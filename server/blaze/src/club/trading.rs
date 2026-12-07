//! The club's side of the transfer market: its bids, watch list, trade pile
//! and sales. Saved with the club and settled whenever the club is looked at.
//!
//! Replies are `FutISSearchServerResponse` and its relatives; request bodies
//! are built by 0x100C8900 (bid), 0x100C5B60 (list), 0x100C4440 (watch).
//! Who buys, and when, is this project's own (market.rs).

use super::{json, Club, TRADE_PILE, WATCH_LIST};
use crate::cards::CardDb;
use crate::http::Reply;
use crate::json::{parse, Value};
use crate::learn::{observe, Trade};
use crate::market::{self, Listing, FIRST_MARKET_ID};

/// Watch states.
pub const WATCHING: i64 = 0;
pub const LEADING: i64 = 1;
pub const OUTBID: i64 = 2;
pub const WON: i64 = 3;
/// Won and moved out of the watch list. Kept for a day, because the game
/// goes on naming the card by the listing's id.
pub const COLLECTED: i64 = 4;
const KEEP_COLLECTED: u64 = 86_400;

/// Someone else's auction the club watches or bids on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Watch {
    pub trade_id: i64,
    pub state: i64,
    /// The club's latest bid; while leading, these coins are held.
    pub bid: i64,
    pub bid_at: u64,
    /// The club's item once won, else 0.
    pub item: i64,
}

/// A card in the trade pile. `trade_id` 0 means not listed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sale {
    pub trade_id: i64,
    pub item: i64,
    /// Kept here because a sold card leaves the club.
    pub card: i64,
    pub starting_bid: i64,
    pub buy_now: i64,
    pub listed: u64,
    pub ends: u64,
    /// The price it sold for; 0 while unsold.
    pub sold: i64,
}

/// Tax taken from every sale, in percent (FUT 13).
const TAX: i64 = 5;

fn fields(line: &str) -> Vec<i64> {
    line.split('|').filter_map(|v| v.parse().ok()).collect()
}

impl Watch {
    pub fn parse(line: &str) -> Option<Watch> {
        let [trade_id, state, bid, bid_at, item] = fields(line).try_into().ok()?;
        Some(Watch { trade_id, state, bid, bid_at: bid_at as u64, item })
    }

    pub fn line(&self) -> String {
        format!("watch={}|{}|{}|{}|{}\n", self.trade_id, self.state, self.bid, self.bid_at, self.item)
    }
}

impl Sale {
    pub fn parse(line: &str) -> Option<Sale> {
        let [trade_id, item, card, starting_bid, buy_now, listed, ends, sold] = fields(line).try_into().ok()?;
        Some(Sale { trade_id, item, card, starting_bid, buy_now, listed: listed as u64, ends: ends as u64, sold })
    }

    pub fn line(&self) -> String {
        format!(
            "sale={}|{}|{}|{}|{}|{}|{}|{}\n",
            self.trade_id, self.item, self.card, self.starting_bid, self.buy_now, self.listed, self.ends, self.sold
        )
    }

    /// When someone buys it and for how much, if anyone will: a fair Buy Now
    /// goes within five minutes, else a fair starting price sells at the end.
    fn buyer(&self, db: &CardDb) -> Option<(u64, i64)> {
        let value = market::price(db, self.card, self.listed / crate::learn::WINDOW);
        if self.buy_now > 0 && self.buy_now <= value * 105 / 100 {
            let wait = 30 + (self.trade_id as u64).wrapping_mul(97) % 270;
            return Some(((self.listed + wait).min(self.ends), self.buy_now));
        }
        let bid = value * 95 / 100;
        (self.starting_bid <= bid).then(|| {
            let top = if self.buy_now > 0 { self.buy_now - 1 } else { i64::MAX };
            (self.ends, bid.min(top).max(self.starting_bid))
        })
    }

    fn active(&self, now: u64) -> bool {
        self.trade_id != 0 && self.sold == 0 && now < self.ends
    }
}

/// A refused market action: the status picks the client's message (461
/// permission denied, 470 not enough coins, 478 no such trade; 0x100B6600).
fn refuse(status: &'static str, code: u32) -> Option<Reply> {
    Some(Reply {
        ctype: "application/json",
        headers: vec![(crate::http::STATUS, status.to_string())],
        body: format!("{{\"code\":{code},\"reason\":\"refused\",\"message\":\"the market refused this\"}}"),
    })
}

const NOT_ALLOWED: (&str, u32) = ("461 Permission Denied", 461);
const NO_COINS: (&str, u32) = ("470 Not Enough Credits", 470);
const NO_TRADE: (&str, u32) = ("478 No Trade Exists", 478);

#[allow(clippy::too_many_arguments)]
fn entry(
    trade_id: i64,
    item: &str,
    // None for a card that has never been listed: see `sale_entry`.
    state: Option<&str>,
    bid_state: &str,
    (starting_bid, current_bid, buy_now): (i64, i64, i64),
    expires: i64,
    watched: bool,
    (seller, established): (&str, u64),
) -> String {
    let state = state.map(|s| format!("\"tradeState\":\"{s}\",")).unwrap_or_default();
    format!(
        "{{\"tradeId\":{trade_id},\"itemData\":{item},{state}\"buyNowPrice\":{buy_now},\"currentBid\":{current_bid},\"offers\":0,\"watched\":{watched},\"bidState\":\"{bid_state}\",\"startingBid\":{starting_bid},\"expires\":{expires},\"sellerName\":\"{seller}\",\"sellerEstablished\":{established}}}"
    )
}

/// The ids a request names, in its path or in `tradeIds=` (the card detail
/// screen, 0x100C3B43), `tradeId=` or `idList=`.
fn ids(call: &str, query: &str) -> Vec<i64> {
    let named = query
        .split('&')
        .filter_map(|p| ["tradeIds=", "tradeId=", "idList="].iter().find_map(|key| p.strip_prefix(key)))
        .flat_map(|v| v.split(','));
    call.split('/').chain(named).filter_map(|v| v.parse().ok()).collect()
}

impl Club {
    /// Item ids held in the trade pile or won and not yet collected.
    pub(super) fn held(&self, item: i64) -> bool {
        self.sales.iter().any(|s| s.item == item && s.sold == 0)
            || self.watches.iter().any(|w| w.state == WON && w.item == item)
    }

    /// The club item behind an id the client sends: a won listing keeps the
    /// listing's item id on the client until it is moved.
    pub(super) fn resolve(&self, id: i64) -> i64 {
        if id < FIRST_MARKET_ID {
            return id;
        }
        self.watches.iter().find(|w| w.trade_id == id && w.item != 0).map_or(id, |w| w.item)
    }

    /// Forget any market record of a card that is leaving.
    pub(super) fn drop_trades(&mut self, item: i64) {
        self.sales.retain(|s| s.item != item || s.sold != 0);
        for watch in self.watches.iter_mut().filter(|w| w.state == WON && w.item == item) {
            watch.state = COLLECTED;
        }
    }

    /// Carry out what has happened since the last look: sales, outbids and
    /// auctions won. True if anything changed.
    pub fn settle(&mut self, db: &CardDb, now: u64) -> bool {
        let mut changed = false;
        let watched = self.watches.len();
        self.watches.retain(|w| w.state != COLLECTED || now < w.bid_at + KEEP_COLLECTED);
        changed |= self.watches.len() != watched;
        for i in 0..self.sales.len() {
            let sale = self.sales[i];
            if sale.trade_id == 0 || sale.sold != 0 {
                continue;
            }
            if let Some((at, price)) = sale.buyer(db)
                && now >= at
            {
                self.sales[i].sold = price;
                self.coins += price - price * TAX / 100;
                observe(db, sale.card, Trade::Sold(price), now);
                self.remove_card(sale.item);
                changed = true;
            }
        }
        for i in 0..self.watches.len() {
            let watch = self.watches[i];
            if watch.state != LEADING {
                continue;
            }
            let Some(l) = market::find(db, watch.trade_id, now) else {
                self.coins += watch.bid;
                self.watches[i].state = OUTBID;
                changed = true;
                continue;
            };
            let answered = (watch.bid_at + 20 + watch.bid_at % 40).min(l.ends.saturating_sub(1));
            if watch.bid < l.ceiling && now >= answered {
                self.coins += watch.bid;
                self.watches[i].state = OUTBID;
                changed = true;
            } else if now >= l.ends {
                self.watches[i].state = WON;
                self.watches[i].item = self.add_card(l.card);
                observe(db, l.card, Trade::Bought(watch.bid), now);
                changed = true;
            }
        }
        changed
    }

    fn market_entry(&self, db: &CardDb, l: &Listing, now: u64) -> Option<String> {
        let watch = self.watches.iter().find(|w| w.trade_id == l.trade_id);
        let others = market::others_bid(l, now);
        let (current, bid_state) = match watch {
            Some(w) if w.state == LEADING => (w.bid, "highest"),
            Some(w) if w.state == OUTBID => ((w.bid + market::step(w.bid)).max(others).min(l.buy_now), "outbid"),
            Some(w) if w.item != 0 => (w.bid, if w.bid >= l.buy_now { "buyNow" } else { "highest" }),
            _ => (others, "none"),
        };
        let over = now >= l.ends || watch.is_some_and(|w| w.item != 0);
        let state = match over {
            false => "active",
            true if current > 0 => "closed",
            true => "expired",
        };
        let item = self.any_item(db, l.trade_id, l.card, if over { "free" } else { "forSale" }, l.ends, 0);
        let expires = if over { -1 } else { (l.ends - now) as i64 };
        let prices = (l.starting_bid, current, l.buy_now);
        let watched = watch.is_some_and(|w| w.state != COLLECTED);
        Some(entry(l.trade_id, &item, Some(state), bid_state, prices, expires, watched, (&l.seller.name, l.seller.established)))
    }

    fn sale_entry(&self, db: &CardDb, sale: &Sale, now: u64) -> Option<String> {
        // The game acts on a Transfer List card only if its state is none or
        // expired (`tradepile` screen). It reads "inactive" as cancelled, and
        // an unknown word as -1: with either, pressing on the card does
        // nothing. A card never listed must have no state at all.
        let (state, current, expires) = if sale.trade_id == 0 {
            (None, 0, 0)
        } else if sale.sold != 0 {
            (Some("closed"), sale.sold, -1)
        } else if now < sale.ends {
            // A buyer who will take it at the end bids halfway through.
            let bid_on = sale.buyer(db).is_some_and(|(at, _)| at == sale.ends) && now * 2 >= sale.listed + sale.ends;
            (Some("active"), if bid_on { sale.starting_bid } else { 0 }, (sale.ends - now) as i64)
        } else {
            (Some("expired"), 0, -1)
        };
        let shown = if state == Some("active") { "forSale" } else { "free" };
        let item = self.any_item(db, sale.item, sale.card, shown, sale.listed, sale.sold);
        let prices = (sale.starting_bid, current, sale.buy_now);
        Some(entry(sale.trade_id, &item, state, "none", prices, expires, false, (&self.name, self.established)))
    }

    fn auctions(&self, entries: Vec<String>, total: usize) -> Option<Reply> {
        json(format!(
            "{{\"credits\":{},\"total\":{total},\"auctionInfo\":[{}],\"duplicateItemIdList\":[]}}",
            self.coins,
            entries.join(",")
        ))
    }

    fn sale_by_trade(&self, id: i64) -> Option<&Sale> {
        self.sales.iter().find(|s| s.trade_id == id && id != 0)
    }

    /// `{"bid":n}` on a listing: Buy Now if it reaches the Buy Now price.
    fn bid(&mut self, db: &CardDb, trade_id: i64, amount: i64, now: u64) -> Option<Reply> {
        let Some(l) = market::find(db, trade_id, now) else { return refuse(NO_TRADE.0, NO_TRADE.1) };
        let at = self.watches.iter().position(|w| w.trade_id == trade_id);
        let watch = at.map(|i| self.watches[i]);
        let others = market::others_bid(&l, now);
        let current = match watch {
            Some(w) if w.state == LEADING => w.bid,
            Some(w) if w.state == OUTBID => (w.bid + market::step(w.bid)).max(others),
            _ => others,
        };
        let least = if current == 0 { l.starting_bid } else { current + market::step(current) };
        let price = amount.min(l.buy_now);
        if l.ends <= now || watch.is_some_and(|w| w.item != 0) || (price < l.buy_now && price < least) {
            return refuse(NOT_ALLOWED.0, NOT_ALLOWED.1);
        }
        // A card bought outright never goes on the watch list.
        if at.is_none() && price < l.buy_now && !self.make_watch_room(db, now) {
            return refuse(NOT_ALLOWED.0, NOT_ALLOWED.1);
        }
        // Raising your own bid costs only the difference.
        let held = watch.filter(|w| w.state == LEADING).map_or(0, |w| w.bid);
        if self.coins < price - held {
            return refuse(NO_COINS.0, NO_COINS.1);
        }
        self.coins -= price - held;
        let mut next = Watch { trade_id, state: LEADING, bid: price, bid_at: now, item: 0 };
        if price >= l.buy_now {
            // Bought outright, it is a new item at once: the game goes to its
            // unassigned cards for it (`FUT_UNASSIGNED_CARDS`, the search
            // screen's script). A card won by bidding waits on the watch list.
            next.state = COLLECTED;
            next.item = self.add_card(l.card);
            observe(db, l.card, Trade::Bought(price), now);
            self.pending.push(next.item);
        }
        match self.watches.iter().position(|w| w.trade_id == trade_id) {
            Some(i) => self.watches[i] = next,
            None => self.watches.push(next),
        }
        json(format!("{{\"credits\":{}}}", self.coins))
    }

    /// The auctions on the watch list.
    fn listed_watches(&self) -> impl Iterator<Item = &Watch> {
        self.watches.iter().filter(|w| w.state != COLLECTED)
    }

    /// Make room for one more watched auction, dropping finished ones that
    /// were never won.
    fn make_watch_room(&mut self, db: &CardDb, now: u64) -> bool {
        if self.listed_watches().count() >= WATCH_LIST as usize {
            self.watches.retain(|w| {
                w.item != 0 || w.state == LEADING || market::find(db, w.trade_id, now).is_some_and(|l| l.ends > now)
            });
        }
        self.listed_watches().count() < WATCH_LIST as usize
    }

    /// Put a card in the trade pile. False if it is full or the card isn't
    /// the club's.
    pub(super) fn to_trade_pile(&mut self, item: i64) -> bool {
        let Some(card) = self.card(item) else { return false };
        if self.sales.iter().any(|s| s.item == item && s.sold == 0) {
            return true;
        }
        if self.sales.len() >= TRADE_PILE as usize {
            return false;
        }
        self.pending.retain(|&p| p != item);
        self.drop_trades(item);
        self.unpick(item);
        for worn in self.worn.iter_mut().filter(|w| **w == item) {
            *worn = 0;
        }
        self.sales.push(Sale { trade_id: 0, item, card, starting_bid: 0, buy_now: 0, listed: 0, ends: 0, sold: 0 });
        true
    }

    /// `{"itemData":{"id":n},"startingBid":n,"buyNowPrice":n,"duration":s}`.
    fn list(&mut self, db: &CardDb, request: &Value, now: u64) -> Option<Reply> {
        let data = request.get("itemData")?;
        let data = data.items().first().unwrap_or(data);
        let item = self.resolve(data.get("id").and_then(Value::int)?);
        let number = |key: &str| request.get(key).and_then(Value::int).unwrap_or(0);
        let (starting_bid, buy_now) = (number("startingBid"), number("buyNowPrice"));
        let priced = (150..=15_000_000).contains(&starting_bid) && (buy_now == 0 || (starting_bid..=15_000_000).contains(&buy_now));
        let listed = self.sales.iter().any(|s| s.item == item && s.active(now));
        if !priced || listed || !self.to_trade_pile(item) {
            return refuse(NOT_ALLOWED.0, NOT_ALLOWED.1);
        }
        self.next_trade += 1;
        let ends = now + number("duration").clamp(3_600, 259_200) as u64;
        let trade_id = self.next_trade;
        let sale = self.sales.iter_mut().find(|s| s.item == item && s.sold == 0)?;
        // Listed again after it ended unsold.
        if sale.trade_id != 0 && now >= sale.ends {
            observe(db, sale.card, Trade::Unsold, now);
        }
        *sale = Sale { trade_id, starting_bid, buy_now, listed: now, ends, ..*sale };
        json(format!("{{\"id\":{trade_id}}}"))
    }

    /// The market calls other than deletes. None if this isn't one.
    pub(super) fn market(&mut self, db: &CardDb, method: &str, call: &str, query: &str, body: &str, now: u64) -> Option<Reply> {
        match (method, call) {
            ("GET", "auctionhouse") => {
                let wanted = market::Search::parse(query);
                let (found, total) = market::search(db, &wanted, now);
                let entries = found.iter().filter_map(|l| self.market_entry(db, l, now)).collect();
                self.auctions(entries, total)
            }
            (_, "auctionhouse") => self.list(db, &parse(body)?, now),
            ("GET", "tradePile") => {
                let entries: Vec<String> = self.sales.iter().filter_map(|s| self.sale_entry(db, s, now)).collect();
                let total = entries.len();
                self.auctions(entries, total)
            }
            ("GET", "watchList") => {
                let entries: Vec<String> = self
                    .listed_watches()
                    .filter_map(|w| market::find(db, w.trade_id, now))
                    .filter_map(|l| self.market_entry(db, &l, now))
                    .collect();
                let total = entries.len();
                self.auctions(entries, total)
            }
            // `{"auctionInfo":[{"id":tradeId}]}`.
            (_, "watchList") => {
                let request = parse(body)?;
                for wanted in request.get("auctionInfo").map(Value::items).unwrap_or_default() {
                    let id = wanted.get("id").and_then(Value::int)?;
                    if market::find(db, id, now).is_none() {
                        return refuse(NO_TRADE.0, NO_TRADE.1);
                    }
                    if !self.watches.iter().any(|w| w.trade_id == id) {
                        if !self.make_watch_room(db, now) {
                            return refuse(NOT_ALLOWED.0, NOT_ALLOWED.1);
                        }
                        self.watches.push(Watch { trade_id: id, state: WATCHING, bid: 0, bid_at: 0, item: 0 });
                    }
                }
                json("{}".into())
            }
            ("GET", _) if call == "trade" || call.starts_with("trade/") => {
                // Offers of cards for cards are not made here.
                if call.ends_with("/offer") {
                    return json("{\"offer\":[]}".into());
                }
                let entries: Vec<String> = ids(call, query)
                    .iter()
                    .filter_map(|&id| match self.sale_by_trade(id) {
                        Some(sale) => self.sale_entry(db, sale, now),
                        None => market::find(db, id, now).and_then(|l| self.market_entry(db, &l, now)),
                    })
                    .collect();
                // An empty list crashes the game (live, 2026-12-03).
                if entries.is_empty() {
                    return refuse(NO_TRADE.0, NO_TRADE.1);
                }
                json(format!("{{\"credits\":{},\"auctionInfo\":[{}]}}", self.coins, entries.join(",")))
            }
            _ if call == "trade" || call.starts_with("trade/") => {
                let request = parse(body)?;
                // An offer of cards alone has no bid: not made here, so refused.
                let amount = request.get("bid").and_then(Value::int).unwrap_or(0);
                let id = ids(call, query).first().copied().or_else(|| request.get("tradeId").and_then(Value::int))?;
                self.bid(db, id, amount, now)
            }
            _ => None,
        }
    }

    /// `ut/delete/<game>/trade...`: clear sold and unsold listings (an unsold
    /// card goes back to the club). `.../watchList`: stop watching.
    pub(super) fn market_delete(&mut self, db: &CardDb, call: &str, query: &str, now: u64) -> bool {
        let named = ids(call, query);
        if call.starts_with("watchList") {
            // A leading bid stays: the coins are in it.
            self.watches.retain(|w| !named.contains(&w.trade_id) || w.state == LEADING || w.state == COLLECTED);
            return true;
        }
        if call.starts_with("trade") {
            self.sales.retain(|s| {
                let wanted = if named.is_empty() { s.sold != 0 } else { named.contains(&s.trade_id) };
                let gone = wanted && !s.active(now);
                // Taken back after it ended unsold.
                if gone && s.trade_id != 0 && s.sold == 0 {
                    observe(db, s.card, Trade::Unsold, now);
                }
                !gone
            });
            return true;
        }
        false
    }

    /// The hub's `tradePile` and `watchlist` counts.
    pub(super) fn market_summary(&self, db: &CardDb, now: u64) -> String {
        let selling = self.sales.iter().filter(|s| s.active(now)).count();
        // The Transfer Market tile's live auction count.
        let live = market::live(db, now) + selling;
        let sold = self.sales.iter().filter(|s| s.sold != 0).count();
        let of = |state: i64| self.watches.iter().filter(|w| w.state == state).count();
        format!(
            "\"auctionCount\":{live},\"tradePile\":{{\"count\":{},\"selling\":{selling},\"sold\":{sold},\"notification\":{sold}}},\"watchlist\":{{\"count\":{},\"winning\":{},\"outbid\":{},\"notification\":{}}}",
            self.sales.len(),
            self.listed_watches().count(),
            of(LEADING),
            of(OUTBID),
            of(WON)
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::club::tests::fake;

    const NOW: u64 = 1_796_000_000;

    fn club(db: &CardDb) -> Club {
        let mut club = Club::new(db, "Mine", "MIN", NOW);
        club.coins = 100_000;
        club
    }

    fn first_listing(db: &CardDb) -> Listing {
        let (found, total) = market::search(db, &market::Search::parse("type=player&start=0&num=16"), NOW);
        assert!(total > 100 && found.len() == 16);
        // Pick one with time to spare.
        found.into_iter().find(|l| l.ends > NOW + 600).unwrap_or_else(|| {
            let (more, _) = market::search(db, &market::Search::parse("start=500&num=1"), NOW);
            more[0].clone()
        })
    }

    #[test]
    fn a_bought_card_moves_through_new_items_to_a_listing() {
        let db = fake();
        let mut club = club(&db);
        let l = first_listing(&db);
        let before = club.in_club().count();
        let offer = format!("trade/{}/offer", l.trade_id);
        let bought = format!("{{\"bid\":{},\"itemData\":[]}}", l.buy_now);
        club.market(&db, "POST", &offer, "", &bought, NOW).unwrap();
        let item = club.watches[0].item;
        assert_eq!((club.pending.contains(&item), club.listed_watches().count()), (true, 0), "bought: a new item");

        // The requests the game sends next, naming the card by the listing.
        let to = |pile: &str| {
            parse(&format!("{{\"itemData\":[{{\"id\":{},\"pile\":\"{pile}\",\"swap\":0,\"tradeId\":0}}]}}", l.trade_id)).unwrap()
        };
        let moved = club.move_items(&to("purchased")).unwrap();
        assert!(moved.contains("\"pile\":\"purchased\",\"success\":true"), "{moved}");
        assert_eq!((club.pending.contains(&item), club.listed_watches().count()), (true, 0));
        assert_eq!(club.in_club().count(), before);

        assert!(club.move_items(&to("trade")).unwrap().contains("\"success\":true"));
        let pile = club.market(&db, "GET", "tradePile", "", "", NOW).unwrap().body;
        assert!(pile.contains("\"tradeId\":0") && !pile.contains("tradeState"), "never listed, no state: {pile}");
        let ask = format!("{{\"itemData\":{{\"id\":{}}},\"startingBid\":200,\"buyNowPrice\":500,\"duration\":3600}}", l.trade_id);
        let listed = club.market(&db, "POST", "auctionhouse", "", &ask, NOW).unwrap();
        assert_eq!(listed.body, "{\"id\":1}");
        assert!(club.sales.iter().any(|s| s.item == item && s.trade_id == 1));
    }

    #[test]
    fn buyers_pay_for_pace_the_big_leagues_and_names() {
        let mut db = fake();
        db.leagues = [(1, 13), (2, 99)].into();
        let card = |id, rating, position, team, pace| crate::cards::Player {
            id, name: String::new(), nation: 14, rating, position, team, rare: 1, attributes: [pace, 70, 60, 70, 40, 70],
        };
        let price = |p: crate::cards::Player| market::value(&db, &p);
        // A quick silver forward in England costs more than an ordinary gold.
        let silver = price(card(5, 74, 25, 1, 93));
        assert!(silver > 10 * price(card(5, 74, 25, 1, 70)));
        assert!(silver > price(card(5, 82, 25, 2, 80)));
        assert!(price(card(5, 82, 25, 1, 80)) > price(card(5, 82, 25, 2, 80)));
        // A keeper's first number is not pace.
        assert_eq!(price(card(5, 74, 0, 2, 93)), price(card(5, 74, 0, 2, 50)));
        // A wanted name, and his special card too.
        assert!(price(card(41236, 88, 25, 2, 77)) > 5 * price(card(5, 88, 25, 2, 77)));
        assert!(price(card(15 << 24 | 41236, 88, 25, 2, 77)) > 5 * price(card(15 << 24 | 5, 88, 25, 2, 77)));
    }

    #[test]
    fn items_are_sold_on_the_market_too() {
        let mut db = fake();
        db.consumables = vec![crate::cards::Consumable { id: 5_001_001, subtype: 201, rating: 80, rare: true, amount: [8; 3] }];
        let mut club = club(&db);
        for (kind, item_type) in [("development&cat=contract", "contract"), ("staff", "manager"), ("ball", "ball"), ("clubInfo&cat=kit", "kit")] {
            let query = format!("type={kind}&start=0&num=16");
            let (found, total) = market::search(&db, &market::Search::parse(&query), NOW);
            assert!(total > 0, "{kind}");
            for l in &found {
                let again = market::find(&db, l.trade_id, NOW).unwrap();
                assert_eq!((again.card, again.buy_now, again.ends), (l.card, l.buy_now, l.ends), "{kind}");
                assert!(l.trade_id >= FIRST_MARKET_ID && l.trade_id <= i64::from(i32::MAX));
            }
            let page = club.market(&db, "GET", "auctionhouse", &query, "", NOW).unwrap().body;
            assert!(page.contains(&format!("\"itemType\":\"{item_type}\"")), "{kind}: {page}");
        }
        assert_eq!(market::search(&db, &market::Search::parse("type=staff&cat=physio"), NOW).1, 0);

        // Buy a contract, then sell it from the trade pile.
        let (found, _) = market::search(&db, &market::Search::parse("type=development"), NOW);
        let l = found[0].clone();
        assert!(club.bid(&db, l.trade_id, l.buy_now, NOW).unwrap().headers.is_empty());
        let item = club.watches[0].item;
        assert_eq!(club.card(item), Some(5_001_001));
        let body = format!("{{\"itemData\":[{{\"id\":{},\"pile\":\"trade\"}}]}}", l.trade_id);
        assert!(club.move_items(&parse(&body).unwrap()).unwrap().contains("\"success\":true"));
        let value = market::worth(&db, 5_001_001);
        let ask = format!("{{\"itemData\":{{\"id\":{item}}},\"startingBid\":150,\"buyNowPrice\":{value},\"duration\":3600}}");
        assert!(club.list(&db, &parse(&ask).unwrap(), NOW).unwrap().headers.is_empty());
        let pile = club.market(&db, "GET", "tradePile", "", "", NOW).unwrap().body;
        assert!(pile.contains("\"itemType\":\"contract\"") && pile.contains("\"tradeState\":\"active\""), "{pile}");
        let coins = club.coins;
        club.settle(&db, NOW + 3_601);
        assert_eq!((club.coins, club.card(item)), (coins + value - value * 5 / 100, None));
    }

    #[test]
    fn the_card_detail_request_finds_its_listing() {
        let db = fake();
        let mut club = club(&db);
        let l = first_listing(&db);
        // The path and query the game sent before it crashed on an empty list.
        let query = format!("tradeIds={}", l.trade_id);
        let reply = club.market(&db, "GET", "trade", &query, "", NOW).unwrap();
        assert!(reply.body.contains(&format!("\"tradeId\":{}", l.trade_id)), "{}", reply.body);
        let unknown = club.market(&db, "GET", "trade", "tradeIds=99", "", NOW).unwrap();
        assert!(unknown.headers[0].1.starts_with("478"));
    }

    #[test]
    fn a_trade_id_names_the_same_listing() {
        let db = fake();
        let l = first_listing(&db);
        let again = market::find(&db, l.trade_id, NOW + 100).unwrap();
        assert_eq!((again.card, again.buy_now, again.ends), (l.card, l.buy_now, l.ends));
        // Still the same auction after it has ended.
        assert_eq!(market::find(&db, l.trade_id, l.ends + 30).unwrap().ends, l.ends);
        assert!(l.trade_id >= FIRST_MARKET_ID && l.trade_id <= i64::from(i32::MAX));
        assert!(market::find(&db, 7, NOW).is_none());
    }

    #[test]
    fn buy_now_pays_and_the_card_is_a_new_item() {
        let db = fake();
        let mut club = club(&db);
        let l = first_listing(&db);
        let before = club.in_club().count();
        let reply = club.bid(&db, l.trade_id, l.buy_now, NOW).unwrap();
        assert!(reply.headers.is_empty(), "{}", reply.body);
        assert_eq!(club.coins, 100_000 - l.buy_now);
        // Among the new items, not the watch list, and not yet in the club.
        let item = club.watches[0].item;
        assert_eq!((club.pending.contains(&item), club.listed_watches().count(), club.in_club().count()), (true, 0, before));
        let moved = club.move_items(&parse(&format!("{{\"itemData\":[{{\"id\":{},\"pile\":\"club\"}}]}}", l.trade_id)).unwrap()).unwrap();
        assert!(moved.contains("\"success\":true"), "{moved}");
        assert!(club.listed_watches().count() == 0 && club.in_club().count() == before + 1);
    }

    #[test]
    fn many_purchases_do_not_fill_the_watch_list() {
        let db = fake();
        let mut club = club(&db);
        club.coins = 100_000_000;
        let (found, _) = market::search(&db, &market::Search::parse("start=0&num=100"), NOW);
        let live: Vec<&Listing> = found.iter().filter(|l| l.ends > NOW).take(WATCH_LIST as usize + 3).collect();
        assert!(live.len() > WATCH_LIST as usize, "{} live listings", live.len());
        for l in live {
            let reply = club.bid(&db, l.trade_id, l.buy_now, NOW).unwrap();
            assert!(reply.headers.is_empty(), "{}", reply.body);
        }
    }

    #[test]
    fn a_low_bid_is_outbid_and_refunded_a_high_one_wins() {
        let db = fake();
        let l = first_listing(&db);
        let mut low = club(&db);
        let current = market::others_bid(&l, NOW);
        let least = if current == 0 { l.starting_bid } else { current + market::step(current) };
        if least < l.ceiling {
            low.bid(&db, l.trade_id, least, NOW);
            assert!(low.settle(&db, NOW + 90));
            assert_eq!((low.watches[0].state, low.coins), (OUTBID, 100_000));
        }
        let mut high = club(&db);
        let top = l.ceiling.max(least);
        if top < l.buy_now {
            high.bid(&db, l.trade_id, top, NOW);
            high.settle(&db, l.ends + 1);
            assert_eq!((high.watches[0].state, high.coins), (WON, 100_000 - top));
        }
        // Too little, or more than the club has.
        let mut poor = club(&db);
        poor.coins = 0;
        assert!(poor.bid(&db, l.trade_id, l.buy_now, NOW).unwrap().headers[0].1.starts_with("470"));
        assert!(poor.bid(&db, l.trade_id, 1, NOW).unwrap().headers[0].1.starts_with("461"));
    }

    #[test]
    fn a_fairly_priced_card_sells_less_tax_and_a_dear_one_does_not() {
        let db = fake();
        let mut club = club(&db);
        let (item, dear) = (club.slots[1], club.slots[2]);
        let value = market::worth(&db, club.card(item).unwrap());
        for (id, buy_now) in [(item, value), (dear, value * 20)] {
            let body = format!("{{\"itemData\":{{\"id\":{id}}},\"startingBid\":{},\"buyNowPrice\":{buy_now},\"duration\":3600}}", if id == item { 150 } else { buy_now - 100 });
            let reply = club.list(&db, &parse(&body).unwrap(), NOW).unwrap();
            assert!(reply.headers.is_empty(), "{}", reply.body);
        }
        assert!(!club.slots.contains(&item), "a listed card leaves the squad");
        club.settle(&db, NOW + 3_601);
        assert_eq!(club.coins, 100_000 + value - value * 5 / 100);
        assert!(club.card(item).is_none() && club.card(dear).is_some());
        assert!(club.market_summary(&db, NOW + 3_601).contains("\"sold\":1"));
        // Clearing sold items keeps the unsold one listed as expired.
        assert!(club.market_delete(&db, "trade", "", NOW + 3_601));
        assert_eq!(club.sales.len(), 1);
    }
}
