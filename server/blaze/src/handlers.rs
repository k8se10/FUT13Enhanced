//! Command handlers. Unknown commands get an empty success reply and are
//! logged as UNHANDLED: the reply keeps the game moving so the next request
//! shows up in the log. Each real reply is added once the game's exact
//! request is captured. See re_notes/blaze_protocol.md for the confirmed
//! request/response record.

use crate::packet::Packet;
use crate::tdf::Writer;
use crate::{HOST, Logger, MAIN_PORT};

pub const C_AUTH: u16 = 0x0001;
pub const C_GAMEMANAGER: u16 = 0x0004;
pub const C_REDIRECTOR: u16 = 0x0005;
pub const C_STATS: u16 = 0x0007;
pub const C_UTIL: u16 = 0x0009;
pub const C_USERSESSIONS: u16 = 0x7802;

/// Per-connection state.
#[derive(Default)]
pub struct Session {}

pub fn dispatch(p: &Packet, _s: &mut Session, log: &Logger, conn: &str) -> Vec<Packet> {
    match (p.component, p.command) {
        (C_REDIRECTOR, 0x0001) => vec![get_server_instance(p)],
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

/// Redirector::getServerInstance: tells the game where the main Blaze server
/// is. Layout follows the Blaze 3 ServerInstanceInfo shape (ADDR union of an
/// IP address struct, SECU, XDNS); SECU=0 means plain TCP.
fn get_server_instance(p: &Packet) -> Packet {
    let ip: i64 = HOST
        .split('.')
        .map(|o| o.parse::<i64>().unwrap())
        .fold(0, |acc, o| (acc << 8) | o);
    let mut w = Writer::new();
    w.union_start("ADDR", 0x00)
        .struct_start("VALU")
        .str("HOST", HOST)
        .int("IP", ip)
        .int("PORT", MAIN_PORT as i64)
        .struct_end();
    w.int("SECU", 0).int("XDNS", 0);
    p.response(w.finish())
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
        (C_AUTH, 0x64) => "listPersonas",
        (C_AUTH, 0x6E) => "loginPersona",
        (C_AUTH, 0x98) => "originLogin",
        (C_USERSESSIONS, 0x08) => "updateHardwareFlags",
        (C_USERSESSIONS, 0x14) => "updateNetworkInfo",
        _ => return format!("{comp}::0x{command:04x}"),
    };
    format!("{comp}::{cmd}")
}
