//! What happens to cards as they are used: contracts run down, players tire
//! and get hurt; contract, fitness, healing and team talk cards put that
//! right, and training cards boost them or change their position or formation.

use super::{CONTRACTS, Club, MANAGER_ITEM};
use crate::cards::{CardDb, Training, tier, training};
use crate::json::Value;

/// The client's `injuryType` names. A one-injury healing card's `cardsubtype`
/// is 210 plus the place here.
const INJURIES: [&str; 8] = ["none", "head", "shoulder", "arm", "back", "hip", "leg", "foot"];
/// This project's cap on contracts, fitness and morale.
const MOST: i64 = 99;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Condition {
    pub contract: i64,
    pub fitness: i64,
    pub morale: i64,
    /// Place in `INJURIES`; 0 is unhurt.
    pub injury: usize,
    pub injury_games: i64,
    /// Games played, goals, yellow and red cards: the card's `statsList`
    /// places 0 to 3 (CardsDLL 0x100A7150).
    pub stats: [i64; 4],
    /// The training card boosting him until his next match (its database id),
    /// or 0: the card's `training`.
    pub training: i64,
    /// A position or formation card's change; -1 and 0 for none.
    pub position: i64,
    pub formation: i64,
}

impl Default for Condition {
    fn default() -> Self {
        Condition { contract: CONTRACTS, fitness: 99, morale: 50, injury: 0, injury_games: 0, stats: [0; 4], training: 0, position: -1, formation: 0 }
    }
}

impl Condition {
    pub fn injury_name(&self) -> &'static str {
        INJURIES.get(self.injury).copied().unwrap_or("none")
    }

    /// The saved line: `cond=item,contract,fitness,morale,injury,games`, then
    /// `played,goals,yellows,reds`, then `training,position,formation` (older
    /// saves stop earlier).
    pub fn line(&self, item: i64) -> String {
        let [played, goals, yellows, reds] = self.stats;
        format!(
            "cond={item},{},{},{},{},{},{played},{goals},{yellows},{reds},{},{},{}\n",
            self.contract, self.fitness, self.morale, self.injury, self.injury_games, self.training, self.position, self.formation
        )
    }

    pub fn parse(text: &str) -> Option<(i64, Condition)> {
        let v: Vec<i64> = text.split(',').map(|v| v.parse().ok()).collect::<Option<_>>()?;
        let &[item, contract, fitness, morale, injury, injury_games, ref rest @ ..] = v.as_slice() else { return None };
        let (stats, changes) = match rest.len() {
            0 => ([0; 4], [0, -1, 0]),
            4 => (rest.try_into().ok()?, [0, -1, 0]),
            7 => (rest[..4].try_into().ok()?, rest[4..].try_into().ok()?),
            _ => return None,
        };
        let [training, position, formation] = changes;
        let injury = usize::try_from(injury).ok().filter(|&i| i < INJURIES.len())?;
        Some((item, Condition { contract, fitness, morale, injury, injury_games, stats, training, position, formation }))
    }
}

/// Cards a club holds any number of: the card database's consumable ids.
pub fn stacks(card: i64) -> bool {
    (5_001_000..5_005_000).contains(&card)
}

/// Quick sell value of a card that isn't a player's. This project's own
/// figures.
pub fn item_value(rating: i64, rare: bool) -> i64 {
    match (tier(rating), rare) {
        (0, false) => 5,
        (0, true) => 15,
        (1, false) => 15,
        (1, true) => 40,
        (_, false) => 30,
        (_, true) => 80,
    }
}

impl Club {
    pub fn condition(&self, item: i64) -> Condition {
        self.conditions.get(&item).copied().unwrap_or_default()
    }

    /// After a match: take over what the client says of each player (match end
    /// `items[]`, 0x10055360), add to their records, and use up a contract for
    /// the eleven and the manager. A player has played if he started, or came
    /// back more tired than he was.
    pub(super) fn wear(&mut self, report: &Value) {
        // A match passes for everyone who is hurt.
        for c in self.conditions.values_mut().filter(|c| c.injury != 0) {
            c.injury_games = (c.injury_games - 1).max(0);
            if c.injury_games == 0 {
                c.injury = 0;
            }
        }
        for entry in report.get("items").map(Value::items).unwrap_or_default() {
            let Some(item) = entry.get("id").and_then(Value::int).filter(|&i| self.card(i).is_some()) else { continue };
            let mut c = self.condition(item);
            let number = |key: &str| entry.get(key).and_then(Value::int);
            // The report leaves out what is zero.
            let played = self.slots[..11].contains(&item) || number("fitness").is_some_and(|v| v < c.fitness);
            let add = [i64::from(played), number("goals").unwrap_or(0), number("yellowCards").unwrap_or(0), number("redCards").unwrap_or(0)];
            for (total, now) in c.stats.iter_mut().zip(add) {
                *total += now.clamp(0, MOST);
            }
            // Training lasts for one match.
            if played {
                c.training = 0;
            }
            // Whether these are the new values or the change isn't known yet
            // (no real match report is logged), so only a value that can be a
            // new one is taken.
            if let Some(v) = number("fitness").filter(|v| (1..=MOST).contains(v)) {
                c.fitness = v;
            }
            if let Some(v) = number("morale").filter(|v| (1..=MOST).contains(v)) {
                c.morale = v;
            }
            // The type comes by name or by number.
            let injury = entry.get("injuryType").and_then(|v| match v.str() {
                Some(name) => INJURIES.iter().position(|&i| i == name),
                None => v.int().and_then(|i| usize::try_from(i).ok()).filter(|&i| i < INJURIES.len()),
            });
            if let Some(injury) = injury {
                c.injury = injury;
                c.injury_games = if injury == 0 { 0 } else { number("injuryGames").unwrap_or(1).clamp(0, MOST) };
            }
            self.conditions.insert(item, c);
        }
        let eleven: Vec<i64> = self.slots[..11].iter().copied().filter(|&i| i != 0).chain([MANAGER_ITEM]).collect();
        for item in eleven {
            let mut c = self.condition(item);
            c.contract = (c.contract - 1).max(0);
            self.conditions.insert(item, c);
        }
    }

    /// Use the card `which` (an item id, or the card's database id) on the
    /// items the request names; the reply lists what changed
    /// (`FutApplyCardServerResponse`, 0x100C7400). None, changing nothing, if
    /// no such card is held or it would do nothing.
    pub(super) fn apply(&mut self, db: &CardDb, which: i64, request: &Value) -> Option<String> {
        let consumable = |item: i64| self.card(item).and_then(|c| db.consumable(c));
        let used = if consumable(which).is_some() {
            which
        } else {
            self.in_club().chain(self.pending.iter().copied()).find(|&i| self.card(i) == Some(which))?
        };
        let card = self.card(used).and_then(|c| db.consumable(c))?;
        let (subtype, amount, kind) = (card.subtype, card.amount, card.id);
        let mut targets: Vec<i64> =
            request.get("apply").map(Value::items).unwrap_or_default().iter().filter_map(|e| e.get("id").and_then(Value::int)).collect();
        // A squad card with nobody named is for the whole squad.
        if targets.is_empty() && matches!(subtype, 220 | 222) {
            targets = self.slots.iter().copied().filter(|&i| i != 0).collect();
        }
        // Staff add their share to what the card gives.
        let bonus = self.staff_bonuses(db);
        let with = |amount: i64, place: usize| amount + amount * bonus[place] / 100;
        let mut changed = Vec::new();
        for item in targets {
            let player = self.card(item).and_then(|c| db.player(c));
            let manager = item == MANAGER_ITEM || self.card(item).is_some_and(|c| db.item_kind(c) == Some("manager"));
            let old = self.condition(item);
            let mut c = old;
            match subtype {
                201 => {
                    if let Some(p) = player {
                        c.contract = (c.contract + with(amount[usize::from(tier(p.rating))], 0)).min(MOST);
                    }
                }
                // Managers have no rating here: the silver figure.
                202 if manager => c.contract = (c.contract + with(amount[1], 0)).min(MOST),
                211..=218 if player.is_some() && c.injury != 0 && (subtype == 218 || subtype - 210 == c.injury as i64) => {
                    // Physios' places run in the order of `INJURIES`.
                    c.injury_games = (c.injury_games - with(amount[0], 2 + c.injury)).max(0);
                    if c.injury_games == 0 {
                        c.injury = 0;
                    }
                }
                219 | 220 if player.is_some() => c.fitness = (c.fitness + with(amount[0], 2)).min(MOST),
                221 | 222 if player.is_some() => c.morale = (c.morale + with(amount[0], 1)).min(MOST),
                _ => {
                    let position = player.map(|p| if old.position < 0 { p.position } else { old.position });
                    match (training(subtype), position) {
                        (Some(Training::Boost { keeper }), Some(at)) if keeper == (at == 0) => c.training = kind,
                        (Some(Training::PlayerFormation(formation)), Some(_)) => c.formation = formation,
                        (Some(Training::Position { from, to }), Some(at)) if at == from => c.position = to,
                        (Some(Training::ManagerFormation(formation)), None) if manager => c.formation = formation,
                        _ => {}
                    }
                }
            }
            if c != old {
                self.conditions.insert(item, c);
                changed.push(item);
            }
        }
        if changed.is_empty() {
            return None;
        }
        self.drop_trades(used);
        self.remove_card(used);
        let items: Vec<String> = changed
            .into_iter()
            .map(|item| if item == MANAGER_ITEM { self.manager_item() } else { self.player_item(db, item) })
            .collect();
        Some(format!("{{\"itemData\":[{}]}}", items.join(",")))
    }
}
