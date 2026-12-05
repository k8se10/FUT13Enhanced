//! The FUT store: which packs are offered, their text, and what comes out.
//!
//! Layout from CardsDLL (re_notes/fut_client.md, "Store"): the entry parser
//! 0x1005B1A0 files each pack under the category named by
//! `displayGroup.value` (0x10030090); names come from
//! `packs/loc/storepackdescriptions.<lang>.xml`, read by 0x1015AD20.
//!
//! Which packs exist, their sizes, rare counts and contents are FUT 13's
//! (re_notes/fut13_packs.md). The odds are not: EA never published them, so
//! how a slot is filled follows that file's reconstruction, which is an
//! estimate.

use crate::cards::{CardDb, Player};

/// What a pack's slots can hold.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Holds {
    /// Players, consumables, staff and club items, slot by slot.
    Mixed,
    Players,
    Consumables,
    Contracts,
    /// Eleven players and a manager, sold once.
    Team,
    /// This project's own packs for looking at cards.
    Test,
}

pub struct Pack {
    /// The game's own id for the pack. Stored by the client as 16 bits; id 20
    /// is treated specially.
    pub id: i64,
    /// One of the client's category keys (0x1002A800).
    pub category: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub coins: i64,
    pub holds: Holds,
    ratings: (i64, i64),
    size: usize,
    /// How many of its slots are guaranteed rare.
    rares: usize,
    /// The pack's artwork. The install has a background and an icon for 1-6,
    /// but the player picture on the pack only for 1-4: above that the game
    /// draws "not found".
    art: i64,
}

/// One rare slot in this many gives a special card, when the pack's tier has
/// one: about one Premium Gold Pack in 34, one Gold Pack in 100. This
/// project's own figure.
const SPECIAL_ODDS: u64 = 100;

/// Which special a special slot holds: each type's share, by its `rareflag`
/// (in-form 3, Team of the Season 11, Team of the Year 5, Man of the Match 8,
/// record breaker 6). The type is drawn first, so the hundreds of in-forms
/// don't crowd out the handful of TOTY cards. This project's own figures.
const SPECIAL_SHARES: &[(i64, u64)] = &[(3, 42), (11, 35), (5, 15), (8, 6), (6, 2)];

/// How likely one special is, against others of its type. Much flatter than
/// `weight`: a good special should be a hope, not a rumour.
fn special_weight(rating: i64) -> u64 {
    (100 - 6 * (rating - 83).max(0)).max(30) as u64
}

/// One player from a pool, each as likely as `weight` says; `roll` is random.
fn draw<'a>(pool: &[&'a Player], weight: fn(i64) -> u64, roll: u64) -> Option<&'a Player> {
    // `left` runs out inside one player's share of the total.
    let mut left = roll.checked_rem(pool.iter().map(|p| weight(p.rating)).sum())?;
    pool.iter().copied().find(|p| match left.checked_sub(weight(p.rating)) {
        Some(rest) => {
            left = rest;
            false
        }
        None => true,
    })
}

/// A special from `pool`: first the type, by `SPECIAL_SHARES` among the types
/// the pool has, then a card of it.
fn draw_special<'a>(pool: &[&'a Player], kind_roll: u64, card_roll: u64) -> Option<&'a Player> {
    let has = |kind: i64| pool.iter().any(|p| p.rare == kind);
    let present: Vec<(i64, u64)> = SPECIAL_SHARES.iter().copied().filter(|&(kind, _)| has(kind)).collect();
    let mut left = kind_roll.checked_rem(present.iter().map(|(_, share)| share).sum())?;
    for (kind, share) in present {
        match left.checked_sub(share) {
            Some(rest) => left = rest,
            None => {
                let of_kind: Vec<&Player> = pool.iter().copied().filter(|p| p.rare == kind).collect();
                return draw(&of_kind, special_weight, card_roll);
            }
        }
    }
    None
}

/// How likely one player is to be drawn, against others in the same pool. It
/// falls with each rating point, faster above 85, and above 90 the card is
/// rare indeed. EA never published FUT 13's odds, so these are this project's
/// own. With the install's rare golds, a Premium Gold Pack holds an 86+ about
/// once in 9, an 89+ about once in 100, a 91+ about once in 800.
fn weight(rating: i64) -> u64 {
    let w = match rating {
        ..=80 => 100,
        81..=85 => 100 - 7 * (rating - 80),
        86..=90 => 65 - 10 * (rating - 85),
        _ => (15 - 2 * (rating - 90)).max(5),
    };
    w as u64
}

const BRONZE: (i64, i64) = (0, 64);
const SILVER: (i64, i64) = (65, 74);
const GOLD: (i64, i64) = (75, 99);
const ANY: (i64, i64) = (0, 99);

/// Packs for looking at every card, in the store only while
/// `data/test_packs.txt` (paths.rs) exists.
const TEST_PLAYERS: i64 = 12;
const TEST_ITEMS: i64 = 13;
const TEST_PACKS_FILE: &str = "test_packs.txt";

pub fn test_packs_enabled() -> bool {
    crate::paths::data(TEST_PACKS_FILE).exists()
}

impl Pack {
    /// The price in Ball Points: FUT 13's rate of 50 coins to a point
    /// (re_notes/fut13_packs.md: 5,000 coins or 100 points).
    pub fn points(&self) -> i64 {
        (self.coins / 50).max(1)
    }

    pub fn is_test(&self) -> bool {
        self.holds == Holds::Test
    }

    /// Sold only once to a club.
    pub fn once(&self) -> bool {
        self.holds == Holds::Team
    }
}

macro_rules! pack {
    ($id:expr, $category:literal, $name:literal, $text:literal, $coins:literal, $holds:ident, $ratings:ident, $size:literal, $rares:literal, $art:literal) => {
        Pack { id: $id, category: $category, name: $name, text: $text, coins: $coins, holds: Holds::$holds, ratings: $ratings, size: $size, rares: $rares, art: $art }
    };
}

/// In store order: by category, then by price. Prices are FUT 13's where
/// re_notes/fut13_packs.md has them; the others are this project's own.
pub const PACKS: &[Pack] = &[
    pack!(803, "bronze", "Bronze Contracts Pack", "4 bronze contracts", 150, Contracts, BRONZE, 4, 0, 1),
    pack!(101, "bronze", "Bronze Pack", "12 bronze items, 1 rare", 400, Mixed, BRONZE, 12, 1, 1),
    pack!(103, "bronze", "Premium Bronze Pack", "12 bronze items, 3 rare", 750, Mixed, BRONZE, 12, 3, 1),
    pack!(102, "bronze", "Jumbo Bronze Pack", "24 bronze items, 3 rare", 800, Mixed, BRONZE, 24, 3, 1),
    pack!(508, "bronze", "Bronze Players Pack", "12 bronze players, 1 rare", 900, Players, BRONZE, 12, 1, 1),
    pack!(105, "bronze", "Premium Bronze Jumbo Pack", "24 bronze items, 7 rare", 1500, Mixed, BRONZE, 24, 7, 1),
    pack!(804, "silver", "Silver Contracts Pack", "4 silver contracts", 300, Contracts, SILVER, 4, 0, 2),
    pack!(201, "silver", "Silver Pack", "12 silver items, 1 rare", 2500, Mixed, SILVER, 12, 1, 2),
    pack!(203, "silver", "Premium Silver Pack", "12 silver items, 3 rare", 3750, Mixed, SILVER, 12, 3, 2),
    pack!(504, "silver", "Silver Players Pack", "12 silver players, 1 rare", 4500, Players, SILVER, 12, 1, 2),
    pack!(202, "silver", "Jumbo Silver Pack", "24 silver items, 3 rare", 5000, Mixed, SILVER, 24, 3, 2),
    pack!(205, "silver", "Premium Silver Jumbo Pack", "24 silver items, 7 rare", 7500, Mixed, SILVER, 24, 7, 2),
    pack!(805, "gold", "Gold Contracts Pack", "4 gold contracts", 600, Contracts, GOLD, 4, 0, 3),
    pack!(301, "gold", "Gold Pack", "12 gold items, 1 rare", 5000, Mixed, GOLD, 12, 1, 3),
    pack!(304, "gold", "Premium Gold Pack", "12 gold items, 3 rare", 7500, Mixed, GOLD, 12, 3, 4),
    pack!(302, "gold", "Jumbo Gold Pack", "24 gold items, 3 rare", 10000, Mixed, GOLD, 24, 3, 3),
    pack!(500, "gold", "Gold Players Pack", "12 gold players, 1 rare", 12000, Players, GOLD, 12, 1, 3),
    pack!(806, "special", "Mixed Contracts Pack", "4 contracts of any quality", 400, Contracts, ANY, 4, 0, 3),
    pack!(509, "special", "Bronze Players Premium Pack", "12 bronze players, 3 rare", 1800, Players, BRONZE, 12, 3, 1),
    pack!(400, "special", "Consumables Pack", "12 consumables, 1 rare", 3000, Consumables, ANY, 12, 1, 3),
    pack!(506, "special", "Silver Players Premium Pack", "12 silver players, 3 rare", 8500, Players, SILVER, 12, 3, 2),
    pack!(306, "special", "Premium Gold Jumbo Pack", "24 gold items, 7 rare", 15000, Mixed, GOLD, 24, 7, 4),
    pack!(401, "special", "Silver Upgrade Pack", "11 silver players and a manager, once only", 15000, Team, SILVER, 12, 0, 2),
    pack!(402, "special", "Rare Consumables Pack", "12 gold consumables, all rare", 20000, Consumables, GOLD, 12, 12, 4),
    pack!(502, "special", "Gold Players Premium Pack", "12 gold players, 3 rare", 25000, Players, GOLD, 12, 3, 4),
    pack!(403, "special", "Rare Gold Pack", "12 gold items, all rare", 25000, Mixed, GOLD, 12, 12, 4),
    pack!(407, "special", "Gold Upgrade Pack", "11 gold players and a manager, once only", 30000, Team, GOLD, 12, 0, 4),
    pack!(404, "special", "Mega Pack", "30 gold items, 18 rare", 35000, Mixed, GOLD, 30, 18, 4),
    pack!(405, "special", "Rare Players Pack", "12 gold players, all rare", 50000, Players, GOLD, 12, 12, 4),
    pack!(406, "special", "Jumbo Rare Players Pack", "24 gold players, all rare", 100000, Players, GOLD, 24, 24, 4),
    pack!(TEST_PLAYERS, "special", "Test: Every Player Card", "One card of every design, for testing", 1, Test, GOLD, 19, 19, 4),
    pack!(TEST_ITEMS, "special", "Test: Staff And Club Items", "Staff, club items and one of each consumable, for testing", 1, Test, GOLD, 20, 20, 4),
];

const CATEGORIES: &[(&str, &str)] = &[("bronze", "Bronze"), ("silver", "Silver"), ("gold", "Gold"), ("special", "Special Offers")];

/// `GET store/purchasegroup` (`FutStoreGetPackTypesServerResponse`).
pub fn pack_types(now: u64, tests: bool, bought: &[i64]) -> String {
    let packs: Vec<String> = PACKS
        .iter()
        .filter(|p| (tests || !p.is_test()) && !(p.once() && bought.contains(&p.id)))
        .zip(1..)
        .map(|(p, place)| {
            // Categories are listed by their priority.
            let group = CATEGORIES.iter().position(|(k, _)| *k == p.category).unwrap_or(0) + 1;
            // The card tier inside, which for a special offer isn't its
            // category.
            let tier = match p.ratings {
                BRONZE => "bronze",
                SILVER => "silver",
                _ => "gold",
            };
            let money = |name: &str, v: i64| format!("{{\"name\":\"{name}\",\"funds\":{v},\"finalFunds\":{v}}}");
            // "points" are Ball Points. A pack that lists a price in them can
            // be bought with them (CardsDLL 0x10051BA8).
            let prices = [money("coins", p.coins), money("points", p.points())];
            format!(
                "{{\"id\":{id},\"firstPartyStoreId\":{id},\"assetId\":{art},\"displayGroup\":{{\"value\":\"{cat}\",\"priority\":{group}}},\"displayGroupAssetId\":{art},\"displayGroupUseDefaultImage\":true,\"useDefaultImage\":true,\"description\":\"{text}\",\"packType\":\"{tier}\",\"currencies\":[{prices}],\"state\":\"active\",\"saleType\":\"NONE\",\"sortPriority\":{place},\"bonus\":0,\"start\":0,\"end\":0,\"isPremium\":false,\"isSeasonTicketDiscount\":false,\"unopened\":false}}",
                id = p.id,
                art = p.art,
                cat = p.category,
                text = p.text,
                prices = prices.join(","),
            )
        })
        .collect();
    format!("{{\"timestamp\":{now},\"purchase\":[{}]}}", packs.join(","))
}

/// The store's text file. Names are `FUT_STORE_PACK_<id>_NAME|DESC` and
/// `FUT_STORE_CAT_<key>_NAME|DESC`: the loader splits them at underscores.
pub fn descriptions() -> String {
    let unit = |name: String, text: &str| format!("<trans-unit resname=\"{name}\"><source>{text}</source></trans-unit>");
    let mut units = String::new();
    for (key, name) in CATEGORIES {
        units += &unit(format!("FUT_STORE_CAT_{key}_NAME"), name);
        let about = if *key == "special" { name.to_string() } else { format!("{name} packs") };
        units += &unit(format!("FUT_STORE_CAT_{key}_DESC"), &about);
    }
    for p in PACKS {
        units += &unit(format!("FUT_STORE_PACK_{}_NAME", p.id), p.name);
        units += &unit(format!("FUT_STORE_PACK_{}_DESC", p.id), p.text);
    }
    format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><xliff version=\"1.0\"><file><body>{units}</body></file></xliff>")
}

/// The best card of every player-card design.
fn test_players(db: &CardDb) -> Vec<i64> {
    let cards = || db.players.iter().chain(&db.specials).chain(&db.test_cards);
    crate::cards::DESIGNS
        .iter()
        .filter_map(|&(rare, tier)| {
            cards().filter(|p| p.rare == rare && crate::cards::tier(p.rating) == tier).max_by_key(|p| (p.rating, -p.id))
        })
        .map(|p| p.id)
        .collect()
}

/// One of each kind of card that isn't a player.
fn test_items(db: &CardDb) -> Vec<i64> {
    let kits = db.kit_pair();
    let items = [
        db.managers.first().map(|m| m.0),
        kits.map(|k| k.0),
        kits.map(|k| k.1),
        db.badges.first().copied(),
        db.stadiums.first().copied(),
        db.balls.first().copied(),
    ];
    let coaches = ["headCoach", "gkCoach", "physio", "fitnessCoach"]
        .into_iter()
        .filter_map(|kind| db.coaches.iter().find(|c| c.1 == kind).map(|c| c.0));
    // Player and staff contracts, fitness, team talk, healing, player and
    // goalkeeper training, player formation, position, manager formation.
    let consumables = [201, 202, 219, 221, 211, 51, 61, 71, 91, 121]
        .into_iter()
        .filter_map(|subtype| db.consumables.iter().find(|c| c.subtype == subtype).map(|c| c.id));
    items.into_iter().flatten().chain(coaches).chain(consumables).collect()
}

/// The four things a mixed pack's slot can be.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Category {
    Player,
    Consumable,
    Staff,
    ClubItem,
}

/// What a slot of a mixed pack holds, in shares (re_notes/fut13_packs.md,
/// an estimate).
const COMMON_SLOT: &[(Category, u64)] =
    &[(Category::Player, 35), (Category::Consumable, 45), (Category::Staff, 5), (Category::ClubItem, 15)];
/// A rare slot is a player half the time; the rest keeps the shares above.
const RARE_SLOT: &[(Category, u64)] =
    &[(Category::Player, 65), (Category::Consumable, 45), (Category::Staff, 5), (Category::ClubItem, 15)];

/// How often a gold player falls in each rating band, in thousandths (the same
/// file's estimate). Within a band `weight` decides.
const GOLD_BANDS: &[((i64, i64), u64)] =
    &[((75, 79), 650), ((80, 82), 230), ((83, 84), 80), ((85, 86), 25), ((87, 89), 10), ((90, 99), 5)];

/// Kinds of consumable, by `cardsubtype`; of staff and club item, by
/// `itemType`. This project's own shares. A kind with no card of the slot's
/// tier and rarity is left out.
const CONSUMABLE_SHARES: &[(&[i64], u64)] = &[
    (&[201], 45),
    (&[202], 5),
    (&[219, 220], 25),
    (&[211, 212, 213, 214, 215, 216, 217, 218], 15),
    (&[221, 222], 10),
    // Training: boosts, position changes, players' and managers' formations.
    (&[51, 52, 53, 54, 55, 56, 57, 61, 62, 63, 64, 65, 66, 67], 20),
    (&[91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110], 7),
    (&[71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86], 5),
    (&[121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136], 3),
];
const CONTRACT_SHARES: &[(&[i64], u64)] = &[(&[201], 85), (&[202], 15)];
const STAFF_SHARES: &[(&str, u64)] = &[("manager", 60), ("headCoach", 10), ("gkCoach", 10), ("physio", 10), ("fitnessCoach", 10)];
const CLUB_ITEM_SHARES: &[(&str, u64)] = &[("kit", 45), ("custom", 33), ("stadium", 10), ("ball", 12)];

/// An upgrade pack's eleven: a keeper, four defenders, four midfielders and
/// two attackers.
const TEAM_LINES: [u8; 11] = [0, 1, 1, 1, 1, 2, 2, 2, 2, 3, 3];

/// xorshift: the picks only need to look random.
struct Dice(u64);

impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
}

/// One of `options`, each as likely as its share says.
fn pick<T: Copy>(options: &[(T, u64)], roll: u64) -> Option<T> {
    let mut left = roll.checked_rem(options.iter().map(|(_, share)| share).sum())?;
    options.iter().find_map(|&(option, share)| match left.checked_sub(share) {
        Some(rest) => {
            left = rest;
            None
        }
        None => Some(option),
    })
}

/// An ordinary player of the tier from `pool`; gold ones by rating band first.
fn draw_rated<'a>(pool: &[&'a Player], ratings: (i64, i64), dice: &mut Dice) -> Option<&'a Player> {
    if ratings == GOLD {
        let present: Vec<((i64, i64), u64)> = GOLD_BANDS
            .iter()
            .copied()
            .filter(|&((low, high), _)| pool.iter().any(|p| (low..=high).contains(&p.rating)))
            .collect();
        if let Some((low, high)) = pick(&present, dice.roll()) {
            let band: Vec<&Player> = pool.iter().copied().filter(|p| (low..=high).contains(&p.rating)).collect();
            return draw(&band, weight, dice.roll());
        }
    }
    draw(pool, weight, dice.roll())
}

/// A player the pack doesn't hold yet. `rare` None takes either kind, and so
/// does a pool that has none of the kind wanted.
fn draw_player(db: &CardDb, ratings: (i64, i64), rare: Option<bool>, line: Option<u8>, taken: &[i64], dice: &mut Dice) -> Option<i64> {
    let fits = |p: &&Player| {
        (ratings.0..=ratings.1).contains(&p.rating)
            && !taken.contains(&p.id)
            && line.is_none_or(|l| crate::cards::line(p.position) == l)
    };
    let mut pool: Vec<&Player> = db.players.iter().filter(fits).filter(|p| rare.is_none_or(|r| (p.rare != 0) == r)).collect();
    if pool.is_empty() {
        pool = db.players.iter().filter(fits).collect();
    }
    draw_rated(&pool, ratings, dice).map(|p| p.id)
}

/// A consumable: the kind first, then a card of it. A pack can hold several of
/// the same one.
fn draw_consumable(db: &CardDb, shares: &[(&[i64], u64)], (low, high): (i64, i64), rare: Option<bool>, dice: &mut Dice) -> Option<i64> {
    let fits = |c: &&crate::cards::Consumable| (low..=high).contains(&c.rating) && rare.is_none_or(|r| c.rare == r);
    let present: Vec<(&[i64], u64)> = shares
        .iter()
        .copied()
        .filter(|(subtypes, _)| db.consumables.iter().filter(fits).any(|c| subtypes.contains(&c.subtype)))
        .collect();
    let subtypes = pick(&present, dice.roll())?;
    let cards: Vec<i64> = db.consumables.iter().filter(fits).filter(|c| subtypes.contains(&c.subtype)).map(|c| c.id).collect();
    cards.get(dice.roll().checked_rem(cards.len() as u64)? as usize).copied()
}

/// The ids of one kind of staff or club item.
fn of_kind(db: &CardDb, kind: &str) -> Vec<i64> {
    match kind {
        "manager" => db.managers.iter().map(|m| m.0).collect(),
        "kit" => db.kits.iter().map(|k| k.0).collect(),
        "custom" => db.badges.clone(),
        "stadium" => db.stadiums.clone(),
        "ball" => db.balls.clone(),
        coach => db.coaches.iter().filter(|c| c.1 == coach).map(|c| c.0).collect(),
    }
}

/// A staff or club item the pack doesn't hold yet.
fn draw_graded(db: &CardDb, shares: &[(&str, u64)], (low, high): (i64, i64), rare: Option<bool>, taken: &[i64], dice: &mut Dice) -> Option<i64> {
    let fits = |id: &i64| {
        !taken.contains(id) && db.grades.get(id).is_some_and(|&(value, r)| (low..=high).contains(&value) && rare.is_none_or(|w| r == w))
    };
    let present: Vec<(&str, u64)> = shares.iter().copied().filter(|(kind, _)| of_kind(db, kind).iter().any(fits)).collect();
    let kind = pick(&present, dice.roll())?;
    let cards: Vec<i64> = of_kind(db, kind).into_iter().filter(fits).collect();
    cards.get(dice.roll().checked_rem(cards.len() as u64)? as usize).copied()
}

/// An upgrade pack: eleven players and a manager of its tier.
fn team(db: &CardDb, pack: &Pack, dice: &mut Dice) -> Vec<i64> {
    let mut out = Vec::with_capacity(pack.size);
    for line in TEAM_LINES {
        let player = draw_player(db, pack.ratings, None, Some(line), &out, dice)
            .or_else(|| draw_player(db, pack.ratings, None, None, &out, dice));
        out.extend(player);
    }
    out.extend(draw_graded(db, &[("manager", 1)], pack.ratings, None, &out, dice));
    out
}

/// The cards of one opened pack, the guaranteed rares first. A pack never
/// holds the same player, staff or club card twice, but it can hold one the
/// club already has: a duplicate.
pub fn open(db: &CardDb, pack: &Pack, seed: u64) -> Vec<i64> {
    let mut dice = Dice(seed);
    match pack.holds {
        Holds::Test if pack.id == TEST_PLAYERS => return test_players(db),
        Holds::Test => return test_items(db),
        Holds::Team => return team(db, pack, &mut dice),
        _ => {}
    }
    let mut out: Vec<i64> = Vec::with_capacity(pack.size);
    for i in 0..pack.size {
        let rare = i < pack.rares;
        // A rare slot of a pack with players can be a special card.
        if rare && matches!(pack.holds, Holds::Mixed | Holds::Players) && dice.roll().is_multiple_of(SPECIAL_ODDS) {
            let specials: Vec<&Player> = db
                .specials
                .iter()
                .filter(|p| (pack.ratings.0..=pack.ratings.1).contains(&p.rating) && !out.contains(&p.id))
                .collect();
            let (kind_roll, card_roll) = (dice.roll(), dice.roll());
            if let Some(won) = draw_special(&specials, kind_roll, card_roll) {
                out.push(won.id);
                continue;
            }
        }
        let wanted = Some(rare);
        let card = match pack.holds {
            Holds::Mixed => {
                let category = pick(if rare { RARE_SLOT } else { COMMON_SLOT }, dice.roll()).unwrap_or(Category::Player);
                let item = match category {
                    Category::Player => None,
                    Category::Consumable => draw_consumable(db, CONSUMABLE_SHARES, pack.ratings, wanted, &mut dice),
                    Category::Staff => draw_graded(db, STAFF_SHARES, pack.ratings, wanted, &out, &mut dice),
                    Category::ClubItem => draw_graded(db, CLUB_ITEM_SHARES, pack.ratings, wanted, &out, &mut dice),
                };
                item.or_else(|| draw_player(db, pack.ratings, wanted, None, &out, &mut dice))
            }
            // A contracts pack promises no rare: any of its tier.
            Holds::Contracts => draw_consumable(db, CONTRACT_SHARES, pack.ratings, None, &mut dice),
            Holds::Consumables => draw_consumable(db, CONSUMABLE_SHARES, pack.ratings, wanted, &mut dice)
                .or_else(|| draw_consumable(db, CONSUMABLE_SHARES, pack.ratings, None, &mut dice)),
            _ => draw_player(db, pack.ratings, wanted, None, &out, &mut dice),
        };
        out.extend(card);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn by_id(id: i64) -> &'static Pack {
        PACKS.iter().find(|p| p.id == id).unwrap()
    }

    #[test]
    fn better_cards_are_drawn_less_often() {
        // 100 rare golds rated 75 and 100 rated 94.
        let players = (1..=200)
            .map(|id| Player {
                id,
                name: String::new(),
                nation: 0,
                rating: if id <= 100 { 75 } else { 94 },
                position: 0,
                team: 0,
                rare: 1,
                attributes: [0; 6],
            })
            .collect();
        let db = CardDb {
            consumables: Vec::new(),
            coaches: Vec::new(),
            grades: Default::default(),
            specials: Vec::new(),
            test_cards: Vec::new(),
            totw: Vec::new(),
            players,
            managers: Vec::new(),
            starter_manager: 0,
            boosts: Default::default(),
            balls: Vec::new(),
            kits: Vec::new(),
            badges: Vec::new(),
            stadiums: Vec::new(),
            leagues: Default::default(),
        };
        let pack = by_id(301);
        let mut top = 0;
        for seed in 1..=500u64 {
            let won = open(&db, pack, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            assert_eq!(won.len(), 12);
            top += won.iter().filter(|&&id| id > 100).count();
        }
        // Equal numbers, bands 650 to 5: under 1 draw in 100, not 1 in 2.
        let share = top * 1000 / (500 * 12);
        assert!((2..=15).contains(&share), "{share} in 1000");
        assert!((75..99).all(|r| weight(r + 1) <= weight(r) && weight(r + 1) > 0));
    }

    #[test]
    fn the_special_type_is_drawn_before_the_card() {
        let card = |id, rating, rare| Player { id, name: String::new(), nation: 0, rating, position: 0, team: 0, rare, attributes: [0; 6] };
        // 200 in-forms against one Team of the Year card.
        let mut cards: Vec<Player> = (1..=200).map(|id| card(id, 80, 3)).collect();
        cards.push(card(999, 96, 5));
        let pool: Vec<&Player> = cards.iter().collect();
        let toty = (0..570u64)
            .filter(|&n| draw_special(&pool, n, n.wrapping_mul(0x9E37_79B9)).is_some_and(|p| p.id == 999))
            .count();
        // Shares 42 and 15: the TOTY card in 15 of every 57 specials.
        assert_eq!(toty, 150);
        assert!(draw_special(&[], 1, 1).is_none());
        assert!(special_weight(99) >= 30 && special_weight(94) * 3 > special_weight(75));
    }

    #[test]
    fn special_cards_come_from_rare_slots_now_and_then() {
        let card = |id, rating, rare| Player { id, name: String::new(), nation: 0, rating, position: 0, team: 0, rare, attributes: [0; 6] };
        let db = CardDb {
            players: (1..=200).map(|id| card(id, 76, i64::from(id <= 100))).collect(),
            consumables: Vec::new(),
            coaches: Vec::new(),
            grades: Default::default(),
            specials: vec![card(1 << 24 | 1, 97, 11)],
            test_cards: Vec::new(),
            totw: Vec::new(),
            managers: Vec::new(),
            starter_manager: 0,
            boosts: Default::default(),
            balls: Vec::new(),
            kits: Vec::new(),
            badges: Vec::new(),
            stadiums: Vec::new(),
            leagues: Default::default(),
        };
        let found = |pack: &Pack| {
            (1..=3000u64)
                .filter(|seed| open(&db, pack, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1).contains(&(1 << 24 | 1)))
                .count()
        };
        // Premium Gold, three rare slots at 1 in 100: about 90 of 3000 packs.
        let premium = found(by_id(304));
        assert!((60..=125).contains(&premium), "{premium}");
        // Never from a pack whose tier has no special.
        assert_eq!(found(by_id(101)), 0);
    }

    #[test]
    fn the_test_packs_show_every_design_and_item() {
        let mut db = crate::club::tests::fake();
        // One ordinary player per design's tier, then the special designs.
        for (i, rating) in [70, 80].into_iter().enumerate() {
            db.players[i].rating = rating;
        }
        db.players[2].rare = 1;
        db.test_cards = crate::cards::DESIGNS
            .iter()
            .enumerate()
            .filter(|(_, (rare, _))| *rare > 1)
            .map(|(i, &(rare, tier))| {
                let rating = [60, 70, 80][usize::from(tier)];
                Player { id: 15 << 24 | (i as i64 + 1), name: String::new(), nation: 0, rating, position: 0, team: 0, rare, attributes: [0; 6] }
            })
            .collect();
        let players = open(&db, by_id(TEST_PLAYERS), 1);
        assert!(players.iter().all(|&id| db.player(id).is_some()));
        // Every special design, and the ordinary ones this data has.
        assert!(players.len() >= 15, "{}", players.len());
        let items = open(&db, by_id(TEST_ITEMS), 1);
        assert_eq!(items.len(), 6);
        assert!(items.iter().all(|&id| db.item_kind(id).is_some()));
    }

    #[test]
    fn every_pack_has_a_category_and_names() {
        let text = descriptions();
        for p in PACKS {
            assert!(p.id != 20 && p.id < 65_536 && (1..=4).contains(&p.art) && p.rares <= p.size && p.size <= 30);
            assert_eq!(PACKS.iter().filter(|o| o.id == p.id).count(), 1);
            assert!(CATEGORIES.iter().any(|(k, _)| *k == p.category));
            assert!(text.contains(&format!("FUT_STORE_PACK_{}_NAME", p.id)));
        }
        let types = pack_types(1, true, &[]);
        assert_eq!(pack_types(1, false, &[]).matches("\"displayGroup\":").count(), PACKS.len() - 2);
        // An upgrade pack leaves the store once bought.
        assert_eq!(pack_types(1, false, &[401, 301]).matches("\"displayGroup\":").count(), PACKS.len() - 3);
        assert_eq!(types.matches("\"displayGroup\":").count(), PACKS.len());
        assert_eq!(types.matches("{\"name\":\"points\",").count(), PACKS.len());
        assert_eq!((by_id(301).points(), by_id(304).points(), by_id(203).points()), (100, 150, 75));
    }

    /// A small database with every kind of card in every tier and rarity.
    fn full() -> CardDb {
        let mut db = crate::club::tests::fake();
        db.players.clear();
        db.consumables.clear();
        db.coaches.clear();
        db.grades.clear();
        db.managers.clear();
        db.kits.clear();
        db.badges.clear();
        db.stadiums.clear();
        db.balls.clear();
        db.specials.clear();
        let mut next = 0;
        let mut id = || {
            next += 1;
            next
        };
        for rating in [60, 70, 80] {
            for rare in [false, true] {
                for n in 0..40 {
                    db.players.push(Player {
                        id: id(),
                        name: String::new(),
                        nation: 1,
                        rating,
                        position: [0, 5, 14, 25][n % 4],
                        team: 1,
                        rare: i64::from(rare),
                        attributes: [50; 6],
                    });
                }
                for subtype in [201, 202, 219, 220, 211, 221] {
                    db.consumables.push(crate::cards::Consumable { id: 5_000_000 + id(), subtype, rating, rare, amount: [1; 3] });
                }
                for n in 0..30 {
                    let card = 6_000_000 + id();
                    db.grades.insert(card, (rating, rare));
                    match n % 6 {
                        0 => db.managers.push((card, 1)),
                        1 => db.coaches.push((card, "physio")),
                        2 => db.kits.push((card, 2, 1)),
                        3 => db.badges.push(card),
                        4 => db.stadiums.push(card),
                        _ => db.balls.push(card),
                    }
                }
            }
        }
        db
    }

    #[test]
    fn every_pack_keeps_its_size_tier_rares_and_contents() {
        let db = full();
        let facts = |id: i64| -> (i64, bool, &str) {
            if let Some(p) = db.player(id) {
                (p.rating, p.rare != 0, "player")
            } else if let Some(c) = db.consumable(id) {
                (c.rating, c.rare, c.kind())
            } else {
                let &(rating, rare) = db.grades.get(&id).unwrap();
                (rating, rare, db.item_kind(id).unwrap())
            }
        };
        for pack in PACKS.iter().filter(|p| !p.is_test()) {
            for seed in 1..=60u64 {
                let won = open(&db, pack, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
                assert_eq!(won.len(), pack.size, "{}", pack.name);
                let cards: Vec<(i64, bool, &str)> = won.iter().map(|&c| facts(c)).collect();
                assert!(cards.iter().all(|c| (pack.ratings.0..=pack.ratings.1).contains(&c.0)), "{}", pack.name);
                // A contracts or upgrade pack draws either rarity.
                if matches!(pack.holds, Holds::Mixed | Holds::Players | Holds::Consumables) {
                    assert_eq!(cards.iter().filter(|c| c.1).count(), pack.rares, "{}", pack.name);
                }
                let players = cards.iter().filter(|c| c.2 == "player").count();
                match pack.holds {
                    Holds::Players => assert_eq!(players, pack.size),
                    Holds::Consumables => assert_eq!(players, 0),
                    Holds::Contracts => assert!(cards.iter().all(|c| c.2 == "contract")),
                    Holds::Team => {
                        assert_eq!(players, 11);
                        assert_eq!(cards.iter().filter(|c| c.2 == "manager").count(), 1);
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn mixed_packs_follow_the_slot_shares() {
        let db = full();
        let (mut players, mut consumables, mut staff, mut club) = (0, 0, 0, 0);
        for seed in 1..=2000u64 {
            for card in open(&db, by_id(301), seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1) {
                match db.item_kind(card) {
                    _ if db.player(card).is_some() => players += 1,
                    Some("contract" | "health") => consumables += 1,
                    Some("manager" | "physio") => staff += 1,
                    _ => club += 1,
                }
            }
        }
        let share = |n: usize| n * 100 / (2000 * 12);
        // 35, 45, 5 and 15 in a common slot; the one rare slot nudges players up.
        assert!((34..=39).contains(&share(players)), "{}", share(players));
        assert!((42..=47).contains(&share(consumables)), "{}", share(consumables));
        assert!((3..=7).contains(&share(staff)), "{}", share(staff));
        assert!((12..=17).contains(&share(club)), "{}", share(club));
    }
}
