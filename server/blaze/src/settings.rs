//! OSDKSettings (component 0x08C9) data: settings groups -> views -> view
//! data, as the game looks them up by id.
//!
//! Ids and layout come from the decrypted image (tools/re/settingsmap.py,
//! re_notes/blaze_protocol.md "OSDKSettings"):
//! - groups: O_SG_LCKR NRAD QMSG SYSS TCKR USER
//! - views (server-sent): O_SG_USER -> UACCT, UGEN; O_SG_LCKR -> ULCKR
//! - client-owned, never sent: group MUPSET and its view INV (the client
//!   creates MUPSET itself; looked up with stgm->vtbl[0x14] like O_SG_*),
//!   and the 22 matchmaking settings in CLIENT_LOCAL
//!
//! Rule (issue #2): the client dereferences lookups without null checks, so
//! every id the code looks up must be present. But views are carved from a
//! fixed pool of 32 preallocated 0x120-byte blocks (pop at 0x0061BAC0, no
//! underflow check): sending every view in every group (30) exhausted it
//! and crashed at 0x0066F3B9. So views follow the real layout exactly;
//! group setting lists (LSET) stay complete (they passed live).

use crate::tdf::{self, Writer};

pub const GROUPS: &[&str] =
    &["O_SG_LCKR", "O_SG_NRAD", "O_SG_QMSG", "O_SG_SYSS", "O_SG_TCKR", "O_SG_USER"];

/// (group, view, [(setting id, value)]). Placement from the lookups:
/// UACCT/UGEN via O_SG_USER->vtbl[0x38] (0x0069EB88, 0x0068A613);
/// UACCT holds O_SPAMEA/O_SPAMPART (0x0069E9C0), UGEN holds
/// O_FWD_EMAIL/O_EGstat (0x006675E0, 0x0068A580); ULCKR is the locker view
/// with the O_L3_* filters. Values match each setting's type (integer
/// settings "0", string settings their default).
pub const VIEWS: &[(&str, &str, &[(&str, &str)])] = &[
    ("O_SG_USER", "UACCT", &[("O_SPAMEA", "0"), ("O_SPAMPART", "0")]),
    ("O_SG_USER", "UGEN", &[("O_FWD_EMAIL", crate::handlers::ACCOUNT_EMAIL), ("O_EGstat", "0")]),
    (
        "O_SG_LCKR",
        "ULCKR",
        &[("O_L3_FDWNLS", "0"), ("O_L3_FRATNG", "0"), ("O_L3_FUDATE", "0"), ("O_L3_FNAME", "0")],
    ),
];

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
    // Every other O_* id in fifa13.exe (ticker feeds, locker filters,
    // telemetry, news, clubs...): present so no lookup returns null.
    ("O_ARNA", "0"),
    ("O_CLUB_GAMEMODE", "0"),
    ("O_CLUB_MY_ID", "0"),
    ("O_L3_FDWNLS", "0"),
    ("O_L3_FNAME", "0"),
    ("O_L3_FRATNG", "0"),
    ("O_L3_FUDATE", "0"),
    ("O_OP_DND", "0"),
    ("O_OP_LAST_PT", "0"),
    ("O_PRS", "0"),
    ("O_RTP", "0"),
    ("O_SPNS", "0"),
    ("O_TELEMETRY", "0"),
    ("O_TF_AFL", "0"),
    ("O_TF_BUSCH", "0"),
    ("O_TF_CLUBS", "0"),
    ("O_TF_F1", "0"),
    ("O_TF_F_CONCAC", "0"),
    ("O_TF_F_CONFED", "0"),
    ("O_TF_F_CONMEB", "0"),
    ("O_TF_F_ENGLAN", "0"),
    ("O_TF_F_EN_FAC", "0"),
    ("O_TF_F_EN_LOW", "0"),
    ("O_TF_F_EN_WOR", "0"),
    ("O_TF_F_FRANCE", "0"),
    ("O_TF_F_FRIEND", "0"),
    ("O_TF_F_GERMAN", "0"),
    ("O_TF_F_HOLLAN", "0"),
    ("O_TF_F_ITALY", "0"),
    ("O_TF_F_MEXICO", "0"),
    ("O_TF_F_MLS", "0"),
    ("O_TF_F_SAMERI", "0"),
    ("O_TF_F_SCOTLA", "0"),
    ("O_TF_F_SC_LOW", "0"),
    ("O_TF_F_SPAIN", "0"),
    ("O_TF_F_WORLDC", "0"),
    ("O_TF_GAMES", "0"),
    ("O_TF_GOLF", "0"),
    ("O_TF_MLB", "0"),
    ("O_TF_NASCAR", "0"),
    ("O_TF_NBA", "0"),
    ("O_TF_NCAAFBAL", "0"),
    ("O_TF_NFL", "0"),
    ("O_TF_NHL", "0"),
    ("O_TF_NHRA", "0"),
    ("O_TF_N_FIFA", "0"),
    ("O_TF_N_GEN", "0"),
    ("O_TF_N_GOLF", "0"),
    ("O_TF_N_MLB", "0"),
    ("O_TF_N_NBA", "0"),
    ("O_TF_N_NBBALL", "0"),
    ("O_TF_N_NFBALL", "0"),
    ("O_TF_N_NFL", "0"),
    ("O_TF_N_NHL", "0"),
    ("O_TF_TRUCK", "0"),
    ("O_TF_TWITTER", "0"),
    ("O_TF_UEFA_CHA", "0"),
    ("O_TF_UEFA_CUP", "0"),
    ("O_TKfilter", "0"),
    ("O_TKfriend", "0"),
    ("O_TKsport", "0"),
    ("O_WO_NEWS", "0"),
];

/// Settings the client defines itself in the 'stng' subsystem (read from a
/// full-memory dump: 44 local objects, vtable 0x02F6C8F8, id inline at
/// +0x14, options object at +0x30). Redefining them from fetchSettings
/// clobbers their options: crash at 0x010A13D1 (O_GM->vtbl[0x80]() returned
/// 2), issue #2 round 7. Groups/views still reference them by id.
pub const CLIENT_LOCAL: &[&str] = &[
    "O_NT", "O_GEO", "O_JS", "O_HM", "O_SS", "O_SD", "O_PR", "O_CP", "O_MYPT", "O_OPPT", "O_HV",
    "O_PM", "O_MIN", "O_MAX", "O_DSR", "O_RK", "O_DNF", "O_GM", "O_LN", "O_MYT", "O_OPT", "O_ARNA",
];

/// Server-owned settings that must be *string* settings (LSST). Runtime
/// classes: LSST -> 0x6C-byte objects (ctor 0x00652BF0, vtable 0x2F6C2B0,
/// type tag [0x0C] = 0); LSIN -> 0x4C-byte objects (ctor 0x00652370,
/// vtable 0x2F6C150, tag 1). Evidence per id:
/// - O_FWD_EMAIL: account handler 0x006675E0 attaches an object at
///   setting+0x64 (0x00653160), only inside the 0x6C string class. As an
///   integer it read the neighbouring heap ("stat"): crash 0x0063591A.
/// - O_EGstat: its code calls a string-class method (0x00653xxx range).
/// All other server-owned ids stay integer until evidence says otherwise.
pub const STRING_SETTINGS: &[(&str, &str)] = &[
    ("O_FWD_EMAIL", crate::handlers::ACCOUNT_EMAIL),
    ("O_EGstat", "0"),
];

fn is_string(id: &str) -> bool {
    STRING_SETTINGS.iter().any(|(s, _)| *s == id)
}

fn server_owned() -> Vec<&'static str> {
    VIEW_DATA
        .iter()
        .map(|(id, _)| *id)
        .filter(|id| !CLIENT_LOCAL.contains(id) && !is_string(id))
        .collect()
}

fn list_of_structs(w: &mut Writer, tag: &str, n: usize) {
    w.buf.extend_from_slice(&tdf::encode_tag(tag));
    w.buf.push(tdf::T_LIST);
    w.buf.push(tdf::T_STRUCT);
    w.varint(n as i64);
}

/// FetchSettingsResponse { LSIN list<SettingInteger>, LSST list<SettingString> }.
/// Every server-owned id (all O_* ids except CLIENT_LOCAL) is an integer setting: the crash site at 0x0069EBAE sets a bool
/// on O_SPAMEA's setting object (vtbl+0x14), i.e. a toggle. Element types
/// confirmed from the vector vtables' type slot [7] (LSIN/LSST = 3, struct).
/// String-typed ids (STRING_SETTINGS) go in LSST instead, never both. MPVL (map, key/value types not
/// confirmed) is omitted.
pub fn write_settings(w: &mut Writer) {
    let ids = server_owned();
    list_of_structs(w, "LSIN", ids.len());
    for id in ids {
        // SettingInteger { DEF i32, HLAB, ID, LABL, LOCF bits, MPVL map, TOGG bits }
        w.int("DEF", 0)
            .str("HLAB", "")
            .str("ID", id)
            .str("LABL", id)
            .int("LOCF", 0)
            .int("TOGG", 0)
            .struct_end();
    }
    list_of_structs(w, "LSST", STRING_SETTINGS.len());
    for (id, def) in STRING_SETTINGS {
        // SettingString { DEF string, HLAB, ID, LABL, LOCF bits, TOGG bits }
        w.str("DEF", def).str("HLAB", "").str("ID", id).str("LABL", id).int("LOCF", 0).int("TOGG", 0).struct_end();
    }
}

/// FetchSettingsGroupsResponse { LGRP list<SettingGroup{ID LSET LVWS}> }.
/// LSET is list<string> (SettingGroup::mSettingList, vector type slot [7] = 1,
/// 12-byte TdfString elements): the ids of the settings in the group.
pub fn write_groups(w: &mut Writer) {
    list_of_structs(w, "LGRP", GROUPS.len());
    for g in GROUPS {
        w.str("ID", g);
        let ids: Vec<&str> = VIEW_DATA.iter().map(|(id, _)| *id).collect();
        w.str_list("LSET", &ids);
        let views: Vec<_> = VIEWS.iter().filter(|(grp, _, _)| grp == g).collect();
        list_of_structs(w, "LVWS", views.len());
        for (_, v, data) in views {
            // SettingView { ID LVDS list<SettingViewData{DEFS HLAB ID TOGG VAL}> }
            w.str("ID", v);
            list_of_structs(w, "LVDS", data.len());
            for (id, val) in data.iter() {
                w.str("DEFS", val).str("HLAB", "").str("ID", id).int("TOGG", 0).str("VAL", val).struct_end();
            }
            w.struct_end();
        }
        w.struct_end();
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn reply_sizes() {
        let mut g = crate::tdf::Writer::new();
        super::write_groups(&mut g);
        let mut s = crate::tdf::Writer::new();
        super::write_settings(&mut s);
        let ids = super::server_owned();
        assert!(!ids.contains(&"O_GM") && ids.contains(&"O_SPAMEA") && !ids.contains(&"O_FWD_EMAIL"));
        assert!(super::VIEWS.len() < 32, "view pool is 32 blocks");
        println!("{} server-owned settings; groups {} bytes, settings {} bytes", ids.len(), g.finish().len(), s.finish().len());
    }
}
