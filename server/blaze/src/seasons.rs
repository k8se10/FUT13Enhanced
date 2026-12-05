//! Online Seasons (head to head): the season stats and rules the game
//! downloads before it shows the Seasons hub, plus the two Clubs lookups it
//! makes on the way.
//!
//! The game asks for the stat group, then for the values with
//! getStatsByGroupAsync. That reply is empty; the values arrive in a
//! GetStatsAsyncNotification (0x32). Without it the game times out.
//! Stat names are the ones the game's season parser looks up (0x010C6610,
//! and the "projPoints" spellings of 0x00B1C0E0); rule keys are those of its
//! rules parser (0x010FC0B0).

use crate::handlers::{C_STATS, PERSONA_ID};
use crate::packet::Packet;
use crate::tdf::{self, Writer};

/// GetStatsAsyncNotification (name switch 0x01206CA0).
const N_STATS_ASYNC: u16 = 0x0032;
/// The key for stats with no key scope (string at 0x0305B4D0).
const NO_SCOPE: &str = "No_Scope_Defined";
/// Blaze object type of a user: component 0x7802, type 1.
const USER_COMPONENT: i64 = 0x7802;
const USER_TYPE: i64 = 1;

/// Stat groups that share the season stat names.
const GROUPS: &[&str] = &[
    "H2HSeasonalPlay",
    "ClubSeasonalPlay",
    "ClubsSeasonalPlay",
    "FIWCSeasonalPlay",
    "BundesSeasonalPlay",
];

/// How many players are in each division. The reader (0x010EDAC0) takes one
/// entity per division, id 1 upwards, with the stat "count", and stores it at
/// `id - 1` in a 20-place array, checking only the upper end: an id below 1
/// must never be sent.
const COUNT_GROUPS: &[&str] = &[
    "SPDivisionCount",
    "SPClubsDivisionCount",
    "SPFIWCDivisionCount",
    "SPBundesDivisionCount",
];
const COUNT_STATS: &[(&str, i64)] = &[("count", 100)];

/// The stats of a group, or None for a group this module doesn't know.
fn group_stats(name: &str) -> Option<&'static [(&'static str, i64)]> {
    if GROUPS.contains(&name) {
        Some(STATS)
    } else if COUNT_GROUPS.contains(&name) {
        Some(COUNT_STATS)
    } else {
        None
    }
}

/// Season stats and a new player's value for each. Divisions are numbered
/// from the bottom (1) upwards; no season has been played yet.
const STATS: &[(&str, i64)] = &[
    ("seasons", 1),
    ("titlesWon", 0),
    ("leaguesWon", 0),
    ("divsWon1", 0),
    ("divsWon2", 0),
    ("divsWon3", 0),
    ("cupsWon1", 0),
    ("cupsWon2", 0),
    ("cupsWon3", 0),
    ("cupsWon4", 0),
    ("cupsWon5", 0),
    ("cupsElim1", 0),
    ("cupsElim2", 0),
    ("cupsElim3", 0),
    ("cupsElim4", 0),
    ("cupsElim5", 0),
    ("promotions", 0),
    ("holds", 0),
    ("relegations", 0),
    ("rankingPoints", 0),
    ("curDivision", 1),
    ("prevDivision", 1),
    ("maxDivision", 1),
    ("bestDivision", 1),
    ("bestPoints", 0),
    ("curSeasonMov", 0),
    ("lastMatch0", 0),
    ("lastMatch1", 0),
    ("lastMatch2", 0),
    ("lastMatch3", 0),
    ("lastMatch4", 0),
    ("lastMatch5", 0),
    ("seasonWins", 0),
    ("seasonLosses", 0),
    ("seasonTies", 0),
    ("gamesPlayed", 0),
    ("goals", 0),
    ("goalsAgainst", 0),
    ("points", 0),
    ("projectedPts", 0),
    ("projPoints", 0),
    ("prevSeasonWins", 0),
    ("prevSeasonTies", 0),
    ("prevSeasonLosses", 0),
    ("prevPoints", 0),
    ("prevProjectedPts", 0),
    ("prevProjPoints", 0),
    ("extraMatches", 0),
    ("skill", 0),
    ("wins", 0),
    ("ties", 0),
    ("losses", 0),
    ("starLevel", 0),
];

/// Points needed per division, bottom first: (relegation, promotion, title).
/// These are this project's own values, not EA's.
const DIVISIONS: [(i64, i64, i64); 10] = [
    (0, 12, 15),
    (6, 13, 16),
    (6, 14, 17),
    (8, 15, 18),
    (8, 16, 19),
    (8, 16, 19),
    (10, 17, 20),
    (10, 18, 21),
    (10, 19, 22),
    (12, 23, 23),
];

/// Config ids the game uses for season rules (0x01101420).
pub fn is_rules_config(cfid: &str) -> bool {
    matches!(
        cfid,
        "FIFA_H2H_SEASONALPLAY" | "FIFA_FIWC_SEASONALPLAY" | "FIFA_BUNDESLIGA_SEASONALPLAY"
    )
}

/// The season rules as a client config map. Keys left out (cups, gold and
/// silver divisions, assets) keep the game's own defaults.
pub fn rules() -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = [
        ("BOT_DIV", 1),
        ("MAX_GAMES", 10),
        ("NUM_DIV", DIVISIONS.len() as i64),
        ("PTS_LOSS", 0),
        ("PTS_TIE", 1),
        ("PTS_WINS", 3),
        ("TOP_DIV", DIVISIONS.len() as i64),
    ]
    .iter()
    .map(|(k, v)| (k.to_string(), v.to_string()))
    .collect();
    for (i, (relegation, promotion, title)) in DIVISIONS.iter().enumerate() {
        let d = i + 1;
        out.push((format!("DIV_{d}_NAME"), format!("Division {}", DIVISIONS.len() - i)));
        out.push((format!("DIV_{d}_P"), promotion.to_string()));
        out.push((format!("DIV_{d}_R"), relegation.to_string()));
        out.push((format!("DIV_{d}_T"), title.to_string()));
    }
    out.sort();
    out
}

/// Stats::getStatGroupList -> StatGroupList: GRPS list<StatGroupSummary>
/// (DESC KSUM META NAME) for the groups this module serves.
pub fn stat_group_list(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.struct_list_start("GRPS", GROUPS.len() + COUNT_GROUPS.len());
    for name in GROUPS.iter().chain(COUNT_GROUPS) {
        w.str("DESC", name)
            .empty_map("KSUM", tdf::T_STR, tdf::T_INT)
            .str("META", "")
            .str("NAME", name)
            .struct_end();
    }
    p.response(w.finish())
}

/// Stats::getStatGroup -> StatGroupResponse: CNAM DESC ETYP META NAME STAT.
/// None for a group this module doesn't know.
pub fn stat_group(p: &Packet) -> Option<Packet> {
    let name = tdf::find_str(&p.body, "NAME")?;
    let stats = group_stats(&name)?;
    let mut w = Writer::new();
    w.str("CNAM", &name)
        .str("DESC", &name)
        .pair("ETYP", USER_COMPONENT, USER_TYPE)
        .str("META", "")
        .str("NAME", &name)
        .struct_list_start("STAT", stats.len());
    for (stat, _) in stats {
        // StatDescSummary: TYPE 0 = integer.
        w.str("CATG", &name)
            .str("DFLT", "0")
            .int("DRVD", 0)
            .str("FRMT", "%d")
            .str("KIND", "")
            .str("LDSC", stat)
            .str("META", "")
            .str("NAME", stat)
            .str("SDSC", stat)
            .int("TYPE", 0)
            .struct_end();
    }
    Some(p.response(w.finish()))
}

/// Stats::getStatsByGroupAsync: an empty reply, then the values for every
/// asked entity in a GetStatsAsyncNotification (KeyScopedStatValues).
pub fn stats_async(p: &Packet) -> Option<Vec<Packet>> {
    let name = tdf::find_str(&p.body, "NAME")?;
    let stats = group_stats(&name)?;
    let entities: Vec<i64> = if COUNT_GROUPS.contains(&name.as_str()) {
        (1..=DIVISIONS.len() as i64).collect()
    } else {
        tdf::find_int_list(&p.body, "EID").into_iter().map(|id| if id == 0 { PERSONA_ID } else { id }).collect()
    };
    let view = tdf::find_int(&p.body, "VID").unwrap_or(0);

    let mut w = Writer::new();
    w.str("GRNM", &name).str("KEY", NO_SCOPE).int("LAST", 1);
    w.struct_start("STS").struct_list_start("STAT", entities.len());
    for id in &entities {
        // EntityStats: values in the order of the group's STAT list. Only
        // the local player has any; others get the new-player values too.
        let values: Vec<String> = stats.iter().map(|(_, v)| v.to_string()).collect();
        let values: Vec<&str> = values.iter().map(String::as_str).collect();
        w.int("EID", *id)
            .pair("ETYP", USER_COMPONENT, USER_TYPE)
            .int("POFF", 0)
            .str_list("STAT", &values)
            .struct_end();
    }
    w.struct_end().int("VID", view);

    Some(vec![
        p.response(Vec::new()),
        Packet::notify(C_STATS, N_STATS_ASYNC, w.finish()),
    ])
}

/// Clubs::findClubs -> FindClubsResponse: the player is in no club.
pub fn find_clubs(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.struct_list_start("CLST", 0).int("CTCT", 0);
    p.response(w.finish())
}

/// Clubs::getClubsComponentSettings -> ClubsComponentSettings: the limits of
/// pro clubs and one domain for them. There are no clubs (`find_clubs`), so no
/// awards or records either. The figures are this project's own.
pub fn club_settings(p: &Packet) -> Packet {
    const WEEK: i64 = 7 * 86_400;
    let mut w = Writer::new();
    w.struct_list_start("AWST", 0).int("CLDS", 10);
    // ClubDomain: approval needed, id, name, unique names, then the most
    // managers, invitations in and out, members, messages and news items a
    // club has, and how long invitations and tickers last.
    w.struct_list_start("DMNS", 1)
        .int("AMRP", 1)
        .int("DMID", 1)
        .str("DNAM", "FIFA")
        .int("DUED", 1)
        .int("DXGM", 5)
        .int("DXIA", 50)
        .int("DXIV", 50)
        .int("DXMB", 100)
        .int("DXMS", 50)
        .int("DXNW", 50)
        .int("JITV", WEEK)
        .int("TVAL", WEEK)
        .struct_end();
    // Most events and rivals kept, hours before old data goes, then the
    // season's rollover and start times.
    w.int("MXEV", 50).int("MXRV", 5).int("PUHR", 168).struct_list_start("REST", 0).int("SOVR", 0).int("STRT", 0);
    p.response(w.finish())
}

/// Clubs::getInvitations -> GetInvitationsResponse: none.
pub fn club_invitations(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.struct_list_start("CIST", 0);
    p.response(w.finish())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(command: u16, body: Vec<u8>) -> Packet {
        Packet { component: C_STATS, command, error: 0, ptype: 0, id: 7, body }
    }

    fn group_request(name: &str) -> Packet {
        let mut w = Writer::new();
        w.str("NAME", name);
        req(0x0004, w.finish())
    }

    #[test]
    fn group_lists_every_stat() {
        let body = stat_group(&group_request("H2HSeasonalPlay")).unwrap().body;
        let text = tdf::pretty(&body);
        assert!(!text.contains("!!"), "{text}");
        assert!(text.contains(&format!("list<struct>[{}]", STATS.len())), "{text}");
        assert!(stat_group(&group_request("Unknown")).is_none());
    }

    #[test]
    fn values_arrive_as_a_notification_for_the_same_view() {
        let mut w = Writer::new();
        w.int_list_of("EID", &[PERSONA_ID]).str("NAME", "H2HSeasonalPlay").int("VID", 3);
        let out = stats_async(&req(0x0010, w.finish())).unwrap();
        assert_eq!(out.len(), 2);
        assert!(out[0].body.is_empty());
        assert_eq!(out[1].command, N_STATS_ASYNC);
        let text = tdf::pretty(&out[1].body);
        assert!(!text.contains("!!"), "{text}");
        assert!(text.contains("VID (int) = 3"), "{text}");
        assert!(text.contains(NO_SCOPE), "{text}");
        assert!(text.contains(&format!("list<str>[{}]", STATS.len())), "{text}");
    }

    #[test]
    fn division_counts_use_ids_from_one() {
        for name in COUNT_GROUPS {
            assert!(stat_group(&group_request(name)).is_some());
            let mut w = Writer::new();
            w.int_list_of("EID", &[0]).str("NAME", name).int("VID", 4);
            let out = stats_async(&req(0x0010, w.finish())).unwrap();
            let text = tdf::pretty(&out[1].body);
            assert!(text.contains(&format!("list<struct>[{}]", DIVISIONS.len())), "{text}");
            assert!(text.contains("EID (int) = 1
") && !text.contains("EID (int) = 0
"), "{text}");
        }
    }

    #[test]
    fn rules_cover_every_division() {
        let rules = rules();
        for d in 1..=DIVISIONS.len() {
            for key in ["NAME", "P", "R", "T"] {
                let key = format!("DIV_{d}_{key}");
                assert!(rules.iter().any(|(k, _)| *k == key), "{key}");
            }
        }
    }

    #[test]
    fn club_replies_decode() {
        for body in [find_clubs(&req(0x0514, Vec::new())).body, club_invitations(&req(0x0640, Vec::new())).body] {
            let text = tdf::pretty(&body);
            assert!(!text.contains("!!"), "{text}");
        }
    }
}
