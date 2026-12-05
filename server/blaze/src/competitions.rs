//! Single-player Seasons and Tournaments: the lists the game asks for before
//! a match, and the progress it stores. Shapes from CardsDLL's parsers
//! (seasons 0x1006B3F0 / 0x1006AC40, tournaments 0x100678B0 / 0x100670C0;
//! re_notes/fut_client.md, "Seasons and tournaments").
//!
//! The Division 3 to 5 thresholds and prizes and the cup prizes are FUT 13's
//! (re_notes/fut13_game_design.md); everything else is this project's own.
//!
//! An award mapping has no `timesWon`: its parser (0x1006A1D0) knows the key
//! but never reads its value, so an array there loses its place and the game
//! hangs (live, 2026-12-03).

use crate::cards::CardDb;
use crate::json::{self, Value};

const DAY: u64 = 86_400;
const YEAR: u64 = 365 * DAY;
const GAMES: i64 = 10;

/// Points and coins of one division: title, promotion, staying up,
/// relegation. A relegation "threshold" of 0 is the floor.
struct Division {
    /// As shown: 5 is where a new club starts.
    number: i64,
    points: [i64; 4],
    coins: [i64; 4],
    /// Opponents are the clubs whose first eleven averages nearest this.
    opponents: i64,
    difficulty: i64,
}

const DIVISIONS: [Division; 5] = [
    Division { number: 5, points: [15, 12, 0, 0], coins: [2500, 2000, 1000, 0], opponents: 62, difficulty: 1 },
    Division { number: 4, points: [18, 15, 9, 0], coins: [4500, 3600, 2500, 0], opponents: 68, difficulty: 2 },
    Division { number: 3, points: [21, 18, 12, 0], coins: [6500, 5000, 3650, 0], opponents: 73, difficulty: 3 },
    Division { number: 2, points: [22, 19, 13, 0], coins: [8000, 6500, 4500, 0], opponents: 77, difficulty: 4 },
    Division { number: 1, points: [23, 20, 14, 0], coins: [10000, 8000, 5500, 0], opponents: 82, difficulty: 5 },
];

/// The game's names for the four prize levels, in the order of `points`.
const LEVELS: [&str; 4] = ["CHAMPIONSHIP", "PROMOTION", "MAINTENANCE", "RELEGATION"];

struct Cup {
    id: i64,
    rounds: i64,
    coins: i64,
    difficulty: i64,
    opponents: i64,
}

/// Bronze, silver and gold cups. The id also names the AI group the game
/// asks the opponents of.
const CUPS: [Cup; 3] = [
    Cup { id: 1, rounds: 4, coins: 1000, difficulty: 1, opponents: 62 },
    Cup { id: 2, rounds: 4, coins: 1250, difficulty: 2, opponents: 72 },
    Cup { id: 3, rounds: 4, coins: 2000, difficulty: 3, opponents: 80 },
];

/// Games in a season.
pub const SEASON_GAMES: i64 = GAMES;

/// How a finished season came out: the game's name for it, the coins, and
/// the place in `LEVELS` (0 champion, 1 promoted, 2 stayed, 3 relegated).
pub fn season_end(division: i64, points: i64) -> (&'static str, i64, usize) {
    let d = DIVISIONS.iter().find(|d| d.number == division).unwrap_or(&DIVISIONS[0]);
    let level = (0..3).find(|&i| points >= d.points[i]).unwrap_or(3);
    (LEVELS[level], d.coins[level], level)
}

/// What winning a cup pays.
pub fn cup_prize(id: i64) -> i64 {
    CUPS.iter().find(|c| c.id == id).map_or(0, |c| c.coins)
}

/// Club ids from the player's database, nearest a first-eleven average of
/// `rating` first.
pub fn clubs(db: &CardDb, rating: i64, count: usize) -> Vec<i64> {
    let mut squads = std::collections::BTreeMap::<i64, Vec<i64>>::new();
    for p in &db.players {
        if p.team > 0 {
            squads.entry(p.team).or_default().push(p.rating);
        }
    }
    let mut rated: Vec<(i64, i64)> = squads
        .into_iter()
        // A club, not a list of unattached players.
        .filter(|(_, s)| (11..=52).contains(&s.len()))
        .map(|(team, mut s)| {
            s.sort_unstable_by(|a, b| b.cmp(a));
            ((s[..11].iter().sum::<i64>() / 11 - rating).abs(), team)
        })
        .collect();
    rated.sort_unstable();
    rated.into_iter().take(count).map(|(_, team)| team).collect()
}

/// `GET season/list`.
pub fn season_list(db: &CardDb, now: u64) -> String {
    let seasons: Vec<String> = DIVISIONS
        .iter()
        .map(|d| {
            let teams = clubs(db, d.opponents, GAMES as usize);
            let matches: Vec<String> = (1..=GAMES)
                .zip(teams.iter().cycle())
                .map(|(round, team)| {
                    format!(
                        "{{\"roundId\":{round},\"teamId\":{team},\"difficulty\":{},\"coins\":400,\"rewardMult\":1}}",
                        d.difficulty
                    )
                })
                .collect();
            let prizes: Vec<String> = (0..4)
                .map(|i| {
                    format!(
                        "{{\"prizeLevel\":\"{}\",\"thresholdPoint\":{},\"awardMappings\":[{{\"awards\":[{{\"type\":\"coin\",\"value\":{},\"count\":1,\"halId\":0}}]}}]}}",
                        LEVELS[i], d.points[i], d.coins[i]
                    )
                })
                .collect();
            format!(
                "{{\"id\":{n},\"divisionId\":{n},\"type\":\"OFFLINE\",\"numMatches\":{GAMES},\"matchLengthMin\":6,\"elgOperation\":\"AND\",\"elgReq\":[],\"matches\":[{}],\"prizeSet\":[{}],\"trophyResourceId\":{},\"trophyUseCount\":0,\"startDateTime\":{},\"endDateTime\":{},\"untilStartSeconds\":0,\"untilEndSeconds\":{YEAR},\"visStartDays\":0,\"visEndDays\":365}}",
                matches.join(","),
                prizes.join(","),
                5000 + d.number,
                now.saturating_sub(DAY),
                now + YEAR,
                n = d.number,
            )
        })
        .collect();
    format!("{{\"seasons\":[{}]}}", seasons.join(","))
}

/// `GET tournament/list`.
pub fn tournament_list(now: u64) -> String {
    let cups: Vec<String> = CUPS
        .iter()
        .map(|c| {
            let rounds: Vec<String> = (1..=c.rounds)
                .map(|r| {
                    format!("{{\"id\":{r},\"coins\":400,\"difficulty\":{},\"rewardMultiplier\":1}}", c.difficulty)
                })
                .collect();
            format!(
                "{{\"id\":{id},\"type\":\"offline\",\"treeType\":\"knockout\",\"aigroup\":{id},\"numTeams\":{},\"numRounds\":{},\"matchlength\":6,\"eligibilityOperation\":\"AND\",\"elgReq\":[],\"lock\":\"UNLOCKED\",\"unlockreq\":0,\"awardSet\":{{\"awards\":[{{\"awardType\":1,\"value\":{},\"halid\":0}}]}},\"rounds\":[{}],\"starttime\":{},\"endtime\":{},\"timeUntilStart\":0,\"timeUntilEnd\":{YEAR},\"nextReset\":0,\"triesMax\":0,\"triesPeriod\":0,\"triesRemaining\":99,\"trophyResourceId\":{},\"trophyUserCount\":0,\"visStart\":0,\"visEnd\":365}}",
                1i64 << c.rounds,
                c.rounds,
                c.coins,
                rounds.join(","),
                now.saturating_sub(DAY),
                now + YEAR,
                6000 + c.id,
                id = c.id,
            )
        })
        .collect();
    format!("{{\"tournament\":[{}]}}", cups.join(","))
}

/// `GET tournament/teams?groupId=&count=`: the opponents of one cup.
pub fn tournament_teams(db: &CardDb, group: i64, count: usize) -> String {
    let rating = CUPS.iter().find(|c| c.id == group).map_or(CUPS[0].opponents, |c| c.opponents);
    let teams: Vec<String> = clubs(db, rating, count.clamp(1, 32)).iter().map(i64::to_string).collect();
    format!("{{\"teamId\":[{}]}}", teams.join(","))
}

/// The round and packed save of a progress report (`{"round":n,"data":"..."}`,
/// builders 0x100B69E0 and 0x100C65E0). None unless there is a save in it.
pub fn progress(body: &str) -> Option<(i64, String)> {
    let report = json::parse(body)?;
    let round = report.get("round").and_then(Value::int).unwrap_or(0);
    let data = report.get("data").or_else(|| report.get("tournamentData")).and_then(Value::str)?;
    let packed = data.len() >= 8 && data.bytes().all(|b| b.is_ascii_alphanumeric() || b"+/=".contains(&b));
    packed.then(|| (round, data.to_string()))
}

/// A saved season, or the fact that there is none. `data` is base64 of a
/// 4-byte size and the save (decoder 0x1005A050), and the game loads it with
/// no check on either. "None saved" is `seasonId` -1 and no data, which skips
/// the load (0x1008B7CC, 0x1008B954); an empty string or a left-out `data`
/// beside a real id both crashed the game (live, 2026-12-03).
pub fn season_data(id: i64, division: i64, saved: Option<(i64, String)>) -> String {
    match saved {
        Some((round, data)) => {
            format!("{{\"data\":\"{data}\",\"divisionId\":{division},\"round\":{round},\"seasonId\":{id}}}")
        }
        None => format!("{{\"divisionId\":{division},\"round\":0,\"seasonId\":-1}}"),
    }
}

/// A saved cup (`{round, tournamentData}`).
pub fn tournament_data((round, data): (i64, String)) -> String {
    format!("{{\"round\":{round},\"tournamentData\":\"{data}\"}}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::Player;

    /// 40 clubs of 20 players, from 55 to 94.
    fn db() -> CardDb {
        let players = (0..800)
            .map(|i| Player {
                id: i + 1,
                name: String::new(),
                nation: 0,
                rating: 55 + i / 20,
                position: 0,
                team: 100 + i / 20,
                rare: 0,
                attributes: [0; 6],
            })
            .collect();
        CardDb {
            players,
            consumables: Vec::new(),
            coaches: Vec::new(),
            grades: Default::default(),
            specials: Vec::new(),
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
        }
    }

    #[test]
    fn five_seasons_of_ten_games_and_three_cups() {
        let db = db();
        let seasons = json::parse(&season_list(&db, 1_000_000)).unwrap();
        let seasons = seasons.get("seasons").map(Value::items).unwrap();
        assert_eq!(seasons.len(), 5);
        // Either would hang the game.
        assert!(!season_list(&db, 1_000_000).contains("timesWon"));
        for s in seasons {
            assert_eq!(s.get("matches").map(Value::items).unwrap().len(), 10);
            assert_eq!(s.get("prizeSet").map(Value::items).unwrap().len(), 4);
        }
        let cups = json::parse(&tournament_list(1_000_000)).unwrap();
        assert_eq!(cups.get("tournament").map(Value::items).unwrap().len(), 3);
        let teams = json::parse(&tournament_teams(&db, 3, 16)).unwrap();
        assert_eq!(teams.get("teamId").map(Value::items).unwrap().len(), 16);
    }

    #[test]
    fn opponents_match_the_level_asked() {
        let db = db();
        assert_eq!(clubs(&db, 62, 1), vec![107]);
        assert_eq!(clubs(&db, 82, 1), vec![127]);
    }

    #[test]
    fn season_results_follow_the_thresholds() {
        assert_eq!(season_end(5, 15), ("CHAMPIONSHIP", 2500, 0));
        assert_eq!(season_end(5, 12), ("PROMOTION", 2000, 1));
        // Division 5 has no relegation.
        assert_eq!(season_end(5, 0), ("MAINTENANCE", 1000, 2));
        assert_eq!(season_end(3, 11), ("RELEGATION", 0, 3));
    }

    #[test]
    fn nothing_saved_is_season_minus_one() {
        // Anything else crashes the game.
        assert_eq!(season_data(5, 5, None), "{\"divisionId\":5,\"round\":0,\"seasonId\":-1}");
        assert_eq!(progress("{\"round\":1,\"data\":\"\"}"), None);
        let saved = progress("{\"round\":2,\"data\":\"AAAAAAECAwQ=\"}").unwrap();
        assert_eq!(
            season_data(4, 4, Some(saved.clone())),
            "{\"data\":\"AAAAAAECAwQ=\",\"divisionId\":4,\"round\":2,\"seasonId\":4}"
        );
        assert_eq!(tournament_data(saved), "{\"round\":2,\"tournamentData\":\"AAAAAAECAwQ=\"}");
    }
}
