//! EA SPORTS Football Club (the game calls it EASW): the web calls under
//! the `OSDK_EASW_*` URLs, after the login in http.rs. The XML elements are
//! the ones the game's parsers look up (re_notes/easfc.md). The game starts
//! with no Football Club credits, accomplishments or unlocks.

use crate::handlers::PERSONA_NAME;
use crate::http::Reply;

const AVATAR: &str = "http://127.0.0.1/easw/gf";
/// Milliseconds before the next presence event: after, and at the latest.
/// The game reads these as milliseconds: with 300 and 600 it posted about
/// every 0.6 s (live 2026-12-03).
const POLL_AFTER: u32 = 300_000;
const POLL_BEFORE: u32 = 600_000;

fn xml(body: String) -> Option<Reply> {
    Some(Reply {
        ctype: "text/xml",
        headers: vec![],
        body: format!("<?xml version=\"1.0\" encoding=\"UTF-8\"?>{body}"),
    })
}

/// A reply the game does not read.
fn accepted() -> Option<Reply> {
    Some(Reply { ctype: "text/xml", headers: vec![], body: String::new() })
}

/// Reply to an EASW call, or None for anything else.
pub fn route(method: &str, path: &str) -> Option<Reply> {
    let path = path.split('?').next().unwrap_or(path);
    let rest = path
        .strip_prefix("/easw/req/")
        .or_else(|| path.strip_prefix("/easw/event/"))?;
    let last = rest.rsplit('/').next()?;
    // `.../sku/<id>;full` and the like carry the view after a semicolon.
    let view = last.split_once(';').map(|(_, v)| v);
    match (method, view, last) {
        // Parser 0x006B80B0.
        ("GET", None, "configuration") => xml(format!(
            "<sku_config><gameplay_triggers></gameplay_triggers><game_avatar><head_silhouette>{AVATAR}/head_silhouette.png</head_silhouette><body_silhouette>{AVATAR}/body_silhouette.png</body_silhouette></game_avatar><notification default_poll_interval=\"300\"/><buffer_accomplishments>false</buffer_accomplishments></sku_config>"
        )),
        // Parser 0x006DE560.
        ("GET", Some("full"), _) => xml(format!(
            "<persona_game_full><handle>{PERSONA_NAME}</handle><credits>0</credits><cumulative_credits>0</cumulative_credits><avatar><headshot>{AVATAR}/headshot.png</headshot><bodyshot>{AVATAR}/bodyshot.png</bodyshot></avatar><available_accomps></available_accomps><unlocked_items></unlocked_items></persona_game_full>"
        )),
        // Parser 0x006B9520.
        ("GET", Some("summary"), _) => xml(format!(
            "<persona_game_summary><handle>{PERSONA_NAME}</handle><avatar><headshot>{AVATAR}/headshot.png</headshot><bodyshot>{AVATAR}/bodyshot.png</bodyshot><head_silhouette>{AVATAR}/head_silhouette.png</head_silhouette><body_silhouette>{AVATAR}/body_silhouette.png</body_silhouette></avatar><credits>0</credits><cumulative_credits>0</cumulative_credits></persona_game_summary>"
        )),
        // Parser 0x006B9400.
        ("POST", None, "event") => xml(format!(
            "<feed xmlns:c=\"http://xmlns.easw.easports.com/control\"><c:control nextPresenceEventUpdateBestAfter=\"{POLL_AFTER}\" nextPresenceEventUpdateBestBefore=\"{POLL_BEFORE}\"/></feed>"
        )),
        // Parser 0x00708B90.
        ("POST", None, "match_results" | "accomplishments") => {
            xml("<widget-full><meta-data><credit-award>0</credit-award></meta-data></widget-full>".to_string())
        }
        // Parser 0x006DEA70.
        ("GET", None, "unlocked") => xml("<item_list-summary></item_list-summary>".to_string()),
        // No parser: the game reads no reply body.
        ("POST", None, "buddies" | "online_stats" | "bio") => accepted(),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_live_call_is_answered() {
        for (method, path) in [
            ("GET", "/easw/req/sku/395A0001/configuration"),
            ("GET", "/easw/req/personas/1000001/sku/395A0001;full"),
            ("POST", "/easw/req/personas/1000001/sku/395A0001/match_results"),
            ("POST", "/easw/req/personas/1000001/sku/395A0001/online_stats"),
            ("POST", "/easw/req/personas/1000001/buddies"),
            ("POST", "/easw/event/personas/1000001/sku/395A0001/event"),
        ] {
            assert!(route(method, path).is_some(), "{method} {path}");
        }
        assert!(route("GET", "/easw/req/unknown").is_none());
        assert!(route("GET", "/futweb/ut/auth").is_none());
    }
}
