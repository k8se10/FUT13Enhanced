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
//! games or are this project's own. The server only makes player cards, so
//! every pack holds players.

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

/// In store order: by category, then by price. Ids stay with their packs.
pub const PACKS: &[Pack] = &[
    Pack { id: 1, category: "bronze", name: "Bronze Pack", text: "12 bronze players, 1 rare", coins: 400, ratings: BRONZE, size: 12, rares: 1, art: 1 },
    Pack { id: 5, category: "bronze", name: "Premium Bronze Pack", text: "12 bronze players, 3 rare", coins: 750, ratings: BRONZE, size: 12, rares: 3, art: 1 },
    Pack { id: 2, category: "silver", name: "Silver Pack", text: "12 silver players, 1 rare", coins: 2500, ratings: SILVER, size: 12, rares: 1, art: 2 },
    Pack { id: 6, category: "silver", name: "Premium Silver Pack", text: "12 silver players, 3 rare", coins: 3750, ratings: SILVER, size: 12, rares: 3, art: 2 },
    Pack { id: 3, category: "gold", name: "Gold Pack", text: "12 gold players, 1 rare", coins: 5000, ratings: GOLD, size: 12, rares: 1, art: 3 },
    Pack { id: 4, category: "gold", name: "Premium Gold Pack", text: "12 gold players, 3 rare", coins: 7500, ratings: GOLD, size: 12, rares: 3, art: 4 },
    Pack { id: 7, category: "special", name: "Silver Players Premium Pack", text: "12 silver players, all rare", coins: 15000, ratings: SILVER, size: 12, rares: 12, art: 2 },
    Pack { id: 8, category: "special", name: "Jumbo Premium Gold Pack", text: "24 gold players, 7 rare", coins: 15000, ratings: GOLD, size: 24, rares: 7, art: 4 },
    Pack { id: 9, category: "special", name: "Gold Players Premium Pack", text: "12 gold players, 3 rare", coins: 25000, ratings: GOLD, size: 12, rares: 3, art: 4 },
    Pack { id: 10, category: "special", name: "Mega Pack", text: "30 gold players, 18 rare", coins: 35000, ratings: GOLD, size: 30, rares: 18, art: 4 },
    Pack { id: 11, category: "special", name: "Jumbo Rare Players Pack", text: "24 gold players, all rare", coins: 100000, ratings: GOLD, size: 24, rares: 24, art: 4 },
];

const CATEGORIES: &[(&str, &str)] = &[("bronze", "Bronze"), ("silver", "Silver"), ("gold", "Gold"), ("special", "Special Offers")];

/// `GET store/purchasegroup` (`FutStoreGetPackTypesServerResponse`).
pub fn pack_types(now: u64) -> String {
    let packs: Vec<String> = PACKS
        .iter()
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

/// Players for one opened pack, none of them already in `owned`.
pub fn open(db: &CardDb, pack: &Pack, owned: &[i64], seed: u64) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::with_capacity(pack.size);
    let mut state = seed;
    for i in 0..pack.size {
        let rare = i64::from(i < pack.rares);
        let fresh = |p: &&Player| !owned.contains(&p.id) && !out.contains(&p.id);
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
            specials: Vec::new(),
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
            let won = open(&db, pack, &[], seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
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
            specials: vec![card(1 << 24 | 1, 97, 11)],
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
                .filter(|seed| open(&db, pack, &[], seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1).contains(&(1 << 24 | 1)))
                .count()
        };
        // Premium Gold, three rare slots at 1 in 100: about 90 of 3000 packs.
        let premium = found(by_id(4));
        assert!((60..=125).contains(&premium), "{premium}");
        // Never from a pack whose tier has no special.
        assert_eq!(found(by_id(1)), 0);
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
        let types = pack_types(1);
        assert_eq!(types.matches("\"displayGroup\":").count(), PACKS.len());
        assert_eq!(types.matches("{\"name\":\"points\",\"funds\":0,\"finalFunds\":0}").count(), PACKS.len());
    }
}
