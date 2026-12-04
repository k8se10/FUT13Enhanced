//! The Team of the Week challenge. The challenge screens look for the newest
//! public club among the listed friends' clubs and read its squads: those
//! named TOTW, TOTY, and anything else (`SPECIAL`) become the screen's three
//! tabs (CardsDLL 0x10096070). This server adds one such club. Its TOTW squad
//! changes every quarter of an hour, going round every week in the player's
//! special-card list.
//!
//! The screens' scripts (`futtotwsquad`, `futtotwchallenges`) set two rules:
//! the preview shows the squad with the highest id, and a squad is looked up,
//! and its result remembered, by its exact name.

use crate::cards::{CardDb, Player, line};
use crate::club::{CONTRACTS, card_json};
use crate::json::Value;

/// The made-up friend whose club holds the squads. Not the player's own id.
pub const PERSONA: i64 = 2_000_001;
const CLUB: &str = "OfficialK8 TOTW";
/// How long each Team of the Week stays the challenge, in seconds.
pub const PERIOD: u64 = 900;
/// Squad ids of the two squads that don't rotate. The Team of the Week's is
/// `WEEKLY` plus its week, above both, so that the preview shows it.
const TOTY: i64 = 1;
const TOTS: i64 = 2;
const WEEKLY: i64 = 10;
const RARE_TOTY: i64 = 5;
const RARE_TOTS: i64 = 11;
/// Item ids of the squads' cards: nothing the player's club hands out.
const ITEM: i64 = 800_000_000;
const XI: usize = 11;
const SQUAD: usize = 18;

/// Coins for winning, by `matchDifficulty` from the easiest. The amounts are
/// from one web source; the client's numbering is not yet seen live.
const PRIZES: [i64; 6] = [150, 250, 400, 600, 750, 1000];

pub fn prize(difficulty: i64) -> i64 {
    PRIZES[difficulty.clamp(0, PRIZES.len() as i64 - 1) as usize]
}

/// The rotation a starting match counts for (request built at 0x10030D60), or
/// 0 for a match that wins no challenge prize.
pub fn rotation_played(request: &Value, now: u64) -> i64 {
    let challenge = request.get("gameMode").and_then(Value::str) == Some("TOTW_CHALLENGE");
    let prizes = !request.get("grantsGameModePrizes").is_some_and(|v| matches!(v, Value::Bool(false)) || v.str() == Some("false"));
    if challenge && prizes { (now / PERIOD) as i64 } else { 0 }
}

/// The formations the client offers, each with the card position its eleven
/// places want, in the client's order (the game database's `formations`:
/// keeper, defence from the right, midfield, attack). Earlier ones win ties.
const FORMATIONS: [(&str, [i64; XI]); 17] = [
    ("f442", [0, 3, 5, 5, 7, 12, 14, 14, 16, 25, 25]),
    ("f433", [0, 3, 5, 5, 7, 14, 14, 14, 23, 25, 27]),
    ("f451", [0, 3, 5, 5, 7, 12, 14, 14, 14, 16, 25]),
    ("f4231", [0, 3, 5, 5, 7, 10, 10, 18, 18, 18, 25]),
    ("f41212", [0, 3, 5, 5, 7, 10, 12, 16, 18, 25, 25]),
    ("f4222", [0, 3, 5, 5, 7, 10, 10, 18, 18, 25, 25]),
    ("f4312", [0, 3, 5, 5, 7, 14, 14, 14, 18, 25, 25]),
    ("f4321", [0, 3, 5, 5, 7, 14, 14, 14, 20, 22, 25]),
    ("f4411", [0, 3, 5, 5, 7, 12, 14, 14, 16, 21, 25]),
    ("f352", [0, 5, 5, 5, 10, 10, 12, 16, 18, 25, 25]),
    ("f3412", [0, 5, 5, 5, 12, 14, 14, 16, 18, 25, 25]),
    ("f3421", [0, 5, 5, 5, 12, 14, 14, 16, 20, 22, 25]),
    ("f343", [0, 5, 5, 5, 12, 14, 14, 16, 23, 25, 27]),
    ("f532", [0, 2, 5, 5, 5, 8, 14, 14, 14, 25, 25]),
    ("f541", [0, 2, 5, 5, 5, 8, 12, 14, 14, 16, 25]),
    ("f5212", [0, 2, 5, 5, 5, 8, 14, 14, 18, 25, 25]),
    ("f5221", [0, 2, 5, 5, 5, 8, 14, 14, 23, 25, 27]),
];

/// How badly a player of position `card` suits a place wanting `slot`: 0 is
/// his own position.
fn misfit(card: i64, slot: i64) -> u32 {
    // Positions that are all but the same job, then ones he can cover.
    const NEAR: [(i64, i64); 14] = [(3, 2), (7, 8), (10, 14), (14, 18), (18, 21), (21, 25), (12, 23), (16, 27), (23, 20), (27, 22), (20, 21), (22, 21), (20, 25), (22, 25)];
    const COVER: [(i64, i64); 11] = [(3, 7), (2, 8), (12, 16), (23, 27), (20, 22), (2, 12), (8, 16), (3, 5), (7, 5), (5, 10), (18, 20)];
    let pair = |list: &[(i64, i64)]| list.iter().any(|&(a, b)| (a, b) == (card, slot) || (b, a) == (card, slot));
    if card == slot {
        0
    } else if card == 0 || slot == 0 {
        1000
    } else if pair(&NEAR) {
        2
    } else if pair(&COVER) {
        5
    } else {
        match line(card).abs_diff(line(slot)) {
            0 => 8,
            1 => 12,
            _ => 30,
        }
    }
}

/// The best way to stand `eleven` in `slots`: its total misfit and the
/// players in place order.
fn place<'a>(eleven: &[&'a Player], slots: &[i64; XI]) -> (u32, Vec<&'a Player>) {
    // cost[set]: filling the first `set.count_ones()` places with `set`.
    let mut cost = vec![u32::MAX; 1 << XI];
    let mut last = vec![0usize; 1 << XI];
    cost[0] = 0;
    for set in 0..1usize << XI {
        let at = set.count_ones() as usize;
        if cost[set] == u32::MAX || at == XI {
            continue;
        }
        for (i, p) in eleven.iter().enumerate().filter(|(i, _)| set & 1 << i == 0) {
            let next = set | 1 << i;
            let total = cost[set] + misfit(p.position, slots[at]);
            if total < cost[next] {
                cost[next] = total;
                last[next] = i;
            }
        }
    }
    let mut set = (1usize << XI) - 1;
    let total = cost[set];
    let mut order = Vec::with_capacity(XI);
    while set != 0 {
        order.push(eleven[last[set]]);
        set &= !(1 << last[set]);
    }
    order.reverse();
    (total, order)
}

/// The starting eleven of a week's cards, keeper first, and the substitutes.
/// The list holds each week as groups that each begin with a goalkeeper: the
/// starting eleven is the better-rated group, but a card the import skipped
/// leaves some short, and the rest make them up. None under eleven players.
fn week_eleven<'a>(db: &'a CardDb, week: &[&'a Player]) -> Option<(Vec<&'a Player>, Vec<&'a Player>)> {
    let starts: Vec<usize> = (0..week.len()).filter(|&i| i == 0 || week[i].position == 0).collect();
    let groups = starts.iter().enumerate().map(|(n, &from)| &week[from..starts.get(n + 1).copied().unwrap_or(week.len())]);
    // The better group of a real size; a lone card is not a group.
    let first = groups
        .filter(|g| g.len() >= 5)
        .max_by_key(|g| g.iter().map(|p| p.rating).sum::<i64>() * 100 / g.len() as i64)
        .unwrap_or(week);
    let mut ranked: Vec<&Player> = week.to_vec();
    ranked.sort_by_key(|p| (!first.iter().any(|f| f.id == p.id), -p.rating));
    let keeper = ranked
        .iter()
        .copied()
        .find(|p| p.position == 0)
        // A week the list gives no goalkeeper: an ordinary one stands in.
        .or_else(|| db.players.iter().filter(|p| p.position == 0).max_by_key(|p| (p.rating, -p.id)))?;
    ranked.retain(|p| p.id != keeper.id);
    if ranked.len() < XI - 1 {
        return None;
    }
    let mut rest = ranked.split_off(XI - 1);
    rest.sort_by_key(|p| (p.position != 0, -p.rating));
    rest.truncate(SQUAD - XI);
    ranked.insert(0, keeper);
    Some((ranked, rest))
}

struct Squad<'a> {
    id: i64,
    name: String,
    formation: &'static str,
    /// The eleven in the formation's order, then the substitutes.
    players: Vec<&'a Player>,
}

impl Squad<'_> {
    fn rating(&self) -> i64 {
        self.players[..XI].iter().map(|p| p.rating).sum::<i64>() / XI as i64
    }
}

/// A week's squad, in whichever formation its eleven suits best.
fn weekly<'a>(db: &'a CardDb, week: &[&'a Player]) -> Option<(&'static str, Vec<&'a Player>)> {
    let (eleven, bench) = week_eleven(db, week)?;
    let (_, formation, mut players) = FORMATIONS
        .iter()
        .enumerate()
        .map(|(n, (name, slots))| {
            let (total, order) = place(&eleven, slots);
            ((total, n), *name, order)
        })
        .min_by_key(|(key, ..)| *key)?;
    players.extend(bench);
    Some((formation, players))
}

/// The best squad `pool` makes in `formation`: each place takes the best card
/// of its position left, then of the nearest. `pool` is best first. None if
/// there aren't eleven players, one of them a goalkeeper.
fn best_of<'a>(pool: &[&'a Player], formation: &str) -> Option<Vec<&'a Player>> {
    let slots = FORMATIONS.iter().find(|(name, _)| *name == formation)?.1;
    let mut left: Vec<&Player> = pool.to_vec();
    if left.len() < XI || !left.iter().any(|p| p.position == 0) {
        return None;
    }
    let mut chosen = Vec::with_capacity(XI);
    for &slot in &slots {
        let i = (0..left.len()).min_by_key(|&i| (misfit(left[i].position, slot), i))?;
        chosen.push(left.remove(i));
    }
    let (_, mut players) = place(&chosen, &slots);
    players.extend(left.into_iter().take(SQUAD - XI));
    Some(players)
}

/// The club's squads at this moment: the Team of the Week first, then the
/// Team of the Year and Team of the Season where the list has enough cards.
fn squads(db: &CardDb, now: u64) -> Vec<Squad<'_>> {
    let weeks: Vec<(i64, Vec<&Player>)> = db
        .totw
        .iter()
        .map(|(week, cards)| (*week, cards.iter().filter_map(|&c| db.player(c)).collect::<Vec<_>>()))
        .filter(|(_, players)| players.len() >= XI)
        .collect();
    if weeks.is_empty() {
        return Vec::new();
    }
    let (week, players) = &weeks[(now / PERIOD) as usize % weeks.len()];
    // The minute of the hour it changes at, the same in any time zone. Not a
    // countdown: the name has to stay the same until then.
    let until = (now / PERIOD + 1) * PERIOD % 3600 / 60;
    let mut out = Vec::new();
    if let Some((formation, players)) = weekly(db, players) {
        out.push(Squad { id: WEEKLY + week, name: format!("TOTW {week} to :{until:02}"), formation, players });
    }
    for (id, name, rare) in [(TOTY, "TOTY", RARE_TOTY), (TOTS, "Season Best", RARE_TOTS)] {
        let mut best: Vec<&Player> = db.specials.iter().filter(|p| p.rare == rare).collect();
        best.sort_by_key(|p| (-p.rating, p.id));
        // One card of each footballer.
        let mut seen = Vec::new();
        best.retain(|p| {
            let base = p.id & 0xFF_FFFF;
            !seen.contains(&base) && {
                seen.push(base);
                true
            }
        });
        if let Some(players) = best_of(&best, "f433") {
            out.push(Squad { id, name: name.into(), formation: "f433", players });
        }
    }
    out
}

/// `clubUser` (parser 0x100BF9F0).
pub fn public_clubs(db: &CardDb) -> String {
    if db.totw.is_empty() {
        return "{\"user\":[]}".into();
    }
    format!("{{\"user\":[{{\"persona\":\"{CLUB}\",\"personaId\":{PERSONA},\"public\":true}}]}}")
}

/// `user/list?personaIdList=` (parser 0x100C7D90). `established` is now, so
/// that this is the newest club the screen can find.
pub fn user_list(db: &CardDb, query: &str, now: u64) -> String {
    let asked = query
        .split('&')
        .find_map(|p| p.strip_prefix("personaIdList="))
        .is_some_and(|list| list.replace("%2C", ",").split(',').any(|id| id.parse() == Ok(PERSONA)));
    let squads = squads(db, now);
    if !asked || squads.is_empty() {
        return "{\"user\":[]}".into();
    }
    let list: Vec<String> = squads
        .iter()
        .map(|s| {
            format!(
                "{{\"id\":{},\"squadName\":\"{}\",\"formation\":\"{}\",\"chemistry\":100,\"rating\":{}}}",
                s.id,
                s.name,
                s.formation,
                s.rating()
            )
        })
        .collect();
    let (home, away) = db.kit_pair().unwrap_or_default();
    format!(
        "{{\"user\":[{{\"personaId\":{PERSONA},\"clubName\":\"{CLUB}\",\"clubAbbr\":\"K8\",\"established\":\"{now}\",\"badge\":{{\"resourceId\":{}}},\"homekit\":{{\"resourceId\":{home}}},\"awaykit\":{{\"resourceId\":{away}}},\"squadList\":{{\"squad\":[{}]}}}}]}}",
        db.badges.first().copied().unwrap_or(0),
        list.join(",")
    )
}

/// One squad as a squad load reply (parser 0x10058AB0). `id` is None for the
/// club's active squad. A squad that has rotated away gives the current Team
/// of the Week.
pub fn squad(db: &CardDb, id: Option<i64>, now: u64) -> Option<String> {
    let squads = squads(db, now);
    let squad = squads.iter().find(|s| Some(s.id) == id).or_else(|| squads.first())?;
    let first = ITEM + squad.id * 100;
    let players: Vec<String> = squad
        .players
        .iter()
        .enumerate()
        .map(|(i, p)| format!("{{\"index\":{i},\"itemData\":{}}}", card_json(first + i as i64, p, "free", squad.formation, now, 0, &Default::default())))
        .collect();
    // The armband and the set pieces go to the best of the eleven.
    let captain = first + (0..XI).max_by_key(|&i| squad.players[i].rating)? as i64;
    let kickers: Vec<String> = (0..6).map(|i| format!("{{\"index\":{i},\"id\":{captain}}}")).collect();
    let item = |offset: i64, card: i64, kind: &str, state: &str, extra: &str| {
        format!(
            "{{\"id\":{},\"resourceId\":{card},\"itemType\":\"{kind}\",\"itemState\":\"{state}\",\"formation\":\"{}\",\"timestamp\":{now},\"owners\":1,\"lastSalePrice\":0{extra}}}",
            first + 50 + offset,
            squad.formation
        )
    };
    let (home, away) = db.kit_pair().unwrap_or_default();
    let actives = [
        item(0, *db.badges.first()?, "custom", "activeBadge", ""),
        item(1, home, "kit", "activeHomeKit", ""),
        item(2, away, "kit", "activeAwayKit", ""),
        item(3, *db.stadiums.first()?, "stadium", "activeStadium", ""),
        item(4, *db.balls.first()?, "ball", "activeBall", ""),
    ];
    let manager = item(5, db.starter_manager, "manager", "free", &format!(",\"contract\":{CONTRACTS}"));
    Some(format!(
        "{{\"id\":{},\"personaId\":{PERSONA},\"squadName\":\"{}\",\"formation\":\"{}\",\"changed\":{now},\"chemistry\":100,\"starRating\":5,\"captain\":{captain},\"actives\":[{}],\"manager\":[{manager}],\"kicktakers\":[{}],\"players\":[{}]}}",
        squad.id,
        squad.name,
        squad.formation,
        actives.join(","),
        kickers.join(","),
        players.join(",")
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    fn db() -> CardDb {
        let mut db = crate::club::tests::fake();
        for week in 1..=3 {
            let first = (week - 1) * 20 + 1;
            db.totw.push((week, (first..first + 18).collect()));
        }
        db
    }

    #[test]
    fn the_week_changes_every_quarter_hour_and_goes_round() {
        let db = db();
        let name = |now| squads(&db, now)[0].name.clone();
        // One name for the whole quarter hour.
        assert_eq!(name(0), "TOTW 1 to :15");
        assert_eq!(name(899), "TOTW 1 to :15");
        assert_eq!(name(900), "TOTW 2 to :30");
        assert_eq!(name(2700 + 65), "TOTW 1 to :00");
    }

    #[test]
    fn the_club_is_listed_with_a_full_squad() {
        let db = db();
        assert!(public_clubs(&db).contains("\"public\":true"));
        let list = user_list(&db, &format!("personaIdList={PERSONA}"), 900);
        assert!(parse(&list).is_some() && list.contains("TOTW 2"), "{list}");
        assert_eq!(user_list(&db, "personaIdList=5", 900), "{\"user\":[]}");
        // The preview takes the highest id, which has to be the week's squad.
        let shown = squads(&db, 900);
        assert_eq!(shown.iter().max_by_key(|s| s.id).unwrap().name, shown[0].name);
        let squad = squad(&db, Some(WEEKLY + 2), 900).unwrap();
        let value = parse(&squad).expect("valid JSON");
        assert_eq!(value.get("players").map(Value::items).unwrap().len(), SQUAD);
    }

    fn player(id: i64, position: i64, rating: i64) -> Player {
        Player { id, name: String::new(), nation: 1, rating, position, team: 1, rare: 3, attributes: [50; 6] }
    }

    #[test]
    fn a_week_lines_up_its_starters_in_the_formation_that_suits_them() {
        let db = db();
        // Substitutes first, then the eleven, as the lists have them: a 4-3-3.
        let bench = [0, 21, 25, 23, 12, 14, 21];
        let eleven = [0, 25, 27, 23, 14, 14, 14, 7, 5, 5, 3];
        let cards: Vec<Player> = bench
            .iter()
            .map(|&p| (p, 70))
            .chain(eleven.iter().map(|&p| (p, 82)))
            .enumerate()
            .map(|(i, (position, rating))| player(i as i64 + 1, position, rating))
            .collect();
        let week: Vec<&Player> = cards.iter().collect();
        let (formation, players) = weekly(&db, &week).unwrap();
        assert_eq!(formation, "f433");
        let positions: Vec<i64> = players.iter().map(|p| p.position).collect();
        assert_eq!(positions[..XI], [0, 3, 5, 5, 7, 14, 14, 14, 23, 25, 27]);
        assert!(players[..XI].iter().all(|p| p.rating == 82), "a substitute started");
        assert_eq!(players.len(), SQUAD);
    }

    #[test]
    fn every_formation_takes_its_own_positions() {
        for (name, slots) in FORMATIONS {
            let cards: Vec<Player> = slots.iter().rev().enumerate().map(|(i, &p)| player(i as i64, p, 80)).collect();
            let (total, order) = place(&cards.iter().collect::<Vec<_>>(), &slots);
            assert_eq!(total, 0, "{name}");
            assert!(order.iter().zip(slots).all(|(p, slot)| p.position == slot), "{name}");
        }
    }

    #[test]
    fn a_challenge_pays_once_a_rotation() {
        let start = parse("{\"gameMode\":\"TOTW_CHALLENGE\",\"grantsGameModePrizes\":true}").unwrap();
        assert_eq!(rotation_played(&start, 1800), 2);
        assert_eq!(rotation_played(&parse("{\"gameMode\":\"GENERIC\"}").unwrap(), 1800), 0);
        assert_eq!((prize(0), prize(5), prize(99)), (150, 1000, 1000));
    }
}
