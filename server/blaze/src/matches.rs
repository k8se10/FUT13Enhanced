//! Match rewards. The client reports how a match went (`FutDestroyMatch`
//! request, built at 0x1004C0A0 / 0x1004B4A0) and the server decides the
//! coins. The amounts follow re_notes/fut13_game_design.md, section 3, where
//! they come from a single web source.

use crate::json::Value;

/// Paid for finishing a match.
const COMPLETION: i64 = 325;
/// Skill award multipliers, in hundredths.
const ONLINE: i64 = 81;
const OFFLINE: i64 = 53;

/// (stat in the request, coins per unit, cap on the size of the total).
const MINE: &[(&str, i64, i64)] = &[
    ("goals", 40, 200),
    ("shotsOnTarget", 5, 75),
    ("successfulTackles", 1, 20),
    ("corners", 5, 50),
    ("cleansheets", 35, 35),
    ("passingPercentage", 1, 80),
    ("possessionPercentage", 1, 80),
    ("manOfTheMatch", 10, 10),
    ("fouls", -1, 20),
    ("yellowCards", -5, 75),
    ("redCards", -5, 75),
    ("offsides", -1, 15),
];
const GOAL_AGAINST: (i64, i64) = (-15, 75);

#[derive(Debug, PartialEq, Clone, Copy)]
pub enum Outcome {
    Win,
    Draw,
    Loss,
    /// No result and no coins.
    Void,
}

#[derive(Debug, PartialEq)]
pub struct Reward {
    pub outcome: Outcome,
    pub completion: i64,
    pub skill: i64,
}

impl Reward {
    pub fn coins(&self) -> i64 {
        self.completion + self.skill
    }
}

/// The reward for a match-end request, or None if it has no `endReason`.
pub fn reward(request: &Value, online: bool) -> Option<Reward> {
    let reason = request.get("endReason")?.str()?;
    let (outcome, finished) = match reason {
        "WIN" => (Outcome::Win, true),
        "DRAW" => (Outcome::Draw, true),
        "LOSS" => (Outcome::Loss, true),
        // Leaving a match counts against the record and pays nothing.
        "DNF" | "QUIT" => (Outcome::Loss, false),
        _ => (Outcome::Void, false),
    };
    if !finished {
        return Some(Reward { outcome, completion: 0, skill: 0 });
    }
    let stat = |team: &str, name: &str| {
        request.get(team).and_then(|t| t.get(name)).and_then(Value::int).unwrap_or(0).clamp(0, 1000)
    };
    let mut skill: i64 = MINE
        .iter()
        .map(|&(name, per, cap)| (stat("myMatchStats", name) * per).clamp(-cap, cap))
        .sum();
    skill += (stat("opponentMatchStats", "goals") * GOAL_AGAINST.0).max(-GOAL_AGAINST.1);
    let multiplier = if online { ONLINE } else { OFFLINE };
    Some(Reward { outcome, completion: COMPLETION, skill: skill.max(0) * multiplier / 100 })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json::parse;

    #[test]
    fn coins_follow_the_table() {
        let win = parse("{\"endReason\":\"WIN\",\"myMatchStats\":{\"goals\":9,\"shotsOnTarget\":4,\"fouls\":3},\"opponentMatchStats\":{\"goals\":1}}").unwrap();
        // 200 (capped) + 20 - 3 - 15 = 202, times 0.53.
        assert_eq!(reward(&win, false), Some(Reward { outcome: Outcome::Win, completion: 325, skill: 107 }));
        let quit = parse("{\"endReason\":\"QUIT\"}").unwrap();
        assert_eq!(reward(&quit, false).unwrap().coins(), 0);
        assert_eq!(reward(&parse("{}").unwrap(), false), None);
    }
}
