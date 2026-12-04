//! Persistent user settings (Util::userSettingsSave / Load / LoadAll).
//!
//! Stored as one `key<TAB>hex(value)` line per setting in
//! server/data/user_settings.txt. Values are hex-encoded so any
//! bytes the game stores (tabs, newlines) round-trip exactly.

use std::collections::BTreeMap;
use std::sync::Mutex;

const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../data/user_settings.txt");

static SETTINGS: Mutex<Option<BTreeMap<String, String>>> = Mutex::new(None);

fn load_file() -> BTreeMap<String, String> {
    let mut map = BTreeMap::new();
    if let Ok(text) = std::fs::read_to_string(PATH) {
        for line in text.lines() {
            if let Some((k, hexv)) = line.split_once('\t') {
                if let Some(bytes) = unhex(hexv) {
                    map.insert(k.to_string(), String::from_utf8_lossy(&bytes).into_owned());
                }
            }
        }
    }
    map
}

fn save_file(map: &BTreeMap<String, String>) -> std::io::Result<()> {
    if let Some(dir) = std::path::Path::new(PATH).parent() {
        std::fs::create_dir_all(dir)?;
    }
    let mut out = String::new();
    for (k, v) in map {
        out.push_str(k);
        out.push('\t');
        out.push_str(&v.bytes().map(|b| format!("{b:02x}")).collect::<String>());
        out.push('\n');
    }
    let tmp = format!("{PATH}.tmp");
    std::fs::write(&tmp, out)?;
    std::fs::rename(tmp, PATH)
}

fn unhex(s: &str) -> Option<Vec<u8>> {
    if s.len() % 2 != 0 {
        return None;
    }
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok()).collect()
}

fn with<R>(f: impl FnOnce(&mut BTreeMap<String, String>) -> R) -> R {
    let mut g = SETTINGS.lock().unwrap();
    let map = g.get_or_insert_with(load_file);
    f(map)
}

pub fn get(key: &str) -> Option<String> {
    with(|m| m.get(key).cloned())
}

pub fn set(key: &str, value: &str) -> std::io::Result<()> {
    with(|m| {
        m.insert(key.to_string(), value.to_string());
        save_file(m)
    })
}

pub fn all() -> Vec<(String, String)> {
    with(|m| m.iter().map(|(k, v)| (k.clone(), v.clone())).collect())
}
