//! OSDKSettings (component 0x08C9) data: settings groups -> views -> view
//! data, as the game looks them up by id.
//!
//! Ids and layout come from the decrypted image (tools/re/settingsmap.py,
//! re_notes/blaze_protocol.md "OSDKSettings"):
//! - groups: O_SG_LCKR NRAD QMSG SYSS TCKR USER
//! - views: MUPSET INV UGEN UACCT ULCKR
//! - view data: O_* ids (UACCT: O_SPAMEA O_SPAMPART; UGEN: O_FWD_EMAIL
//!   O_EGstat; MUPSET/INV: the matchup options)
//!
//! Rule (issue #2): the client dereferences lookups without null checks, so
//! every group carries every view and every view carries every data id.
//! Extra entries cost nothing; a missing one crashes the game.

use crate::tdf::{self, Writer};

pub const GROUPS: &[&str] =
    &["O_SG_LCKR", "O_SG_NRAD", "O_SG_QMSG", "O_SG_SYSS", "O_SG_TCKR", "O_SG_USER"];

pub const VIEWS: &[&str] = &["MUPSET", "INV", "UGEN", "UACCT", "ULCKR"];

/// (id, value). Values: "No" for the email/marketing opt-ins (the game's
/// own "Yes"/"No" strings at 0x3C9605C/60), "OSDK_ANY" (0x3C96064) for
/// matchup filters, "0" for counters/flags.
pub const VIEW_DATA: &[(&str, &str)] = &[
    ("O_SPAMEA", "No"),
    ("O_SPAMPART", "No"),
    ("O_FWD_EMAIL", "No"),
    ("O_EGstat", "0"),
    ("O_GeoOver", "0"),
    ("O_MYT", "OSDK_ANY"),
    ("O_OPT", "OSDK_ANY"),
    ("O_V_ROOM", "OSDK_ANY"),
    ("O_JS", "OSDK_ANY"),
    ("O_HM", "OSDK_ANY"),
    ("O_PR", "OSDK_ANY"),
    ("O_SS", "OSDK_ANY"),
    ("O_SD", "OSDK_ANY"),
    ("O_CP", "OSDK_ANY"),
    ("O_NT", "OSDK_ANY"),
    ("O_GEO", "OSDK_ANY"),
    ("O_RK", "OSDK_ANY"),
    ("O_MIN", "OSDK_ANY"),
    ("O_MAX", "OSDK_ANY"),
    ("O_DSR", "OSDK_ANY"),
    ("O_DNF", "OSDK_ANY"),
    ("O_GM", "OSDK_ANY"),
    ("O_LN", "OSDK_ANY"),
    ("O_HV", "OSDK_ANY"),
    ("O_PM", "OSDK_ANY"),
    ("O_MYPT", "OSDK_ANY"),
    ("O_OPPT", "OSDK_ANY"),
];

fn list_of_structs(w: &mut Writer, tag: &str, n: usize) {
    w.buf.extend_from_slice(&tdf::encode_tag(tag));
    w.buf.push(tdf::T_LIST);
    w.buf.push(tdf::T_STRUCT);
    w.varint(n as i64);
}

/// FetchSettingsGroupsResponse { LGRP list<SettingGroup{ID LSET LVWS}> }.
/// LSET is left out (element type unconfirmed). Views carry the values.
pub fn write_groups(w: &mut Writer) {
    list_of_structs(w, "LGRP", GROUPS.len());
    for g in GROUPS {
        w.str("ID", g);
        list_of_structs(w, "LVWS", VIEWS.len());
        for v in VIEWS {
            // SettingView { ID LVDS list<SettingViewData{DEFS HLAB ID TOGG VAL}> }
            w.str("ID", v);
            list_of_structs(w, "LVDS", VIEW_DATA.len());
            for (id, val) in VIEW_DATA {
                w.str("DEFS", val).str("HLAB", "").str("ID", id).int("TOGG", 0).str("VAL", val).struct_end();
            }
            w.struct_end();
        }
        w.struct_end();
    }
}
