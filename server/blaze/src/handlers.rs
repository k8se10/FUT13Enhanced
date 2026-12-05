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
pub const C_CLUBS: u16 = 0x000B;
pub const C_CENSUS: u16 = 0x000A;
pub const C_MAIL: u16 = 0x000E;
pub const C_MESSAGING: u16 = 0x000F;
pub const C_GAMEREPORTING: u16 = 0x001C;
pub const C_UTIL: u16 = 0x0009;
pub const C_ROOMS: u16 = 0x0015;
/// FIFA's OSDKSettings component (registered as "OSDKSETTINGSInstance" at
/// 0x006C8A40). Commands from its name switch at 0x006A21F0:
/// 1 fetchSettings, 2 fetchSettingsGroups.
pub const C_OSDKSETTINGS: u16 = 0x08C9;

pub const C_USERSESSIONS: u16 = 0x7802;

/// UTIL_USS_RECORD_NOT_FOUND = 0x00C80009 (from the game's error-name
/// function at 0x01208880).
const ERR_USS_RECORD_NOT_FOUND: u16 = 0x00C8;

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
        (C_UTIL, 0x0008) => vec![post_auth(p)],
        (C_UTIL, 0x0005) => vec![get_telemetry_server(p)],
        (C_UTIL, 0x0004) => vec![localize_strings(p)],
        (C_UTIL, 0x000A) => vec![user_settings_load(p, log, conn)],
        (C_UTIL, 0x000B) => vec![user_settings_save(p, log, conn)],
        (C_UTIL, 0x000C) => vec![user_settings_load_all(p)],
        (C_AUTH, 0x001E) => vec![get_account(p)],
        (C_AUTH, 0x0014) => vec![update_account(p)],
        (C_AUTH, 0x00F2) => vec![get_email_opt_in_settings(p)],
        (C_AUTH, 0x0021) => vec![p.response(Vec::new())], // hasEntitlement: empty = has it
        (C_AUTH, 0x0020) => vec![list_entitlements(p)],
        (C_OSDKSETTINGS, 0x0001) => vec![fetch_settings(p)],
        (C_OSDKSETTINGS, 0x0002) => vec![fetch_settings_groups(p)],
        (0x0019, 0x0006) => vec![get_lists(p)],
        (C_STATS, 0x0014) => vec![get_period_ids(p)],
        (C_STATS, 0x0004) => match crate::seasons::stat_group(p) {
            Some(reply) => vec![reply],
            None => unhandled(p, log, conn),
        },
        (C_STATS, 0x0010) => match crate::seasons::stats_async(p) {
            Some(replies) => replies,
            None => unhandled(p, log, conn),
        },
        (C_CLUBS, 0x0514) => vec![crate::seasons::find_clubs(p)],
        (C_CLUBS, 0x0640) => vec![crate::seasons::club_invitations(p)],
        (C_CLUBS, 0x0A28) => vec![crate::seasons::club_settings(p)],
        (C_STATS, 0x0003) => vec![crate::seasons::stat_group_list(p)],
        (C_STATS, 0x000F) => vec![key_scopes_map(p)],
        (C_MESSAGING, 0x0002) => vec![fetch_messages(p)],
        (C_USERSESSIONS, 0x000D) => vec![lookup_users(p)],
        (c, cmd) if is_notice(c, cmd) => vec![p.response(Vec::new())],
        (C_AUTH, 0x0046) => {
            s.logged_in = false;
            vec![p.response(Vec::new())]
        }
        _ => unhandled(p, log, conn),
    }
}

/// Commands that only tell the server something: their whole reply is an
/// empty success (the SDK has no response class for them).
fn is_notice(component: u16, command: u16) -> bool {
    matches!(
        (component, command),
        // updateHardwareFlags, updateNetworkInfo, overrideUserGeoIPData
        (C_USERSESSIONS, 0x0008 | 0x0014 | 0x0018)
            // subscribeToCensusData, unsubscribeFromCensusData
            | (C_CENSUS, 0x0001 | 0x0002)
            // selectViewUpdates, selectCategoryUpdates, toggleJoinedRoomNotifications
            | (C_ROOMS, 0x000A | 0x000B | 0x0096)
            // Mail::updateMailSettings
            | (C_MAIL, 0x0001)
            // submitOfflineGameReport (ResultNotification 0x72 not sent)
            | (C_GAMEREPORTING, 0x0002)
    )
}

/// Stats::getKeyScopesMap -> KeyScopes { KSIT map<str, struct> }: this
/// server's stats have no key scopes.
fn key_scopes_map(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.empty_map("KSIT", tdf::T_STR, tdf::T_STRUCT);
    p.response(w.finish())
}

/// Messaging::fetchMessages -> FetchMessageResponse { MCNT }: no messages.
fn fetch_messages(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.int("MCNT", 0);
    p.response(w.finish())
}

/// UserSessions::lookupUsers -> UserDataResponse { ULST list<UserData> }.
/// This server knows only the local player, so none of the asked-for friends
/// are found. The request holds their names: it is not kept anywhere else.
fn lookup_users(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.struct_list_start("ULST", 0);
    p.response(w.finish())
}

/// An empty success reply, logged so the command shows up for study.
fn unhandled(p: &Packet, log: &Logger, conn: &str) -> Vec<Packet> {
    log.log(&format!(
        "[{conn}] UNHANDLED {} (comp=0x{:04x} cmd=0x{:04x}), sending empty reply",
        name_of(p.component, p.command),
        p.component,
        p.command
    ));
    vec![p.response(Vec::new())]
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

/// Client-config URLs (merged by the game from every CFID map).
///
/// FUTBOOTCFGFILE_URL: the FUT boot config. The game's local routing file
/// (cfgrouting.xml in data7.big) maps service "fut" to a network file at
/// this config var + "futBoot.xml" (appended unless the URL already holds
/// it, 0x00B7B540). Without the key the download request at 0x009169A0
/// fails at once, sets the error bytes +0x14E/+0x14F and FUT shows "servers
/// unavailable" (issue #3). Served by http.rs.
///
/// OSDK_EASW_*: EA SPORTS World URLs, read at 0x00708600 (64-byte buffers).
/// OSDK_EASW_ALLOWED_LOCALES (read at 0x006B86C8): comma-separated 4-char
/// locale patterns, '*' = any char. The built-in default "----" matches no
/// locale, so the EASW login (`<AUTH_URL>/v2/authentication`, 0x006DC250)
/// never ran, the EASW session stayed empty (spwd+0xBF38 = 0) and FUT's web
/// login (CardsDLL 0x10068A00, needs EASW-Session) sent nothing (issue #3
/// round 4). Served by http.rs.
///
/// DIME_FILES_PATH: where the store engine downloads `dimecfg.xml` and the
/// store descriptions (cfgrouting.xml in data7.big, services "dimecfg",
/// "storecfg", "storedesc"). Without it the game keeps its local copy, whose
/// Origin products keep the engine disconnected. Served by dime.rs.
///
/// FUT_RS4_BASE_URL: base of FUT's own web API (CardsDLL 0x10052910; calls
/// are `<base>ut/auth`, `<base>ut/<id>/user`, ...). Default
/// `http://easw.easports.com:8099/` is not redirected; point it here.
const CLIENT_URLS: &[(&str, &str)] = &[
    ("FUTBOOTCFGFILE_URL", "http://127.0.0.1/fut/futBoot.xml"),
    ("FUT_RS4_BASE_URL", "http://127.0.0.1/futweb/"),
    ("DIME_FILES_PATH", "http://127.0.0.1/dime/"),
    // FUT's content server (captain packs, card data): the DLL appends
    // "/fut/" (CardsDLL 0x10052C99), defaulting to EA's dead content host.
    ("FUTDYNAMICMESSAGES_URL_BASE", "http://127.0.0.1/content"),
    ("OSDK_EASW_ALLOWED_LOCALES", "****"),
    ("OSDK_EASW_AUTH_URL", "http://127.0.0.1/easw/auth"),
    ("OSDK_EASW_REQ_URL", "http://127.0.0.1/easw/req"),
    ("OSDK_EASW_MEDIA_URL", "http://127.0.0.1/easw/media"),
    ("OSDK_EASW_EVENT_URL", "http://127.0.0.1/easw/event"),
    ("OSDK_EASW_GF_FILE_URL", "http://127.0.0.1/easw/gf"),
];

/// Util::fetchClientConfig: a string map per config id (CFID). The game
/// merges them, so the URL keys go in every map except the season rules.
fn fetch_client_config(p: &Packet) -> Packet {
    let cfid = tdf::find_str(&p.body, "CFID").unwrap_or_default();
    let mut w = Writer::new();
    if crate::seasons::is_rules_config(&cfid) {
        w.str_map_owned("CONF", &crate::seasons::rules());
    } else {
        w.str_map("CONF", CLIENT_URLS);
    }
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

/// Telemetry server info (GetTelemetryServerResponse). Points at localhost
/// with no listener; the game treats telemetry as fire-and-forget.
fn telemetry_fields(w: &mut Writer) {
    w.str("ADRS", HOST)
        .int("ANON", 0)
        .str("DISA", "")
        .str("FILT", "")
        .int("LOC", 1701729619)
        .str("NOOK", "")
        .int("PORT", 9988)
        .int("SDLY", 15000)
        .str("SESS", "")
        .str("SKEY", "")
        .int("SPCT", 0)
        .str("STIM", "");
}

/// Util::postAuth -> PostAuthResponse: PSS TELE TICK UROP structs.
fn post_auth(p: &Packet) -> Packet {
    let mut w = Writer::new();
    // PSS (PssConfig): no PSS server
    w.struct_start("PSS")
        .str("ADRS", "")
        .str("PJID", "")
        .int("PORT", 0)
        .int("TIID", 0)
        .struct_end();
    w.struct_start("TELE");
    telemetry_fields(&mut w);
    w.struct_end();
    // TICK (GetTickerServerResponse)
    w.struct_start("TICK")
        .str("ADRS", HOST)
        .int("PORT", 8999)
        .str("SKEY", "")
        .struct_end();
    // UROP (UserOptions)
    w.struct_start("UROP")
        .int("TMOP", 0)
        .int("UID", PERSONA_ID)
        .struct_end();
    p.response(w.finish())
}

/// Util::getTelemetryServer -> GetTelemetryServerResponse
fn get_telemetry_server(p: &Packet) -> Packet {
    let mut w = Writer::new();
    telemetry_fields(&mut w);
    p.response(w.finish())
}

/// Util::localizeStrings -> LocalizeStringsResponse { SMAP map<str,str>, UTXT }
fn localize_strings(p: &Packet) -> Packet {
    let ids = tdf::find_str_list(&p.body, "LSID");
    let pairs: Vec<(String, String)> =
        ids.iter().map(|id| (id.clone(), crate::strings::localize(id))).collect();
    let mut w = Writer::new();
    w.str_map_owned("SMAP", &pairs).str("UTXT", "");
    p.response(w.finish())
}

/// Util::userSettingsLoad -> UserSettingsResponse { DATA KEY SMAP },
/// or UTIL_USS_RECORD_NOT_FOUND when the key was never saved (what a real
/// server does; an empty reply crashed the game on "AchievementCache").
fn user_settings_load(p: &Packet, log: &Logger, conn: &str) -> Packet {
    let key = tdf::find_str(&p.body, "KEY").unwrap_or_default();
    match crate::store::get(&key) {
        Some(data) => {
            let mut w = Writer::new();
            w.str("DATA", &data).str("KEY", &key);
            p.response(w.finish())
        }
        None => {
            log.log(&format!("[{conn}] user setting '{key}' not stored, replying UTIL_USS_RECORD_NOT_FOUND"));
            p.error_reply(ERR_USS_RECORD_NOT_FOUND)
        }
    }
}

/// Util::userSettingsSave { DATA KEY UID }: persist, empty reply.
fn user_settings_save(p: &Packet, log: &Logger, conn: &str) -> Packet {
    let key = tdf::find_str(&p.body, "KEY").unwrap_or_default();
    let data = tdf::find_str(&p.body, "DATA").unwrap_or_default();
    if let Err(e) = crate::store::set(&key, &data) {
        log.log(&format!("[{conn}] FAILED to save user setting '{key}': {e}"));
    } else {
        log.log(&format!("[{conn}] saved user setting '{key}' ({} bytes)", data.len()));
    }
    p.response(Vec::new())
}

/// Util::userSettingsLoadAll -> UserSettingsLoadAllResponse { SMAP }
fn user_settings_load_all(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.str_map_owned("SMAP", &crate::store::all());
    p.response(w.finish())
}

/// AccountInfo fields. Enum fields (GOPT RC STAS STAT TPOT) are left at
/// their defaults until their values are mapped.
fn account_info(w: &mut Writer) {
    w.int("AMU", 0)
        .str("ASRC", "303107")
        .str("CO", "US")
        .str("DOB", "1990-01-01")
        .str("DTCR", "2013-01-01")
        .str("LATH", "")
        .str("LN", "en")
        .str("MAIL", ACCOUNT_EMAIL)
        .str("PML", "")
        .str("TOSV", "")
        .int("UDU", 0)
        .int("UID", ACCOUNT_ID);
}

/// Authentication::getAccount -> AccountInfo
fn get_account(p: &Packet) -> Packet {
    let mut w = Writer::new();
    account_info(&mut w);
    p.response(w.finish())
}

/// Authentication::updateAccount -> UpdateAccountResponse { INFO PCTK }
fn update_account(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.struct_start("INFO");
    account_info(&mut w);
    w.struct_end().str("PCTK", SESSION_KEY);
    p.response(w.finish())
}

/// Authentication::getEmailOptInSettings -> { EAMC PMC } (both opted out)
fn get_email_opt_in_settings(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.int("EAMC", 0).int("PMC", 0);
    p.response(w.finish())
}

/// OSDKSettings::fetchSettings -> every setting id as an integer setting.
fn fetch_settings(p: &Packet) -> Packet {
    let mut w = Writer::new();
    crate::settings::write_settings(&mut w);
    p.response(w.finish())
}

/// OSDKSettings::fetchSettingsGroups -> every group with every view and
/// every view-data id (see settings.rs; null lookups crash the client).
fn fetch_settings_groups(p: &Packet) -> Packet {
    let mut w = Writer::new();
    crate::settings::write_groups(&mut w);
    p.response(w.finish())
}

/// Stats::getPeriodIds -> PeriodIds: current daily/weekly/monthly period
/// numbers (days/weeks/months since the Unix epoch), rollover at hour 0 /
/// day 1, plus retention counts.
fn get_period_ids(p: &Packet) -> Packet {
    let days = now() / 86_400;
    let weeks = days / 7;
    let months = days * 12 / 365;
    let mut w = Writer::new();
    w.int("DBUF", 0)
        .int("DHOU", 0)
        .int("DLY", days)
        .int("DRET", 30)
        .int("MBUF", 0)
        .int("MDAY", 1)
        .int("MHOU", 0)
        .int("MLY", months)
        .int("MRET", 12)
        .int("WBUF", 0)
        .int("WDAY", 1)
        .int("WHOU", 0)
        .int("WLY", weeks)
        .int("WRET", 8);
    p.response(w.finish())
}

/// Entitlement group FIFA 13 asks for (ListEntitlementsRequest GNLS).
const ENT_GROUP: &str = "FIFA13PCBoxContent";

/// (tag, EntitlementType). Types from the enum table at 0x305E500:
/// ONLINE_ACCESS = 1, DEFAULT = 5. Tags are the content tags in fifa13.exe
/// (0x3052594..0x30525C4) plus the online-access entitlement.
const ENTITLEMENTS: &[(&str, i64)] = &[
    ("ONLINE_ACCESS", 1),
    ("FIFA13_FUT_PREORDER", 5),
    ("FIFA13_EASFC_PREORDER", 5),
    ("FIFA13_ADIDAS_PREORDER", 5),
];

/// Authentication::listEntitlements (0x20) -> Entitlements { NLST list<Entitlement> }.
/// FIFA's scan at 0x010FBAC0 counts an entitlement only if GNAM (+0x1C) ==
/// "FIFA13PCBoxContent", TAG (+0x10) and PRID (+0x3C) are non-empty, and
/// STAT (+0x60) == 1 (the game's own check, so ACTIVE = 1).
fn list_entitlements(p: &Packet) -> Packet {
    let mut w = Writer::new();
    w.buf.extend_from_slice(&tdf::encode_tag("NLST"));
    w.buf.push(tdf::T_LIST);
    w.buf.push(tdf::T_STRUCT);
    w.varint(ENTITLEMENTS.len() as i64);
    for (i, (tag, ty)) in ENTITLEMENTS.iter().enumerate() {
        w.str("DEVI", "")
            .str("GDAY", "2012-09-25T00:00Z")
            .str("GNAM", ENT_GROUP)
            .int("ID", 5_000_001 + i as i64)
            .int("ISCO", 0)
            .int("PID", PERSONA_ID)
            .str("PJID", "FIFA13")
            .int("PRCA", 0)
            .str("PRID", "FIFA13_0000")
            .int("STAT", 1)
            .int("STRC", 0)
            .str("TAG", tag)
            .str("TDAY", "")
            .int("TYPE", *ty)
            .int("UCNT", 0)
            .int("VER", 0)
            .struct_end();
    }
    p.response(w.finish())
}

/// AssociationLists::getLists (0x19/0x06) -> Lists { LMAP list<ListMembers> }.
/// The game asks for its friends list (type 1) and the OSDK preferred/avoid
/// player lists; each is returned by identity with no members.
fn get_lists(p: &Packet) -> Packet {
    let lists: &[(&str, i64)] = &[("", 1), ("OSDKPreferredPlayerList", 0), ("OSDKAvoidPlayerList", 0)];
    let mut w = Writer::new();
    w.buf.extend_from_slice(&tdf::encode_tag("LMAP"));
    w.buf.push(tdf::T_LIST);
    w.buf.push(tdf::T_STRUCT);
    w.varint(lists.len() as i64);
    for (name, ty) in lists {
        // ListMembers { INFO ListInfo{BOID FLGS LID{LNM TYPE} LMS PRID} MEML OFRC TOCT }
        w.struct_start("INFO")
            .triple("BOID", 0, 0, 0)
            .int("FLGS", 1)
            .struct_start("LID")
            .str("LNM", name)
            .int("TYPE", *ty)
            .struct_end()
            .int("LMS", 100)
            .int("PRID", 0)
            .struct_end();
        w.buf.extend_from_slice(&tdf::encode_tag("MEML"));
        w.buf.push(tdf::T_LIST);
        w.buf.push(tdf::T_STRUCT);
        w.varint(0);
        w.int("OFRC", 0).int("TOCT", 0).struct_end();
    }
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
        C_CENSUS => "CensusData",
        0x000B => "Clubs",
        C_MAIL => "Mail",
        C_MESSAGING => "Messaging",
        C_ROOMS => "Rooms",
        C_OSDKSETTINGS => "OSDKSettings",
        0x0019 => "AssociationLists",
        C_GAMEREPORTING => "GameReporting",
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
        (C_AUTH, 0x14) => "updateAccount",
        (C_AUTH, 0x1D) => "listUserEntitlements2",
        (C_AUTH, 0x1E) => "getAccount",
        (C_AUTH, 0x21) => "hasEntitlement",
        (C_AUTH, 0xF2) => "getEmailOptInSettings",
        (C_ROOMS, 0x0A) => "selectViewUpdates",
        (C_ROOMS, 0x0B) => "selectCategoryUpdates",
        (C_ROOMS, 0x96) => "toggleJoinedRoomNotifications",
        (C_CENSUS, 0x01) => "subscribeToCensusData",
        (C_CENSUS, 0x02) => "unsubscribeFromCensusData",
        (C_MAIL, 0x01) => "updateMailSettings",
        (C_GAMEREPORTING, 0x02) => "submitOfflineGameReport",
        (C_OSDKSETTINGS, 0x01) => "fetchSettings",
        (C_OSDKSETTINGS, 0x02) => "fetchSettingsGroups",
        (0x000F, 0x02) => "fetchMessages",
        (0x0019, 0x06) => "getLists",
        (C_AUTH, 0x20) => "listEntitlements",
        (C_STATS, 0x03) => "getStatGroupList",
        (C_STATS, 0x04) => "getStatGroup",
        (C_STATS, 0x10) => "getStatsByGroupAsync",
        (C_CLUBS, 0x0514) => "findClubs",
        (C_CLUBS, 0x0640) => "getInvitations",
        (C_CLUBS, 0x0A28) => "getClubsComponentSettings",
        (C_STATS, 0x0F) => "getKeyScopesMap",
        (C_STATS, 0x14) => "getPeriodIds",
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
        (C_USERSESSIONS, 0x0D) => "lookupUsers",
        (C_USERSESSIONS, 0x14) => "updateNetworkInfo",
        (C_USERSESSIONS, 0x18) => "overrideUserGeoIPData",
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
            post_auth(&req(C_UTIL, 8)).body,
            get_telemetry_server(&req(C_UTIL, 5)).body,
            user_settings_load_all(&req(C_UTIL, 0xC)).body,
            get_account(&req(C_AUTH, 0x1E)).body,
            update_account(&req(C_AUTH, 0x14)).body,
            get_email_opt_in_settings(&req(C_AUTH, 0xF2)).body,
            fetch_settings_groups(&req(C_OSDKSETTINGS, 2)).body,
            fetch_settings(&req(C_OSDKSETTINGS, 1)).body,
            get_lists(&req(0x0019, 6)).body,
            list_entitlements(&req(C_AUTH, 0x20)).body,
            get_period_ids(&req(C_STATS, 0x14)).body,
            user_authenticated().body,
            key_scopes_map(&req(C_STATS, 0xF)).body,
            fetch_messages(&req(C_MESSAGING, 2)).body,
            lookup_users(&req(C_USERSESSIONS, 0xD)).body,
            crate::seasons::stat_group_list(&req(C_STATS, 3)).body,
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
        (C_STATS, 0x32) => "Stats::GetStatsAsyncNotification",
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
