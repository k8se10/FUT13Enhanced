//! HTTP responder on 127.0.0.1:80 for the files the game downloads by URL
//! from its client config (see handlers::CLIENT_URLS).
//!
//! Every request is logged in full (request line, headers, body size) and
//! every reply is logged. Unknown paths get a 404 and are logged UNHANDLED,
//! so new downloads show up in the log just as unknown Blaze commands do.

use crate::Logger;
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};

pub const HTTP_PORT: u16 = 80;

/// FUT boot config, parsed by the Fut2Adapter (0x00984EC0 -> 0x00982DE0).
/// Layout and checks, from the parser code:
/// - <cfgVersion>: decimal, stored at +0x140; must be non-zero (0 sets the
///   error byte +0x13C at </FutCfg>).
/// - <futDlc><fut12> (0x0097E820 -> 0x009781C0):
///   - <minorVersion>: +0x11C, must be non-zero, and must equal the
///     installed package's fut_version (dlc\dlc_CardsDLL\info.dlc,
///     FUTDLC01: "1"), else the gate sets bit 4, "download update".
///   - <bootString>: string at +0x12C.
///   - <futNotAvailable>: non-zero sets +0x150, gate bit 0x20,
///     "try again later". Must be 0.
///   - <revision> (0x00973E90): <futSubVersion> then <Language>
///     (0x0096C410): <dimeUniqueId> hex -> +0x120 (only when futSubVersion ==
///     minorVersion; must be non-zero), <size> decimal -> +0x128.
///   - <key> (0x008F11D0): <dimeUniqueId> hex -> +0x148 (must be non-zero),
///     <futKeyType> decimal -> +0x154 (0: no key check, gate bit 2).
/// The dimeUniqueId values are this project's own ids (no EA DIME store).
pub const FUT_BOOT_XML: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<FutCfg>
	<cfgVersion>1</cfgVersion>
	<futDlc>
		<fut12>
			<minorVersion>1</minorVersion>
			<bootString>FUT13</bootString>
			<futNotAvailable>0</futNotAvailable>
			<key>
				<dimeUniqueId>13000001</dimeUniqueId>
				<futKeyType>0</futKeyType>
			</key>
			<revision>
				<futSubVersion>1</futSubVersion>
				<Language>
					<dimeUniqueId>13000002</dimeUniqueId>
					<size>1</size>
				</Language>
			</revision>
		</fut12>
	</futDlc>
</FutCfg>
"#;

/// One HTTP reply: content type, extra headers, body.
/// A header that sets the reply's status line instead of being sent.
pub const STATUS: &str = ":status";

pub struct Reply {
    pub ctype: &'static str,
    pub headers: Vec<(&'static str, String)>,
    pub body: String,
}

/// EA SPORTS World login headers. The game reads only the response headers
/// (up to 0x300 bytes, 'htxt', 0x006DC617) and parses them at 0x006F8330
/// (`/v2/authentication`) or 0x006F8660 (`/extension`, the renewal):
/// - `EASW-Token`: required; non-empty means success (LOGIN_SUCCESS), copied
///   to spwd+0xB0 (max 0x400).
/// - `EASW-Session`: spwd+0x4B0, max 0x44 incl. terminator. FUT sends it as
///   `identification.EASW-Session` in its own login (CardsDLL 0x10068D22).
/// - `EASW-Nucleus-Persona`: int64 persona id (max 0x20 chars).
/// - `EASW-Userid`: user id (max 0x18 chars).
/// Each value ends at the CR of its header line.
pub const EASW_TOKEN: &str = "fut13-local-easw-token-0001";
pub const EASW_SESSION: &str = "fut13-local-easw-session-0001";

fn easw_login() -> Reply {
    Reply {
        ctype: "text/xml",
        headers: vec![
            ("EASW-Token", EASW_TOKEN.to_string()),
            ("EASW-Session", EASW_SESSION.to_string()),
            ("EASW-Nucleus-Persona", crate::handlers::PERSONA_ID.to_string()),
            ("EASW-Userid", crate::handlers::ACCOUNT_ID.to_string()),
        ],
        body: String::new(),
    }
}

/// FUT web session id returned by `ut/auth`.
pub const FUT_SID: &str = "fut13-local-sid-0001";

/// UTC time as `YYYY-MM-DDTHH:MM:SS+0000`.
pub fn utc_stamp(unix: u64) -> String {
    let days = (unix / 86_400) as i64;
    let secs = unix % 86_400;
    // civil_from_days (Howard Hinnant)
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = yoe + era * 400 + if m <= 2 { 1 } else { 0 };
    format!("{y:04}-{m:02}-{d:02}T{:02}:{:02}:{:02}+0000", secs / 3600, secs / 60 % 60, secs % 60)
}

/// FUT web login reply (`POST <FUT_RS4_BASE_URL>ut/auth`, JSON request with
/// the EASW session/token). Parsed by CardsDLL 0x10068780 when the request
/// succeeded (state 2, 0x10068980); key ids from 0x10068010:
/// - `sid` (0): string, stored at +0xB18 (the FUT web session).
/// - `serverTime` (1): `YYYY-MM-DDTHH:MM:SS`, read as numbers at char
///   offsets 0/5/8/11/14/17, stored at +0xB30.
/// - `lastOnlineTime` (2): recognised, not stored.
fn fut_auth() -> Reply {
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let t = utc_stamp(now);
    Reply {
        ctype: "application/json",
        headers: vec![],
        body: format!(
            "{{\"protocol\":\"http\",\"ipPort\":\"127.0.0.1:80\",\"serverTime\":\"{t}\",\"lastOnlineTime\":\"{t}\",\"sid\":\"{FUT_SID}\"}}"
        ),
    }
}

/// FUT trusted-device check (`GET ut/game/fifa13/phishing/trusteddevice
/// ?deviceId=..`, sent with `X-UT-SID` after `ut/auth`). Parsed by CardsDLL
/// 0x100C22D0 into three booleans, by global key-table index (0x101890F8):
/// `trusted` (0x205) -> +0x20, `changed` (0x4F) -> +0x21, `exists` (0x9F)
/// -> +0x22. A trusted device with an existing question skips the
/// security-question flow.
fn fut_trusted_device() -> Reply {
    Reply {
        ctype: "application/json",
        headers: vec![],
        body: "{\"trusted\":true,\"exists\":true,\"changed\":false}".to_string(),
    }
}

/// FUT security question (`ut/game/fifa13/phishing/question?deviceId=..`,
/// fetched right after the trusted-device check). Same path, with
/// `&question=%d&answer=%s`, sets the answer. Parsed by CardsDLL 0x100C1EF0:
/// `question` (key 0x176) -> +0x20, `attempts` (0x16) -> +0x24,
/// `recoverAttempts` (0x17F) -> +0x28, all ints. Attempts are the tries
/// left, as in the later FUT web API.
fn fut_phishing_question() -> Reply {
    Reply {
        ctype: "application/json",
        headers: vec![],
        body: "{\"question\":1,\"attempts\":5,\"recoverAttempts\":20}".to_string(),
    }
}

/// A JSON reply whose body the client does not parse: validate
/// (0x100CAE60) and set-answer (0x100CAB60) only need HTTP 200; logout
/// (`ut/delete/auth`) likewise.
fn fut_ok() -> Reply {
    Reply { ctype: "application/json", headers: vec![], body: "{}".to_string() }
}

/// FUT game settings (`GET ut/game/fifa13/settings`, after the phishing
/// checks). Parsed by CardsDLL 0x100C9030: key `configs` (0x61) holds a
/// list of `{type (0x206): string, value (0x21D): number}`; the type is
/// matched by name:
/// - `maximumTradePileSize` -> +0x20
/// - `getOperationTimeoutSec` -> timer (value * 1000 ms)
/// - `clubCreateThreshold` -> +0x24
/// - `fifaPointsCancelTransactionFix` -> +0x28
pub const FUT_SETTINGS: &[(&str, i64)] = &[
    ("maximumTradePileSize", 30),
    ("getOperationTimeoutSec", 60),
    ("clubCreateThreshold", 0),
    ("fifaPointsCancelTransactionFix", 1),
];

fn fut_settings() -> Reply {
    let items: Vec<String> = FUT_SETTINGS
        .iter()
        .map(|(t, v)| format!("{{\"type\":\"{t}\",\"value\":{v}}}"))
        .collect();
    Reply {
        ctype: "application/json",
        headers: vec![],
        body: format!("{{\"configs\":[{}]}}", items.join(",")),
    }
}

/// FUT 12 history (`GET ut/game/fifa13/user/historical`), asked after
/// `user` says there is no club. Parsed by CardsDLL 0x100C3510:
/// `clubName` and `clubAbbr` strings, `isReturningUser` bool (+0x50). Not a
/// returning player; the names are filled anyway (no empty values).
fn fut_historical() -> Reply {
    Reply {
        ctype: "application/json",
        headers: vec![],
        body: "{\"clubName\":\"FUT13 FC\",\"clubAbbr\":\"F13\",\"isReturningUser\":false}".to_string(),
    }
}

/// `PUT ut/game/fifa13/match/reset`, sent at FUT startup. Parsed by CardsDLL
/// 0x100C62C0: `reset` bool (+0x20). No unfinished match to reset.
fn fut_match_reset() -> Reply {
    Reply { ctype: "application/json", headers: vec![], body: "{\"reset\":false}".to_string() }
}

/// One-off user actions (`GET ut/game/fifa13/user/action?actionType=`),
/// asked on the new-player path. Parsed by CardsDLL 0x100BFC80: `actions`
/// is a list of `{actionType}`; `INTRO_DONE` or `CHARITY_MATCH_PLAYED`
/// sets the flag at +0x20. A new player has done neither, so the list is
/// truthfully empty (the parser checks for end-of-list first, 0x100BFD23).
fn fut_user_actions(done: &[String]) -> Reply {
    let list: Vec<String> = done.iter().map(|a| format!("{{\"actionType\":\"{a}\"}}")).collect();
    Reply { ctype: "application/json", headers: vec![], body: format!("{{\"actions\":[{}]}}", list.join(",")) }
}

/// User actions the game has reported, one per line, kept across sessions.
const ACTIONS_FILE: &str = "fut_actions.txt";

fn stored_actions(path: &str) -> Vec<String> {
    std::fs::read_to_string(path).map(|s| s.lines().map(str::to_string).collect()).unwrap_or_default()
}

/// Record an action once. Only the client's own `A-Z0-9_` names are kept.
fn record_action(path: &str, name: &str) -> std::io::Result<()> {
    if name.is_empty() || !name.bytes().all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || b == b'_') {
        return Ok(());
    }
    let mut all = stored_actions(path);
    if !all.iter().any(|a| a == name) {
        all.push(name.to_string());
        if let Some(dir) = std::path::Path::new(path).parent() {
            std::fs::create_dir_all(dir)?;
        }
        std::fs::write(path, all.join("\n") + "\n")?;
    }
    Ok(())
}

/// Route a request path (query string ignored) to its reply.
fn route(path: &str) -> Option<Reply> {
    let path = path.split('?').next().unwrap_or(path);
    if path == "/fut/futBoot.xml" {
        return Some(Reply { ctype: "text/xml", headers: vec![], body: FUT_BOOT_XML.to_string() });
    }
    if let Some(name) = path.strip_prefix("/dime/") {
        return match crate::dime::file(name) {
            Ok(body) => Some(Reply { ctype: "text/xml", headers: vec![], body }),
            Err(e) => {
                crate::warn(&format!("store file {name}: {e}"));
                None
            }
        };
    }
    // "%s/v2/authentication%s" (0x006DC4F7): a suffix may follow.
    if path.starts_with("/easw/auth/v2/authentication") || path == "/easw/auth/extension" {
        return Some(easw_login());
    }
    if path == "/futweb/ut/auth" {
        return Some(fut_auth());
    }
    if path == "/futweb/ut/game/fifa13/phishing/trusteddevice" {
        return Some(fut_trusted_device());
    }
    if path == "/futweb/ut/game/fifa13/user/historical" {
        return Some(fut_historical());
    }
    if path == "/futweb/ut/game/fifa13/match/reset" {
        return Some(fut_match_reset());
    }
    if path.starts_with("/content/fut/packs/loc/storepackdescriptions.") {
        return Some(Reply { ctype: "text/xml", headers: vec![], body: crate::shop::descriptions() });
    }
    if path == "/content/fut/packs/icebreaker/icebreakerpacklist.json" {
        let body = crate::cards::db()?.icebreaker_pack_list();
        return Some(Reply { ctype: "application/json", headers: vec![], body });
    }
    if path == "/futweb/ut/game/fifa13/user/action" {
        return Some(fut_user_actions(&stored_actions(&crate::paths::data(ACTIONS_FILE).to_string_lossy())));
    }
    // `user/action/<NAME>` (0x10052F50): its reply class has no parser.
    if let Some(name) = path.strip_prefix("/futweb/ut/game/fifa13/user/action/") {
        if let Err(e) = record_action(&crate::paths::data(ACTIONS_FILE).to_string_lossy(), name) {
            crate::warn(&format!("could not save user action {name}: {e}"));
        }
        return Some(fut_ok());
    }
    if let Some(file) = path.strip_prefix("/content/fut/loc/PC/") {
        // Text files, any language. No leaderboard categories are offered
        // yet, so that file has no strings to define.
        let body = if file.starts_with("icebreaker.") {
            crate::cards::db()?.icebreaker_strings()
        } else if file.starts_with("leaderboards.") {
            crate::cards::loc_file("")
        } else {
            return None;
        };
        return Some(Reply { ctype: "text/xml", headers: vec![], body });
    }
    if path == "/futweb/ut/game/fifa13/settings" {
        return Some(fut_settings());
    }
    if path == "/futweb/ut/game/fifa13/phishing/question" {
        return Some(fut_phishing_question());
    }
    if path == "/futweb/ut/game/fifa13/phishing/validate" || path == "/futweb/ut/delete/auth" {
        return Some(fut_ok());
    }
    None
}

pub async fn run(log: Arc<Logger>) {
    let listener = match TcpListener::bind((crate::HOST, HTTP_PORT)).await {
        Ok(l) => l,
        Err(e) => {
            log.log(&format!("HTTP: cannot bind {}:{HTTP_PORT}: {e}", crate::HOST));
            return;
        }
    };
    log.log(&format!("HTTP server listening on {}:{HTTP_PORT}", crate::HOST));
    let mut conn_id = 0u32;
    loop {
        let (stream, addr) = match listener.accept().await {
            Ok(a) => a,
            Err(e) => {
                log.log(&format!("HTTP accept error: {e}"));
                continue;
            }
        };
        conn_id += 1;
        let name = format!("http#{conn_id}");
        log.log(&format!("[{name}] connection from {addr}"));
        let log = log.clone();
        tokio::spawn(async move { serve(stream, &name, &log).await });
    }
}

async fn serve(mut stream: TcpStream, name: &str, log: &Logger) {
    let mut buf = Vec::new();
    loop {
        // Read one request: headers up to \r\n\r\n, then Content-Length bytes.
        let hdr_end = loop {
            if let Some(end) = head_end(&buf) {
                break end;
            }
            let mut chunk = [0u8; 4096];
            match stream.read(&mut chunk).await {
                Ok(0) => {
                    if !buf.is_empty() {
                        log.log(&format!("[{name}] closed mid-request: {:?}", String::from_utf8_lossy(&buf)));
                    } else {
                        log.log(&format!("[{name}] client closed connection"));
                    }
                    return;
                }
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e) => {
                    log.log(&format!("[{name}] read error: {e}"));
                    return;
                }
            }
        };
        let head = String::from_utf8_lossy(&buf[..hdr_end]).into_owned();
        let clen = head
            .lines()
            .find_map(|l| {
                let (k, v) = l.split_once(':')?;
                k.eq_ignore_ascii_case("content-length").then(|| v.trim().parse::<usize>().ok())?
            })
            .unwrap_or(0);
        while buf.len() < hdr_end + clen {
            let mut chunk = [0u8; 4096];
            match stream.read(&mut chunk).await {
                Ok(0) => break,
                Ok(n) => buf.extend_from_slice(&chunk[..n]),
                Err(e) => {
                    log.log(&format!("[{name}] read error: {e}"));
                    return;
                }
            }
        }
        let body_end = (hdr_end + clen).min(buf.len());
        let body = buf[hdr_end..body_end].to_vec();
        buf.drain(..body_end);

        log.log(&format!(
            "[{name}] <<< HTTP REQUEST\n{}{}",
            head,
            if body.is_empty() { String::new() } else { format!("[body {} bytes] {:?}\n", body.len(), String::from_utf8_lossy(&body)) }
        ));

        let mut parts = head.lines().next().unwrap_or("").split_whitespace();
        let method = parts.next().unwrap_or("");
        let path = parts.next().unwrap_or("");
        let keep_alive = !head.to_ascii_lowercase().contains("connection: close");

        let club = crate::club::route(method, path, &String::from_utf8_lossy(&body));
        for note in crate::club::take_notes() {
            log.log(&format!("[{name}] CLUB {note}"));
        }
        let picture = crate::art::image(path);
        let found = match &picture {
            Some(_) => Some(Reply { ctype: "image/png", headers: vec![], body: String::new() }),
            None => club.or_else(|| crate::easw::route(method, path)).or_else(|| route(path)),
        };
        let (status, reply) = match found {
            // No club yet: CardsDLL maps HTTP 465 to error 1,
            // CARDS_CB_ERR_NO_USER_INFO (table at 0x100B6600).
            None if method == "GET" && path.split('?').next() == Some("/futweb/ut/game/fifa13/user") => (
                "465 No User",
                Reply { ctype: "application/json", headers: vec![], body: "{\"code\":465,\"reason\":\"no user\",\"message\":\"no club yet\"}".to_string() },
            ),
            Some(r) => ("200 OK", r),
            None => {
                log.log(&format!("[{name}] UNHANDLED HTTP {method} {path}, sending 404"));
                ("404 Not Found", Reply { ctype: "text/plain", headers: vec![], body: String::new() })
            }
        };
        let status = reply.headers.iter().find(|(k, _)| *k == STATUS).map_or(status, |(_, v)| v.as_str());
        let send_body = method != "HEAD";
        let mut extra = String::new();
        for (k, v) in reply.headers.iter().filter(|(k, _)| *k != STATUS) {
            extra.push_str(&format!("{k}: {v}\r\n"));
        }
        // A picture is the only reply that isn't text.
        let payload: &[u8] = picture.as_deref().unwrap_or(reply.body.as_bytes());
        let shown = match &picture {
            Some(_) => "[placeholder picture]",
            None if send_body => reply.body.as_str(),
            None => "",
        };
        let mut resp = format!(
            "HTTP/1.1 {status}\r\nContent-Type: {}\r\nContent-Length: {}\r\n{extra}Connection: {}\r\n\r\n",
            reply.ctype,
            payload.len(),
            if keep_alive { "keep-alive" } else { "close" },
        )
        .into_bytes();
        if send_body {
            resp.extend_from_slice(payload);
        }
        log.log(&format!(
            "[{name}] >>> HTTP {status} {path} ({} bytes)\n{extra}{}",
            payload.len(),
            shown
        ));
        if let Err(e) = stream.write_all(&resp).await {
            log.log(&format!("[{name}] write error: {e}"));
            return;
        }
        if !keep_alive {
            let _ = stream.shutdown().await;
            log.log(&format!("[{name}] closed (Connection: close)"));
            return;
        }
    }
}

/// End of the header block. FUT's ProtoHttp ends its last header with a
/// bare LF before the blank line (`Accept-Encoding: gzip\n\r\n`, seen live
/// 2026-12-03), so accept "\n\r\n" and "\n\n" as well as "\r\n\r\n".
fn head_end(buf: &[u8]) -> Option<usize> {
    let a = find(buf, b"\n\r\n").map(|i| i + 3);
    let b = find(buf, b"\n\n").map(|i| i + 2);
    match (a, b) {
        (Some(x), Some(y)) => Some(x.min(y)),
        (x, y) => x.or(y),
    }
}

fn find(h: &[u8], n: &[u8]) -> Option<usize> {
    h.windows(n.len()).position(|w| w == n)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fut_boot_routes_and_holds_gate_values() {
        let r = route("/fut/futBoot.xml?x=1").unwrap();
        let (ctype, body) = (r.ctype, r.body.as_str());
        assert_eq!(ctype, "text/xml");
        // minorVersion must match the installed fut_version ("1") and
        // futSubVersion must equal minorVersion for +0x120 to be set.
        assert!(body.contains("<minorVersion>1</minorVersion>"));
        assert!(body.contains("<futSubVersion>1</futSubVersion>"));
        assert!(body.contains("<futNotAvailable>0</futNotAvailable>"));
        assert!(body.contains("<cfgVersion>1</cfgVersion>"));
        // minorVersion is parsed before revision (the Language id is kept
        // only when futSubVersion == the already-parsed minorVersion).
        assert!(body.find("<minorVersion>").unwrap() < body.find("<revision>").unwrap());
        assert!(route("/nope").is_none());
    }

    #[test]
    fn header_end_accepts_protohttp_bare_lf() {
        let raw = b"GET /x HTTP/1.1\r\nAccept-Encoding: gzip\n\r\nBODY";
        assert_eq!(&raw[head_end(raw).unwrap()..], b"BODY");
        let std = b"GET /x HTTP/1.1\r\nHost: a\r\n\r\nB";
        assert_eq!(&std[head_end(std).unwrap()..], b"B");
        assert!(head_end(b"GET /x HTTP/1.1\r\nHost: a\r\n").is_none());
        let r = route("/futweb/ut/game/fifa13/phishing/trusteddevice?deviceId=1").unwrap();
        assert!(r.body.contains("\"trusted\":true"));
        let q = route("/futweb/ut/game/fifa13/phishing/question?deviceId=1").unwrap();
        assert!(q.body.contains("\"question\":1") && q.body.contains("\"attempts\":5"));
        assert_eq!(route("/futweb/ut/game/fifa13/phishing/validate?deviceId=1&answer=x").unwrap().body, "{}");
        assert!(route("/futweb/ut/delete/auth").is_some());
        assert_eq!(fut_user_actions(&[]).body, "{\"actions\":[]}");
        let file = std::env::temp_dir().join(format!("fut13-actions-{}.txt", std::process::id()));
        let file = file.to_str().unwrap();
        record_action(file, "INTRO_DONE").unwrap();
        record_action(file, "INTRO_DONE").unwrap();
        record_action(file, "bad name\n").unwrap();
        assert_eq!(stored_actions(file), ["INTRO_DONE"]);
        assert_eq!(fut_user_actions(&stored_actions(file)).body, "{\"actions\":[{\"actionType\":\"INTRO_DONE\"}]}");
        std::fs::remove_file(file).unwrap();
        let h = route("/futweb/ut/game/fifa13/user/historical").unwrap().body;
        assert!(h.contains("\"isReturningUser\":false") && h.contains("\"clubName\":\"FUT13 FC\""));
        assert_eq!(route("/futweb/ut/game/fifa13/match/reset").unwrap().body, "{\"reset\":false}");
        let st = route("/futweb/ut/game/fifa13/settings").unwrap().body;
        assert!(st.starts_with("{\"configs\":[{\"type\":\"maximumTradePileSize\",\"value\":30}"));
        assert_eq!(st.matches("\"type\"").count(), 4);
    }

    #[test]
    fn fut_auth_reply_matches_parser() {
        assert_eq!(utc_stamp(0), "1970-01-01T00:00:00+0000");
        assert_eq!(utc_stamp(1_796_317_140), "2026-12-03T16:59:00+0000");
        let b = route("/futweb/ut/auth").unwrap().body;
        assert!(b.contains("\"sid\":\"fut13-local-sid-0001\""));
        // serverTime digits sit at the offsets the parser reads
        let i = b.find("\"serverTime\":\"").unwrap() + 14;
        let t = &b[i..i + 19];
        for (o, n) in [(0, 4), (5, 2), (8, 2), (11, 2), (14, 2), (17, 2)] {
            assert!(t[o..o + n].chars().all(|c| c.is_ascii_digit()), "{t}");
        }
    }

    #[test]
    fn easw_login_headers_fit_the_parser() {
        for p in ["/easw/auth/v2/authentication", "/easw/auth/v2/authenticationNucleusPersona", "/easw/auth/extension"] {
            let r = route(p).unwrap();
            let get = |k: &str| r.headers.iter().find(|(n, _)| *n == k).map(|(_, v)| v.clone()).unwrap();
            assert!(!get("EASW-Token").is_empty() && get("EASW-Token").len() < 0x400);
            assert!(get("EASW-Session").len() < 0x44);
            assert!(get("EASW-Nucleus-Persona").parse::<i64>().is_ok());
            assert!(get("EASW-Userid").len() < 0x18);
            // the whole header block must fit the 0x300-byte 'htxt' buffer
            let block: usize = r.headers.iter().map(|(k, v)| k.len() + v.len() + 4).sum::<usize>() + 120;
            assert!(block < 0x300);
        }
    }
}
