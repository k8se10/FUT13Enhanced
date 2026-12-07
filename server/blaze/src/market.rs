//! Other sellers' auctions on the transfer market.
//!
//! Nothing here is stored: a listing is worked out from the clock, so the
//! market is always full and a trade id alone says which card it is, what it
//! costs and when it ends. Prices, bidding and seller names are this project's
//! own (EA never published a price model). Later, bot managers with their own
//! coins and cards can replace this (known_issues #10).

use crate::cards::{training, CardDb, Player, Training};

/// How long every generated auction runs.
const WINDOW: u64 = crate::learn::WINDOW;
/// Ids from here are generated listings; the club's own are small numbers.
pub const FIRST_MARKET_ID: i64 = 1 << 30;

const SELLERS: [&str; 24] = [
    "Rovers FC", "Athletic 09", "Dynamo XI", "The Reds", "Park Lane", "Kop End", "Samba Stars", "Tiki Taka",
    "North Bank", "Calcio Club", "Old Boys", "Counter FC", "Galacticos", "Sunday Side", "Route One", "False Nine",
    "Catenaccio", "Wing Play", "Total FC", "Super Subs", "Clean Sheet", "Top Bins", "Park The Bus", "Golden Boot",
];

#[derive(Debug, Clone)]
pub struct Listing {
    pub trade_id: i64,
    /// Card database id (a special's has its version in the top bits).
    pub card: i64,
    pub starting_bid: i64,
    pub buy_now: i64,
    /// Unix time the auction ends.
    pub ends: u64,
    pub seller: &'static str,
    /// What other buyers will bid up to. A bid of at least this holds.
    pub ceiling: i64,
    /// Seeds the other buyers' behaviour.
    seed: u64,
}

fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// The smallest raise at a price (FUT's bidding steps).
pub fn step(price: i64) -> i64 {
    match price {
        ..1_000 => 50,
        1_000..10_000 => 100,
        10_000..50_000 => 250,
        50_000..100_000 => 500,
        _ => 1_000,
    }
}

fn round_price(price: i64) -> i64 {
    price / step(price) * step(price)
}

/// Players buyers wanted well beyond what their numbers say, by player id,
/// with what that multiplies their price by: Ronaldo, Messi (less than his
/// rating alone gives), Ribery, Robben, Ibrahimovic, Neymar, Thiago Silva,
/// Dani Alves, Marcelo, Agbonlahor and Reus.
const DEMAND: [(i64, f64); 11] = [
    (20801, 1.5), (158023, 0.7), (156616, 1.8), (9014, 2.5), (41236, 8.0), (190871, 7.0), (164240, 2.2),
    (146530, 6.0), (176676, 4.0), (164469, 6.0), (188350, 3.0),
];

/// Wide players and forwards, by position id.
const ATTACKERS: [i64; 9] = [12, 16, 18, 20, 21, 22, 23, 25, 27];

/// What pace does to a price: most for a silver quick enough to run past gold
/// defenders, then for wide players, forwards and full backs.
fn pace_premium(p: &Player) -> f64 {
    // A keeper's first number is not pace.
    if p.position == 0 {
        return if p.rating >= 75 { 0.7 } else { 1.0 };
    }
    let pace = p.attributes[0];
    let steps = |table: &[(i64, f64)], other: f64| table.iter().find(|s| pace >= s.0).map_or(other, |s| s.1);
    let attacker = ATTACKERS.contains(&p.position);
    let full_back = matches!(p.position, 2 | 3 | 7 | 8);
    let centre_back = p.position == 5;
    match p.rating {
        75.. if attacker => steps(&[(95, 3.0), (92, 2.2), (89, 1.8), (86, 1.4), (82, 1.1), (75, 0.8)], 0.5),
        75.. if full_back => steps(&[(88, 4.0), (83, 2.5), (79, 1.5), (75, 1.0)], 0.6),
        75.. if centre_back => steps(&[(80, 2.5), (75, 1.6), (68, 1.0)], 0.6),
        75.. => steps(&[(85, 2.0), (80, 1.5), (70, 1.0)], 0.8),
        65.. if attacker => steps(&[(92, 30.0), (89, 15.0), (86, 6.0), (82, 2.5)], 1.0),
        65.. if full_back => steps(&[(92, 18.0), (88, 9.0), (83, 3.0)], 1.0),
        65.. if centre_back => steps(&[(90, 15.0), (82, 6.0), (78, 3.0)], 1.0),
        65.. => steps(&[(88, 4.0), (83, 2.0)], 1.0),
        _ if attacker || full_back => steps(&[(92, 8.0), (88, 4.0), (84, 2.0)], 1.0),
        _ => 1.0,
    }
}

/// What a card goes for, in coins: by rating, then by what buyers chased in
/// FUT 13 (pace, the English and Spanish leagues, Brazilians, a few names).
/// Fitted to prices fan guides gave at the time (re_notes/fut13_prices.md).
pub fn value(db: &CardDb, p: &Player) -> i64 {
    let rare = p.rare != 0;
    let base: i64 = match p.rating {
        ..65 => if rare { 350 } else { 200 },
        65..75 => if rare { 500 } else { 300 },
        75..80 => if rare { 900 } else { 600 },
        rating => {
            let gold = match rating {
                80 => 1_000,
                81 => 1_500,
                82 => 2_200,
                83 => 3_200,
                84 => 5_000,
                85 => 11_000,
                86 => 22_000,
                87 => 40_000,
                88 => 70_000,
                89 => 110_000,
                90 => 200_000,
                91 => 320_000,
                92 => 480_000,
                93 => 650_000,
                94 => 850_000,
                95 => 1_200_000,
                96 => 1_800_000,
                _ => 2_500_000,
            };
            if rare { gold } else { gold * 7 / 10 }
        }
    };
    // The best cards are dear for their rating already: traits move them less.
    let weight = match p.rating {
        ..85 => 1.0,
        85..88 => 0.6,
        _ => 0.3,
    };
    let league = match db.leagues.get(&p.team) {
        Some(13) => 1.6,
        Some(53) => 1.25,
        // Italy, Germany and Brazil; then France; then the rest.
        Some(31 | 19 | 7) => 1.0,
        Some(16) => 0.9,
        _ => 0.7,
    };
    let brazilian = match p.nation {
        54 if p.rating < 75 => 1.8,
        54 => 1.15,
        _ => 1.0,
    };
    let strong = if matches!(p.position, 21 | 25) && p.attributes[5] >= 80 { 1.15 } else { 1.0 };
    let skilful = if p.position != 0 && p.attributes[3] >= 88 { 1.25 } else { 1.0 };
    let traits: f64 = [pace_premium(p), league, brazilian, strong, skilful].iter().map(|f| 1.0 + (f - 1.0) * weight).product();
    // A special card's id holds the player's beneath its version.
    let demand = DEMAND.iter().find(|d| d.0 == p.id & 0xFF_FFFF).map_or(1.0, |d| d.1);
    let mut value = (base as f64 * traits * demand) as i64;
    // The special types' `rareflag`s (cards.rs).
    value = match p.rare {
        3 => value * 3 + 5_000,
        5 => value * 8,
        6 => value * 4,
        8 => value * 4,
        11 => value * 5 + 10_000,
        _ => value,
    };
    round_price(value.clamp(200, 10_000_000))
}

/// Every card that can be listed, in an order that stays the same.
fn card_at(db: &CardDb, index: usize) -> Option<&Player> {
    match index.checked_sub(db.players.len()) {
        None => db.players.get(index),
        Some(special) => db.specials.get(special),
    }
}

/// How many of a card are for sale at once, in this window.
fn copies(p: &Player, special: bool, window: u64) -> u64 {
    let roll = mix(window.wrapping_mul(31) ^ p.id as u64);
    match p.rating {
        _ if special => u64::from(roll % 3 == 0),
        ..83 => 3,
        83..86 => 2,
        86..90 => 1,
        _ => u64::from(roll % 2 == 0),
    }
}

/// Staff, club items and consumables take the copy number players never use;
/// their index then names the card and which of its copies this is.
const ITEMS: u64 = 3;
const ITEM_COPIES: u64 = 4;

/// Every card that isn't a player's, in an order that stays the same.
fn items(db: &CardDb) -> Vec<i64> {
    let managers = db.managers.iter().map(|m| m.0);
    let club = db.kits.iter().map(|k| k.0).chain(db.badges.iter().copied());
    let club = club.chain(db.stadiums.iter().copied()).chain(db.balls.iter().copied());
    let staff = db.coaches.iter().map(|c| c.0);
    managers.chain(club).chain(staff).chain(db.consumables.iter().map(|c| c.id)).collect()
}

/// What such a card goes for: by its tier and rarity, more for stadiums and
/// for the position, formation, coach and manager cards buyers paid up for in
/// FUT 13 (re_notes/fut13_prices.md).
fn item_value(db: &CardDb, card: i64) -> i64 {
    let consumable = db.consumable(card);
    let (rating, rare) = consumable.map(|c| (c.rating, c.rare)).or_else(|| db.grades.get(&card).copied()).unwrap_or((0, false));
    let usual = [200, 300, 500][usize::from(crate::cards::tier(rating))] * if rare { 2 } else { 1 };
    // 4-1-2-1-2 above all, then the other shapes squads were built in.
    let shape = |formation| match formation {
        14 => 6_000,
        3 | 8 | 16 => 2_500,
        _ => 800,
    };
    let value = match consumable.and_then(|c| training(c.subtype)) {
        // CAM to CM, then CF to ST, then the way back for each.
        Some(Training::Position { from: 18, to: 14 }) => 8_000,
        Some(Training::Position { from: 21, to: 25 }) => 6_000,
        Some(Training::Position { from: 14 | 25, to: 18 | 21 }) => 3_000,
        Some(Training::Position { .. }) => 1_500,
        Some(Training::PlayerFormation(formation)) => shape(formation),
        Some(Training::ManagerFormation(formation)) => shape(formation) / 2,
        _ if db.stadiums.contains(&card) => usual * 4,
        // Rare silver head coaches were the ones traded.
        _ if rare && crate::cards::tier(rating) == 1 && db.coaches.iter().any(|c| *c == (card, "headCoach")) => 4_000,
        // A manager who adds much to contracts.
        _ if db.boosts.get(&card).is_some_and(|b| b.iter().any(|&(place, per_cent)| place == 0 && per_cent >= 15)) => 2_500,
        _ => usual,
    };
    round_price(value)
}

/// What any card goes for, before what the market has learned.
pub fn worth(db: &CardDb, card: i64) -> i64 {
    db.player(card).map_or_else(|| item_value(db, card), |p| value(db, p))
}

/// What a card goes for in the market window `window`, with what the market
/// has learned from real trades (learn.rs).
pub fn price(db: &CardDb, card: i64, window: u64) -> i64 {
    round_price((worth(db, card) as f64 * crate::learn::factor(db, card, window)) as i64).max(150)
}

/// Consumables are plentiful; there is one of anything else at a time.
fn item_copies(db: &CardDb, card: i64) -> u64 {
    if db.consumable(card).is_some() { 3 } else { 1 }
}

/// Auctions of one card and copy are offset so they don't all end together.
fn offset(card: i64, copy: u64) -> u64 {
    mix((card as u64) << 3 | copy) % WINDOW
}

/// The auction of `card`'s `copy` in `window`; `low` is the part of its trade
/// id that names the two.
fn listing(card: i64, value: i64, low: u64, copy: u64, window: u64) -> Listing {
    let seed = mix(mix(card as u64) ^ window << 4 ^ copy);
    let buy_now = round_price(value * (90 + (seed % 51) as i64) / 100).max(200);
    let starting_bid = round_price(buy_now * (55 + (seed >> 8 & 31) as i64) / 100).max(150).min(buy_now - 50);
    let ceiling = round_price(value * (80 + (seed >> 16 & 31) as i64) / 100).clamp(starting_bid, buy_now - step(buy_now - 1));
    let trade_id = (0x4000 | (window % 0x4000)) << 16 | low;
    Listing {
        trade_id: trade_id as i64,
        card,
        starting_bid,
        buy_now,
        ends: offset(card, copy) + (window + 1) * WINDOW,
        seller: SELLERS[(seed >> 24) as usize % SELLERS.len()],
        ceiling: ceiling.max(starting_bid),
        seed,
    }
}

fn player_listing(db: &CardDb, p: &Player, index: usize, copy: u64, window: u64) -> Listing {
    listing(p.id, price(db, p.id, window), copy << 14 | (index as u64 + 1), copy, window)
}

fn item_listing(db: &CardDb, card: i64, index: usize, copy: u64, window: u64) -> Listing {
    let low = ITEMS << 14 | (index as u64 * ITEM_COPIES + copy + 1);
    listing(card, price(db, card, window), low, copy, window)
}

/// The window a trade id belongs to, for the auction offset by `offset`.
fn window_of(id: u64, offset: u64, now: u64) -> Option<u64> {
    let current = now.saturating_sub(offset) / WINDOW;
    // The id keeps only part of the window number: take the latest match.
    let window = current - current % 0x4000 + (id >> 16 & 0x3FFF);
    if window > current + 1 { window.checked_sub(0x4000) } else { Some(window) }
}

/// The listing a trade id names, running or ended.
pub fn find(db: &CardDb, trade_id: i64, now: u64) -> Option<Listing> {
    if trade_id < FIRST_MARKET_ID || trade_id > i64::from(i32::MAX) {
        return None;
    }
    let id = trade_id as u64;
    let index = (id & 0x3FFF).checked_sub(1)? as usize;
    let copy = id >> 14 & 3;
    if copy == ITEMS {
        let (index, copy) = (index / ITEM_COPIES as usize, index as u64 % ITEM_COPIES);
        let card = *items(db).get(index)?;
        let window = window_of(id, offset(card, copy), now)?;
        return (copy < item_copies(db, card)).then(|| item_listing(db, card, index, copy, window));
    }
    let p = card_at(db, index)?;
    let window = window_of(id, offset(p.id, copy), now)?;
    (copy < copies(p, index >= db.players.len(), window)).then(|| player_listing(db, p, index, copy, window))
}

/// The highest bid from other buyers so far; 0 if nobody has bid.
pub fn others_bid(l: &Listing, now: u64) -> i64 {
    if l.seed >> 32 & 3 == 0 {
        return 0;
    }
    // They start at some point in the hour and work up to their ceiling.
    let elapsed = now.saturating_sub(l.ends.saturating_sub(WINDOW)).min(WINDOW) as i64;
    let first = ((l.seed >> 34) % (WINDOW * 4 / 5)) as i64;
    if elapsed < first {
        return 0;
    }
    let raised = (l.ceiling - l.starting_bid) * (elapsed - first) / (WINDOW as i64 - first);
    round_price(l.starting_bid + raised).max(l.starting_bid)
}

/// How many auctions are running.
pub fn live(db: &CardDb, now: u64) -> usize {
    search(db, &Search::default(), now).1
}

/// What a search asks for (`?type=&start=&num=` and filters, 0x100C1780).
#[derive(Default)]
pub struct Search<'a> {
    pub kind: &'a str,
    pub level: &'a str,
    pub position: &'a str,
    pub zone: &'a str,
    pub nation: i64,
    pub league: i64,
    pub team: i64,
    pub min_bid: i64,
    pub max_bid: i64,
    pub min_buy: i64,
    pub max_buy: i64,
    /// The narrower kind within `kind` (table 0x101733C8).
    pub category: &'a str,
    pub start: usize,
    pub count: usize,
}

impl<'a> Search<'a> {
    pub fn parse(query: &'a str) -> Search<'a> {
        let text = |key: &str| query.split('&').find_map(|p| p.strip_prefix(key)?.strip_prefix('=')).unwrap_or("");
        let number = |key: &str| text(key).parse().unwrap_or(0);
        Search {
            kind: text("type"),
            level: text("lev"),
            position: text("pos"),
            zone: text("zone"),
            nation: number("nat"),
            league: number("leag"),
            team: number("team"),
            min_bid: number("micr"),
            max_bid: number("macr"),
            min_buy: number("minb"),
            max_buy: number("maxb"),
            category: text("cat"),
            start: number("start").max(0) as usize,
            count: match number("num") {
                n @ 1..=100 => n as usize,
                _ => 16,
            },
        }
    }

    /// A club search (`ut/<game>/club`): `level`, `position` (a position or
    /// a zone name), `nation`, `league` and `team`, -1 for any.
    pub fn club(query: &'a str) -> Search<'a> {
        let text = |key: &str| query.split('&').find_map(|p| p.strip_prefix(key)?.strip_prefix('=')).unwrap_or("");
        let number = |key: &str| text(key).parse().unwrap_or(0);
        let position = text("position");
        let zone = matches!(position, "goalKeeper" | "defense" | "midfield" | "attacker");
        Search {
            level: text("level"),
            position: if zone { "" } else { position },
            zone: if zone { position } else { text("zone") },
            nation: number("nation"),
            league: number("league"),
            team: number("team"),
            ..Search::default()
        }
    }

    /// The item types a search for something other than players covers (the
    /// client's `type` table, 0x10173490); none for a player search.
    fn item_kinds(&self) -> &'static [&'static str] {
        match self.kind {
            "staff" => &["manager", "headCoach", "gkCoach", "physio", "fitnessCoach"],
            "clubInfo" => &["kit", "custom"],
            "stadium" => &["stadium"],
            "ball" => &["ball"],
            "training" => &["training"],
            "development" => &["contract", "health", "training"],
            _ => &[],
        }
    }

    /// Whether a card that isn't a player's passes the filters.
    fn wants_item(&self, db: &CardDb, card: i64) -> bool {
        let Some(kind) = db.item_kind(card).filter(|k| self.item_kinds().contains(k)) else { return false };
        let consumable = db.consumable(card);
        let subtype = consumable.map_or(0, |c| c.subtype);
        let category = match self.category {
            "" | "any" => true,
            "manager" | "headCoach" | "fitnessCoach" | "physio" | "kit" | "stadium" | "ball" => kind == self.category,
            "GKCoach" => kind == "gkCoach",
            "badge" => kind == "custom",
            "playerTraining" => (51..=57).contains(&subtype),
            "GKTraining" => (61..=67).contains(&subtype),
            "playerFormation" => (71..=86).contains(&subtype),
            "position" => (91..=110).contains(&subtype),
            "managerFormation" => (121..=136).contains(&subtype),
            "contract" => (201..=202).contains(&subtype),
            "healing" => (211..=218).contains(&subtype),
            "fitness" => (219..=220).contains(&subtype),
            "teamTalks" => (221..=222).contains(&subtype),
            // League logos, and the player categories.
            _ => false,
        };
        let rating = consumable.map(|c| c.rating).or_else(|| db.grades.get(&card).map(|g| g.0)).unwrap_or(0);
        let level = match self.level {
            "bronze" => rating < 65,
            "silver" => (65..75).contains(&rating),
            "gold" => rating >= 75,
            _ => true,
        };
        category && level && (self.nation <= 0 || db.managers.iter().any(|m| m.0 == card && m.1 == self.nation))
    }

    /// Whether a running listing passes the price filters.
    fn affords(&self, l: &Listing, now: u64) -> bool {
        let bid = others_bid(l, now);
        let next = if bid == 0 { l.starting_bid } else { bid + step(bid) };
        l.ends > now + 5
            && (self.min_bid <= 0 || next >= self.min_bid)
            && (self.max_bid <= 0 || next <= self.max_bid)
            && (self.min_buy <= 0 || l.buy_now >= self.min_buy)
            && (self.max_buy <= 0 || l.buy_now <= self.max_buy)
    }

    /// Whether a player passes the card filters (not the prices).
    pub fn wants(&self, db: &CardDb, p: &Player) -> bool {
        let level = match self.level {
            "bronze" => p.rating < 65,
            "silver" => (65..75).contains(&p.rating),
            "gold" => p.rating >= 75,
            _ => true,
        };
        let position = match self.position {
            "" | "any" => true,
            wanted => crate::cards::POSITIONS.iter().any(|(name, id)| *name == wanted && *id == p.position),
        };
        let zone = match self.zone {
            "goalKeeper" => p.position == 0,
            "defense" => (1..=8).contains(&p.position),
            "midfield" => (9..=19).contains(&p.position),
            "attacker" => p.position >= 20,
            _ => true,
        };
        level
            && position
            && zone
            && (self.nation <= 0 || p.nation == self.nation)
            && (self.team <= 0 || p.team == self.team)
            && (self.league <= 0 || db.leagues.get(&p.team) == Some(&self.league))
    }
}

/// One page of the auctions matching a search, ending soonest first, and how
/// many match in all.
pub fn search(db: &CardDb, wanted: &Search, now: u64) -> (Vec<Listing>, usize) {
    let mut found = Vec::new();
    if matches!(wanted.kind, "" | "any" | "player") {
        for index in 0..db.players.len() + db.specials.len() {
            let Some(p) = card_at(db, index).filter(|p| wanted.wants(db, p)) else { continue };
            for copy in 0..ITEMS {
                let window = now.saturating_sub(offset(p.id, copy)) / WINDOW;
                if copy < copies(p, index >= db.players.len(), window) {
                    found.push(player_listing(db, p, index, copy, window));
                }
            }
        }
    } else if !wanted.item_kinds().is_empty() {
        for (index, card) in items(db).into_iter().enumerate().filter(|&(_, card)| wanted.wants_item(db, card)) {
            for copy in 0..item_copies(db, card) {
                let window = now.saturating_sub(offset(card, copy)) / WINDOW;
                found.push(item_listing(db, card, index, copy, window));
            }
        }
    }
    found.retain(|l| wanted.affords(l, now));
    found.sort_by_key(|l| (l.ends, l.trade_id));
    let total = found.len();
    (found.into_iter().skip(wanted.start).take(wanted.count).collect(), total)
}
