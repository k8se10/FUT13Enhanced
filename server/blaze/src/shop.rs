//! The FUT store: which packs are offered, their text, and what comes out.
//!
//! Layout from CardsDLL (re_notes/fut_client.md, "Store"): the entry parser
//! 0x1005B1A0 files each pack under the category named by
//! `displayGroup.value` (0x10030090); names come from
//! `packs/loc/storepackdescriptions.<lang>.xml`, read by 0x1015AD20.
//!
//! Prices of the bronze and gold packs are FUT 13's. The silver price is
//! borrowed from later games, and the contents (twelve players, how many
//! rare) are this project's own.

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
    rares: usize,
    /// Artwork number; the install has 1 to 6.
    art: i64,
}

pub const PACK_SIZE: usize = 12;

/// One rare slot in this many gives a special card, when the pack's tier has
/// one: about one Premium Gold Pack in 10, one Gold Pack in 30. This
/// project's own figure.
const SPECIAL_ODDS: u64 = 30;

/// How likely one player is to be drawn, against others in the same pool. It
/// falls a little with each rating point, faster above 85, and above 90 the
/// card is rare indeed. EA never published FUT 13's odds, so these are this
/// project's own. With the install's rare golds, a Premium Gold Pack holds an
/// 89+ about once in 40, a 91+ about once in 230.
fn weight(rating: i64) -> u64 {
    let w = match rating {
        ..=80 => 100,
        81..=85 => 100 - 3 * (rating - 80),
        86..=90 => 85 - 8 * (rating - 85),
        _ => (45 - 4 * (rating - 90)).max(20),
    };
    w as u64
}

pub const PACKS: &[Pack] = &[
    Pack { id: 1, category: "bronze", name: "Bronze Pack", text: "12 bronze players", coins: 400, ratings: (0, 64), rares: 1, art: 1 },
    Pack { id: 2, category: "silver", name: "Silver Pack", text: "12 silver players", coins: 2500, ratings: (65, 74), rares: 1, art: 2 },
    Pack { id: 3, category: "gold", name: "Gold Pack", text: "12 gold players, 1 rare", coins: 5000, ratings: (75, 99), rares: 1, art: 3 },
    Pack { id: 4, category: "gold", name: "Premium Gold Pack", text: "12 gold players, 3 rare", coins: 7500, ratings: (75, 99), rares: 3, art: 4 },
];

const CATEGORIES: &[(&str, &str)] = &[("bronze", "Bronze"), ("silver", "Silver"), ("gold", "Gold")];

/// `GET store/purchasegroup` (`FutStoreGetPackTypesServerResponse`).
pub fn pack_types(now: u64) -> String {
    let packs: Vec<String> = PACKS
        .iter()
        .map(|p| {
            let money = |name: &str, v: i64| format!("{{\"name\":\"{name}\",\"funds\":{v},\"finalFunds\":{v}}}");
            // FIFA Points are free. The balance the store shows is the Origin
            // wallet, which the server can't set (it reads 0 without Origin),
            // so the price is what makes them free: any "points" entry
            // enables paying with them (CardsDLL 0x10051BA8).
            let prices = [money("coins", p.coins), money("points", 0)];
            format!(
                "{{\"id\":{id},\"firstPartyStoreId\":{id},\"assetId\":{art},\"displayGroup\":{{\"value\":\"{cat}\",\"priority\":{id}}},\"displayGroupAssetId\":{art},\"displayGroupUseDefaultImage\":true,\"useDefaultImage\":true,\"description\":\"{text}\",\"packType\":\"{cat}\",\"currencies\":[{prices}],\"state\":\"active\",\"saleType\":\"NONE\",\"sortPriority\":{id},\"bonus\":0,\"start\":0,\"end\":0,\"isPremium\":false,\"isSeasonTicketDiscount\":false,\"unopened\":false}}",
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
        units += &unit(format!("FUT_STORE_CAT_{key}_DESC"), &format!("{name} packs"));
    }
    for p in PACKS {
        units += &unit(format!("FUT_STORE_PACK_{}_NAME", p.id), p.name);
        units += &unit(format!("FUT_STORE_PACK_{}_DESC", p.id), p.text);
    }
    format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><xliff version=\"1.0\"><file><body>{units}</body></file></xliff>")
}

/// Players for one opened pack, none of them already in `owned`.
pub fn open(db: &CardDb, pack: &Pack, owned: &[i64], seed: u64) -> Vec<i64> {
    let mut out: Vec<i64> = Vec::with_capacity(PACK_SIZE);
    let mut state = seed;
    for i in 0..PACK_SIZE {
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
            if !specials.is_empty() {
                pool = specials;
            }
        }
        let state = roll();
        let total: u64 = pool.iter().map(|p| weight(p.rating)).sum();
        if total != 0 {
            // `left` runs out inside one player's share of the total.
            let mut left = state % total;
            let won = pool.iter().find(|p| match left.checked_sub(weight(p.rating)) {
                Some(rest) => {
                    left = rest;
                    false
                }
                None => true,
            });
            out.extend(won.map(|p| p.id));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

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
        };
        let pack = &PACKS[2];
        let mut top = 0;
        for seed in 1..=500u64 {
            let won = open(&db, pack, &[], seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
            assert_eq!(won.len(), PACK_SIZE);
            top += won.iter().filter(|&&id| id > 100).count();
        }
        // Equal numbers, weights 100 to 29: about 22% of draws, not 50%.
        let share = top * 100 / (500 * PACK_SIZE);
        assert!((18..=27).contains(&share), "{share}%");
        assert!((75..99).all(|r| weight(r + 1) <= weight(r) && weight(r + 1) > 0));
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
        };
        let found = |pack: &Pack| {
            (1..=3000u64)
                .filter(|seed| open(&db, pack, &[], seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1).contains(&(1 << 24 | 1)))
                .count()
        };
        // Premium Gold, three rare slots at 1 in 30: about 290 of 3000 packs.
        let premium = found(&PACKS[3]);
        assert!((230..=350).contains(&premium), "{premium}");
        // Never from a pack whose tier has no special.
        assert_eq!(found(&PACKS[0]), 0);
    }

    #[test]
    fn every_pack_has_a_category_and_names() {
        let text = descriptions();
        for p in PACKS {
            assert!(p.id != 20 && (1..=6).contains(&p.art));
            assert!(CATEGORIES.iter().any(|(k, _)| *k == p.category));
            assert!(text.contains(&format!("FUT_STORE_PACK_{}_NAME", p.id)));
        }
        let types = pack_types(1);
        assert_eq!(types.matches("\"displayGroup\":").count(), PACKS.len());
        assert_eq!(types.matches("{\"name\":\"points\",\"funds\":0,\"finalFunds\":0}").count(), PACKS.len());
    }
}
