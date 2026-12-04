//! The Team of the Week challenge. The challenge screens look for the newest
//! public club among the listed friends' clubs and read its squads: those
//! named TOTW, TOTY, and anything else (`SPECIAL`) become the screen's three
//! tabs (CardsDLL 0x10096070). This server adds one such club. Its TOTW squad
//! changes every quarter of an hour, going round every week in the player's
//! special-card list.

use crate::cards::{CardDb, Player, SQUAD_SLOTS, line};
use crate::club::{CONTRACTS, card_json};
use crate::json::Value;

/// The made-up friend whose club holds the squads. Not the player's own id.
pub const PERSONA: i64 = 2_000_001;
const CLUB: &str = "OfficialK8 TOTW";
/// How long each Team of the Week stays the challenge, in seconds.
pub const PERIOD: u64 = 900;
/// Squad ids of the two squads that don't rotate; the others are week numbers.
const TOTY: i64 = 101;
const TOTS: i64 = 102;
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

struct Squad<'a> {
    id: i64,
    name: String,
    /// The eleven in the default formation's order, then the substitutes.
    players: Vec<&'a Player>,
}

impl Squad<'_> {
    fn rating(&self) -> i64 {
        self.players[..XI].iter().map(|p| p.rating).sum::<i64>() / XI as i64
    }
}

/// An eleven and up to seven substitutes from `pool`, best-placed first in
/// the order given. None if there aren't eleven players.
fn pick<'a>(db: &'a CardDb, pool: &[&'a Player]) -> Option<Vec<&'a Player>> {
    let keeper = pool
        .iter()
        .copied()
        .find(|p| p.position == 0)
        // A week the list gives no goalkeeper: an ordinary one stands in.
        .or_else(|| db.players.iter().filter(|p| p.position == 0).max_by_key(|p| (p.rating, -p.id)))?;
    let mut rest: Vec<&Player> = pool.iter().copied().filter(|p| p.id != keeper.id).collect();
    if rest.len() < XI - 1 {
        return None;
    }
    let mut eleven: Vec<&Player> = rest.drain(..XI - 1).collect();
    let mut out = vec![keeper];
    for &want in &SQUAD_SLOTS[1..XI] {
        let best = (0..eleven.len()).min_by_key(|&i| {
            let p = eleven[i].position;
            (p != want, line(p) != line(want), line(p).abs_diff(line(want)))
        })?;
        out.push(eleven.remove(best));
    }
    out.extend(rest.into_iter().take(SQUAD - XI));
    Some(out)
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
    let left = PERIOD - now % PERIOD;
    let mut out = Vec::new();
    if let Some(players) = pick(db, players) {
        // The time left, as it stood when the screen asked.
        out.push(Squad { id: *week, name: format!("TOTW {week} - {}:{:02}", left / 60, left % 60), players });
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
        if let Some(players) = pick(db, &best) {
            out.push(Squad { id, name: name.into(), players });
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
                "{{\"id\":{},\"squadName\":\"{}\",\"formation\":\"f442\",\"chemistry\":100,\"rating\":{}}}",
                s.id,
                s.name,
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
        .map(|(i, p)| format!("{{\"index\":{i},\"itemData\":{}}}", card_json(first + i as i64, p, "free", "f442", now, 0, &Default::default())))
        .collect();
    // The armband and the set pieces go to the best of the eleven.
    let captain = first + (0..XI).max_by_key(|&i| squad.players[i].rating)? as i64;
    let kickers: Vec<String> = (0..6).map(|i| format!("{{\"index\":{i},\"id\":{captain}}}")).collect();
    let item = |offset: i64, card: i64, kind: &str, state: &str, extra: &str| {
        format!(
            "{{\"id\":{},\"resourceId\":{card},\"itemType\":\"{kind}\",\"itemState\":\"{state}\",\"formation\":\"f442\",\"timestamp\":{now},\"owners\":1,\"lastSalePrice\":0{extra}}}",
            first + 50 + offset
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
        "{{\"id\":{},\"personaId\":{PERSONA},\"squadName\":\"{}\",\"formation\":\"f442\",\"changed\":{now},\"chemistry\":100,\"starRating\":5,\"captain\":{captain},\"actives\":[{}],\"manager\":[{manager}],\"kicktakers\":[{}],\"players\":[{}]}}",
        squad.id,
        squad.name,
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
        assert_eq!(name(0), "TOTW 1 - 15:00");
        assert_eq!(name(899), "TOTW 1 - 0:01");
        assert_eq!(name(900), "TOTW 2 - 15:00");
        assert_eq!(name(2700 + 65), "TOTW 1 - 13:55");
    }

    #[test]
    fn the_club_is_listed_with_a_full_squad() {
        let db = db();
        assert!(public_clubs(&db).contains("\"public\":true"));
        let list = user_list(&db, &format!("personaIdList={PERSONA}"), 900);
        assert!(parse(&list).is_some() && list.contains("TOTW 2"), "{list}");
        assert_eq!(user_list(&db, "personaIdList=5", 900), "{\"user\":[]}");
        let squad = squad(&db, Some(2), 900).unwrap();
        let value = parse(&squad).expect("valid JSON");
        assert_eq!(value.get("players").map(Value::items).unwrap().len(), SQUAD);
    }

    #[test]
    fn a_challenge_pays_once_a_rotation() {
        let start = parse("{\"gameMode\":\"TOTW_CHALLENGE\",\"grantsGameModePrizes\":true}").unwrap();
        assert_eq!(rotation_played(&start, 1800), 2);
        assert_eq!(rotation_played(&parse("{\"gameMode\":\"GENERIC\"}").unwrap(), 1800), 0);
        assert_eq!((prize(0), prize(5), prize(99)), (150, 1000, 1000));
    }
}
