//! Read files out of EA's BIG4 archives in the player's own FIFA 13 install,
//! opened read-only. What is read stays in memory: nothing of EA's is shipped
//! or copied into the project. Python twin: `tools/re/bigfile.py`.

use std::collections::HashMap;
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::OnceLock;

const DEFAULT_GAME_DIR: &str = r"D:\FIFA 13\Game";

/// The game's folder, when the server runs inside the game.
static GAME_DIR: OnceLock<PathBuf> = OnceLock::new();

pub fn set_game_dir(dir: PathBuf) {
    let _ = GAME_DIR.set(dir);
}

/// The player's `FIFA 13\Game` folder: `FIFA13_GAME_DIR` if set, else the one
/// the server runs in, else the usual one on the development machine.
pub fn game_dir() -> PathBuf {
    std::env::var_os("FIFA13_GAME_DIR")
        .map(PathBuf::from)
        .or_else(|| GAME_DIR.get().cloned())
        .unwrap_or_else(|| DEFAULT_GAME_DIR.into())
}

/// The named entries of one archive, in order, unpacked if compressed.
pub fn read(path: &Path, names: &[&str]) -> Result<Vec<Vec<u8>>, String> {
    let fail = |e: std::io::Error| format!("{}: {e}", path.display());
    let mut file = File::open(path).map_err(fail)?;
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
    names
        .iter()
        .map(|&name| {
            let &(off, size) = slices.get(name).ok_or_else(|| format!("{name} not in the archive"))?;
            let mut buf = vec![0u8; size as usize];
            file.seek(SeekFrom::Start(off.into()))
                .and_then(|_| file.read_exact(&mut buf))
                .map_err(|e| format!("{name}: {e}"))?;
            unchunk(buf).map_err(|e| format!("{name}: {e}"))
        })
        .collect()
}

/// EA's `chunkzip`: a 40-byte header (total size at 12, chunk count at 20,
/// big-endian), then per chunk, after up to 32 bytes of padding, its packed
/// size, type 1 and a raw deflate stream. Other data is returned unchanged.
fn unchunk(data: Vec<u8>) -> Result<Vec<u8>, String> {
    if !data.starts_with(b"chunkzip") {
        return Ok(data);
    }
    let word = |at: usize| -> Option<usize> {
        Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize)
    };
    let total = word(12).ok_or("chunkzip header is truncated")?;
    let chunks = word(20).ok_or("chunkzip header is truncated")?;
    let mut out = Vec::with_capacity(total);
    let mut pos = 40;
    for n in 0..chunks {
        let (at, size) = (pos..=pos + 32)
            .find_map(|at| {
                let size = word(at)?;
                (word(at + 4)? == 1 && size > 0 && at + 8 + size <= data.len()).then_some((at + 8, size))
            })
            .ok_or_else(|| format!("chunk {n} not found"))?;
        let part = miniz_oxide::inflate::decompress_to_vec_with_limit(&data[at..at + size], total)
            .map_err(|e| format!("chunk {n}: {:?}", e.status))?;
        out.extend_from_slice(&part);
        pos = at + size;
    }
    if out.len() != total {
        return Err(format!("unpacked {} bytes, expected {total}", out.len()));
    }
    Ok(out)
}
