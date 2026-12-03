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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::Player;
    use crate::json::{self, Value};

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
            specials: Vec::new(),
            managers: Vec::new(),
            starter_manager: 0,
            balls: Vec::new(),
            kits: Vec::new(),
            badges: Vec::new(),
            stadiums: Vec::new(),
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
}
