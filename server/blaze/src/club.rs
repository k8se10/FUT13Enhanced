//! The player's FUT club: created by `POST ut/game/fifa13/user`, saved in
//! `data/fut_club.txt` (paths.rs), and served by the web calls that follow.
//!
//! Reply keys are the ones each CardsDLL parser reads (re_notes/
//! fut_web_api.md). What a new club holds follows re_notes/
//! fut13_game_design.md: 22 bronze players and a manager, 7 contracts each,
//! 500 coins. Which players, kits, badge, stadium and ball are this
//! project's own choices, as are the free FIFA Points.

/// Things that went wrong while answering, for the server log (http.rs writes
/// them there; the console alone is not seen).
static NOTES: std::sync::Mutex<Vec<String>> = std::sync::Mutex::new(Vec::new());

macro_rules! note {
    ($($arg:tt)*) => {
        NOTES.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(format!($($arg)*))
    };
}

pub fn take_notes() -> Vec<String> {
    std::mem::take(&mut *NOTES.lock().unwrap_or_else(std::sync::PoisonError::into_inner))
}

mod condition;
mod trading;
pub(crate) use condition::Condition;

use crate::competitions;
use crate::totw;
use crate::cards::{CardDb, Player, SQUAD_SLOTS};
use crate::handlers::PERSONA_ID;
use crate::http::Reply;
use crate::json::{self, Value};
use crate::market;
use crate::matches::{self, Outcome};
use crate::shop;
use std::path::Path;
use trading::{Sale, Watch};

const CLUB_FILE: &str = "fut_club.txt";

const START_COINS: i64 = 500;
/// Ball Points, this project's own second currency (never sold): a new club's
/// welcome, what each day adds, and what a won match adds. The game knows it
/// as its "points"; the loader renames it and shows the balance.
const WELCOME_POINTS: i64 = 5_000;
const DAILY_POINTS: i64 = 500;
const WIN_POINTS: i64 = 50;

/// The day a time falls on (midnight UTC), for the daily Ball Points.
fn day(now: u64) -> i64 {
    (now / 86_400) as i64
}
pub(crate) const CONTRACTS: i64 = 7;
/// Players in a new squad; the 23rd place stays empty.
const STARTERS: usize = 22;
const FORMATION: &str = "f442";
/// The first striker's place in the starting eleven.
const CAPTAIN_SLOT: usize = 9;
/// A club that was never named; the game is told it may still rename it.
const DEFAULT_NAME: &str = "FUT13 FC";
const SQUAD_NAME: &str = "Squad 1";
/// Pile sizes. Key 2 is the trade pile; 4 as the watch list is assumed.
const TRADE_PILE: i64 = 30;
const WATCH_LIST: i64 = 30;
/// Pile key 3. With it unsent the game shows Consumables "FULL!" at none
/// owned; that 3 is the consumables pile is inferred from that. The size is
/// this project's own.
const CONSUMABLES: i64 = 50;

/// Unique item ids: players from here by their place in `Club::cards`, then
/// the manager and the five active club items, far above any player's.
const PLAYER_ITEM: i64 = 1_000;
const MANAGER_ITEM: i64 = 900_000_000;
const ACTIVE_ITEM: i64 = 900_000_100;

/// (itemType, itemState) of the active items, in the order they are saved.
const ACTIVE_KINDS: [(&str, &str); 5] = [
    ("custom", "activeBadge"),
    ("kit", "activeHomeKit"),
    ("kit", "activeAwayKit"),
    ("stadium", "activeStadium"),
    ("ball", "activeBall"),
];

#[derive(Debug, PartialEq)]
pub struct Club {
    pub name: String,
    pub abbr: String,
    pub established: u64,
    pub coins: i64,
    /// Card database ids of the owned players. A card's item id is
    /// `PLAYER_ITEM` plus its place here, so it stays with the card; a sold
    /// card leaves a 0 behind.
    pub cards: Vec<i64>,
    /// Item ids by squad place; 0 is empty.
    pub slots: [i64; 23],
    pub manager: i64,
    pub actives: [i64; 5],
    /// The owned card made active in each of those places (its item id), or 0
    /// while the club's first one is (`actives`).
    pub worn: [i64; 5],
    pub squad_name: String,
    pub formation: String,
    pub chemistry: i64,
    pub stars: i64,
    /// Item ids.
    pub captain: i64,
    pub kicktakers: [i64; 6],
    pub won: i64,
    pub draw: i64,
    pub loss: i64,
    /// A match was started and not yet reported; 2 if it is an online one.
    pub playing: i64,
    /// Item ids bought but not yet sent to the club.
    pub pending: Vec<i64>,
    /// The id of the active squad, whose name, players and settings are the
    /// fields above.
    pub squad_id: i64,
    /// The squads that aren't active.
    pub others: Vec<Squad>,
    /// Other sellers' auctions the club watches or has bid on.
    pub watches: Vec<Watch>,
    /// The trade pile.
    pub sales: Vec<Sale>,
    /// The id of the club's last listing.
    pub next_trade: i64,
    /// The single-player division, 5 (lowest) to 1.
    pub division: i64,
    /// Games played and points taken in the season so far.
    pub season_games: i64,
    pub season_points: i64,
    pub trophies: i64,
    /// What the match being played counts towards: season id, cup id, and 1
    /// if it is the cup final. 0 where it doesn't.
    pub fixture: [i64; 3],
    /// Team of the Week challenge: the rotation being played (0 if none) and
    /// the last one whose prize was paid.
    pub totw: [i64; 2],
    /// Once-only packs already bought.
    pub upgrades: Vec<i64>,
    /// Contracts, fitness and the rest of each card that differs from a new
    /// one, by item id.
    pub conditions: std::collections::BTreeMap<i64, Condition>,
    /// Ball Points, and the day the last daily ones were given.
    pub points: i64,
    pub points_day: i64,
    /// The Ball Points introduction is still to be shown, on the first visit
    /// to the hub (so only after FUT's own introduction).
    pub points_intro: bool,
}

/// One saved squad. The manager and the club items are shared by all of them.
#[derive(Clone, Debug, PartialEq)]
pub struct Squad {
    pub id: i64,
    pub name: String,
    pub formation: String,
    pub chemistry: i64,
    pub stars: i64,
    pub captain: i64,
    pub kicktakers: [i64; 6],
    pub slots: [i64; 23],
}

/// FUT 13's squad limit (re_notes/fut13_game_design.md).
const MAX_SQUADS: usize = 15;

/// Seconds since 1970.
fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

/// Names go back out inside JSON, so quotes, backslashes and control
/// characters are dropped.
fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|&c| !c.is_control() && c != '"' && c != '\\').take(max).collect()
}

/// A bronze player for each starting place, preferring the exact position
/// and non-rare cards. `seed` varies the pick from club to club.
fn starter_players(db: &CardDb, seed: u64) -> [i64; 23] {
    let mut squad = [0i64; 23];
    for (slot, &want) in SQUAD_SLOTS.iter().enumerate().take(STARTERS) {
        let free = |p: &&Player| !squad.contains(&p.id);
        let mut pool: Vec<&Player> =
            db.players.iter().filter(free).filter(|p| p.position == want && p.rating < 65 && p.rare == 0).collect();
        if pool.is_empty() {
            pool = db.players.iter().filter(free).filter(|p| p.rating < 65).collect();
        }
        if pool.is_empty() {
            pool = db.players.iter().filter(free).collect();
        }
        if !pool.is_empty() {
            let pick = seed.wrapping_add(slot as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 16;
            squad[slot] = pool[(pick % pool.len() as u64) as usize].id;
        }
    }
    squad
}

impl Squad {
    fn parse(line: &str) -> Option<Squad> {
        let mut f = line.splitn(8, '|');
        let list = |v: &str| v.split(',').map(|x| x.parse().ok()).collect::<Option<Vec<i64>>>();
        Some(Squad {
            id: f.next()?.parse().ok()?,
            formation: f.next()?.to_string(),
            chemistry: f.next()?.parse().ok()?,
            stars: f.next()?.parse().ok()?,
            captain: f.next()?.parse().ok()?,
            kicktakers: list(f.next()?)?.try_into().ok()?,
            slots: list(f.next()?)?.try_into().ok()?,
            name: f.next()?.to_string(),
        })
    }
}

impl Club {
    fn active(&self) -> Squad {
        Squad {
            id: self.squad_id,
            name: self.squad_name.clone(),
            formation: self.formation.clone(),
            chemistry: self.chemistry,
            stars: self.stars,
            captain: self.captain,
            kicktakers: self.kicktakers,
            slots: self.slots,
        }
    }

    fn activate(&mut self, squad: Squad) {
        self.squad_id = squad.id;
        self.squad_name = squad.name;
        self.formation = squad.formation;
        self.chemistry = squad.chemistry;
        self.stars = squad.stars;
        self.captain = squad.captain;
        self.kicktakers = squad.kicktakers;
        self.slots = squad.slots;
    }

    /// Make squad `id` the active one. False if there is no such squad.
    pub fn switch_squad(&mut self, id: i64) -> bool {
        if id == self.squad_id {
            return true;
        }
        let Some(at) = self.others.iter().position(|q| q.id == id) else { return false };
        let next = self.others.remove(at);
        let current = self.active();
        self.others.push(current);
        self.activate(next);
        true
    }

    /// `POST squad` (body built by 0x100B1110 without a path id): a new, empty
    /// squad, which becomes the active one. Its id is the one asked for if
    /// free. None at the squad limit.
    fn create_squad(&mut self, body: &str) -> Option<i64> {
        let request = json::parse(body)?;
        if self.others.len() + 1 >= MAX_SQUADS {
            return None;
        }
        let used = |id: i64| id == self.squad_id || self.others.iter().any(|q| q.id == id);
        let wanted = request.get("id").and_then(Value::int).filter(|&id| (0..MAX_SQUADS as i64).contains(&id));
        let id = wanted.filter(|&id| !used(id)).or_else(|| (0..MAX_SQUADS as i64).find(|&id| !used(id)))?;
        let current = self.active();
        self.others.push(current);
        self.activate(Squad {
            id,
            name: format!("Squad {}", id + 1),
            formation: FORMATION.into(),
            chemistry: 0,
            stars: 0,
            captain: 0,
            kicktakers: [0; 6],
            slots: [0; 23],
        });
        self.save_squad(body)?;
        Some(id)
    }

    /// Delete squad `id`. The last squad can't be deleted.
    fn delete_squad(&mut self, id: i64) -> bool {
        if id == self.squad_id {
            let Some(next) = self.others.iter().map(|q| q.id).min() else { return false };
            self.switch_squad(next);
        }
        let before = self.others.len();
        self.others.retain(|q| q.id != id);
        self.others.len() < before
    }

    pub fn new(db: &CardDb, name: &str, abbr: &str, now: u64) -> Club {
        let (home, away) = db.kit_pair().unwrap_or_default();
        let picked = starter_players(db, now);
        let mut cards = Vec::new();
        let mut slots = [0i64; 23];
        for (slot, &card) in picked.iter().enumerate().filter(|(_, c)| **c != 0) {
            slots[slot] = PLAYER_ITEM + cards.len() as i64;
            cards.push(card);
        }
        let captain = slots[CAPTAIN_SLOT];
        Club {
            name: clean(name, 32),
            abbr: clean(abbr, 8),
            established: now,
            coins: START_COINS,
            cards,
            slots,
            manager: db.starter_manager,
            actives: [db.badges[0], home, away, db.stadiums[0], db.balls[0]],
            worn: [0; 5],
            squad_name: SQUAD_NAME.into(),
            formation: FORMATION.into(),
            chemistry: 0,
            stars: 1,
            captain,
            kicktakers: [captain; 6],
            won: 0,
            draw: 0,
            loss: 0,
            playing: 0,
            pending: Vec::new(),
            squad_id: 0,
            others: Vec::new(),
            watches: Vec::new(),
            sales: Vec::new(),
            next_trade: 0,
            division: 5,
            season_games: 0,
            season_points: 0,
            trophies: 0,
            fixture: [0; 3],
            totw: [0; 2],
            conditions: Default::default(),
            upgrades: Vec::new(),
            // The welcome is the first day's; daily ones start the day after.
            points: WELCOME_POINTS,
            points_day: day(now),
            points_intro: true,
        }
    }

    /// Add today's Ball Points if they haven't been given. Missed days don't
    /// add up. True if anything changed.
    fn daily(&mut self, now: u64) -> bool {
        if day(now) <= self.points_day {
            return false;
        }
        self.points += DAILY_POINTS;
        self.points_day = day(now);
        true
    }

    fn text(&self) -> String {
        let list = |v: &[i64]| v.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        let others: String = self
            .others
            .iter()
            .map(|q| {
                format!(
                    "other={}|{}|{}|{}|{}|{}|{}|{}\n",
                    q.id, q.formation, q.chemistry, q.stars, q.captain, list(&q.kicktakers), list(&q.slots), q.name
                )
            })
            .collect();
        let conditions: String = self.conditions.iter().map(|(&item, c)| c.line(item)).collect();
        let upgrades: String = self.upgrades.iter().map(|id| format!("upgrade={id}\n")).collect();
        let trades: String =
            self.watches.iter().map(Watch::line).chain(self.sales.iter().map(Sale::line)).chain([conditions, upgrades]).collect();
        format!(
            "name={}\nabbr={}\nestablished={}\ncoins={}\ncards={}\nslots={}\nmanager={}\nactives={}\nsquad={}\nformation={}\nchemistry={}\nstars={}\ncaptain={}\nkicktakers={}\nwon={}\ndraw={}\nloss={}\nplaying={}\npending={}\nsquad_id={}\nnext_trade={}\ndivision={}\nseason_games={}\nseason_points={}\ntrophies={}\nfixture={}\ntotw={}\npoints={}\npoints_day={}\npoints_intro={}\nworn={}\n{others}{trades}",
            self.name,
            self.abbr,
            self.established,
            self.coins,
            list(&self.cards),
            list(&self.slots),
            self.manager,
            list(&self.actives),
            self.squad_name,
            self.formation,
            self.chemistry,
            self.stars,
            self.captain,
            list(&self.kicktakers),
            self.won,
            self.draw,
            self.loss,
            self.playing,
            list(&self.pending),
            self.squad_id,
            self.next_trade,
            self.division,
            self.season_games,
            self.season_points,
            self.trophies,
            list(&self.fixture),
            list(&self.totw),
            self.points,
            self.points_day,
            i64::from(self.points_intro),
            list(&self.worn),
        )
    }

    fn parse(text: &str) -> Option<Club> {
        let get = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('='));
        let list = |key: &str| -> Option<Vec<i64>> { get(key)?.split(',').map(|v| v.parse().ok()).collect() };
        Some(Club {
            name: get("name")?.to_string(),
            abbr: get("abbr")?.to_string(),
            established: get("established")?.parse().ok()?,
            coins: get("coins")?.parse().ok()?,
            cards: list("cards")?,
            slots: list("slots")?.try_into().ok()?,
            manager: get("manager")?.parse().ok()?,
            actives: list("actives")?.try_into().ok()?,
            worn: list("worn").and_then(|v| v.try_into().ok()).unwrap_or([0; 5]),
            squad_name: get("squad")?.to_string(),
            formation: get("formation")?.to_string(),
            chemistry: get("chemistry")?.parse().ok()?,
            stars: get("stars")?.parse().ok()?,
            captain: get("captain")?.parse().ok()?,
            kicktakers: list("kicktakers")?.try_into().ok()?,
            won: get("won").and_then(|v| v.parse().ok()).unwrap_or(0),
            draw: get("draw").and_then(|v| v.parse().ok()).unwrap_or(0),
            loss: get("loss").and_then(|v| v.parse().ok()).unwrap_or(0),
            playing: get("playing").and_then(|v| v.parse().ok()).unwrap_or(0),
            pending: get("pending").unwrap_or("").split(',').filter_map(|v| v.parse().ok()).collect(),
            squad_id: get("squad_id").and_then(|v| v.parse().ok()).unwrap_or(0),
            others: text.lines().filter_map(|l| Squad::parse(l.strip_prefix("other=")?)).collect(),
            watches: text.lines().filter_map(|l| Watch::parse(l.strip_prefix("watch=")?)).collect(),
            sales: text.lines().filter_map(|l| Sale::parse(l.strip_prefix("sale=")?)).collect(),
            next_trade: get("next_trade").and_then(|v| v.parse().ok()).unwrap_or(0),
            division: get("division").and_then(|v| v.parse().ok()).unwrap_or(5),
            season_games: get("season_games").and_then(|v| v.parse().ok()).unwrap_or(0),
            season_points: get("season_points").and_then(|v| v.parse().ok()).unwrap_or(0),
            trophies: get("trophies").and_then(|v| v.parse().ok()).unwrap_or(0),
            fixture: list("fixture").and_then(|v| v.try_into().ok()).unwrap_or([0; 3]),
            totw: list("totw").and_then(|v| v.try_into().ok()).unwrap_or([0; 2]),
            conditions: text.lines().filter_map(|l| Condition::parse(l.strip_prefix("cond=")?)).collect(),
            upgrades: text.lines().filter_map(|l| l.strip_prefix("upgrade=")?.parse().ok()).collect(),
            points: get("points").and_then(|v| v.parse().ok()).unwrap_or(0),
            points_day: get("points_day").and_then(|v| v.parse().ok()).unwrap_or(0),
            points_intro: get("points_intro") != Some("0"),
        })
    }

    pub fn load(path: &Path) -> Option<Club> {
        Club::parse(&std::fs::read_to_string(path).ok()?)
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        // The server lives in the game's process: write beside the save and
        // swap it in, so that a game crash can't leave half a club.
        let mut beside = path.as_os_str().to_owned();
        beside.push(".tmp");
        std::fs::write(&beside, self.text())?;
        std::fs::rename(&beside, path)
    }

    /// The card database id of a player item.
    fn card(&self, item: i64) -> Option<i64> {
        self.cards.get(usize::try_from(item - PLAYER_ITEM).ok()?).copied().filter(|&c| c != 0)
    }

    /// Item ids of the players still owned.
    fn owned(&self) -> impl Iterator<Item = i64> + '_ {
        (PLAYER_ITEM..PLAYER_ITEM + self.cards.len() as i64).filter(|&item| self.card(item).is_some())
    }

    /// Owned players already sent to the club.
    fn in_club(&self) -> impl Iterator<Item = i64> + '_ {
        self.owned().filter(|&item| !self.pending.contains(&item) && !self.held(item))
    }

    /// A new card for the club; its item id.
    fn add_card(&mut self, card: i64) -> i64 {
        self.cards.push(card);
        PLAYER_ITEM + self.cards.len() as i64 - 1
    }

    /// Buy and open a pack (request built by 0x100C0640:
    /// `FutCreatePackServerResponse`), with coins or Ball Points as asked.
    /// None if the pack is unknown or there isn't enough to pay.
    fn buy(&mut self, db: &CardDb, request: &Value, seed: u64) -> Option<String> {
        let id = request.get("packId")?.int()?;
        let pack = shop::PACKS.iter().find(|p| p.id == id && (!p.is_test() || shop::test_packs_enabled()))?;
        if pack.once() && self.upgrades.contains(&id) {
            return None;
        }
        let (balance, price) = match request.get("currency").and_then(Value::str) {
            None | Some("COINS") => (&mut self.coins, pack.coins),
            Some("POINTS" | "MTX") => (&mut self.points, pack.points()),
            Some(_) => return None,
        };
        if *balance < price {
            return None;
        }
        *balance -= price;
        if pack.once() {
            self.upgrades.push(id);
        }
        let first = self.cards.len();
        let won = shop::open(db, pack, seed | 1);
        self.cards.extend(&won);
        let new: Vec<i64> = (first..self.cards.len()).map(|i| PLAYER_ITEM + i as i64).collect();
        self.pending.extend(&new);
        let items: Vec<String> = new.iter().map(|&item| self.player_item(db, item)).collect();
        Some(format!(
            "{{\"purchasedPackId\":{id},\"numberItems\":{},\"itemList\":[{}],\"duplicateItemIdList\":[{}]}}",
            items.len(),
            items.join(","),
            self.duplicates(&new)
        ))
    }

    /// The copy already owned that makes `item` a duplicate: the same card in
    /// the club, or an earlier one still waiting to be moved there.
    fn duplicate_of(&self, item: i64) -> Option<i64> {
        let card = self.card(item)?;
        // Contracts and the like are simply held in numbers.
        if condition::stacks(card) || self.in_club().any(|o| o == item) {
            return None;
        }
        let same = || self.owned().filter(|&o| o != item && self.card(o) == Some(card));
        same()
            .find(|&o| self.in_club().any(|c| c == o))
            .or_else(|| same().find(|&o| o < item && self.pending.contains(&o)))
    }

    /// `duplicateItemIdList` entries for these items.
    fn duplicates(&self, items: &[i64]) -> String {
        let entries: Vec<String> = items
            .iter()
            .filter_map(|&item| {
                let of = self.duplicate_of(item)?;
                Some(format!("{{\"itemId\":{item},\"duplicateItemId\":{of}}}"))
            })
            .collect();
        entries.join(",")
    }

    /// Put `new` where `old` was: in every squad, and in the club while `old`
    /// goes back to the new items.
    fn swap(&mut self, old: i64, new: i64) {
        let others = self.others.iter_mut().flat_map(|q| q.slots.iter_mut().chain(q.kicktakers.iter_mut()).chain([&mut q.captain]));
        let active = self.slots.iter_mut().chain(self.kicktakers.iter_mut()).chain([&mut self.captain]);
        for slot in active.chain(others).filter(|s| **s == old) {
            *slot = new;
        }
        self.pending.retain(|&p| p != new);
        self.pending.push(old);
    }

    /// Move items (request built by 0x100CA0D0, reply parser 0x100CA420)
    /// to the club or the trade pile. A refused move gives the one reason
    /// the client knows.
    fn move_items(&mut self, request: &Value) -> Option<String> {
        let results: Vec<String> = request
            .get("itemData")?
            .items()
            .iter()
            .filter_map(|entry| {
                let sent = entry.get("id")?.int()?;
                let item = self.resolve(sent);
                let pile = entry.get("pile").and_then(Value::str).unwrap_or("");
                // A duplicate can't join the club; the game's `swap` trades
                // it for the copy that is there.
                let duplicate = self.duplicate_of(item);
                let swap = entry.get("swap").and_then(Value::int).unwrap_or(0) != 0;
                let ok = match pile {
                    // The consumables pile holds so many.
                    "club" if self.consumables_full(item) => false,
                    // A card on sale stays where it is until the auction ends.
                    "club" if self.card(item).is_some() && !self.on_sale(item) => match duplicate {
                        Some(old) if swap && self.in_club().any(|o| o == old) => {
                            self.drop_trades(item);
                            self.swap(old, item);
                            true
                        }
                        Some(_) => false,
                        None => {
                            self.pending.retain(|&p| p != item);
                            self.drop_trades(item);
                            true
                        }
                    },
                    "trade" if self.card(item).is_some() => self.to_trade_pile(item),
                    // Back to the new items: where the game puts a card it
                    // has just bought.
                    "purchased" if self.card(item).is_some() && !self.on_sale(item) => {
                        self.drop_trades(item);
                        if !self.pending.contains(&item) {
                            self.pending.push(item);
                        }
                        true
                    }
                    _ => false,
                };
                let pile = match pile {
                    "club" => "club",
                    "purchased" => "purchased",
                    _ => "trade",
                };
                Some(if ok {
                    format!("{{\"id\":{sent},\"pile\":\"{pile}\",\"success\":true}}")
                } else {
                    format!("{{\"id\":{sent},\"pile\":\"{pile}\",\"success\":false,\"reason\":\"Destination Full\"}}")
                })
            })
            .collect();
        Some(format!("{{\"itemData\":[{}]}}", results.join(",")))
    }

    /// Whether `item` is a used-up card on its way into a full consumables
    /// pile.
    fn consumables_full(&self, item: i64) -> bool {
        let stacked = |i: i64| self.card(i).is_some_and(condition::stacks);
        stacked(item) && self.pending.contains(&item) && self.in_club().filter(|&i| stacked(i)).count() >= CONSUMABLES as usize
    }

    fn on_sale(&self, item: i64) -> bool {
        let now = now();
        self.sales.iter().any(|s| s.item == item && s.trade_id != 0 && s.sold == 0 && now < s.ends)
    }

    /// Take a card out of every squad.
    fn unpick(&mut self, item: i64) {
        let others = self.others.iter_mut().flat_map(|q| q.slots.iter_mut());
        for slot in self.slots.iter_mut().chain(others).filter(|s| **s == item) {
            *slot = 0;
        }
        let fallback = self.slots.iter().copied().find(|&s| s != 0 && s != item).unwrap_or(0);
        if self.captain == item {
            self.captain = fallback;
        }
        for kicker in self.kicktakers.iter_mut().filter(|k| **k == item) {
            *kicker = fallback;
        }
    }

    /// A card leaves the club for good.
    fn remove_card(&mut self, item: i64) {
        if self.card(item).is_none() {
            return;
        }
        self.unpick(item);
        self.conditions.remove(&item);
        for worn in self.worn.iter_mut().filter(|w| **w == item) {
            *worn = 0;
        }
        self.cards[(item - PLAYER_ITEM) as usize] = 0;
        self.pending.retain(|&p| p != item);
    }

    fn player_item(&self, db: &CardDb, item: i64) -> String {
        self.any_item(db, item, self.card(item).unwrap_or(0), "free", self.established, 0)
    }

    /// Any card as the client reads it, under the id given: the club's own, or
    /// one on the market. Only a player card shows the time and sale price.
    fn any_item(&self, db: &CardDb, item: i64, card: i64, state: &str, timestamp: u64, last_sale: i64) -> String {
        if let Some(p) = db.player(card) {
            return card_json(item, p, state, &self.formation, timestamp, last_sale, &self.condition(item));
        }
        let kind = db.item_kind(card).unwrap_or("player");
        let mut extra = match item_grade(db, card) {
            Some((rating, rare)) => format!(
                ",\"rating\":{rating},\"rareflag\":{},\"discardValue\":{}",
                i64::from(rare),
                condition::item_value(rating, rare)
            ),
            None => String::new(),
        };
        if kind == "manager" {
            extra += &format!(",\"contract\":{}", self.condition(item).contract);
        }
        self.item(item, card, kind, state, &extra)
    }

    fn item(&self, id: i64, card: i64, kind: &str, state: &str, extra: &str) -> String {
        format!(
            "{{\"id\":{id},\"resourceId\":{card},\"itemType\":\"{kind}\",\"itemState\":\"{state}\",\"formation\":\"{}\",\"timestamp\":{},\"owners\":1,\"lastSalePrice\":0{extra}}}",
            formation_name(self.condition(id).formation).unwrap_or(&self.formation),
            self.established,
        )
    }

    fn manager_item(&self) -> String {
        let extra = format!(",\"contract\":{}", self.condition(MANAGER_ITEM).contract);
        self.item(MANAGER_ITEM, self.manager, "manager", "free", &extra)
    }

    /// (item id, card id) of the active item in place `i` of `ACTIVE_KINDS`.
    fn worn_item(&self, i: usize) -> (i64, i64) {
        match self.card(self.worn[i]) {
            Some(card) => (self.worn[i], card),
            None => (ACTIVE_ITEM + i as i64, self.actives[i]),
        }
    }

    fn active_items(&self) -> Vec<String> {
        ACTIVE_KINDS
            .iter()
            .enumerate()
            .map(|(i, (kind, state))| {
                let (item, card) = self.worn_item(i);
                self.item(item, card, kind, state, "")
            })
            .collect()
    }

    /// The place in `ACTIVE_KINDS` a club item of this card goes.
    fn active_place(db: &CardDb, card: i64) -> Option<usize> {
        match db.item_kind(card)? {
            "custom" => Some(0),
            // Category 3 is an away kit.
            "kit" => Some(if db.kits.iter().any(|k| k.0 == card && k.1 == 3) { 2 } else { 1 }),
            "stadium" => Some(3),
            "ball" => Some(4),
            _ => None,
        }
    }

    /// Make a badge, kit, stadium or ball the club's active one (`item/<id>`
    /// with `itemState`, 0x100D0660). `which` is an item id or a card
    /// database id.
    pub(crate) fn wear_item(&mut self, db: &CardDb, which: i64) -> bool {
        // One of the club's first items: nothing else is worn in its place.
        let first = (0..5).find(|&i| which == ACTIVE_ITEM + i as i64 || which == self.actives[i]);
        if let Some(i) = first {
            self.worn[i] = 0;
            return true;
        }
        let Some(item) = self.in_club().find(|&i| i == which).or_else(|| self.in_club().find(|&i| self.card(i) == Some(which))) else {
            return false;
        };
        let Some(i) = self.card(item).and_then(|card| Self::active_place(db, card)) else { return false };
        self.worn[i] = item;
        true
    }

    /// A club item as a search lists it: the club's first ones too.
    fn club_item(&self, db: &CardDb, item: i64) -> String {
        let first = usize::try_from(item - ACTIVE_ITEM).ok().filter(|&i| i < 5);
        let card = first.map_or_else(|| self.card(item).unwrap_or(0), |i| self.actives[i]);
        let state = (0..5).find(|&i| self.worn_item(i).0 == item).map_or("free", |i| ACTIVE_KINDS[i].1);
        self.any_item(db, item, card, state, self.established, 0)
    }

    /// A starting eleven's average rating.
    fn rating(&self, db: &CardDb, slots: &[i64; 23]) -> i64 {
        let ratings = slots[..11]
            .iter()
            .filter_map(|&item| self.card(item))
            .filter_map(|c| db.player(c))
            .map(|p| p.rating);
        ratings.sum::<i64>() / 11
    }

    /// The squad object (parser 0x10058AB0): 23 places, 5 actives, a manager
    /// list and 6 kick takers. Every place is listed: the game writes each one
    /// listed over what it already holds (a place with no card empties it), so
    /// a place left out keeps the player from the squad shown before.
    pub fn squad(&self, db: &CardDb) -> String {
        let players: Vec<String> = (0..23)
            .map(|slot| match self.slots[slot] {
                0 => format!("{{\"index\":{slot}}}"),
                card => format!("{{\"index\":{slot},\"itemData\":{}}}", self.player_item(db, card)),
            })
            .collect();
        let kicktakers: Vec<String> =
            self.kicktakers.iter().enumerate().map(|(i, id)| format!("{{\"index\":{i},\"id\":{id}}}")).collect();
        format!(
            "{{\"id\":{},\"personaId\":{PERSONA_ID},\"squadName\":\"{}\",\"formation\":\"{}\",\"changed\":{},\"chemistry\":{},\"starRating\":{},\"captain\":{},\"actives\":[{}],\"manager\":[{}],\"kicktakers\":[{}],\"players\":[{}]}}",
            self.squad_id,
            self.squad_name,
            self.formation,
            self.established,
            self.chemistry,
            self.stars,
            self.captain,
            self.active_items().join(","),
            self.manager_item(),
            kicktakers.join(","),
            players.join(","),
        )
    }

    pub fn squad_list(&self, db: &CardDb) -> String {
        let mut squads = self.others.clone();
        squads.push(self.active());
        squads.sort_by_key(|q| q.id);
        let squads: Vec<String> = squads
            .iter()
            .map(|q| {
                format!(
                    "{{\"id\":{},\"squadName\":\"{}\",\"formation\":\"{}\",\"chemistry\":{},\"rating\":{}}}",
                    q.id,
                    q.name,
                    q.formation,
                    q.chemistry,
                    self.rating(db, &q.slots)
                )
            })
            .collect();
        format!("{{\"squad\":[{}]}}", squads.join(","))
    }

    fn currencies(&self) -> String {
        let one = |name: &str, v: i64| format!("{{\"name\":\"{name}\",\"funds\":{v},\"finalFunds\":{v}}}");
        format!("[{},{}]", one("coins", self.coins), one("points", self.points))
    }

    /// Take a squad save (body built by CardsDLL 0x100B1110). Players are
    /// item ids the club owns, each used once; anything else is rejected and
    /// the saved squad stays as it was.
    /// `PUT user/club` {`clubName`, `clubAbbr`}.
    fn rename(&mut self, body: &str) -> Option<()> {
        let request = json::parse(body)?;
        let text = |key: &str, max: usize| request.get(key).and_then(Value::str).map(|v| clean(v, max)).filter(|v| !v.is_empty());
        self.name = text("clubName", 32)?;
        self.abbr = text("clubAbbr", 8)?;
        Some(())
    }

    pub fn save_squad(&mut self, body: &str) -> Option<()> {
        let request = json::parse(body)?;
        // A rename (body built by 0x100B0A50) sends only `id` and the name.
        if request.get("players").is_none() {
            self.squad_name = clean(request.get("squadName")?.str()?, 32);
            return Some(());
        }
        let item_id = |v: &Value| v.get("id").and_then(Value::int);
        let mut next = [0i64; 23];
        let players = request.get("players")?.items();
        // The game can name a card the club doesn't have (one it kept from the
        // introduction squad, or has just sold). That place is left empty and
        // the rest is still saved.
        let mut refused = Vec::new();
        for player in players {
            let index = usize::try_from(player.get("index")?.int()?).ok().filter(|&i| i < 23)?;
            let sent = player.get("itemData").and_then(item_id).unwrap_or(0);
            // A card just won on the market still goes by its listing's id.
            let item = self.resolve(sent);
            if item == 0 {
                continue;
            }
            if self.card(item).is_none() || next.contains(&item) {
                refused.push((index, sent));
                continue;
            }
            next[index] = item;
        }
        if !refused.is_empty() {
            note!("squad save: left empty the places (index, id) naming cards the club doesn't have: {refused:?}");
        }
        // A save that lists no places, or none with a card the club has where
        // some were refused, changes no places.
        if !players.is_empty() && (refused.is_empty() || next.iter().any(|&c| c != 0)) {
            self.slots = next;
        }
        if let Some(name) = request.get("squadName").and_then(Value::str) {
            self.squad_name = clean(name, 32);
        }
        if let Some(f) = request.get("formation").and_then(Value::str)
            && !f.is_empty()
            && f.len() <= 12
            && f.bytes().all(|b| b.is_ascii_alphanumeric())
        {
            self.formation = f.to_string();
        }
        if let Some(v) = request.get("chemistry").and_then(Value::int) {
            self.chemistry = v;
        }
        if let Some(v) = request.get("starRating").and_then(Value::int) {
            self.stars = v;
        }
        if let Some(v) = request.get("captain").and_then(Value::int).filter(|&v| self.card(v).is_some()) {
            self.captain = v;
        }
        for kicker in request.get("kicktakers").map(Value::items).unwrap_or_default() {
            let index = kicker.get("index").and_then(Value::int).and_then(|i| usize::try_from(i).ok());
            if let (Some(i @ 0..6), Some(item)) = (index, item_id(kicker))
                && self.card(item).is_some()
            {
                self.kicktakers[i] = item;
            }
        }
        Some(())
    }

    /// What a match about to start counts towards (request built at
    /// 0x10030D60: `seasonId`, or `tournamentId` and, in a final,
    /// `tournamentTrophyRound`).
    fn start_fixture(&mut self, request: &Value) {
        let number = |key: &str| request.get(key).and_then(Value::int).unwrap_or(0).max(0);
        let last = request.get("tournamentTrophyRound").is_some_and(|v| {
            matches!(v, Value::Bool(true)) || v.str() == Some("true")
        });
        self.fixture = [number("seasonId"), number("tournamentId"), i64::from(last)];
    }

    /// Count a result towards its season or cup. Returns the season coins,
    /// the cup coins, and the finished season's id and result name.
    fn count_result(&mut self, outcome: Outcome) -> (i64, i64, Option<(i64, &'static str)>) {
        let [season, cup, last] = std::mem::take(&mut self.fixture);
        if outcome == Outcome::Void {
            return (0, 0, None);
        }
        if cup > 0 && last == 1 && outcome == Outcome::Win {
            self.trophies += 1;
            return (0, competitions::cup_prize(cup), None);
        }
        if !(1..=5).contains(&season) {
            return (0, 0, None);
        }
        // A season in another division starts its own count.
        if season != self.division {
            (self.division, self.season_games, self.season_points) = (season, 0, 0);
        }
        self.season_games += 1;
        self.season_points += match outcome {
            Outcome::Win => 3,
            Outcome::Draw => 1,
            _ => 0,
        };
        if self.season_games < competitions::SEASON_GAMES {
            return (0, 0, None);
        }
        let (name, coins, level) = competitions::season_end(season, self.season_points);
        match level {
            0 => {
                self.trophies += 1;
                self.division = (season - 1).max(1);
            }
            1 => self.division = (season - 1).max(1),
            3 => self.division = (season + 1).min(5),
            _ => {}
        }
        (self.season_games, self.season_points) = (0, 0);
        (coins, 0, Some((season, name)))
    }

    /// Take a match end report and return the reply
    /// (`FutDestroyMatchServerResponse`, parser 0x1004C5C0), with the id of
    /// a season it finished. Coins are paid once, only for a match this
    /// server saw start.
    fn end_match(&mut self, report: &Value) -> Option<(String, Option<i64>)> {
        let reward = matches::reward(report, self.playing == 2)?;
        let paid = if self.playing != 0 { reward.coins() } else { 0 };
        if self.playing != 0 {
            match reward.outcome {
                Outcome::Win => {
                    self.won += 1;
                    self.points += WIN_POINTS;
                }
                Outcome::Draw => self.draw += 1,
                Outcome::Loss => self.loss += 1,
                Outcome::Void => {}
            }
        }
        if self.playing != 0 && reward.outcome != Outcome::Void {
            self.wear(report);
        }
        let (season_coins, cup_coins, season_over) =
            if self.playing != 0 { self.count_result(reward.outcome) } else { (0, 0, None) };
        let rotation = std::mem::take(&mut self.totw[0]);
        let mut prize = 0;
        // Once for each rotation of the challenge.
        if self.playing != 0 && reward.outcome == Outcome::Win && rotation != 0 && rotation != self.totw[1] {
            prize = totw::prize(report.get("matchDifficulty").and_then(Value::int).unwrap_or(0));
            self.totw[1] = rotation;
        }
        self.coins += paid + season_coins + cup_coins + prize;
        self.playing = 0;
        let completion = if paid > 0 { reward.completion } else { 0 };
        let result = season_over.map_or(String::new(), |(_, name)| format!("\"seasonEndResult\":\"{name}\","));
        let reply = format!(
            "{{{result}\"matchCoins\":{paid},\"participationAward\":{completion},\"seasonCoins\":{season_coins},\"tournamentCoins\":{cup_coins},\"boostConis\":0,\"boostCountLeft\":0,\"teamOfTournamentWinner\":false,\"gameModeAward\":{{\"coins\":{prize},\"bidTokens\":0}},\"matchCoinPartials\":[],\"matchCoinMultipliers\":[],\"userData\":{USER_DATA}}}"
        );
        Some((reply, season_over.map(|(id, _)| id)))
    }

    /// Quick sell: each owned player listed leaves the club and the squad,
    /// and pays 0.3, 1.5 or 4 times the rating by tier (rare: 0.75, 3.5, 8).
    fn discard(&mut self, db: &CardDb, items: &[i64]) {
        for &sent in items {
            let item = self.resolve(sent);
            let Some(card) = self.card(item) else { continue };
            if self.on_sale(item) {
                continue;
            }
            let other = || item_grade(db, card).map(|(rating, rare)| condition::item_value(rating, rare));
            self.coins += db.player(card).map(discard_value).or_else(other).unwrap_or(0);
            self.drop_trades(item);
            self.remove_card(item);
        }
    }

    /// Club search (`ut/<game>/club`, `FutStickerBookSearchServerResponse`
    /// `itemData`): owned cards of the `type` asked for, filtered, then paged
    /// by `start` and `count`. Only the player filters are seen live.
    fn search(&self, db: &CardDb, query: &str) -> String {
        let param = |key: &str| query.split('&').find_map(|p| p.strip_prefix(key)?.strip_prefix('='));
        let kinds: &[&str] = match param("type") {
            None | Some("player" | "1") => &["player"],
            Some("staff") => &["manager", "headCoach", "gkCoach", "physio", "fitnessCoach"],
            Some("clubInfo") => &["kit", "custom"],
            Some("stadium") => &["stadium"],
            Some("ball") => &["ball"],
            Some("development") => &["contract", "health", "training"],
            Some("training") => &["training"],
            Some(_) => &[],
        };
        let wanted = crate::market::Search::club(query);
        // A position card moves the player the filter sees.
        let passes = |item: i64, card: i64| {
            db.player(card).is_none_or(|p| match self.condition(item).position {
                ..0 => wanted.wants(db, p),
                position => wanted.wants(db, &Player { position, ..p.clone() }),
            })
        };
        let start: usize = param("start").and_then(|v| v.parse().ok()).unwrap_or(0);
        // The game asks for its consumables without a count: give it as many
        // as the pile holds.
        let usual = if param("type") == Some("development") { CONSUMABLES as usize } else { 50 };
        let count: usize = param("count").and_then(|v| v.parse().ok()).unwrap_or(usual);
        let mut found: Vec<i64> = self
            .in_club()
            .filter(|&item| self.card(item).is_some_and(|c| kinds.contains(&db.item_kind(c).unwrap_or("player")) && passes(item, c)))
            .collect();
        // The badge, kits, stadium and ball the club began with are its own too.
        let first = (0..5).filter(|&i| db.item_kind(self.actives[i]).is_some_and(|k| kinds.contains(&k)));
        found.extend(first.map(|i| ACTIVE_ITEM + i as i64));
        // Best first, as the game's searches have always listed them.
        found.sort_by_key(|&item| {
            let rating = |c| db.player(c).map(|p| p.rating).or_else(|| item_grade(db, c).map(|g| g.0));
            let first = usize::try_from(item - ACTIVE_ITEM).ok().and_then(|i| self.actives.get(i).copied());
            std::cmp::Reverse(self.card(item).or(first).and_then(rating).unwrap_or(0))
        });
        let items: Vec<String> = found
            .into_iter()
            .skip(start)
            .take(count)
            .map(|item| {
                let club_item = item >= ACTIVE_ITEM && item < ACTIVE_ITEM + 5
                    || self.card(item).and_then(|c| Self::active_place(db, c)).is_some();
                if club_item { self.club_item(db, item) } else { self.player_item(db, item) }
            })
            .collect();
        format!("{{\"itemData\":[{}]}}", items.join(","))
    }

    /// `FutGetUserInfoServerResponse` (parser 0x100AC050).
    /// `GET club/stats/club` (`FutStickerBookStats2ServerResponse`,
    /// 0x100D1EB0): how many of each kind the club holds, under every type
    /// name the client knows (0x100D08C0).
    fn club_stats(&self, db: &CardDb) -> String {
        let players: Vec<&Player> =
            self.in_club().filter_map(|item| self.card(item)).filter_map(|id| db.player(id)).collect();
        let others = |kind: &str| {
            let cards = self.in_club().filter_map(|item| self.card(item));
            cards.filter(|&c| db.item_kind(c) == Some(kind)).count() as i64
        };
        let used = |wanted: &[i64]| {
            let cards = self.in_club().filter_map(|item| self.card(item));
            cards.filter_map(|c| db.consumable(c)).filter(|c| wanted.contains(&c.subtype)).count() as i64
        };
        let contracts = used(&[201, 202]);
        let (talks, fitness, healing) =
            (used(&[221, 222]), used(&[219, 220]), used(&[211, 212, 213, 214, 215, 216, 217, 218]));
        let training = {
            let cards = self.in_club().filter_map(|item| self.card(item));
            cards.filter_map(|c| db.consumable(c)).filter(|c| c.kind() == "training").count() as i64
        };
        let (managers, stadia, balls, kits, badges) =
            (others("manager"), others("stadium"), others("ball"), others("kit"), others("custom"));
        let count = |f: &dyn Fn(&Player) -> bool| players.iter().filter(|p| f(p)).count() as i64;
        let stats: [(&str, i64); 32] = [
            ("players", players.len() as i64),
            ("playersBronze", count(&|p| p.rating < 65)),
            ("playersSilver", count(&|p| (65..75).contains(&p.rating))),
            ("playersGold", count(&|p| p.rating >= 75)),
            ("rarePlayers", count(&|p| p.rare != 0)),
            ("staff", 1 + managers + others("headCoach") + others("gkCoach") + others("physio") + others("fitnessCoach")),
            ("staffManager", 1 + managers),
            ("staffHeadCoach", others("headCoach")),
            ("staffGKCoach", others("gkCoach")),
            ("staffPhysio", others("physio")),
            ("staffFitnessCoach", others("fitnessCoach")),
            ("stadia", 1 + stadia),
            ("balls", 1 + balls),
            ("kits", 2 + kits),
            ("kitsHome", 1),
            ("kitsAway", 1),
            ("badges", 1 + badges),
            ("badgeDBid", self.worn_item(0).1),
            ("leagueLogos", 0),
            ("trophies", self.trophies),
            ("trophiesOffline", self.trophies),
            ("trophiesOnline", 0),
            ("trophiesFeaturedOffline", 0),
            ("trophiesFeaturedOnline", 0),
            ("trophiesSeasonOffline", 0),
            ("trophiesSeasonOnline", 0),
            ("consumables", contracts + talks + fitness + healing + training),
            ("consumablesContract", contracts),
            ("consumablesTraining", training),
            ("consumablesTeamTalks", talks),
            ("consumablesFitness", fitness),
            ("consumablesHealing", healing),
        ];
        let stats: Vec<String> = stats
            .iter()
            .map(|(t, v)| format!("{{\"contextId\":1,\"contextValue\":0,\"type\":\"{t}\",\"typeValue\":{v}}}"))
            .collect();
        format!("{{\"stat\":[{}]}}", stats.join(","))
    }

    /// `GET leaderboards/period/<p>/user/<persona>`
    /// (`FutGetLBEntryDataServerCall`, parser 0x100C1430): the club's record.
    /// `category` lists scores for the leaderboards the server offers, and it
    /// offers none.
    fn leaderboard_entry(&self) -> String {
        format!(
            "{{\"category\":[],\"clubInfo\":{{\"credits\":{},\"won\":{},\"draw\":{},\"loss\":{},\"trophies\":{},\"badgeDBid\":{}}}}}",
            self.coins, self.won, self.draw, self.loss, self.trophies, self.worn_item(0).1
        )
    }

    pub fn user_info(&self, db: &CardDb) -> String {
        format!(
            "{{\"personaId\":{PERSONA_ID},\"clubName\":\"{}\",\"clubAbbr\":\"{}\",\"established\":\"{}\",\"accountCreatedPlatformName\":\"pc\",\"clubNameChangeAllowed\":{},\"currencies\":{},\"won\":{},\"draw\":{},\"loss\":{},\"trophies\":{},\"divisionOffline\":{},\"divisionOnline\":5,\"purchased\":false,\"seasonTicket\":false,\"bidTokens\":{{\"count\":0,\"updateTime\":{}}},\"reliability\":{{\"reliability\":100,\"matchUnfinishedTime\":{}}},\"unopenedPacks\":{UNOPENED},\"actives\":[{}],\"squadList\":{}}}",
            self.name,
            self.abbr,
            self.established,
            self.name == DEFAULT_NAME,
            self.currencies(),
            self.won,
            self.draw,
            self.loss,
            self.trophies,
            self.division,
            self.established,
            // An "unfinished match" makes the hub show one popup, which the
            // loader words as the Ball Points introduction.
            i64::from(self.points_intro),
            self.active_items().join(","),
            self.squad_list(db),
        )
    }

    /// `FutCreateUserServerResponse` (parser 0x100CB3F0).
    fn created(&self, db: &CardDb) -> String {
        let mut starter: Vec<String> = self.owned().map(|item| self.player_item(db, item)).collect();
        starter.push(self.manager_item());
        starter.extend(self.active_items());
        format!(
            "{{\"login\":{},\"bonusPacks\":false,\"starterPack\":[{}],\"userData\":{USER_DATA}}}",
            self.user_info(db),
            starter.join(","),
        )
    }

    /// `FutGetHubDataServerResponse` (parser 0x10158C60). Season numbers and
    /// the message count are strings. `activeMessage.message` is left out: the
    /// parser (0x1015807D) takes it as a string of JSON, and there is none.
    fn hub(&self, db: &CardDb) -> String {
        let season = |division: i64, games: i64, points: i64| {
            format!(
                "{{\"divisionId\":\"{division}\",\"gamesPlayed\":\"{games}\",\"points\":\"{points}\",\"totalGames\":\"{}\"}}",
                competitions::SEASON_GAMES
            )
        };
        let offline = season(self.division, self.season_games, self.season_points);
        // Online play is not offered.
        let online = season(5, 0, 0);
        format!(
            "{{\"squad\":{},\"clubPlayers\":{},{},\"offlineSeason\":{offline},\"onlineSeason\":{online},\"activeMessage\":{{\"count\":\"0\"}},\"tournament\":[],\"leaderboard\":[]}}",
            self.squad(db),
            self.in_club().filter(|&item| self.card(item).is_some_and(|c| db.player(c).is_some())).count(),
            self.market_summary(db, now()),
        )
    }
}

/// Rating and rarity of a card that isn't a player's.
fn item_grade(db: &CardDb, card: i64) -> Option<(i64, bool)> {
    db.consumable(card).map(|c| (c.rating, c.rare)).or_else(|| db.grades.get(&card).copied())
}

/// A player card as the client reads it.
pub(crate) fn card_json(id: i64, p: &Player, state: &str, formation: &str, timestamp: u64, last_sale: i64, c: &Condition) -> String {
    let attributes: Vec<String> =
        p.attributes.iter().enumerate().map(|(i, v)| format!("{{\"index\":{i},\"value\":{v}}}")).collect();
    // Games, goals, yellow and red cards; the fifth place is not shown.
    let stats: Vec<String> =
        c.stats.iter().chain(&[0]).enumerate().map(|(i, v)| format!("{{\"index\":{i},\"value\":{v}}}")).collect();
    // Position and formation cards change what the card says of itself.
    let formation = formation_name(c.formation).unwrap_or(formation);
    let position = if c.position < 0 { p.position } else { c.position };
    format!(
        "{{\"id\":{id},\"resourceId\":{},\"itemType\":\"player\",\"itemState\":\"{state}\",\"formation\":\"{formation}\",\"timestamp\":{timestamp},\"owners\":1,\"lastSalePrice\":{last_sale},\"rating\":{},\"rareflag\":{},\"teamid\":{},\"preferredPosition\":\"{}\",\"discardValue\":{},\"contract\":{},\"fitness\":{},\"morale\":{},\"training\":{},\"injuryType\":\"{}\",\"injuryGames\":{},\"suspension\":0,\"attributeList\":[{}],\"statsList\":[{stats}],\"lifetimeStats\":[{stats}]}}",
        p.id,
        p.rating,
        p.rare,
        p.team,
        position_name(position),
        discard_value(p),
        c.contract,
        c.fitness,
        c.morale,
        c.training,
        c.injury_name(),
        c.injury_games,
        attributes.join(","),
        stats = stats.join(","),
    )
}

/// Quick sell value (re_notes/fut13_game_design.md), in coins.
fn discard_value(p: &Player) -> i64 {
    // In tenths of the rating.
    let tenths = match (p.rating, p.rare != 0) {
        (..65, false) => 3,
        (..65, true) => 7,
        (65..75, false) => 15,
        (65..75, true) => 35,
        (_, false) => 40,
        (_, true) => 80,
    };
    p.rating * tenths / 10
}

/// Every staff bonus type the client reads (0x100C2C40), as per cents: the
/// apply screen shows a card's amount plus that share of it.
const STAFF_BONUSES: [&str; 22] = [
    "contract", "managerTalk", "fitness", "physioHead", "physioShoudler", "physioArm", "physioBack", "physioHip",
    "physioLeg", "physioFoot", "gkDiving", "gkHandling", "gkKicking", "gkReflexes", "gkOneOnOne", "gkPositioning",
    "pace", "shooting", "passing", "dribbling", "defending", "heading",
];

/// This project's cap on any one bonus.
const MOST_BONUS: i64 = 50;

impl Club {
    /// The per cent each staff bonus adds, by place in `STAFF_BONUSES`: the
    /// manager in charge and every coach and physio in the club.
    pub(crate) fn staff_bonuses(&self, db: &CardDb) -> [i64; 22] {
        let mut total = [0; 22];
        let coaches = self
            .in_club()
            .filter_map(|item| self.card(item))
            .filter(|&c| db.coaches.iter().any(|coach| coach.0 == c));
        for card in coaches.chain([self.manager]) {
            for &(place, per_cent) in db.boosts.get(&card).into_iter().flatten() {
                total[place] = (total[place] + per_cent).min(MOST_BONUS);
            }
        }
        total
    }

    /// `GET club/stats/staff` (`FutStaffBonusServerResponse`, 0x100C2EB0).
    fn staff_bonus_reply(&self, db: &CardDb) -> String {
        let bonuses: Vec<String> = STAFF_BONUSES
            .iter()
            .zip(self.staff_bonuses(db))
            .map(|(t, value)| format!("{{\"type\":\"{t}\",\"value\":{value}}}"))
            .collect();
        format!("{{\"bonus\":[{}]}}", bonuses.join(","))
    }
}

/// No store purchase waiting to be finished (parser 0x100D2430; state names
/// 0x100B38C0).
const NO_TRANSACTION: &str = "{\"state\":\"NoTransaction\",\"transactionId\":0,\"packId\":0,\"firstPartyStoreId\":0,\"useCount\":0,\"useTime\":0,\"useAuth\":0}";
const USER_DATA: &str = "{\"onlineELORating\":1000,\"onlineRatedUser\":false,\"accountResetCount\":0}";
const UNOPENED: &str = "{\"preOrderPacks\":0,\"recoveredPacks\":0}";

fn formation_name(id: i64) -> Option<&'static str> {
    crate::cards::FORMATION_NAMES.iter().find(|f| f.0 == id).map(|f| f.1)
}

fn position_name(position: i64) -> &'static str {
    crate::cards::POSITIONS.iter().find(|p| p.1 == position).map_or("CM", |p| p.0)
}

fn json(body: String) -> Option<Reply> {
    Some(Reply { ctype: "application/json", headers: vec![], body })
}

/// A call this server turns down; the game reports the failure.
fn unavailable() -> Option<Reply> {
    Some(Reply {
        ctype: "application/json",
        headers: vec![(crate::http::STATUS, "461 Permission Denied".to_string())],
        body: "{\"code\":461,\"reason\":\"unavailable\",\"message\":\"not available\"}".to_string(),
    })
}

/// Reply to a club call, or None to leave it to the other routes.
pub fn route(method: &str, path: &str, body: &str) -> Option<Reply> {
    route_at(&crate::paths::data(CLUB_FILE), crate::cards::db()?, method, path, body)
}

/// Remove the club and all it did: the save, the data the client keeps, the
/// season and cup saves, and the one-off actions that would skip a new club's
/// intro. A copy is set aside in `<save>.deleted-<time>/`; nothing reads it.
fn delete_club(file: &Path) -> std::io::Result<()> {
    let kept = file.with_extension(format!("deleted-{}", now()));
    let sidecars = ["tutorialpopups", "managerquest", "totw"]
        .into_iter()
        .map(str::to_string)
        .chain((1..=5).map(|i| format!("season{i}")))
        .chain((1..=3).map(|i| format!("tournament{i}")))
        .map(|name| file.with_extension(format!("{name}.json")));
    for path in [file.to_path_buf(), file.with_file_name("fut_actions.txt")].into_iter().chain(sidecars) {
        let Some(name) = path.file_name().filter(|_| path.exists()) else { continue };
        std::fs::create_dir_all(&kept)?;
        std::fs::rename(&path, kept.join(name))?;
    }
    Ok(())
}

fn route_at(file: &Path, db: &CardDb, method: &str, path: &str, body: &str) -> Option<Reply> {
    let (path, query) = path.split_once('?').unwrap_or((path, ""));
    // Deleting the club: nothing of it carries over to the next one.
    if path == "/futweb/ut/delete/game/fifa13/user" {
        if let Err(e) = delete_club(file) {
            note!("could not delete the club: {e}");
            return None;
        }
        return json("{}".into());
    }
    // Delete a squad (call 12, `ut/delete/<game>/squad/<id>`; the reply body
    // is ignored).
    if let Some(id) = path.strip_prefix("/futweb/ut/delete/game/fifa13/squad/") {
        let mut club = Club::load(file)?;
        if !club.delete_squad(id.parse().ok()?) {
            return None;
        }
        if let Err(e) = club.save(file) {
            note!("could not delete the squad: {e}");
            return None;
        }
        return json("{}".into());
    }
    // Giving up a season or a tournament (calls 58 and 52).
    if let Some(rest) = path.strip_prefix("/futweb/ut/delete/game/fifa13/")
        && let Some(kind) = ["season", "tournament"].into_iter().find(|k| rest.starts_with(k))
    {
        let id: i64 = rest.split('/').find_map(|p| p.parse().ok())?;
        let _ = std::fs::remove_file(file.with_extension(format!("{kind}{id}.json")));
        return json("{}".into());
    }
    // Quick sell (`?itemIds=` from 0x100C9988). `totalCredits` is taken to
    // be the new balance.
    if let Some(rest) = path.strip_prefix("/futweb/ut/delete/game/fifa13/item") {
        let mut club = Club::load(file)?;
        let ids = query.split('&').find_map(|p| p.strip_prefix("itemIds=")).or_else(|| rest.strip_prefix('/'))?;
        let ids: Vec<i64> = ids.split(',').filter_map(|v| v.parse().ok()).collect();
        club.discard(db, &ids);
        if let Err(e) = club.save(file) {
            note!("could not save the club: {e}");
            return None;
        }
        return json(format!("{{\"totalCredits\":{}}}", club.coins));
    }
    // Taking cards off the market lists (calls 64 and 71).
    if let Some(rest) = path.strip_prefix("/futweb/ut/delete/game/fifa13/")
        && (rest.starts_with("trade") || rest.starts_with("watchList"))
    {
        let mut club = Club::load(file)?;
        club.settle(db, now());
        if !club.market_delete(db, rest, query, now()) {
            return None;
        }
        if let Err(e) = club.save(file) {
            note!("could not save the club: {e}");
            return None;
        }
        return json("{}".into());
    }
    let call = path.strip_prefix("/futweb/ut/game/fifa13/")?;
    let club = Club::load(file);
    if call == "user" && method == "POST" {
        // An existing club is kept: creating twice must not replace it.
        let club = club.unwrap_or_else(|| {
            let request = json::parse(body);
            let text = |key: &str, default: &str| {
                request.as_ref().and_then(|r| r.get(key)).and_then(Value::str).unwrap_or(default).to_string()
            };
            let name = text("clubName", DEFAULT_NAME);
            let abbr = text("clubAbbr", "FUT");
            let club = Club::new(db, &name, &abbr, now());
            if let Err(e) = club.save(file) {
                note!("could not save the club: {e}");
            }
            club
        });
        return json(club.created(db));
    }
    // The game saves its own data on the way out, even just after deleting
    // the club: there is nothing left to keep it with.
    if club.is_none() && method != "GET" && call.starts_with("clientdata/") {
        return json("{}".into());
    }
    let mut club = club?;
    // Sales and bids that have run their course, and the day's Ball Points.
    let today = club.daily(now());
    if (club.settle(db, now()) || today)
        && let Err(e) = club.save(file)
    {
        note!("could not save the club: {e}");
    }
    if call == "auctionhouse" || call == "tradePile" || call == "watchList" || call == "trade" || call.starts_with("trade/") {
        let reply = club.market(db, method, call, query, body, now())?;
        if method != "GET"
            && let Err(e) = club.save(file)
        {
            note!("could not save the market: {e}");
            return None;
        }
        return Some(reply);
    }
    match call {
        "user" => json(club.user_info(db)),
        // `FutGetUTStatsServerCallServerResponse` (parser 0x100425F0).
        "utStats" => json(format!("{{\"auctionCount\":{},\"platform\":\"pc\"}}", market::live(db, now()))),
        "user/credits" => json(format!("{{\"currencies\":{},\"unopenedPacks\":{UNOPENED}}}", club.currencies())),
        // The hub is where the introduction's popup shows: once it has been
        // loaded, stop asking for it.
        "hub" => {
            let reply = json(club.hub(db));
            if std::mem::take(&mut club.points_intro)
                && let Err(e) = club.save(file)
            {
                note!("could not save the club: {e}");
            }
            reply
        }
        "squad/list" => json(club.squad_list(db)),
        // Naming the club. The reply parser (0x100CA7F0) reads nothing.
        "user/club" if method != "GET" => {
            club.rename(body)?;
            if let Err(e) = club.save(file) {
                note!("could not save the club name: {e}");
                return None;
            }
            json("{}".into())
        }
        // Both asked for on every entry with a club (seen live 2026-12-03).
        "userdata" if method == "GET" => json(USER_DATA.into()),
        "store/transaction" if method == "GET" => json(NO_TRANSACTION.into()),
        "club/stats/staff" if method == "GET" => json(club.staff_bonus_reply(db)),
        // The new-items screen asks under its own name, same reply
        // (0x100D07C0).
        "club/stats/club" | "club/stats/newcards" if method == "GET" => json(club.club_stats(db)),
        _ if method == "GET" && call.starts_with("leaderboards/period/") && call.contains("/user/") => {
            json(club.leaderboard_entry())
        }
        // A new squad (0x100B0E79 leaves the id off the path).
        "squad" if method != "GET" => {
            let id = club.create_squad(body)?;
            if let Err(e) = club.save(file) {
                note!("could not save the new squad: {e}");
                return None;
            }
            json(format!("{{\"id\":{id}}}"))
        }
        // Another club's squad (`squad/<id>/user/<persona>`, 0x100B0110):
        // the only other club is the Team of the Week's.
        _ if method == "GET" && call.starts_with("squad/") && call.ends_with(&format!("/user/{}", totw::PERSONA)) => {
            let id = call.split('/').nth(1)?.parse().ok();
            json(totw::squad(db, id, now())?)
        }
        // `squad/<id>`: loading a squad makes it the active one; any other
        // method saves or renames it.
        _ if call.strip_prefix("squad/").is_some_and(|id| id.parse::<i64>().is_ok()) => {
            let id: i64 = call.strip_prefix("squad/")?.parse().ok()?;
            if !club.switch_squad(id) {
                return None;
            }
            let reply = if method == "GET" {
                club.squad(db)
            } else {
                if club.save_squad(body).is_none() {
                    note!("squad save not understood, kept the old squad");
                }
                format!("{{\"id\":{id}}}")
            };
            if let Err(e) = club.save(file) {
                note!("could not save the squad: {e}");
                return None;
            }
            json(reply)
        }
        "club" if method == "GET" => json(club.search(db, query)),
        // No friend messages or practice results (parser 0x100CFDB0).
        "activeMessage" if method == "GET" => {
            json("{\"friendMessages\":[],\"PlayAFriendPractice\":{\"win\":0,\"draw\":0,\"loss\":0}}".into())
        }
        // Online play is not offered: refusing the call makes the game say
        // it failed. An offline list in its place crashed it.
        _ if method == "GET" && call.starts_with("season/") && query.split('&').any(|p| p == "type=online") => {
            unavailable()
        }
        "season/list" if method == "GET" => json(competitions::season_list(db, now())),
        "tournament/list" if method == "GET" => json(competitions::tournament_list(now())),
        "tournament/teams" if method == "GET" => {
            let number = |key: &str| query.split('&').find_map(|p| p.strip_prefix(key)?.strip_prefix('=')?.parse().ok());
            let count: i64 = number("count").unwrap_or(16);
            json(competitions::tournament_teams(db, number("groupId").unwrap_or(1), count.max(1) as usize))
        }
        // The tournaments in progress (parser 0x1005C670).
        "tournament/user" | "tournament/user/list" if method == "GET" => {
            let ids: Vec<String> = (1..=3)
                .filter(|id| file.with_extension(format!("tournament{id}.json")).exists())
                .map(|id| id.to_string())
                .collect();
            json(format!("{{\"tournamentId\":[{}]}}", ids.join(",")))
        }
        // A season in progress (`season/user?divisionId=&seasonId=` or
        // `?type=offline`, parser 0x100CE7D0) and a cup in progress (parser
        // 0x100C0000). The data is the game's own competition save.
        _ if call == "season/user"
            || call.starts_with("season/") && call.ends_with("/user")
            || call.strip_prefix("tournament/user/").is_some_and(|id| id.parse::<i64>().is_ok()) =>
        {
            let season = call.starts_with("season");
            let kind = if season { "season" } else { "tournament" };
            let number = |key: &str| query.split('&').find_map(|p| p.strip_prefix(key)?.strip_prefix('=')?.parse::<i64>().ok());
            let saved = |id: i64| file.with_extension(format!("{kind}{id}.json"));
            let division = club.division;
            // Asked by type alone, it is whichever season is in progress,
            // or the division the club is in.
            let id = call
                .split('/')
                .find_map(|p| p.parse::<i64>().ok())
                .or_else(|| number("seasonId"))
                .filter(|&id| id > 0)
                .unwrap_or(division);
            // Quitting (calls 52 and 58 share the update's path).
            if method == "DELETE" {
                let _ = std::fs::remove_file(saved(id));
                if season {
                    (club.season_games, club.season_points) = (0, 0);
                    if let Err(e) = club.save(file) {
                        note!("could not save the club: {e}");
                    }
                }
                return json("{}".into());
            }
            if method != "GET" {
                if competitions::progress(body).is_some()
                    && let Err(e) = std::fs::write(saved(id), body)
                {
                    note!("could not save the {kind}: {e}");
                }
                return json("{}".into());
            }
            let progress = std::fs::read_to_string(saved(id)).ok().and_then(|s| competitions::progress(&s));
            match (season, progress) {
                (true, progress) => json(competitions::season_data(id, number("divisionId").unwrap_or(id), progress)),
                (false, Some(saved)) => json(competitions::tournament_data(saved)),
                // The game loads whatever a cup reply holds, with no check
                // for none (0x10078600), so there is no safe empty answer.
                (false, None) => unavailable(),
            }
        }
        // Match start and end (`match`, `match/<id>/...`); `match/reset` is
        // answered elsewhere. The body says which it is: an end report has
        // `endReason`, a start has `squadId`, anything else changes nothing.
        _ if method != "GET" && call != "match/reset" && (call == "match" || call.starts_with("match/")) => {
            let request = json::parse(body).unwrap_or(Value::Null);
            let reply = if request.get("endReason").is_some() {
                let (reply, season_over) = club.end_match(&request)?;
                // The finished season's save must not be resumed.
                if let Some(id) = season_over {
                    let _ = std::fs::remove_file(file.with_extension(format!("season{id}.json")));
                }
                reply
            } else if request.get("squadId").is_none() {
                return json("{}".into());
            } else {
                // The match is played with the squad it names.
                if let Some(id) = request.get("squadId").and_then(Value::int) {
                    club.switch_squad(id);
                }
                club.start_fixture(&request);
                club.totw[0] = totw::rotation_played(&request, now());
                let online = request.get("type").and_then(Value::str) == Some("ONLINE");
                club.playing = if online { 2 } else { 1 };
                format!("{{\"squad\":{}}}", club.squad(db))
            };
            if let Err(e) = club.save(file) {
                note!("could not save the match: {e}");
                return None;
            }
            json(reply)
        }
        "squad/active" => json(club.squad(db)),
        "clientdata/pileSize" => json(format!(
            "{{\"entries\":[{{\"key\":2,\"value\":{TRADE_PILE}}},{{\"key\":3,\"value\":{CONSUMABLES}}},{{\"key\":4,\"value\":{WATCH_LIST}}}]}}"
        )),
        // The client's own data: kept as sent and handed back.
        "clientdata/tutorialpopups" | "clientdata/managerquest" | "clientdata/totw" => {
            let name = call.rsplit('/').next()?;
            let kept = file.with_extension(format!("{name}.json"));
            if method == "GET" {
                return json(std::fs::read_to_string(kept).unwrap_or_else(|_| "{\"entries\":[]}".into()));
            }
            if json::parse(body).is_some_and(|v| v.get("entries").is_some())
                && let Err(e) = std::fs::write(&kept, body)
            {
                note!("could not save {name}: {e}");
            }
            json("{}".into())
        }
        "purchased/items" if method == "GET" => {
            let items: Vec<String> = club.pending.iter().map(|&item| club.player_item(db, item)).collect();
            json(format!("{{\"itemData\":[{}],\"duplicateItemIdList\":[{}]}}", items.join(","), club.duplicates(&club.pending)))
        }
        // Look at particular cards (`item?idList=a,b`,
        // `FutViewCardsServerResponse`, 0x100C6DA0): the game asks for a new
        // duplicate and the copy already owned.
        "item" if method == "GET" => {
            let ids = query.split('&').find_map(|p| p.strip_prefix("idList="))?;
            let items: Vec<String> = ids
                .split(',')
                .filter_map(|v| v.parse().ok())
                .map(|sent| club.resolve(sent))
                .filter(|&item| club.card(item).is_some())
                .map(|item| club.player_item(db, item))
                .collect();
            // An empty list is never safe to send.
            if items.is_empty() {
                return unavailable();
            }
            json(format!("{{\"itemData\":[{}]}}", items.join(",")))
        }
        "purchased/items" | "item" if method != "GET" => {
            let request = json::parse(body)?;
            let reply = if call == "item" {
                club.move_items(&request)?
            } else {
                let seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos() as u64).unwrap_or(0);
                club.buy(db, &request, seed)?
            };
            if let Err(e) = club.save(file) {
                note!("could not save the club: {e}");
                return None;
            }
            json(reply)
        }
        // Making a badge, kit, stadium or ball active: the client reads nothing
        // from the reply (0x100D04C0).
        _ if method != "GET"
            && call.starts_with("item/")
            && json::parse(body).and_then(|v| v.get("itemState")?.str().map(|s| s.starts_with("active"))) == Some(true) =>
        {
            let which = call.rsplit('/').next()?.parse().ok()?;
            if !club.wear_item(db, which) {
                return unavailable();
            }
            if let Err(e) = club.save(file) {
                note!("could not save the club: {e}");
                return None;
            }
            json("{}".into())
        }
        // Using a contract, fitness, healing or team talk card: `item/<id>`
        // with an `apply[{id}]` body (0x100C7000, 0x100C72A0). Other calls
        // share the path, so the body decides.
        _ if method != "GET" && call.starts_with("item/") && json::parse(body).is_some_and(|v| v.get("apply").is_some()) => {
            let which = call.rsplit('/').next()?.parse().ok()?;
            let Some(reply) = club.apply(db, which, &json::parse(body)?) else { return unavailable() };
            if let Err(e) = club.save(file) {
                note!("could not save the club: {e}");
                return None;
            }
            json(reply)
        }
        _ if method == "GET" && call.starts_with("store/purchasegroup") => json(shop::pack_types(now(), shop::test_packs_enabled(), &club.upgrades)),
        // Nothing has happened to this club that the feed would report
        // (parser 0x10041FF0).
        "eventfeed" if method == "GET" => json(format!(
            "{{\"timestamp\":{},\"event\":[]}}",
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
        )),
        // Which of the listed friends have a club here (parser 0x100BF9F0).
        // This server has one player; the one other club carries the Team
        // of the Week, which the challenge screens read as a friend's club.
        "clubUser" if method == "GET" => json(totw::public_clubs(db)),
        // Those clubs' details and squads (parser 0x100C7D90).
        "user/list" if method == "GET" => json(totw::user_list(db, query, now())),
        _ => None,
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    pub fn fake() -> CardDb {
        let players = (1..=300)
            .map(|id| Player {
                id,
                name: format!("P{id}"),
                nation: 14,
                rating: 55,
                position: SQUAD_SLOTS[(id % 23) as usize],
                team: 1,
                rare: 0,
                attributes: [50; 6],
            })
            .collect();
        CardDb {
            consumables: Vec::new(),
            coaches: Vec::new(),
            grades: Default::default(),
            specials: Vec::new(),
            test_cards: Vec::new(),
            totw: Vec::new(),
            players,
            managers: vec![(1_000_001, 14)],
            starter_manager: 1_000_001,
            boosts: Default::default(),
            balls: vec![8_120_001],
            kits: vec![(6_300_000, 2, 241), (6_400_000, 3, 241)],
            badges: vec![6_000_000],
            stadiums: vec![6_200_000],
            leagues: Default::default(),
        }
    }

    /// Braces and brackets outside strings must pair up.
    fn balanced(json: &str) -> bool {
        let (mut stack, mut quoted) = (Vec::new(), false);
        for c in json.chars() {
            match c {
                '"' => quoted = !quoted,
                '{' | '[' if !quoted => stack.push(c),
                '}' if !quoted && stack.pop() != Some('{') => return false,
                ']' if !quoted && stack.pop() != Some('[') => return false,
                _ => {}
            }
        }
        stack.is_empty() && !quoted
    }

    #[test]
    fn the_totw_club_is_served_and_its_challenge_pays_once() {
        let mut db = fake();
        db.totw.push((1, (1..=18).collect()));
        let file = std::env::temp_dir().join(format!("fut13-totw-{}.txt", std::process::id()));
        Club::new(&db, "Mine", "MIN", 1_000).save(&file).unwrap();
        let get = |path: &str| route_at(&file, &db, "GET", &format!("/futweb/ut/game/fifa13/{path}"), "").unwrap().body;
        assert!(get("clubUser?personaList=Someone").contains("2000001"));
        assert!(get("user/list?personaIdList=2000001").contains("squadList"));
        for squad in ["squad/1/user/2000001", "squad/active/user/2000001"] {
            let body = get(squad);
            assert!(balanced(&body) && body.contains("\"personaId\":2000001"), "{body}");
        }
        let _ = std::fs::remove_file(&file);

        let mut club = Club::new(&db, "Mine", "MIN", 1_000);
        let start = json::parse("{\"squadId\":0,\"gameMode\":\"TOTW_CHALLENGE\"}").unwrap();
        let end = json::parse("{\"endReason\":\"WIN\",\"matchDifficulty\":2}").unwrap();
        for paid in [400, 0] {
            club.start_fixture(&start);
            club.totw[0] = totw::rotation_played(&start, 9_000);
            club.playing = 1;
            let (reply, _) = club.end_match(&end).unwrap();
            assert!(reply.contains(&format!("\"gameModeAward\":{{\"coins\":{paid},")), "{reply}");
        }
    }

    #[test]
    fn ten_wins_take_the_division_title_and_promotion() {
        let db = fake();
        let mut club = Club::new(&db, "Mine", "MIN", 1_000);
        let start = json::parse("{\"squadId\":0,\"type\":\"OFFLINE\",\"seasonId\":5,\"divisionId\":1}").unwrap();
        let end = json::parse("{\"endReason\":\"WIN\"}").unwrap();
        for game in 1..=10 {
            club.start_fixture(&start);
            club.playing = 1;
            let (reply, over) = club.end_match(&end).unwrap();
            assert_eq!(over, (game == 10).then_some(5), "game {game}");
            assert_eq!(reply.contains("\"seasonEndResult\":\"CHAMPIONSHIP\""), game == 10);
        }
        assert_eq!((club.division, club.season_games, club.trophies), (4, 0, 1));
        assert_eq!(club.coins, START_COINS + 10 * 325 + 2500);
        // A cup pays on winning its final only.
        let semi = json::parse("{\"squadId\":0,\"tournamentId\":2}").unwrap();
        let last = json::parse("{\"squadId\":0,\"tournamentId\":2,\"tournamentTrophyRound\":true}").unwrap();
        for (start, prize) in [(semi, 0), (last, 1250)] {
            club.start_fixture(&start);
            club.playing = 1;
            assert!(club.end_match(&end).unwrap().0.contains(&format!("\"tournamentCoins\":{prize},")));
        }
        assert_eq!(Club::parse(&club.text()).unwrap(), club);
    }

    #[test]
    fn competition_calls_never_hand_the_game_an_empty_save() {
        let db = fake();
        let file = std::env::temp_dir().join(format!("fut13-comp-test-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(file.with_extension("tournament1.json"));
        Club::new(&db, "Mine", "MIN", 1_000).save(&file).unwrap();
        let get = |call: &str| route_at(&file, &db, "GET", &format!("/futweb/ut/game/fifa13/{call}"), "").expect(call);
        // The requests the game made before it crashed.
        assert_eq!(get("tournament/user/list").body, "{\"tournamentId\":[]}");
        assert!(get("season/user?type=offline").body.contains("\"seasonId\":-1"));
        assert!(get("season/user?type=online").headers[0].1.starts_with("461"));
        assert!(get("tournament/user/1").headers[0].1.starts_with("461"));
        let save = "{\"round\":1,\"tournamentData\":\"AAAAAAECAwQ=\"}";
        route_at(&file, &db, "PUT", "/futweb/ut/game/fifa13/tournament/user/1", save).unwrap();
        assert_eq!(get("tournament/user/list").body, "{\"tournamentId\":[1]}");
        assert!(get("tournament/user/1").body.contains("\"tournamentData\":\"AAAAAAECAwQ=\""));
        let _ = std::fs::remove_file(file.with_extension("tournament1.json"));
        let _ = std::fs::remove_file(&file);
    }

    #[test]
    fn a_club_search_obeys_its_filters() {
        let mut db = fake();
        // Card 7: a gold striker of nation 52 at team 241, league 53.
        let p = &mut db.players[6];
        (p.rating, p.position, p.nation, p.team) = (86, 25, 52, 241);
        db.leagues.insert(241, 53);
        let mut club = Club::new(&db, "A", "A", 0);
        club.cards.clear();
        club.slots = [0; 23];
        club.add_card(7);
        club.add_card(8);
        let found = |filters: &str| {
            let query = format!("year=2013&type=player&{filters}&start=0&count=50");
            club.search(&db, &query).matches("\"resourceId\":").count()
        };
        assert_eq!(found("position=any&level=any&nation=-1&league=-1&team=-1"), 2);
        for filters in ["position=ST&level=gold", "nation=52", "league=53", "team=241", "position=attacker&level=gold"] {
            assert_eq!(found(filters), 1, "{filters}");
        }
        assert_eq!(found("position=ST&level=bronze"), 0);
        // The 86 comes before the 55 although it was added to the club first.
        club.cards.swap(0, 1);
        let all = club.search(&db, "type=player&start=0&count=50");
        assert!(all.find("\"resourceId\":7,") < all.find("\"resourceId\":8,"), "{all}");
    }

    #[test]
    fn duplicates_are_marked_and_cannot_join_the_club() {
        let db = fake();
        let mut club = Club::new(&db, "A", "A", 0);
        club.cards.clear();
        club.slots = [0; 23];
        let first = club.add_card(7);
        let copy = club.add_card(7);
        let other = club.add_card(8);
        club.slots[0] = first;
        club.captain = first;
        club.pending = vec![copy, other];
        assert_eq!(club.duplicates(&club.pending), format!("{{\"itemId\":{copy},\"duplicateItemId\":{first}}}"));

        let to_club = |item: i64, swap: i64| {
            json::parse(&format!("{{\"itemData\":[{{\"id\":{item},\"pile\":\"club\",\"swap\":{swap}}}]}}")).unwrap()
        };
        assert!(club.move_items(&to_club(copy, 0)).unwrap().contains("\"success\":false"));
        assert_eq!(club.pending, vec![copy, other]);
        // Swapping puts the new copy in the old one's place.
        assert!(club.move_items(&to_club(copy, 1)).unwrap().contains("\"success\":true"));
        assert_eq!((club.slots[0], club.captain), (copy, copy));
        assert_eq!(club.pending, vec![other, first]);
        assert!(club.move_items(&to_club(other, 0)).unwrap().contains("\"success\":true"));

        // Cards that aren't players keep their own type.
        let manager = club.add_card(db.managers[0].0);
        assert!(club.player_item(&db, manager).contains("\"itemType\":\"manager\""));
        assert!(!club.search(&db, "type=player").contains("\"itemType\":\"manager\""));
        assert!(club.search(&db, "type=staff").contains("\"itemType\":\"manager\""));
    }

    #[test]
    fn a_club_is_created_saved_and_served() {
        let db = fake();
        let file = std::env::temp_dir().join(format!("fut13-club-test-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let user = "/futweb/ut/game/fifa13/user";
        assert!(route_at(&file, &db, "GET", user, "").is_none(), "no club yet");

        let request = "{\"useFut1Data\":false,\"clubName\":\"My \\\"Club\",\"clubAbbr\":\"MYC\",\"purchased\":false}";
        let created = route_at(&file, &db, "POST", user, request).unwrap().body;
        assert!(balanced(&created), "{created}");
        assert!(created.contains("\"starterPack\":[") && created.contains("\"clubAbbr\":\"MYC\""));

        let club = Club::load(&file).unwrap();
        let mut players = club.cards.clone();
        players.sort_unstable();
        players.dedup();
        assert_eq!(players.len(), STARTERS);
        assert!(club.slots[..11].iter().all(|&c| c != 0), "no empty starting place");
        assert_eq!(club.coins, START_COINS);

        for call in ["user", "user/credits", "hub", "squad/list", "squad/active?active=true", "squad/0", "clientdata/pileSize", "purchased/items", "tradePile", "watchList", "activeMessage", "tournament/user"] {
            let reply = route_at(&file, &db, "GET", &format!("/futweb/ut/game/fifa13/{call}"), "").expect(call);
            assert!(balanced(&reply.body), "{call}: {}", reply.body);
        }
        // Swap the first two players and change formation.
        let (a, b) = (club.slots[0], club.slots[1]);
        let save = format!(
            "{{\"id\":0,\"squadName\":\"New XI\",\"formation\":\"f433\",\"captain\":{a},\"players\":[{{\"index\":0,\"itemData\":{{\"id\":{b}}}}},{{\"index\":1,\"itemData\":{{\"id\":{a}}}}}],\"kicktakers\":[{{\"index\":2,\"id\":{b}}}]}}"
        );
        let squad = "/futweb/ut/game/fifa13/squad/0";
        route_at(&file, &db, "PUT", squad, &save).unwrap();
        let saved = Club::load(&file).unwrap();
        assert_eq!((saved.slots[0], saved.slots[1], saved.captain, saved.kicktakers[2]), (b, a, a, b));
        assert_eq!((saved.formation.as_str(), saved.squad_name.as_str()), ("f433", "New XI"));
        route_at(&file, &db, "PUT", squad, "{\"id\":0,\"squadName\":\"Renamed\"}").unwrap();
        let mut saved = saved;
        saved.squad_name = "Renamed".into();
        assert_eq!(Club::load(&file).unwrap(), saved);
        let quest = "/futweb/ut/game/fifa13/clientdata/managerquest";
        let sent = "{\"entries\":[{\"key\":1,\"value\":2}]}";
        route_at(&file, &db, "PUT", quest, sent).unwrap();
        assert_eq!(route_at(&file, &db, "GET", quest, "").unwrap().body, sent);
        let _ = std::fs::remove_file(file.with_extension("managerquest.json"));
        // A save with nothing usable in it changes nothing.
        for bad in ["{\"players\":[{\"index\":0,\"itemData\":{\"id\":5}}]}", "{\"players\":[]}", "not json"] {
            route_at(&file, &db, "PUT", squad, bad).unwrap();
            assert_eq!(Club::load(&file).unwrap(), saved);
        }
        let page = route_at(&file, &db, "GET", "/futweb/ut/game/fifa13/club?year=2013&type=player&start=20&count=10", "").unwrap();
        assert!(balanced(&page.body));
        assert_eq!(page.body.matches("\"itemType\":\"player\"").count(), 2);
        // A match pays once, and only after it was started.
        let start = "/futweb/ut/game/fifa13/match";
        let end = "{\"matchId\":0,\"endReason\":\"WIN\",\"myMatchStats\":{\"goals\":2}}";
        let unstarted = route_at(&file, &db, "PUT", "/futweb/ut/game/fifa13/match/0/end", end).unwrap();
        assert!(unstarted.body.contains("\"matchCoins\":0,"));
        let started = route_at(&file, &db, "POST", start, "{\"squadId\":0,\"type\":\"OFFLINE\"}").unwrap();
        assert!(balanced(&started.body) && started.body.starts_with("{\"squad\":"));
        // Another call under `match` leaves the started match alone.
        route_at(&file, &db, "PUT", "/futweb/ut/game/fifa13/match/0/ready", "").unwrap();
        assert_eq!(Club::load(&file).unwrap().playing, 1);
        for expected in [325 + 42, 0] {
            let ended = route_at(&file, &db, "PUT", "/futweb/ut/game/fifa13/match/0/end", end).unwrap();
            assert!(balanced(&ended.body) && ended.body.contains(&format!("\"matchCoins\":{expected},")), "{}", ended.body);
        }
        let after = Club::load(&file).unwrap();
        assert_eq!((after.won, after.coins), (1, START_COINS + 367));
        let club = after;

        // Quick selling pays 0.3 x 55 = 16 and empties the squad place.
        let sold = club.slots[1];
        let reply = route_at(&file, &db, "POST", &format!("/futweb/ut/delete/game/fifa13/item?itemIds={sold},{sold}"), "").unwrap();
        assert_eq!(reply.body, format!("{{\"totalCredits\":{}}}", club.coins + 16));
        let club = Club::load(&file).unwrap();
        assert!(!club.slots.contains(&sold) && club.captain != sold);
        assert_eq!(club.owned().count(), STARTERS - 1);

        // The store: a bronze pack costs 400, waits in the unassigned pile,
        // then moves to the club. An unaffordable pack changes nothing.
        let packs = route_at(&file, &db, "GET", "/futweb/ut/game/fifa13/store/purchasegroup", "").unwrap();
        assert!(balanced(&packs.body), "{}", packs.body);
        let purchased = "/futweb/ut/game/fifa13/purchased/items";
        assert!(route_at(&file, &db, "POST", purchased, "{\"packId\":304,\"currency\":\"COINS\"}").is_none());
        let before = Club::load(&file).unwrap();
        let opened = route_at(&file, &db, "POST", purchased, "{\"packId\":101,\"currency\":\"COINS\"}").unwrap();
        assert!(balanced(&opened.body) && opened.body.contains("\"numberItems\":12"), "{}", opened.body);
        let bought = Club::load(&file).unwrap();
        assert_eq!((bought.coins, bought.pending.len()), (before.coins - 400, 12));
        assert_eq!(bought.in_club().count(), before.owned().count());
        // A duplicate can't be moved, so take a card the club doesn't have.
        let fresh = bought.pending.iter().copied().find(|&item| bought.duplicate_of(item).is_none()).unwrap();
        let moves = format!("{{\"itemData\":[{{\"id\":{fresh},\"pile\":\"club\"}}]}}");
        let moved = route_at(&file, &db, "PUT", "/futweb/ut/game/fifa13/item", &moves).unwrap();
        assert!(moved.body.contains("\"success\":true"));
        let club = Club::load(&file).unwrap();
        assert_eq!(club.pending.len(), 11);

        // Asked for straight after creating a club (seen live 2026-12-03).
        for (call, entries) in [("club/stats/staff", 22), ("club/stats/club", 32), ("club/stats/newcards", 32)] {
            let r = route_at(&file, &db, "GET", &format!("/futweb/ut/game/fifa13/{call}"), "").unwrap();
            assert!(balanced(&r.body) && r.body.matches("\"type\":").count() == entries, "{}", r.body);
        }

        // Asked for after naming the club, then the client's own data.
        for call in ["purchased/items", "clientdata/totw"] {
            let r = route_at(&file, &db, "GET", &format!("/futweb/ut/game/fifa13/{call}"), "").unwrap();
            assert!(balanced(&r.body), "{}", r.body);
        }

        // A second squad: created empty, filled, then the first loaded again.
        let squads = "/futweb/ut/game/fifa13/squad";
        let before = Club::load(&file).unwrap();
        let new = "{\"id\":1,\"squadName\":\"dds\",\"chemistry\":0,\"starRating\":0,\"rating\":0,\"formation\":\"f442\",\"manager\":[{\"id\":0}],\"players\":[]}";
        assert_eq!(route_at(&file, &db, "POST", squads, new).unwrap().body, "{\"id\":1}");
        let two = Club::load(&file).unwrap();
        assert_eq!((two.squad_id, two.squad_name.as_str(), two.others.len()), (1, "dds", 1));
        assert!(two.slots.iter().all(|&s| s == 0));
        let list = route_at(&file, &db, "GET", &format!("{squads}/list"), "").unwrap();
        assert!(balanced(&list.body) && list.body.matches("\"squadName\"").count() == 2, "{}", list.body);
        let first = route_at(&file, &db, "GET", &format!("{squads}/{}", before.squad_id), "").unwrap();
        assert!(balanced(&first.body) && first.body.starts_with("{\"id\":0,"), "{}", first.body);
        assert_eq!(Club::load(&file).unwrap().slots, before.slots);
        route_at(&file, &db, "DELETE", "/futweb/ut/delete/game/fifa13/squad/1", "").unwrap();
        assert!(Club::load(&file).unwrap().others.is_empty());

        // Asked for after a pack is opened.
        let entry = "/futweb/ut/game/fifa13/leaderboards/period/alltime/user/1000001";
        let r = route_at(&file, &db, "GET", entry, "").unwrap();
        assert!(balanced(&r.body) && r.body.contains("\"clubInfo\""), "{}", r.body);

        // Asked for from the hub.
        for call in ["eventfeed", "clubUser?personaList=a,b", "auctionhouse?type=player&start=0&num=13"] {
            let r = route_at(&file, &db, "GET", &format!("/futweb/ut/game/fifa13/{call}"), "").unwrap();
            assert!(balanced(&r.body), "{}", r.body);
        }

        // Entering Ultimate Team with a club asks for these two.
        for (call, key) in [("userdata", "onlineELORating"), ("store/transaction", "NoTransaction")] {
            let r = route_at(&file, &db, "GET", &format!("/futweb/ut/game/fifa13/{call}"), "").unwrap();
            assert!(balanced(&r.body) && r.body.contains(key), "{}", r.body);
        }

        // Creating again keeps the first club.
        route_at(&file, &db, "POST", user, "{\"clubName\":\"Other\"}").unwrap();
        assert_eq!(Club::load(&file).unwrap(), club);

        // Naming the club (the request seen live).
        let renamed = route_at(&file, &db, "PUT", "/futweb/ut/game/fifa13/user/club", "{\"clubName\":\"Essen VfL\",\"clubAbbr\":\"Ess\"}");
        assert!(renamed.is_some());
        let named = Club::load(&file).unwrap();
        assert_eq!((named.name.as_str(), named.abbr.as_str()), ("Essen VfL", "Ess"));
        assert!(named.user_info(&db).contains("\"clubNameChangeAllowed\":false"));

        route_at(&file, &db, "POST", "/futweb/ut/delete/game/fifa13/user", "").unwrap();
        assert!(Club::load(&file).is_none());
        // A copy is set aside, where nothing reads it.
        let stem = format!("{}.deleted-", file.file_stem().unwrap().to_str().unwrap());
        let kept: Vec<_> = std::fs::read_dir(std::env::temp_dir())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter(|e| e.file_name().to_string_lossy().starts_with(&stem))
            .collect();
        assert!(kept.iter().any(|e| e.path().join(file.file_name().unwrap()).exists()));
        for e in kept {
            std::fs::remove_dir_all(e.path()).ok();
        }
        assert!(route_at(&file, &db, "PUT", "/futweb/ut/game/fifa13/clientdata/totw", "{}").is_some());
    }

    #[test]
    fn used_up_cards_are_listed_and_applied() {
        let mut db = fake();
        let card = |id, subtype, amount| crate::cards::Consumable { id, subtype, rating: 80, rare: false, amount };
        db.consumables = vec![card(5_001_001, 201, [2, 4, 8]), card(5_002_001, 219, [20; 3])];
        let file = std::env::temp_dir().join(format!("fut13-consumables-{}.txt", std::process::id()));
        let mut club = Club::new(&db, "Mine", "MIN", 1_000);
        let player = club.add_card(db.players[0].id);
        let contract = club.add_card(5_001_001);
        let second = club.add_card(5_001_001);
        let fitness = club.add_card(5_002_001);
        // Two of the same used-up card are not a duplicate.
        assert_eq!(club.duplicate_of(second), None);
        club.conditions.insert(player, Condition { contract: 3, fitness: 60, ..Default::default() });
        club.save(&file).unwrap();

        let list = route_at(&file, &db, "GET", "/futweb/ut/game/fifa13/club?year=2013&type=development&level=any", "").unwrap();
        assert!(list.body.contains("\"itemType\":\"contract\"") && list.body.contains("\"itemType\":\"health\""), "{}", list.body);
        assert!(!list.body.contains("\"itemType\":\"player\""), "{}", list.body);

        let target = format!("{{\"apply\":[{{\"id\":{player}}}]}}");
        let reply = route_at(&file, &db, "PUT", &format!("/futweb/ut/game/fifa13/item/{contract}"), &target).unwrap();
        let gained = [2, 4, 8][usize::from(crate::cards::tier(db.players[0].rating))];
        assert!(reply.body.contains(&format!("\"contract\":{}", 3 + gained)), "{}", reply.body);
        // By the card's database id too.
        let reply = route_at(&file, &db, "POST", "/futweb/ut/game/fifa13/item/5002001", &target).unwrap();
        assert!(reply.body.contains("\"fitness\":80"), "{}", reply.body);

        let saved = Club::load(&file).unwrap();
        assert_eq!(saved.card(contract), None);
        assert_eq!(saved.card(fitness), None);
        assert_eq!(saved.card(second), Some(5_001_001));
        assert_eq!(saved.condition(player).fitness, 80);

        // A card that would do nothing is refused and kept.
        let refused = route_at(&file, &db, "PUT", &format!("/futweb/ut/game/fifa13/item/{second}"), "{\"apply\":[]}").unwrap();
        assert!(refused.body.contains("461"));
        assert_eq!(Club::load(&file).unwrap().card(second), Some(5_001_001));
        std::fs::remove_file(&file).ok();
    }

    #[test]
    fn training_cards_boost_and_change_position_and_formation() {
        let mut db = fake();
        let card = |id, subtype| crate::cards::Consumable { id, subtype, rating: 80, rare: false, amount: [10; 3] };
        // Pace, goalkeeper diving, RB to RWB, player 4-3-3, manager 4-3-3.
        db.consumables = vec![card(5_003_001, 51), card(5_003_022, 61), card(5_003_059, 94), card(5_003_052, 80), card(5_003_088, 130)];
        let keeper = db.players.iter().find(|p| p.position == 0).unwrap().id;
        let back = db.players.iter().find(|p| p.position == 3).unwrap().id;
        let mut club = Club::new(&db, "Mine", "MIN", 1_000);
        let (keeper, back) = (club.add_card(keeper), club.add_card(back));
        let cards: Vec<i64> = db.consumables.iter().map(|c| club.add_card(c.id)).collect();
        let on = |item: i64| json::parse(&format!("{{\"apply\":[{{\"id\":{item}}}]}}")).unwrap();

        // A card for the wrong kind of player is refused and kept.
        assert_eq!(club.apply(&db, cards[0], &on(keeper)), None);
        assert_eq!(club.apply(&db, cards[1], &on(back)), None);
        let boosted = club.apply(&db, cards[0], &on(back)).unwrap();
        assert!(boosted.contains("\"training\":5003001"), "{boosted}");
        let moved = club.apply(&db, cards[2], &on(back)).unwrap();
        assert!(moved.contains("\"preferredPosition\":\"RWB\""), "{moved}");
        let shaped = club.apply(&db, cards[3], &on(back)).unwrap();
        assert!(shaped.contains("\"formation\":\"f433\""), "{shaped}");
        let manager = club.apply(&db, cards[4], &on(MANAGER_ITEM)).unwrap();
        assert!(manager.contains("\"itemType\":\"manager\"") && manager.contains("\"formation\":\"f433\""), "{manager}");
        assert_eq!(club.card(cards[0]), None, "used up");

        // The changes are saved; training goes after a match he plays.
        let file = std::env::temp_dir().join(format!("fut13-training-{}.txt", std::process::id()));
        club.save(&file).unwrap();
        let mut saved = Club::load(&file).unwrap();
        assert_eq!(saved.condition(back), club.condition(back));
        saved.wear(&json::parse(&format!("{{\"items\":[{{\"id\":{back},\"fitness\":80}}]}}")).unwrap());
        let after = saved.condition(back);
        assert_eq!((after.training, after.position, after.formation), (0, 2, 8));
        std::fs::remove_file(&file).ok();
    }

    #[test]
    fn an_owned_ball_can_be_made_active_and_the_first_one_again() {
        let mut db = fake();
        db.balls.push(8_120_002);
        let mut club = Club::new(&db, "Mine", "MIN", 1_000);
        let first = club.worn_item(4);
        let ball = club.add_card(8_120_002);
        let file = std::env::temp_dir().join(format!("fut13-active-{}.txt", std::process::id()));
        club.save(&file).unwrap();
        let path = format!("/futweb/ut/game/fifa13/item/{ball}");
        route_at(&file, &db, "PUT", &path, "{\"itemState\":\"active\"}").unwrap();
        let club = &mut Club::load(&file).unwrap();
        assert_eq!(club.worn_item(4), (ball, 8_120_002));
        // The search lists both, and says which is active.
        let found = club.search(&db, "type=ball");
        assert!(found.contains(&format!("\"id\":{ball},\"resourceId\":8120002,\"itemType\":\"ball\",\"itemState\":\"activeBall\"")), "{found}");
        assert!(found.contains(&format!("\"id\":{},\"resourceId\":{},\"itemType\":\"ball\",\"itemState\":\"free\"", first.0, first.1)), "{found}");
        assert!(club.wear_item(&db, first.0));
        assert_eq!(club.worn_item(4), first);
        // Selling the active one puts the first back.
        assert!(club.wear_item(&db, ball));
        club.remove_card(ball);
        assert_eq!(club.worn_item(4), first);
        std::fs::remove_file(&file).ok();
    }

    #[test]
    fn staff_add_their_share_to_what_a_card_gives() {
        let mut db = fake();
        db.consumables = vec![crate::cards::Consumable { id: 5_002_001, subtype: 219, rating: 80, rare: false, amount: [20; 3] }];
        db.coaches = vec![(3_000_004, "fitnessCoach")];
        db.boosts = [(3_000_004, vec![(2, 10)]), (db.starter_manager, vec![(0, 15), (1, 5)])].into();
        let mut club = Club::new(&db, "Mine", "MIN", 1_000);
        let player = club.add_card(db.players[0].id);
        let card = club.add_card(5_002_001);
        club.add_card(3_000_004);
        let reply = club.staff_bonus_reply(&db);
        assert!(reply.contains("\"type\":\"contract\",\"value\":15") && reply.contains("\"type\":\"fitness\",\"value\":10"), "{reply}");
        club.conditions.insert(player, Condition { fitness: 50, ..Default::default() });
        let used = json::parse(&format!("{{\"apply\":[{{\"id\":{player}}}]}}")).unwrap();
        club.apply(&db, card, &used).unwrap();
        assert_eq!(club.condition(player).fitness, 72);
    }

    #[test]
    fn ball_points_come_daily_and_with_wins_and_buy_packs() {
        let db = fake();
        let noon = 100 * 86_400 + 43_200;
        let mut club = Club::new(&db, "Mine", "MIN", noon);
        assert_eq!(club.points, 5_000);
        // Nothing more the same day; one day's worth however many were missed.
        assert!(!club.daily(noon + 600));
        assert!(club.daily(noon + 86_400));
        assert!(club.daily(noon + 9 * 86_400));
        assert_eq!(club.points, 6_000);
        assert!(club.currencies().contains("{\"name\":\"points\",\"funds\":6000"));
        club.playing = 1;
        club.end_match(&json::parse(r#"{"endReason":"WIN"}"#).unwrap()).unwrap();
        assert_eq!(club.points, 6_050);
        club.playing = 1;
        club.end_match(&json::parse(r#"{"endReason":"LOSS"}"#).unwrap()).unwrap();
        assert_eq!(club.points, 6_050);
        // A Gold Pack is 100 Ball Points and leaves the coins alone.
        let coins = club.coins;
        let gold = json::parse(r#"{"packId":301,"currency":"POINTS"}"#).unwrap();
        assert!(club.buy(&db, &gold, 7).is_some());
        assert_eq!((club.points, club.coins), (5_950, coins));
        club.points = 99;
        assert!(club.buy(&db, &gold, 7).is_none());
        assert_eq!(club.points, 99);
        let saved = Club::parse(&club.text()).unwrap();
        assert_eq!((saved.points, saved.points_day), (club.points, club.points_day));
    }

    #[test]
    fn the_ball_points_introduction_is_asked_for_until_the_hub_loads() {
        let db = fake();
        let file = std::env::temp_dir().join(format!("fut13-intro-{}.txt", std::process::id()));
        std::fs::remove_file(&file).ok();
        let flag = |on: i64| format!("\"matchUnfinishedTime\":{on}}}");
        let created = route_at(&file, &db, "POST", "/futweb/ut/game/fifa13/user", "{}").unwrap();
        assert!(created.body.contains(&flag(1)), "{}", created.body);
        let again = route_at(&file, &db, "GET", "/futweb/ut/game/fifa13/user", "").unwrap();
        assert!(again.body.contains(&flag(1)));
        route_at(&file, &db, "GET", "/futweb/ut/game/fifa13/hub", "").unwrap();
        let after = route_at(&file, &db, "GET", "/futweb/ut/game/fifa13/user", "").unwrap();
        assert!(after.body.contains(&flag(0)), "{}", after.body);
        std::fs::remove_file(&file).ok();
    }

    #[test]
    fn a_new_squad_lists_every_place_as_empty() {
        let db = fake();
        let mut club = Club::new(&db, "Mine", "MIN", 100);
        assert!(club.squad(&db).contains(r#"{"index":0,"itemData":"#));
        let new = r#"{"id":1,"squadName":"dds","formation":"f442","manager":[{"id":0}],"players":[]}"#;
        assert_eq!(club.create_squad(new), Some(1));
        let squad = club.squad(&db);
        for place in 0..23 {
            assert!(squad.contains(&format!("{{\"index\":{place}}}")), "{place}: {squad}");
        }
        assert!(!squad.contains("itemData"), "{squad}");
    }

    #[test]
    fn a_stray_card_does_not_lose_the_squad() {
        let db = fake();
        let mut club = Club::new(&db, "Mine", "MIN", 100);
        let (a, b) = (club.slots[0], club.slots[9]);
        let body = format!(
            "{{\"id\":0,\"formation\":\"f4321\",\"players\":[{{\"index\":0,\"itemData\":{{\"id\":{b}}}}},{{\"index\":1,\"itemData\":{{\"id\":{a}}}}},{{\"index\":2,\"itemData\":{{\"id\":{a}}}}},{{\"index\":22,\"itemData\":{{\"id\":171975}}}}]}}"
        );
        assert_eq!(club.save_squad(&body), Some(()));
        assert_eq!((club.slots[0], club.slots[1], club.slots[2], club.slots[22]), (b, a, 0, 0));
        assert_eq!(club.formation, "f4321");
        let notes = take_notes().join("\n");
        assert!(notes.contains("(2, ") && notes.contains("(22, 171975)"), "{notes}");
    }

    #[test]
    fn particular_cards_can_be_looked_at() {
        let db = fake();
        let file = std::env::temp_dir().join(format!("fut13-view-{}.txt", std::process::id()));
        let mut club = Club::new(&db, "Mine", "MIN", 1_000);
        let first = club.add_card(db.players[0].id);
        let copy = club.add_card(db.players[0].id);
        club.save(&file).unwrap();
        let path = format!("/futweb/ut/game/fifa13/item?idList={copy},{first}");
        let reply = route_at(&file, &db, "GET", &path, "").unwrap();
        assert_eq!(reply.body.matches("\"resourceId\"").count(), 2, "{}", reply.body);
        let none = route_at(&file, &db, "GET", "/futweb/ut/game/fifa13/item?idList=999999", "").unwrap();
        assert!(none.body.contains("461"));
        std::fs::remove_file(&file).ok();
    }

    #[test]
    fn a_match_uses_contracts_and_keeps_the_report_on_fitness() {
        let mut club = Club::new(&fake(), "Mine", "MIN", 1_000);
        club.slots = [0; 23];
        let player = club.add_card(7);
        let bench = club.add_card(8);
        club.slots[0] = player;
        club.slots[11] = bench;
        let report = json::parse(&format!(
            "{{\"items\":[{{\"id\":{player},\"fitness\":71,\"morale\":55,\"injuryType\":\"hip\",\"injuryGames\":2}}]}}"
        ))
        .unwrap();
        club.wear(&report);
        let c = club.condition(player);
        assert_eq!((c.contract, c.fitness, c.morale, c.injury_name(), c.injury_games), (CONTRACTS - 1, 71, 55, "hip", 2));
        assert_eq!(club.condition(bench).contract, CONTRACTS);
        assert_eq!(club.condition(MANAGER_ITEM).contract, CONTRACTS - 1);
        assert_eq!(Condition::parse(c.line(player).trim().strip_prefix("cond=").unwrap()), Some((player, c)));
    }

    #[test]
    fn a_player_keeps_his_record_of_games_goals_and_cards() {
        let db = fake();
        let mut club = Club::new(&db, "Mine", "MIN", 1_000);
        club.slots = [0; 23];
        let (starter, came_on, unused) = (club.add_card(7), club.add_card(8), club.add_card(9));
        club.slots[0] = starter;
        club.slots[11] = came_on;
        club.slots[12] = unused;
        // As the game reports it: zeros left out, an unused player untired.
        let report = json::parse(&format!(
            "{{\"items\":[{{\"id\":{starter},\"goals\":2,\"yellowCards\":1,\"fitness\":95}},{{\"id\":{came_on},\"fitness\":97}},{{\"id\":{unused},\"fitness\":99}}]}}"
        ))
        .unwrap();
        club.wear(&report);
        club.wear(&report);
        assert_eq!(club.condition(starter).stats, [2, 4, 2, 0]);
        // The second time he is as tired as the report says, so he sat it out.
        assert_eq!(club.condition(came_on).stats, [1, 0, 0, 0]);
        assert_eq!(club.condition(unused).stats, [0; 4]);
        let card = card_json(starter, db.player(7).unwrap(), "free", "f442", 0, 0, &club.condition(starter));
        assert!(card.contains("\"statsList\":[{\"index\":0,\"value\":2},{\"index\":1,\"value\":4}"), "{card}");
        // A save from before records were kept still loads.
        assert_eq!(Condition::parse("5,3,99,50,0,0").unwrap().1.stats, [0; 4]);
    }
}
