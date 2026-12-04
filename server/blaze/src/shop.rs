//! The FUT store: which packs are offered, their text, and what comes out.
//!
//! Layout from CardsDLL (re_notes/fut_client.md, "Store"): the entry parser
//! 0x1005B1A0 files each pack under the category named by
//! `displayGroup.value` (0x10030090); names come from
//! `packs/loc/storepackdescriptions.<lang>.xml`, read by 0x1015AD20.
//!
//! Which packs exist follows FUT 13 (re_notes/fut13_game_design.md, "Store
//! packs"). Its prices are known for Bronze, Gold, Premium Gold, Premium Gold
//! Jumbo (24 items, 7 rare), Gold Players Premium (3 rare), Mega (30 items)
//! and Jumbo Rare Players; the other prices and counts are taken from later
//! games or are this project's own. The "Players" packs hold only
//! players; the others are half players, half contracts, fitness, healing and
//! team talk cards, in this project's own proportions.

use crate::cards::{CardDb, Player};

pub struct Pack {
    /// Stored by the client as 16 bits; id 20 is treated specially.
    pub id: i64,
    /// One of the client's category keys (0x1002A800).
    pub category: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    pub coins: i64,
    ratings: (i64, i64),
    size: usize,
    rares: usize,
    /// Half of it is cards that are used up.
    mixed: bool,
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

/// Packs for looking at every card, in the store only while
/// `server/data/test_packs.txt` exists.
const TEST_PLAYERS: i64 = 12;
const TEST_ITEMS: i64 = 13;
const TEST_PACKS_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/test_packs.txt");

pub fn test_packs_enabled() -> bool {
    std::path::Path::new(TEST_PACKS_FILE).exists()
}

impl Pack {
    pub fn is_test(&self) -> bool {
        self.id == TEST_PLAYERS || self.id == TEST_ITEMS
    }
}

/// In store order: by category, then by price. Ids stay with their packs.
pub const PACKS: &[Pack] = &[
    Pack { id: 1, category: "bronze", name: "Bronze Pack", text: "12 bronze items, 1 rare", coins: 400, ratings: BRONZE, size: 12, rares: 1, mixed: true, art: 1 },
    Pack { id: 5, category: "bronze", name: "Premium Bronze Pack", text: "12 bronze items, 3 rare", coins: 750, ratings: BRONZE, size: 12, rares: 3, mixed: true, art: 1 },
    Pack { id: 2, category: "silver", name: "Silver Pack", text: "12 silver items, 1 rare", coins: 2500, ratings: SILVER, size: 12, rares: 1, mixed: true, art: 2 },
    Pack { id: 6, category: "silver", name: "Premium Silver Pack", text: "12 silver items, 3 rare", coins: 3750, ratings: SILVER, size: 12, rares: 3, mixed: true, art: 2 },
    Pack { id: 3, category: "gold", name: "Gold Pack", text: "12 gold items, 1 rare", coins: 5000, ratings: GOLD, size: 12, rares: 1, mixed: true, art: 3 },
    Pack { id: 4, category: "gold", name: "Premium Gold Pack", text: "12 gold items, 3 rare", coins: 7500, ratings: GOLD, size: 12, rares: 3, mixed: true, art: 4 },
    Pack { id: 7, category: "special", name: "Silver Players Premium Pack", text: "12 silver players, all rare", coins: 15000, ratings: SILVER, size: 12, rares: 12, mixed: false, art: 2 },
    Pack { id: 8, category: "special", name: "Jumbo Premium Gold Pack", text: "24 gold items, 7 rare", coins: 15000, ratings: GOLD, size: 24, rares: 7, mixed: true, art: 4 },
    Pack { id: 9, category: "special", name: "Gold Players Premium Pack", text: "12 gold players, 3 rare", coins: 25000, ratings: GOLD, size: 12, rares: 3, mixed: false, art: 4 },
    Pack { id: 10, category: "special", name: "Mega Pack", text: "30 gold items, 18 rare", coins: 35000, ratings: GOLD, size: 30, rares: 18, mixed: true, art: 4 },
    Pack { id: 11, category: "special", name: "Jumbo Rare Players Pack", text: "24 gold players, all rare", coins: 100000, ratings: GOLD, size: 24, rares: 24, mixed: false, art: 4 },
    Pack { id: TEST_PLAYERS, category: "special", name: "Test: Every Player Card", text: "One card of every design, for testing", coins: 1, ratings: GOLD, size: 19, rares: 19, mixed: false, art: 4 },
    Pack { id: TEST_ITEMS, category: "special", name: "Test: Staff And Club Items", text: "A manager, kits, badge, stadium and ball, for testing", coins: 1, ratings: GOLD, size: 6, rares: 6, mixed: false, art: 4 },
];

const CATEGORIES: &[(&str, &str)] = &[("bronze", "Bronze"), ("silver", "Silver"), ("gold", "Gold"), ("special", "Special Offers")];

/// `GET store/purchasegroup` (`FutStoreGetPackTypesServerResponse`).
pub fn pack_types(now: u64, tests: bool) -> String {
    let packs: Vec<String> = PACKS
        .iter()
        .filter(|p| tests || !p.is_test())
        .zip(1..)
        .map(|(p, place)| {
            // Categories are listed by their priority.
            let group = CATEGORIES.iter().position(|(k, _)| *k == p.category).unwrap_or(0) + 1;
            // The card tier inside, which for a special offer isn't its
            // category.
            let tier = match p.ratings {
                GOLD => "gold",
                SILVER => "silver",
                _ => "bronze",
            };
            let money = |name: &str, v: i64| format!("{{\"name\":\"{name}\",\"funds\":{v},\"finalFunds\":{v}}}");
            // FIFA Points are free. The balance the store shows is the Origin
            // wallet, which the server can't set (it reads 0 without Origin),
            // so the price is what makes them free: any "points" entry
            // enables paying with them (CardsDLL 0x10051BA8).
            let prices = [money("coins", p.coins), money("points", 0)];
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
    items.into_iter().flatten().collect()
}

/// What a used-up slot holds: each kind's share, by `cardsubtype`. This
/// project's own figures.
const CONSUMABLE_SHARES: &[(&[i64], u64)] =
    &[(&[201], 45), (&[202], 5), (&[219, 220], 25), (&[211, 212, 213, 214, 215, 216, 217, 218], 15), (&[221, 222], 10)];

/// A contract, fitness, healing or team talk card of the pack's tier: the kind
/// first, then a card of it, rare if the slot is. A pack can hold several of
/// the same one.
fn draw_consumable(db: &CardDb, (low, high): (i64, i64), rare: bool, kind_roll: u64, card_roll: u64) -> Option<i64> {
    let fits = |subtypes: &[i64]| {
        let all: Vec<&crate::cards::Consumable> =
            db.consumables.iter().filter(|c| subtypes.contains(&c.subtype) && (low..=high).contains(&c.rating)).collect();
        let wanted: Vec<&crate::cards::Consumable> = all.iter().copied().filter(|c| c.rare == rare).collect();
        if wanted.is_empty() { all } else { wanted }
    };
    let present: Vec<(Vec<&crate::cards::Consumable>, u64)> =
        CONSUMABLE_SHARES.iter().map(|&(subtypes, share)| (fits(subtypes), share)).filter(|(cards, _)| !cards.is_empty()).collect();
    let mut left = kind_roll.checked_rem(present.iter().map(|(_, share)| share).sum())?;
    for (cards, share) in present {
        match left.checked_sub(share) {
            Some(rest) => left = rest,
            None => return cards.get((card_roll % cards.len() as u64) as usize).map(|c| c.id),
        }
    }
    None
}

/// The cards of one opened pack. A pack never holds the same card twice, but
/// it can hold one the club already has: a duplicate.
pub fn open(db: &CardDb, pack: &Pack, seed: u64) -> Vec<i64> {
    match pack.id {
        TEST_PLAYERS => return test_players(db),
        TEST_ITEMS => return test_items(db),
        _ => {}
    }
    let mut out: Vec<i64> = Vec::with_capacity(pack.size);
    let mut state = seed;
    // Players first, and so the pack's rares go to them first.
    let players = if pack.mixed && !db.consumables.is_empty() { pack.size.div_ceil(2) } else { pack.size };
    for i in 0..pack.size {
        let rare = i64::from(i < pack.rares);
        let fresh = |p: &&Player| !out.contains(&p.id);
        let tier = |p: &&Player| (pack.ratings.0..=pack.ratings.1).contains(&p.rating);
        let mut pool: Vec<&Player> = db.players.iter().filter(tier).filter(|p| p.rare == rare).filter(fresh).collect();
        if pool.is_empty() {
            pool = db.players.iter().filter(tier).filter(fresh).collect();
        }
        // xorshift: the picks only need to look random.
        let mut roll = || {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            state
        };
        if i >= players
            && let Some(card) = draw_consumable(db, pack.ratings, rare == 1, roll(), roll())
        {
            out.push(card);
            continue;
        }
        if rare == 1 && roll().is_multiple_of(SPECIAL_ODDS) {
            let specials: Vec<&Player> = db.specials.iter().filter(tier).filter(fresh).collect();
            if let Some(won) = draw_special(&specials, roll(), roll()) {
                out.push(won.id);
                continue;
            }
        }
        out.extend(draw(&pool, weight, roll()).map(|p| p.id));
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
            specials: Vec::new(),
            test_cards: Vec::new(),
            totw: Vec::new(),
            players,
            managers: Vec::new(),
            starter_manager: 0,
            balls: Vec::new(),
            kits: Vec::new(),
            badges: Vec::new(),
            stadiums: Vec::new(),
            leagues: Default::default(),
        };
        let pack = by_id(3);
        let mut top = 0;
        for seed in 1..=500u64 {
            let won = open(&db, pack, seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            assert_eq!(won.len(), 12);
            top += won.iter().filter(|&&id| id > 100).count();
        }
        // Equal numbers, weights 100 to 7: about 7% of draws, not 50%.
        let share = top * 100 / (500 * 12);
        assert!((4..=10).contains(&share), "{share}%");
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
            specials: vec![card(1 << 24 | 1, 97, 11)],
            test_cards: Vec::new(),
            totw: Vec::new(),
            managers: Vec::new(),
            starter_manager: 0,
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
        let premium = found(by_id(4));
        assert!((60..=125).contains(&premium), "{premium}");
        // Never from a pack whose tier has no special.
        assert_eq!(found(by_id(1)), 0);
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
            assert!(p.id != 20 && (1..=4).contains(&p.art) && p.rares <= p.size && p.size <= 30);
            assert_eq!(PACKS.iter().filter(|o| o.id == p.id).count(), 1);
            assert!(CATEGORIES.iter().any(|(k, _)| *k == p.category));
            assert!(text.contains(&format!("FUT_STORE_PACK_{}_NAME", p.id)));
        }
        let types = pack_types(1, true);
        assert_eq!(pack_types(1, false).matches("\"displayGroup\":").count(), PACKS.len() - 2);
        assert_eq!(types.matches("\"displayGroup\":").count(), PACKS.len());
        assert_eq!(types.matches("{\"name\":\"points\",\"funds\":0,\"finalFunds\":0}").count(), PACKS.len());
    }

    #[test]
    fn mixed_packs_are_half_used_up_cards() {
        let player = |id| Player { id, name: String::new(), nation: 1, rating: 80, position: 25, team: 1, rare: 0, attributes: [50; 6] };
        let card = |id, subtype, rare| crate::cards::Consumable { id, subtype, rating: 80, rare, amount: [1; 3] };
        let db = CardDb {
            consumables: vec![card(5_001_001, 201, false), card(5_002_001, 219, false), card(5_001_005, 201, true)],
            specials: Vec::new(),
            test_cards: Vec::new(),
            totw: Vec::new(),
            players: (1..40).map(player).collect(),
            managers: Vec::new(),
            starter_manager: 0,
            balls: Vec::new(),
            kits: Vec::new(),
            badges: Vec::new(),
            stadiums: Vec::new(),
            leagues: Default::default(),
        };
        let won = open(&db, by_id(3), 12345);
        assert_eq!(won.len(), 12);
        assert_eq!(won.iter().filter(|&&c| c >= 5_000_000).count(), 6);
        // The "Players" packs stay players only.
        assert!(open(&db, by_id(9), 12345).iter().all(|&c| c < 5_000_000));
    }
}
