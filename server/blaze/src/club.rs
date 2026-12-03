//! The player's FUT club: created by `POST ut/game/fifa13/user`, saved in
//! `server/data/fut_club.txt`, and served by the web calls that follow.
//!
//! Reply keys are the ones each CardsDLL parser reads (re_notes/
//! fut_web_api.md). What a new club holds follows re_notes/
//! fut13_game_design.md: 22 bronze players and a manager, 7 contracts each,
//! 500 coins. Which players, kits, badge, stadium and ball are this
//! project's own choices, as are the free FIFA Points.

use crate::cards::{CardDb, Player, SQUAD_SLOTS};
use crate::handlers::PERSONA_ID;
use crate::http::Reply;
use std::path::Path;

const CLUB_FILE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/fut_club.txt");

const START_COINS: i64 = 500;
const FREE_POINTS: i64 = 100_000;
const CONTRACTS: i64 = 7;
/// Players in a new squad; the 23rd place stays empty.
const STARTERS: usize = 22;
const FORMATION: &str = "f442";
const SQUAD_NAME: &str = "Squad 1";
/// Pile sizes. Key 2 is the trade pile; 4 as the watch list is assumed.
const TRADE_PILE: i64 = 30;
const WATCH_LIST: i64 = 30;

/// Unique item ids: players from here by squad slot, then the manager and
/// the five active club items.
const PLAYER_ITEM: i64 = 1_000;
const MANAGER_ITEM: i64 = 2_000;
const ACTIVE_ITEM: i64 = 3_000;

/// (itemType, itemState) of the active items, in the order they are saved.
const ACTIVE_KINDS: [(&str, &str); 5] = [
    ("custom", "activeBadge"),
    ("kit", "activeHomeKit"),
    ("kit", "activeAwayKit"),
    ("stadium", "activeStadium"),
    ("ball", "activeBall"),
];

#[derive(Debug, PartialEq)]
pub struct Club {
    pub name: String,
    pub abbr: String,
    pub established: u64,
    pub coins: i64,
    /// Card database ids by squad slot; 0 is empty.
    pub players: [i64; 23],
    pub manager: i64,
    pub actives: [i64; 5],
}

/// Names go back out inside JSON, so quotes, backslashes and control
/// characters are dropped.
fn clean(s: &str, max: usize) -> String {
    s.chars().filter(|&c| !c.is_control() && c != '"' && c != '\\').take(max).collect()
}

/// The string value of `"key":"..."` in a flat JSON request body.
fn json_str(body: &str, key: &str) -> Option<String> {
    let at = body.find(&format!("\"{key}\""))? + key.len() + 2;
    let rest = body[at..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())
}

/// A bronze player for each starting place, preferring the exact position
/// and non-rare cards. `seed` varies the pick from club to club.
fn starter_players(db: &CardDb, seed: u64) -> [i64; 23] {
    let mut squad = [0i64; 23];
    for (slot, &want) in SQUAD_SLOTS.iter().enumerate().take(STARTERS) {
        let free = |p: &&Player| !squad.contains(&p.id);
        let mut pool: Vec<&Player> =
            db.players.iter().filter(free).filter(|p| p.position == want && p.rating < 65 && p.rare == 0).collect();
        if pool.is_empty() {
            pool = db.players.iter().filter(free).filter(|p| p.rating < 65).collect();
        }
        if pool.is_empty() {
            pool = db.players.iter().filter(free).collect();
        }
        if !pool.is_empty() {
            let pick = seed.wrapping_add(slot as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 16;
            squad[slot] = pool[(pick % pool.len() as u64) as usize].id;
        }
    }
    squad
}

impl Club {
    pub fn new(db: &CardDb, name: &str, abbr: &str, now: u64) -> Club {
        let (home, away) = db.kit_pair().unwrap_or_default();
        Club {
            name: clean(name, 32),
            abbr: clean(abbr, 8),
            established: now,
            coins: START_COINS,
            players: starter_players(db, now),
            manager: db.starter_manager,
            actives: [db.badges[0], home, away, db.stadiums[0], db.balls[0]],
        }
    }

    fn text(&self) -> String {
        let list = |v: &[i64]| v.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        format!(
            "name={}\nabbr={}\nestablished={}\ncoins={}\nplayers={}\nmanager={}\nactives={}\n",
            self.name,
            self.abbr,
            self.established,
            self.coins,
            list(&self.players),
            self.manager,
            list(&self.actives),
        )
    }

    fn parse(text: &str) -> Option<Club> {
        let get = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix('='));
        let list = |key: &str| -> Option<Vec<i64>> { get(key)?.split(',').map(|v| v.parse().ok()).collect() };
        Some(Club {
            name: get("name")?.to_string(),
            abbr: get("abbr")?.to_string(),
            established: get("established")?.parse().ok()?,
            coins: get("coins")?.parse().ok()?,
            players: list("players")?.try_into().ok()?,
            manager: get("manager")?.parse().ok()?,
            actives: list("actives")?.try_into().ok()?,
        })
    }

    pub fn load(path: &Path) -> Option<Club> {
        Club::parse(&std::fs::read_to_string(path).ok()?)
    }

    pub fn save(&self, path: &Path) -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, self.text())
    }

    fn player_item(&self, db: &CardDb, slot: usize) -> String {
        let card = self.players[slot];
        let Some(p) = db.players.iter().find(|p| p.id == card) else {
            return self.item(PLAYER_ITEM + slot as i64, card, "player", "free", "");
        };
        let tier = if p.rare == 0 { 3 } else { 7 };
        let attributes: Vec<String> =
            p.attributes.iter().enumerate().map(|(i, v)| format!("{{\"index\":{i},\"value\":{v}}}")).collect();
        let zeros: Vec<String> = (0..5).map(|i| format!("{{\"index\":{i},\"value\":0}}")).collect();
        let position = position_name(p.position);
        let extra = format!(
            ",\"rating\":{},\"rareflag\":{},\"teamid\":{},\"preferredPosition\":\"{position}\",\"discardValue\":{},\"contract\":{CONTRACTS},\"fitness\":99,\"morale\":50,\"training\":0,\"injuryType\":\"none\",\"injuryGames\":0,\"suspension\":0,\"attributeList\":[{}],\"statsList\":[{zeros}],\"lifetimeStats\":[{zeros}]",
            p.rating,
            p.rare,
            p.team,
            p.rating * tier / 10,
            attributes.join(","),
            zeros = zeros.join(","),
        );
        self.item(PLAYER_ITEM + slot as i64, card, "player", "free", &extra)
    }

    fn item(&self, id: i64, card: i64, kind: &str, state: &str, extra: &str) -> String {
        format!(
            "{{\"id\":{id},\"resourceId\":{card},\"itemType\":\"{kind}\",\"itemState\":\"{state}\",\"formation\":\"{FORMATION}\",\"timestamp\":{},\"owners\":1,\"lastSalePrice\":0{extra}}}",
            self.established,
        )
    }

    fn manager_item(&self) -> String {
        self.item(MANAGER_ITEM, self.manager, "manager", "free", &format!(",\"contract\":{CONTRACTS}"))
    }

    fn active_items(&self) -> Vec<String> {
        ACTIVE_KINDS
            .iter()
            .enumerate()
            .map(|(i, (kind, state))| self.item(ACTIVE_ITEM + i as i64, self.actives[i], kind, state, ""))
            .collect()
    }

    /// The starting eleven's average rating.
    fn rating(&self, db: &CardDb) -> i64 {
        let ratings = self.players[..11].iter().filter_map(|&c| db.players.iter().find(|p| p.id == c)).map(|p| p.rating);
        ratings.sum::<i64>() / 11
    }

    /// The squad object (parser 0x10058AB0): up to 23 players, 5 actives,
    /// a manager list and 6 kick takers.
    pub fn squad(&self, db: &CardDb) -> String {
        let players: Vec<String> = (0..23)
            .filter(|&slot| self.players[slot] != 0)
            .map(|slot| format!("{{\"index\":{slot},\"itemData\":{}}}", self.player_item(db, slot)))
            .collect();
        let captain = PLAYER_ITEM + 9;
        let kicktakers: Vec<String> =
            (0..6).map(|i| format!("{{\"index\":{i},\"id\":{captain}}}")).collect();
        format!(
            "{{\"id\":0,\"personaId\":{PERSONA_ID},\"squadName\":\"{SQUAD_NAME}\",\"formation\":\"{FORMATION}\",\"changed\":{},\"chemistry\":0,\"starRating\":1,\"captain\":{captain},\"actives\":[{}],\"manager\":[{}],\"kicktakers\":[{}],\"players\":[{}]}}",
            self.established,
            self.active_items().join(","),
            self.manager_item(),
            kicktakers.join(","),
            players.join(","),
        )
    }

    pub fn squad_list(&self, db: &CardDb) -> String {
        format!(
            "{{\"squad\":[{{\"id\":0,\"squadName\":\"{SQUAD_NAME}\",\"formation\":\"{FORMATION}\",\"chemistry\":0,\"rating\":{}}}]}}",
            self.rating(db)
        )
    }

    fn currencies(&self) -> String {
        let one = |name: &str, v: i64| format!("{{\"name\":\"{name}\",\"funds\":{v},\"finalFunds\":{v}}}");
        format!("[{},{}]", one("coins", self.coins), one("points", FREE_POINTS))
    }

    /// `FutGetUserInfoServerResponse` (parser 0x100AC050).
    pub fn user_info(&self, db: &CardDb) -> String {
        format!(
            "{{\"personaId\":{PERSONA_ID},\"clubName\":\"{}\",\"clubAbbr\":\"{}\",\"established\":\"{}\",\"accountCreatedPlatformName\":\"pc\",\"clubNameChangeAllowed\":true,\"currencies\":{},\"won\":0,\"draw\":0,\"loss\":0,\"trophies\":0,\"divisionOffline\":10,\"divisionOnline\":10,\"purchased\":false,\"seasonTicket\":false,\"bidTokens\":{{\"count\":0,\"updateTime\":{}}},\"reliability\":{{\"reliability\":100,\"matchUnfinishedTime\":0}},\"unopenedPacks\":{UNOPENED},\"actives\":[{}],\"squadList\":{}}}",
            self.name,
            self.abbr,
            self.established,
            self.currencies(),
            self.established,
            self.active_items().join(","),
            self.squad_list(db),
        )
    }

    /// `FutCreateUserServerResponse` (parser 0x100CB3F0).
    fn created(&self, db: &CardDb) -> String {
        let mut starter: Vec<String> =
            (0..23).filter(|&s| self.players[s] != 0).map(|s| self.player_item(db, s)).collect();
        starter.push(self.manager_item());
        starter.extend(self.active_items());
        format!(
            "{{\"login\":{},\"bonusPacks\":false,\"starterPack\":[{}],\"userData\":{{\"onlineELORating\":1000,\"onlineRatedUser\":false,\"accountResetCount\":0}}}}",
            self.user_info(db),
            starter.join(","),
        )
    }

    /// `FutGetHubDataServerResponse` (parser 0x10158C60). Season numbers and
    /// the message count are strings. `activeMessage.message` is left out: the
    /// parser (0x1015807D) takes it as a string of JSON, and there is none.
    fn hub(&self, db: &CardDb) -> String {
        let season = "{\"divisionId\":\"10\",\"gamesPlayed\":\"0\",\"points\":\"0\",\"totalGames\":\"10\"}";
        format!(
            "{{\"squad\":{},\"clubPlayers\":{},\"auctionCount\":0,\"offlineSeason\":{season},\"onlineSeason\":{season},\"tradePile\":{{\"count\":0,\"selling\":0,\"sold\":0,\"notification\":0}},\"watchlist\":{{\"count\":0,\"winning\":0,\"outbid\":0,\"notification\":0}},\"activeMessage\":{{\"count\":\"0\"}},\"tournament\":[],\"leaderboard\":[]}}",
            self.squad(db),
            self.players.iter().filter(|&&c| c != 0).count(),
        )
    }
}

const UNOPENED: &str = "{\"preOrderPacks\":0,\"recoveredPacks\":0}";

fn position_name(position: i64) -> &'static str {
    match position {
        0 => "GK",
        2 => "RWB",
        3 => "RB",
        5 => "CB",
        7 => "LB",
        8 => "LWB",
        10 => "CDM",
        12 => "RM",
        16 => "LM",
        18 => "CAM",
        20 => "RF",
        21 => "CF",
        22 => "LF",
        23 => "RW",
        25 => "ST",
        27 => "LW",
        _ => "CM",
    }
}

fn json(body: String) -> Option<Reply> {
    Some(Reply { ctype: "application/json", headers: vec![], body })
}

/// Reply to a club call, or None to leave it to the other routes.
pub fn route(method: &str, path: &str, body: &str) -> Option<Reply> {
    route_at(Path::new(CLUB_FILE), crate::cards::db()?, method, path, body)
}

fn route_at(file: &Path, db: &CardDb, method: &str, path: &str, body: &str) -> Option<Reply> {
    let path = path.split('?').next().unwrap_or(path);
    if path == "/futweb/ut/delete/game/fifa13/user" {
        if let Err(e) = std::fs::remove_file(file)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            eprintln!("could not reset the club: {e}");
            return None;
        }
        return json("{}".into());
    }
    let call = path.strip_prefix("/futweb/ut/game/fifa13/")?;
    let club = Club::load(file);
    if call == "user" && method == "POST" {
        // An existing club is kept: creating twice must not replace it.
        let club = club.unwrap_or_else(|| {
            let name = json_str(body, "clubName").unwrap_or_else(|| "FUT13 FC".into());
            let abbr = json_str(body, "clubAbbr").unwrap_or_else(|| "FUT".into());
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
            let club = Club::new(db, &name, &abbr, now);
            if let Err(e) = club.save(file) {
                eprintln!("could not save the club: {e}");
            }
            club
        });
        return json(club.created(db));
    }
    let club = club?;
    match call {
        "user" => json(club.user_info(db)),
        "user/credits" => json(format!("{{\"currencies\":{},\"unopenedPacks\":{UNOPENED}}}", club.currencies())),
        "hub" => json(club.hub(db)),
        "squad/list" => json(club.squad_list(db)),
        // Saving is not kept yet: the request body is in the log.
        "squad/0" if method != "GET" => json("{\"id\":0}".into()),
        "squad/active" | "squad/0" => json(club.squad(db)),
        "clientdata/pileSize" => json(format!(
            "{{\"entries\":[{{\"key\":2,\"value\":{TRADE_PILE}}},{{\"key\":4,\"value\":{WATCH_LIST}}}]}}"
        )),
        "clientdata/tutorialpopups" | "clientdata/managerquest" => {
            json(if method == "GET" { "{\"entries\":[]}".into() } else { "{}".into() })
        }
        "purchased" if method == "GET" => json("{\"itemData\":[],\"duplicateItemIdList\":[]}".into()),
        "tradePile" | "watchList" if method == "GET" => json(format!(
            "{{\"credits\":{},\"total\":0,\"auctionInfo\":[],\"duplicateItemIdList\":[]}}",
            club.coins
        )),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake() -> CardDb {
        let players = (1..=300)
            .map(|id| Player {
                id,
                name: format!("P{id}"),
                nation: 14,
                rating: 55,
                position: SQUAD_SLOTS[(id % 23) as usize],
                team: 1,
                rare: 0,
                attributes: [50; 6],
            })
            .collect();
        CardDb {
            players,
            managers: vec![(1_000_001, 14)],
            starter_manager: 1_000_001,
            balls: vec![8_120_001],
            kits: vec![(6_300_000, 2, 241), (6_400_000, 3, 241)],
            badges: vec![6_000_000],
            stadiums: vec![6_200_000],
        }
    }

    /// Braces and brackets outside strings must pair up.
    fn balanced(json: &str) -> bool {
        let (mut stack, mut quoted) = (Vec::new(), false);
        for c in json.chars() {
            match c {
                '"' => quoted = !quoted,
                '{' | '[' if !quoted => stack.push(c),
                '}' if !quoted && stack.pop() != Some('{') => return false,
                ']' if !quoted && stack.pop() != Some('[') => return false,
                _ => {}
            }
        }
        stack.is_empty() && !quoted
    }

    #[test]
    fn a_club_is_created_saved_and_served() {
        let db = fake();
        let file = std::env::temp_dir().join(format!("fut13-club-test-{}.txt", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let user = "/futweb/ut/game/fifa13/user";
        assert!(route_at(&file, &db, "GET", user, "").is_none(), "no club yet");

        let request = "{\"useFut1Data\":false,\"clubName\":\"My \\\"Club\",\"clubAbbr\":\"MYC\",\"purchased\":false}";
        let created = route_at(&file, &db, "POST", user, request).unwrap().body;
        assert!(balanced(&created), "{created}");
        assert!(created.contains("\"starterPack\":[") && created.contains("\"clubAbbr\":\"MYC\""));

        let club = Club::load(&file).unwrap();
        let mut players: Vec<i64> = club.players.iter().copied().filter(|&c| c != 0).collect();
        players.sort_unstable();
        players.dedup();
        assert_eq!(players.len(), STARTERS);
        assert!(club.players[..11].iter().all(|&c| c != 0), "no empty starting place");
        assert_eq!(club.coins, START_COINS);

        for call in ["user", "user/credits", "hub", "squad/list", "squad/active?active=true", "squad/0", "clientdata/pileSize", "purchased", "tradePile", "watchList"] {
            let reply = route_at(&file, &db, "GET", &format!("/futweb/ut/game/fifa13/{call}"), "").expect(call);
            assert!(balanced(&reply.body), "{call}: {}", reply.body);
        }
        // Creating again keeps the first club.
        route_at(&file, &db, "POST", user, "{\"clubName\":\"Other\"}").unwrap();
        assert_eq!(Club::load(&file).unwrap(), club);

        route_at(&file, &db, "POST", "/futweb/ut/delete/game/fifa13/user", "").unwrap();
        assert!(Club::load(&file).is_none());
    }
}
