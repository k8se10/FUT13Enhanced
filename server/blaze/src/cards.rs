//! FUT's card catalogue, read at runtime from the player's own FIFA 13
//! install (`dlc/dlc_CardsDLL/dlc/cards0.big`, opened read-only). Nothing of
//! EA's is shipped or copied into the project.
//!
//! The archive is BIG4; the two entries used are a t3db database and its
//! XML schema, both stored uncompressed. Python twin: `tools/re/t3db.py`.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::PathBuf;
use std::sync::OnceLock;

const DEFAULT_GAME_DIR: &str = r"D:\FIFA 13\Game";
const BIG_PATH: &str = "dlc/dlc_CardsDLL/dlc/cards0.big";
const DB_ENTRY: &str = "data/db/cards_ng_db.db";
const META_ENTRY: &str = "data/db/cards_ng_db-meta.xml";

/// FIFA nation ids of the five first-run captains, in the order of the
/// client's captain switch (CardsDLL 0x100722B5): French, English,
/// Argentinian, German, Italian.
const CAPTAIN_NATIONS: [i64; 5] = [18, 14, 52, 21, 27];

/// Packs per captain. On selection the client picks id `3 * captain +
/// random(0..3)` and builds the squad from that entry (CardsDLL 0x100EAB42,
/// 0x100EC140), so the ids must be exactly 0..15.
const PACKS_PER_CAPTAIN: usize = 3;

/// The starting slot the practice auction fills. The intro squad screen's
/// script removes its player itself, and the client gives every `itemList`
/// player this slot's formation position (CardsDLL 0x100E8253, `push 0xa`).
/// The server must still fill it: the charity-match opponent comes from the
/// same packs, and the match preview (0x100A5FC0) crashes on an empty slot.
const AUCTION_SLOT: usize = 10;
const STRIKER: i64 = 25;

/// Preferred positions of a 4-4-2 starting eleven, then bench and reserves
/// (0 GK, 3 RB, 5 CB, 7 LB, 12 RM, 14 CM, 16 LM, 25 ST).
pub const SQUAD_SLOTS: [i64; 23] =
    [0, 3, 5, 5, 7, 12, 14, 14, 16, 25, 25, 0, 5, 3, 14, 14, 25, 12, 0, 5, 7, 16, 25];

pub struct Player {
    pub id: i64,
    /// Common name if the player has one, else surname.
    pub name: String,
    pub nation: i64,
    pub rating: i64,
    pub position: i64,
    pub team: i64,
    pub rare: i64,
    /// `attribute1` to `attribute6`: the six numbers on the card.
    pub attributes: [i64; 6],
}

pub struct CardDb {
    pub players: Vec<Player>,
    /// (card id, nation)
    pub managers: Vec<(i64, i64)>,
    /// The manager card with the lowest `value`, for new clubs.
    pub starter_manager: i64,
    pub balls: Vec<i64>,
    /// (card id, category: 2 home, 3 away, team id)
    pub kits: Vec<(i64, i64, i64)>,
    pub badges: Vec<i64>,
    pub stadiums: Vec<i64>,
}

static DB: OnceLock<Option<CardDb>> = OnceLock::new();

/// Load the catalogue once. `Err` explains why FUT card content can't be served.
pub fn init() -> Result<&'static CardDb, String> {
    let dir = std::env::var_os("FIFA13_GAME_DIR").map(PathBuf::from).unwrap_or_else(|| DEFAULT_GAME_DIR.into());
    let mut error = None;
    let db = DB.get_or_init(|| match load(dir.join(BIG_PATH)) {
        Ok(db) => Some(db),
        Err(e) => {
            error = Some(e);
            None
        }
    });
    db.as_ref().ok_or_else(|| error.unwrap_or_else(|| "card database not loaded".into()))
}

pub fn db() -> Option<&'static CardDb> {
    DB.get().and_then(Option::as_ref)
}

fn load(path: PathBuf) -> Result<CardDb, String> {
    let fail = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut file = File::open(&path).map_err(fail)?;
    let mut head = [0u8; 16];
    file.read_exact(&mut head).map_err(fail)?;
    if &head[..3] != b"BIG" {
        return Err(format!("{}: not a BIG archive", path.display()));
    }
    let count = u32::from_be_bytes(head[8..12].try_into().unwrap()) as usize;
    let mut table = Vec::new();
    (&mut file).take(count as u64 * 128).read_to_end(&mut table).map_err(fail)?;

    let mut slices = HashMap::new();
    let mut pos = 0;
    for _ in 0..count {
        let rec = table.get(pos..pos + 8).ok_or("BIG table is truncated")?;
        let off = u32::from_be_bytes(rec[..4].try_into().unwrap());
        let size = u32::from_be_bytes(rec[4..].try_into().unwrap());
        let len = table[pos + 8..].iter().position(|&b| b == 0).ok_or("BIG name unterminated")?;
        let name = String::from_utf8_lossy(&table[pos + 8..pos + 8 + len]).into_owned();
        slices.insert(name, (off, size));
        pos += 8 + len + 1;
    }
    let mut entry = |name: &str| -> Result<Vec<u8>, String> {
        let &(off, size) = slices.get(name).ok_or_else(|| format!("{name} not in the archive"))?;
        let mut buf = vec![0u8; size as usize];
        file.seek(SeekFrom::Start(off.into())).and_then(|_| file.read_exact(&mut buf)).map_err(|e| format!("{name}: {e}"))?;
        Ok(buf)
    };
    let db = entry(DB_ENTRY)?;
    let meta = entry(META_ENTRY)?;
    parse(&db, &String::from_utf8_lossy(&meta))
}

struct Table {
    name: String,
    /// field short name -> (name, range low)
    fields: HashMap<String, (String, i64)>,
}

fn attr<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    let start = line.find(&format!(" {name}=\""))? + name.len() + 3;
    let len = line[start..].find('"')?;
    Some(&line[start..start + len])
}

/// Table short name -> schema, from the XML shipped beside the database.
fn parse_meta(xml: &str) -> HashMap<String, Table> {
    let mut tables = HashMap::new();
    let mut current: Option<(String, Table)> = None;
    for line in xml.lines().map(str::trim) {
        if line.starts_with("<table ") {
            if let (Some(name), Some(short)) = (attr(line, "name"), attr(line, "shortname")) {
                current = Some((short.into(), Table { name: name.into(), fields: HashMap::new() }));
            }
        } else if line.starts_with("<field ") {
            if let (Some((_, t)), Some(name), Some(short)) = (&mut current, attr(line, "name"), attr(line, "shortname")) {
                let low = attr(line, "rangelow").and_then(|v| v.parse().ok()).unwrap_or(0);
                t.fields.insert(short.into(), (name.into(), low));
            }
        } else if line.starts_with("</table>")
            && let Some((short, t)) = current.take()
        {
            tables.insert(short, t);
        }
    }
    tables
}

fn le32(d: &[u8], at: usize) -> Result<usize, String> {
    d.get(at..at + 4).map(|b| u32::from_le_bytes(b.try_into().unwrap()) as usize).ok_or_else(|| "database truncated".into())
}

/// Bit-packed little-endian unsigned integer inside a record.
fn bits(rec: &[u8], bit: usize, depth: usize) -> u64 {
    (0..depth).fold(0, |v, i| {
        let at = bit + i;
        let set = rec.get(at / 8).is_some_and(|b| b >> (at % 8) & 1 != 0);
        v | (u64::from(set) << i)
    })
}

struct Located<const N: usize> {
    /// (bit offset, bit depth, range low) of each wanted column
    columns: [(usize, usize, i64); N],
    first: usize,
    rec_size: usize,
    valid: usize,
}

fn locate<const N: usize>(db: &[u8], meta: &HashMap<String, Table>, name: &str, want: [&str; N]) -> Result<Located<N>, String> {
    let count = le32(db, 16)?;
    let base = 24 + count * 8 + 4;
    for i in 0..count {
        let short = db.get(24 + i * 8..28 + i * 8).ok_or("database truncated")?;
        let Some(table) = meta.get(&*String::from_utf8_lossy(short)).filter(|t| t.name == name) else { continue };
        let at = base + le32(db, 28 + i * 8)?;
        let rec_size = le32(db, at + 4)?;
        let valid = le32(db, at + 16)? >> 16;
        let n_fields = *db.get(at + 24).ok_or("database truncated")? as usize;

        let mut columns = [None; N];
        for f in 0..n_fields {
            let pos = at + 36 + f * 16;
            let short = db.get(pos + 8..pos + 12).ok_or("database truncated")?;
            let Some((field, low)) = table.fields.get(&*String::from_utf8_lossy(short)) else { continue };
            if let Some(slot) = want.iter().position(|w| w == field) {
                columns[slot] = Some((le32(db, pos + 4)?, le32(db, pos + 12)?, *low));
            }
        }
        if let Some(missing) = columns.iter().position(Option::is_none) {
            return Err(format!("{name} has no column {}", want[missing]));
        }
        let first = at + 36 + n_fields * 16;
        return Ok(Located { columns: columns.map(Option::unwrap), first, rec_size, valid });
    }
    Err(format!("table {name} not found"))
}

fn record<'a, const N: usize>(db: &'a [u8], t: &Located<N>, r: usize) -> Result<&'a [u8], String> {
    db.get(t.first + r * t.rec_size..t.first + (r + 1) * t.rec_size).ok_or_else(|| "database truncated".into())
}

/// The integer columns `want` of every record of table `name`.
fn rows<const N: usize>(db: &[u8], meta: &HashMap<String, Table>, name: &str, want: [&str; N]) -> Result<Vec<[i64; N]>, String> {
    let t = locate(db, meta, name, want)?;
    (0..t.valid)
        .map(|r| {
            let rec = record(db, &t, r)?;
            Ok(t.columns.map(|(bit, depth, low)| bits(rec, bit, depth) as i64 + low))
        })
        .collect()
}

/// The compressed-string columns `want` of every record. A record holds an
/// offset into the block after the records: a Huffman tree (4 bytes a node:
/// child, leaf for each bit; the tree ends where the first string starts),
/// then each string as a length byte and bits, most significant first.
/// The decoded bytes are UTF-8.
fn strings<const N: usize>(db: &[u8], meta: &HashMap<String, Table>, name: &str, want: [&str; N]) -> Result<Vec<[String; N]>, String> {
    let t = locate(db, meta, name, want)?;
    let block = t.first + t.valid * t.rec_size;
    let mut offsets = Vec::with_capacity(t.valid);
    for r in 0..t.valid {
        let rec = record(db, &t, r)?;
        offsets.push(t.columns.map(|(bit, _, _)| le32(rec, bit / 8).map_or(-1, |v| v as u32 as i32 as i64)));
    }
    let tree_len = offsets.iter().flatten().copied().filter(|&o| o >= 0).min().unwrap_or(0) as usize;
    let tree = db.get(block..block + tree_len).ok_or("string block truncated")?;
    let decode = |off: i64| -> Result<String, String> {
        if off < 0 {
            return Ok(String::new());
        }
        let mut at = block + off as usize;
        let len = *db.get(at).ok_or("string truncated")? as usize;
        let mut out = Vec::with_capacity(len);
        let mut node = 0usize;
        while out.len() < len {
            at += 1;
            let byte = *db.get(at).ok_or("string truncated")?;
            for b in (0..8).rev() {
                let pair = node * 4 + 2 * usize::from(byte >> b & 1);
                let &[child, leaf] = tree.get(pair..pair + 2).ok_or("bad string tree")? else { unreachable!() };
                if child == 0 {
                    out.push(leaf);
                    node = 0;
                    if out.len() == len {
                        break;
                    }
                } else {
                    node = usize::from(child);
                }
            }
        }
        Ok(String::from_utf8_lossy(&out).into_owned())
    };
    offsets.into_iter().map(|row| {
        let mut out: [String; N] = std::array::from_fn(|_| String::new());
        for (slot, off) in out.iter_mut().zip(row) {
            *slot = decode(off)?;
        }
        Ok(out)
    }).collect()
}

fn parse(db: &[u8], meta_xml: &str) -> Result<CardDb, String> {
    if !db.starts_with(b"DB\x00\x08") {
        return Err("not a t3db database".into());
    }
    let meta = parse_meta(meta_xml);
    let ids = |table: &str| -> Result<Vec<i64>, String> {
        Ok(rows(db, &meta, table, ["carddbid"])?.into_iter().map(|[id]| id).collect())
    };
    let names = strings(db, &meta, "fcc_playercards", ["lastname", "commonname"])?;
    let cheapest_manager = rows(db, &meta, "managercards", ["carddbid", "value"])?
        .into_iter()
        .min_by_key(|&[id, value]| (value, id))
        .map_or(0, |[id, _]| id);
    let columns = [
        "carddbid", "nation", "rating", "preferredposition", "teamid", "rare", "attribute1", "attribute2", "attribute3",
        "attribute4", "attribute5", "attribute6",
    ];
    let out = CardDb {
        players: rows(db, &meta, "fcc_playercards", columns)?
            .into_iter()
            .zip(names)
            .map(|([id, nation, rating, position, team, rare, a1, a2, a3, a4, a5, a6], [last, common])| {
                let name = if common.is_empty() { last } else { common };
                Player { id, name, nation, rating, position, team, rare, attributes: [a1, a2, a3, a4, a5, a6] }
            })
            .collect(),
        starter_manager: cheapest_manager,
        managers: rows(db, &meta, "managercards", ["carddbid", "nation"])?.into_iter().map(|[id, n]| (id, n)).collect(),
        balls: ids("fcc_balls")?,
        kits: rows(db, &meta, "fcc_kitcards", ["carddbid", "category", "teamid"])?.into_iter().map(|[id, c, t]| (id, c, t)).collect(),
        badges: ids("fcc_badgecards")?,
        stadiums: ids("fcc_stadium")?,
    };
    if out.players.is_empty() || out.managers.is_empty() || out.balls.is_empty() || out.kit_pair().is_none() || out.badges.len() < 2 || out.stadiums.is_empty() {
        return Err("card database is missing a card type".into());
    }
    Ok(out)
}

/// 0 goalkeeper, 1 defender, 2 midfielder, 3 attacker.
fn line(position: i64) -> u8 {
    match position {
        0 => 0,
        1..=8 => 1,
        9..=19 => 2,
        _ => 3,
    }
}

pub struct CaptainPack {
    pub squad: [i64; 23],
    /// Strikers offered in the practice auction.
    pub auction: [i64; 10],
    pub captain: i64,
    pub manager: i64,
    /// The user's squad takes entry 0 and the opponent's entry 1; both take
    /// the rest (CardsDLL 0x100E7E0B). So: badge, opponent badge, home kit,
    /// away kit, stadium, ball.
    pub actives: [i64; 6],
}

impl CardDb {
    /// The first home kit that has an away kit for the same team.
    pub fn kit_pair(&self) -> Option<(i64, i64)> {
        self.kits.iter().filter(|k| k.1 == 2).find_map(|home| {
            let away = self.kits.iter().find(|k| k.1 == 3 && k.2 == home.2)?;
            Some((home.0, away.0))
        })
    }

    /// A first-run squad: the nation's best player as captain, and silver
    /// players (65-74) of that nation around them, best fit per position.
    /// Teammates in `avoid` are passed over, so variants differ.
    pub fn captain_pack(&self, nation: i64, avoid: &[i64]) -> CaptainPack {
        let captain = self
            .players
            .iter()
            .filter(|p| p.nation == nation)
            .max_by_key(|p| (p.rating, -p.id))
            .unwrap_or(&self.players[0]);
        let mut squad = [0i64; 23];
        let captain_slot = SQUAD_SLOTS
            .iter()
            .enumerate()
            .position(|(i, &s)| i != AUCTION_SLOT && s == captain.position)
            .or_else(|| SQUAD_SLOTS.iter().position(|&s| line(s) == line(captain.position)))
            .unwrap_or(9);
        squad[captain_slot] = captain.id;

        for (slot, &want) in SQUAD_SLOTS.iter().enumerate() {
            if squad[slot] != 0 {
                continue;
            }
            // Lowest key wins: own nation, then silver, then position fit.
            let pick = self
                .players
                .iter()
                .filter(|p| !squad.contains(&p.id) && !avoid.contains(&p.id))
                .min_by_key(|p| {
                    let fit = if p.position == want { 0 } else if line(p.position) == line(want) { 1 } else { 2 };
                    (p.nation != nation, !(65..75).contains(&p.rating), fit, -p.rating, p.id)
                });
            squad[slot] = pick.map_or(captain.id, |p| p.id);
        }
        let manager = self.managers.iter().find(|m| m.1 == nation).unwrap_or(&self.managers[0]).0;
        let (home, away) = self.kit_pair().unwrap_or_default();
        let actives = [self.badges[0], self.badges[1], home, away, self.stadiums[0], self.balls[0]];

        // Ten silver strikers, own nation first, none already in the squad.
        let mut strikers: Vec<&Player> = self.players.iter().filter(|p| p.position == STRIKER && !squad.contains(&p.id)).collect();
        strikers.sort_by_key(|p| (!(65..75).contains(&p.rating), p.nation != nation, -p.rating, p.id));
        let mut auction = [captain.id; 10];
        for (slot, p) in auction.iter_mut().zip(strikers) {
            *slot = p.id;
        }
        CaptainPack { squad, auction, captain: captain.id, manager, actives }
    }

    /// `loc/PC/icebreaker.<LANG>.xml`, parsed by CardsDLL 0x10155E60 /
    /// 0x10155D10: `message_set target="fut-locstrings"` holding
    /// `locstring id=...` elements. The captain names are the server's.
    pub fn icebreaker_strings(&self) -> String {
        let escape = |s: &str| s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        let entries: String = CAPTAIN_NATIONS
            .iter()
            .enumerate()
            .map(|(i, &nation)| {
                let captain = self.captain_pack(nation, &[]).captain;
                let name = self.players.iter().find(|p| p.id == captain).map_or("Captain", |p| &p.name);
                format!("<locstring id=\"FUT_IB_CAPTAINNAME_{i}\">{}</locstring>", escape(name))
            })
            .collect();
        loc_file(&entries)
    }

    /// `packs/icebreaker/icebreakerpacklist.json`, parsed by CardsDLL
    /// 0x10159F40 / 0x10159AB0. Card ids resolve as `id & 0xFFFFFF` in the
    /// client's own database (0x1005660E). Array lengths are the parser's
    /// capacities: squad 23, squadActives 6, kicktakers 6, itemList and the
    /// price lists 10.
    pub fn icebreaker_pack_list(&self) -> String {
        let list = |v: &[i64]| v.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        let mut used = Vec::new();
        let packs: Vec<String> = (0..CAPTAIN_NATIONS.len() * PACKS_PER_CAPTAIN)
            .map(|id| {
                let (captain, variant) = (id / PACKS_PER_CAPTAIN, id % PACKS_PER_CAPTAIN);
                if variant == 0 {
                    used.clear();
                }
                let p = self.captain_pack(CAPTAIN_NATIONS[captain], &used);
                used.extend(p.squad.iter().filter(|&&card| card != p.captain));
                let kicktakers: Vec<i64> = p.squad[5..11].to_vec();
                format!(
                    "{{\"id\":{id},\"image\":1,\"formation\":\"f442\",\"manager\":{},\"squad\":[{}],\"squadActives\":[{}],\"kicktakers\":[{}],\"itemList\":[{}],\"bidPrices\":[{}],\"buyoutPrices\":[{}]}}",
                    p.manager,
                    list(&p.squad),
                    list(&p.actives),
                    list(&kicktakers),
                    list(&p.auction),
                    list(&[150; 10]),
                    list(&[300; 10]),
                )
            })
            .collect();
        format!("{{\"packList\":[{}]}}", packs.join(","))
    }
}

/// A FUT server text file around `entries`.
pub fn loc_file(entries: &str) -> String {
    format!("<?xml version=\"1.0\" encoding=\"utf-8\"?><message_set target=\"fut-locstrings\">{entries}</message_set>")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fake() -> CardDb {
        let players = (1..=200)
            .map(|id| Player { id, name: format!("P&{id}"), nation: CAPTAIN_NATIONS[(id % 5) as usize], rating: if id <= 5 { 90 } else { 70 }, position: SQUAD_SLOTS[(id % 23) as usize], team: 1, rare: 0, attributes: [70; 6] })
            .collect();
        CardDb { players, managers: vec![(1000001, 14)], starter_manager: 1000001, balls: vec![8120001], kits: vec![(6300000, 2, 241), (6400000, 3, 241)], badges: vec![6000000, 6000001], stadiums: vec![6200000] }
    }

    #[test]
    fn captain_pack_fills_every_slot_with_distinct_players() {
        let db = fake();
        for nation in CAPTAIN_NATIONS {
            let p = db.captain_pack(nation, &[]);
            let mut ids = p.squad.to_vec();
            ids.sort_unstable();
            ids.dedup();
            assert_eq!(ids.len(), 23);
            assert!(!ids.contains(&0) && ids.contains(&p.captain));
            assert_ne!(p.squad[AUCTION_SLOT], p.captain);
            for id in p.auction {
                assert!(!p.squad.contains(&id));
                assert_eq!(db.players.iter().find(|c| c.id == id).unwrap().position, STRIKER);
            }
            assert_eq!(p.actives[2..4], [6300000, 6400000]);
        }
        let xml = db.icebreaker_strings();
        assert!(xml.contains("<locstring id=\"FUT_IB_CAPTAINNAME_4\">P&amp;"));
        let json = db.icebreaker_pack_list();
        assert_eq!(json.matches("\"formation\":\"f442\"").count(), 15);
        for id in 0..15 {
            assert!(json.contains(&format!("{{\"id\":{id},")), "no pack {id}");
        }
    }

    #[test]
    fn meta_and_bit_fields_parse() {
        let meta = parse_meta("<table name=\"t\" shortname=\"abcd\">\n<field name=\"carddbid\" shortname=\"wxyz\" rangelow=\"-1\" />\n</table>");
        assert_eq!(meta["abcd"].fields["wxyz"], ("carddbid".to_string(), -1));
        assert_eq!(bits(&[0b1011_0000, 0b0000_0001], 4, 5), 0b11011);
    }

    /// Runs against the real install when there is one.
    #[test]
    fn reads_the_installed_card_database() {
        let path = PathBuf::from(DEFAULT_GAME_DIR).join(BIG_PATH);
        if !path.exists() {
            return;
        }
        let db = load(path).unwrap();
        assert_eq!(db.players.len(), 11048);
        let club = crate::club::Club::new(&db, "Test", "TST", 1);
        assert!(club.players[..22].iter().all(|&c| db.players.iter().any(|p| p.id == c && p.rating < 65)));
        assert_ne!(club.manager, 0);
        let argentina = db.captain_pack(52, &[]);
        let second = db.captain_pack(52, &argentina.squad.iter().copied().filter(|&c| c != 158023).collect::<Vec<_>>());
        assert!(second.captain == 158023 && second.squad != argentina.squad && !second.squad.contains(&0));
        assert_eq!(argentina.actives[..4], [6000000, 6000001, 6300000, 6400000]);
        assert!(argentina.auction.iter().all(|&id| {
            db.players.iter().any(|p| p.id == id && p.position == STRIKER && (65..75).contains(&p.rating))
        }));
        assert_eq!(argentina.captain, 158023);
        assert!(db.icebreaker_strings().contains("FUT_IB_CAPTAINNAME_2\">Messi<"));
        assert!(db.icebreaker_strings().contains("FUT_IB_CAPTAINNAME_0\">Ribéry<"));
        assert!(!argentina.squad.contains(&0));
    }
}
