//! Command handlers. Unknown commands get an empty success reply and are
//! logged as UNHANDLED: the reply keeps the game moving so the next request
//! shows up in the log. Each real reply is added once the game's exact
//! request is captured. See re_notes/blaze_protocol.md for the confirmed
//! request/response record.
//!
//! Field sets come from FIFA 13's own TDF member tables, extracted from a
//! memory dump with tools/re/classmap.py (tools/re/classmap.txt). Class
//! names are given in each function's doc comment.

use crate::packet::Packet;
use crate::tdf::{self, Writer};
use crate::{HOST, Logger, MAIN_PORT};
use std::time::{SystemTime, UNIX_EPOCH};

pub const C_AUTH: u16 = 0x0001;
pub const C_GAMEMANAGER: u16 = 0x0004;
pub const C_REDIRECTOR: u16 = 0x0005;
pub const C_STATS: u16 = 0x0007;
pub const C_UTIL: u16 = 0x0009;
pub const C_USERSESSIONS: u16 = 0x7802;

// UserSessions notification ids, confirmed from FIFA 13's own
// notification-name switch at 0x011EA920 (decrypted image, 2026-12-03).
const N_USER_EXTENDED_DATA_UPDATE: u16 = 0x0001;
const N_USER_ADDED: u16 = 0x0002;
const N_USER_AUTHENTICATED: u16 = 0x0008;

/// The single local account. Fixed ids keep saves and logs stable.
pub const ACCOUNT_ID: i64 = 1_000_001;
pub const PERSONA_ID: i64 = 1_000_001;
pub const PERSONA_NAME: &str = "FUT13Player";
pub const ACCOUNT_EMAIL: &str = "player@fut13.local";
pub const SESSION_KEY: &str = "fut13-local-session-key-0001";

/// Per-connection state.
#[derive(Default)]
pub struct Session {
    pub logged_in: bool,
}

fn now() -> i64 {
    SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() as i64
}

pub fn dispatch(p: &Packet, s: &mut Session, log: &Logger, conn: &str) -> Vec<Packet> {
    match (p.component, p.command) {
        (C_REDIRECTOR, 0x0001) => vec![get_server_instance(p)],
        (C_UTIL, 0x0007) => vec![pre_auth(p)],
        (C_UTIL, 0x0002) => vec![ping(p)],
        (C_UTIL, 0x0001) => vec![fetch_client_config(p)],
        (C_AUTH, 0x0028) => vec![login(p)],
        (C_AUTH, 0x0050) => vec![create_persona(p)],
        (C_AUTH, 0x006E) => {
            s.logged_in = true;
            let mut out = vec![login_persona(p)];
            out.extend(session_notifications());
            out
        }
        (C_AUTH, 0x0046) => {
            s.logged_in = false;
            vec![p.response(Vec::new())]
        }
        _ => {
            log.log(&format!(
                "[{conn}] UNHANDLED {} (comp=0x{:04x} cmd=0x{:04x}), sending empty reply",
                name_of(p.component, p.command),
                p.component,
                p.command
            ));
            vec![p.response(Vec::new())]
        }
    }
}

fn ip_u32(host: &str) -> i64 {
    host.split('.').map(|o| o.parse::<i64>().unwrap()).fold(0, |acc, o| (acc << 8) | o)
}

/// Redirector::getServerInstance. Confirmed live 2026-12-03: the game
/// accepts this and connects to MAIN_PORT.
fn get_server_instance(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.union_start("ADDR", 0x00)
        .struct_start("VALU")
        .str("HOST", HOST)
        .int("IP", ip_u32(HOST))
        .int("PORT", MAIN_PORT as i64)
        .struct_end();
    w.int("SECU", 0).int("XDNS", 0);
    p.response(w.finish())
}

/// Util::preAuth: server info, supported components, QoS servers.
fn pre_auth(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.int("ANON", 0)
        .str("ASRC", "303107")
        .int_list_of(
            "CIDS",
            &[
                0x0001, 0x0004, 0x0005, 0x0007, 0x0009, 0x000A, 0x000B, 0x000F, 0x0019,
                0x001C, 0x7802,
            ],
        )
        .str("CNGN", "")
        .struct_start("CONF")
        .str_map(
            "CONF",
            &[
                ("pingPeriod", "15s"),
                ("voipHeadsetUpdateRate", "1000"),
                ("xlspConnectionIdleTimeout", "300"),
                ("connIdleTimeout", "90s"),
                ("defaultRequestTimeout", "60s"),
            ],
        )
        .struct_end()
        .str("INST", "fifa-2013-pc")
        .int("MINR", 0)
        .str("NASP", "cem_ea_id")
        .str("PILD", "")
        .str("PLAT", "pc")
        .str("PTVR", "")
        // QoS: bandwidth + latency ping sites. Point them at localhost; the
        // game may fail its QoS tests, which should only affect matchmaking.
        .struct_start("QOSS")
        .struct_start("BWPS")
        .str("PSA", HOST)
        .int("PSP", 17502)
        .str("SNA", "local")
        .struct_end()
        .int("LNP", 10);
    // LTPS: map<string, struct>
    w.buf.extend_from_slice(&tdf::encode_tag("LTPS"));
    w.buf.push(tdf::T_MAP);
    w.buf.push(tdf::T_STR);
    w.buf.push(tdf::T_STRUCT);
    w.varint(1);
    w.varint("local".len() as i64 + 1);
    w.buf.extend_from_slice(b"local\0");
    w.str("PSA", HOST).int("PSP", 17502).str("SNA", "local").struct_end();
    w.int("SVID", 0x4541_0805)
        .struct_end()
        .str("RSRC", "303107")
        .str("SVER", "Blaze 3.19.3.0 (FUT13 Revival local server)");
    p.response(w.finish())
}

/// Util::ping: server time.
fn ping(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.int("STIM", now());
    p.response(w.finish())
}

/// Util::fetchClientConfig: a string map per config id. Empty for now;
/// keys get added when the game is seen needing them.
fn fetch_client_config(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.str_map("CONF", &[]);
    p.response(w.finish())
}

/// PersonaDetails: DSNM LAST:i32 PID:i64 PLAT:enum STAS:enum XREF:u64
fn persona_fields(w: &mut Writer) {
    w.str("DSNM", PERSONA_NAME)
        .int("LAST", now())
        .int("PID", PERSONA_ID)
        .int("STAS", 0)
        .int("XREF", 0);
}

/// Authentication::login (TYPE=1 is an Origin auth token): accept any token,
/// return the one local account and its persona list.
fn login(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.str("LDHT", "").int("NTOS", 0).str("PCTK", SESSION_KEY);
    // PLST: list<struct> with one persona
    w.buf.extend_from_slice(&tdf::encode_tag("PLST"));
    w.buf.push(tdf::T_LIST);
    w.buf.push(tdf::T_STRUCT);
    w.varint(1);
    persona_fields(&mut w);
    w.struct_end();
    w.str("PRIV", "")
        .str("SKEY", SESSION_KEY)
        .int("SPAM", 0)
        .str("THST", "")
        .str("TSUI", "")
        .str("TURI", "")
        .int("UID", ACCOUNT_ID);
    p.response(w.finish())
}

/// Authentication::createPersona (0x50): return the existing persona.
fn create_persona(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.struct_start("PDTL");
    persona_fields(&mut w);
    w.struct_end();
    p.response(w.finish())
}

/// Authentication::loginPersona: session info for the persona.
fn login_persona(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.int("BUID", PERSONA_ID)
        .int("FRST", 0)
        .str("KEY", SESSION_KEY)
        .int("LLOG", now())
        .str("MAIL", ACCOUNT_EMAIL)
        .struct_start("PDTL");
    persona_fields(&mut w);
    w.struct_end().int("UID", ACCOUNT_ID);
    p.response(w.finish())
}

/// The user-session data block shared by both notifications.
fn session_data(w: &mut Writer) {
    w.struct_start("DATA")
        .union_unset("ADDR")
        .str("BPS", "local")
        .str("CTY", "");
    // DMAP: map<int,int>
    w.buf.extend_from_slice(&tdf::encode_tag("DMAP"));
    w.buf.push(tdf::T_MAP);
    w.buf.push(tdf::T_INT);
    w.buf.push(tdf::T_INT);
    w.varint(0);
    w.int("HWFG", 0)
        .int_list_of("PSLM", &[0])
        .struct_start("QDAT")
        .int("DBPS", 0)
        .int("NATT", 0)
        .int("UBPS", 0)
        .struct_end()
        .int("UATT", 0);
    // ULST: list<triple>, empty
    w.buf.extend_from_slice(&tdf::encode_tag("ULST"));
    w.buf.push(tdf::T_LIST);
    w.buf.push(tdf::T_TRIPLE);
    w.varint(0);
    w.struct_end();
}

/// UserAuthenticated (8) payload, UserSessionLoginInfo:
/// ALOC:i32 BUID:u64 DSNM FRST:bool KEY LAST:i32 LLOG:i64 MAIL PID:i64
/// PLAT:enum UID:i64 XREF:u64
fn user_authenticated() -> Packet {
    let mut w = Writer::new();
    w.int("ALOC", 1701729619)
        .int("BUID", PERSONA_ID)
        .str("DSNM", PERSONA_NAME)
        .int("FRST", 0)
        .str("KEY", SESSION_KEY)
        .int("LAST", now())
        .int("LLOG", now())
        .str("MAIL", ACCOUNT_EMAIL)
        .int("PID", PERSONA_ID)
        .int("UID", ACCOUNT_ID)
        .int("XREF", 0);
    Packet::notify(C_USERSESSIONS, N_USER_AUTHENTICATED, w.finish())
}

/// After loginPersona the server announces the user's session:
/// UserAuthenticated (8), UserAdded (2), then UserSessionExtendedDataUpdate (1).
fn session_notifications() -> Vec<Packet> {
    let mut added = Writer::new();
    session_data(&mut added);
    added
        .struct_start("USER")
        .int("AID", ACCOUNT_ID)
        .int("ALOC", 1701729619) // "enUS", the same LOC value the game sends
        .blob("EXBB", &[])
        .int("EXID", 0)
        .int("ID", PERSONA_ID)
        .str("NAME", PERSONA_NAME)
        .int("ORIG", 0)
        .struct_end();

    let mut ext = Writer::new();
    session_data(&mut ext);
    ext.int("SUBS", 0).int("USID", PERSONA_ID);

    vec![
        user_authenticated(),
        Packet::notify(C_USERSESSIONS, N_USER_ADDED, added.finish()),
        Packet::notify(C_USERSESSIONS, N_USER_EXTENDED_DATA_UPDATE, ext.finish()),
    ]
}

/// Readable names for logging. Names follow the standard BlazeSDK
/// component/command numbering; titles may add their own components.
pub fn name_of(component: u16, command: u16) -> String {
    let comp = match component {
        C_AUTH => "Authentication",
        C_GAMEMANAGER => "GameManager",
        C_REDIRECTOR => "Redirector",
        C_STATS => "Stats",
        C_UTIL => "Util",
        0x000A => "CensusData",
        0x000B => "Clubs",
        0x000F => "Messaging",
        0x0019 => "AssociationLists",
        0x001C => "GameReporting",
        C_USERSESSIONS => "UserSessions",
        _ => return format!("Component0x{component:04x}::0x{command:04x}"),
    };
    let cmd = match (component, command) {
        (C_REDIRECTOR, 0x01) => "getServerInstance",
        (C_UTIL, 0x01) => "fetchClientConfig",
        (C_UTIL, 0x02) => "ping",
        (C_UTIL, 0x03) => "setClientData",
        (C_UTIL, 0x04) => "localizeStrings",
        (C_UTIL, 0x05) => "getTelemetryServer",
        (C_UTIL, 0x06) => "getTickerServer",
        (C_UTIL, 0x07) => "preAuth",
        (C_UTIL, 0x08) => "postAuth",
        (C_UTIL, 0x0A) => "userSettingsLoad",
        (C_UTIL, 0x0B) => "userSettingsSave",
        (C_UTIL, 0x0C) => "userSettingsLoadAll",
        (C_UTIL, 0x14) => "filterForProfanity",
        (C_UTIL, 0x15) => "fetchQosConfig",
        (C_UTIL, 0x16) => "setClientMetrics",
        (C_UTIL, 0x17) => "setConnectionState",
        (C_UTIL, 0x19) => "getUserOptions",
        (C_UTIL, 0x1A) => "setUserOptions",
        (C_AUTH, 0x1D) => "listUserEntitlements2",
        (C_AUTH, 0x24) => "getAuthToken",
        (C_AUTH, 0x28) => "login",
        (C_AUTH, 0x32) => "silentLogin",
        (C_AUTH, 0x3C) => "expressLogin",
        (C_AUTH, 0x46) => "logout",
        (C_AUTH, 0x50) => "createPersona",
        (C_AUTH, 0x64) => "listPersonas",
        (C_AUTH, 0x6E) => "loginPersona",
        (C_AUTH, 0x98) => "originLogin",
        (C_USERSESSIONS, 0x08) => "updateHardwareFlags",
        (C_USERSESSIONS, 0x14) => "updateNetworkInfo",
        _ => return format!("{comp}::0x{command:04x}"),
    };
    format!("{comp}::{cmd}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn req(component: u16, command: u16) -> Packet {
        Packet { component, command, error: 0, ptype: 0, id: 1, body: Vec::new() }
    }

    /// Every reply we build must decode cleanly with our own decoder.
    #[test]
    fn all_replies_decode_cleanly() {
        let mut bodies = vec![
            get_server_instance(&req(C_REDIRECTOR, 1)).body,
            pre_auth(&req(C_UTIL, 7)).body,
            ping(&req(C_UTIL, 2)).body,
            fetch_client_config(&req(C_UTIL, 1)).body,
            login(&req(C_AUTH, 0x28)).body,
            create_persona(&req(C_AUTH, 0x50)).body,
            login_persona(&req(C_AUTH, 0x6E)).body,
            user_authenticated().body,
        ];
        bodies.extend(session_notifications().into_iter().map(|p| p.body));
        for b in bodies {
            let s = tdf::pretty(&b);
            assert!(!s.contains("!!"), "{s}");
        }
    }
}

/// Readable names for notifications (separate id space from commands).
/// UserSessions ids confirmed from FIFA 13's own switch at 0x011EA920.
pub fn notify_name(component: u16, command: u16) -> String {
    let n = match (component, command) {
        (C_USERSESSIONS, 0x01) => "UserSessions::UserSessionExtendedDataUpdate",
        (C_USERSESSIONS, 0x02) => "UserSessions::UserAdded",
        (C_USERSESSIONS, 0x03) => "UserSessions::UserRemoved",
        (C_USERSESSIONS, 0x04) => "UserSessions::UserSessionDisconnected",
        (C_USERSESSIONS, 0x05) => "UserSessions::UserUpdated",
        (C_USERSESSIONS, 0x08) => "UserSessions::UserAuthenticated",
        (C_USERSESSIONS, 0x09) => "UserSessions::UserUnauthenticated",
        _ => return format!("Notify 0x{component:04x}::0x{command:04x}"),
    };
    n.to_string()
}
