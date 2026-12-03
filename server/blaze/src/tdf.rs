//! Blaze 3 TDF (tagged data format) encoding and decoding.
//!
//! Wire format, confirmed against FIFA 13's first redirector request
//! (re_notes/blaze_protocol.md):
//! - tag: 3 bytes, 4 chars of 6 bits each (char - 0x20), packed big-endian
//! - type byte: 0 int, 1 string, 2 blob, 3 struct, 4 list, 5 map,
//!   6 union, 7 int list, 8 pair, 9 triple, 0xA float
//! - int: varint (first byte: bit7 continue, bit6 sign, 6 value bits;
//!   then bit7 continue + 7 value bits per byte)
//! - string: varint length including the NUL terminator, then bytes
//! - struct: fields until a 0x00 terminator
//! - union: 1 key byte (0x7F = unset), then one tagged field if set

#![allow(dead_code)]

pub const T_INT: u8 = 0x0;
pub const T_STR: u8 = 0x1;
pub const T_BLOB: u8 = 0x2;
pub const T_STRUCT: u8 = 0x3;
pub const T_LIST: u8 = 0x4;
pub const T_MAP: u8 = 0x5;
pub const T_UNION: u8 = 0x6;
pub const T_INTLIST: u8 = 0x7;
pub const T_PAIR: u8 = 0x8;
pub const T_TRIPLE: u8 = 0x9;
pub const T_FLOAT: u8 = 0xA;

pub const UNION_UNSET: u8 = 0x7F;

pub fn encode_tag(tag: &str) -> [u8; 3] {
    let b = tag.as_bytes();
    let mut v: u32 = 0;
    for i in 0..4 {
        let c = if i < b.len() { (b[i].to_ascii_uppercase() - 0x20) & 0x3F } else { 0 };
        v |= (c as u32) << (18 - 6 * i);
    }
    [(v >> 16) as u8, (v >> 8) as u8, v as u8]
}

pub fn decode_tag(b: [u8; 3]) -> String {
    let v = ((b[0] as u32) << 16) | ((b[1] as u32) << 8) | b[2] as u32;
    let mut s = String::new();
    for i in 0..4 {
        let c = (v >> (18 - 6 * i)) & 0x3F;
        if c != 0 {
            s.push((c as u8 + 0x20) as char);
        }
    }
    s
}

// ---------------------------------------------------------------- writer

#[derive(Default)]
pub struct Writer {
    pub buf: Vec<u8>,
}

impl Writer {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn varint(&mut self, v: i64) {
        let neg = v < 0;
        let mut u = v.unsigned_abs();
        let mut first = (u & 0x3F) as u8;
        if neg {
            first |= 0x40;
        }
        u >>= 6;
        if u > 0 {
            first |= 0x80;
        }
        self.buf.push(first);
        while u > 0 {
            let mut b = (u & 0x7F) as u8;
            u >>= 7;
            if u > 0 {
                b |= 0x80;
            }
            self.buf.push(b);
        }
    }

    fn head(&mut self, tag: &str, ty: u8) {
        self.buf.extend_from_slice(&encode_tag(tag));
        self.buf.push(ty);
    }

    pub fn int(&mut self, tag: &str, v: i64) -> &mut Self {
        self.head(tag, T_INT);
        self.varint(v);
        self
    }

    pub fn str(&mut self, tag: &str, s: &str) -> &mut Self {
        self.head(tag, T_STR);
        self.raw_str(s);
        self
    }

    fn raw_str(&mut self, s: &str) {
        self.varint(s.len() as i64 + 1);
        self.buf.extend_from_slice(s.as_bytes());
        self.buf.push(0);
    }

    pub fn blob(&mut self, tag: &str, b: &[u8]) -> &mut Self {
        self.head(tag, T_BLOB);
        self.varint(b.len() as i64);
        self.buf.extend_from_slice(b);
        self
    }

    pub fn struct_start(&mut self, tag: &str) -> &mut Self {
        self.head(tag, T_STRUCT);
        self
    }

    pub fn struct_end(&mut self) -> &mut Self {
        self.buf.push(0);
        self
    }

    /// Union with a value: key byte, then the caller writes one tagged field
    /// (conventionally "VALU").
    pub fn union_start(&mut self, tag: &str, key: u8) -> &mut Self {
        self.head(tag, T_UNION);
        self.buf.push(key);
        self
    }

    pub fn union_unset(&mut self, tag: &str) -> &mut Self {
        self.head(tag, T_UNION);
        self.buf.push(UNION_UNSET);
        self
    }

    pub fn str_list(&mut self, tag: &str, items: &[&str]) -> &mut Self {
        self.head(tag, T_LIST);
        self.buf.push(T_STR);
        self.varint(items.len() as i64);
        for s in items {
            self.raw_str(s);
        }
        self
    }

    /// list<struct> of `len` elements: the caller writes each element's
    /// fields and ends it with `struct_end`.
    pub fn struct_list_start(&mut self, tag: &str, len: usize) -> &mut Self {
        self.head(tag, T_LIST);
        self.buf.push(T_STRUCT);
        self.varint(len as i64);
        self
    }

    /// A map with no entries.
    pub fn empty_map(&mut self, tag: &str, key: u8, value: u8) -> &mut Self {
        self.head(tag, T_MAP);
        self.buf.push(key);
        self.buf.push(value);
        self.varint(0);
        self
    }

    pub fn int_list_of(&mut self, tag: &str, items: &[i64]) -> &mut Self {
        self.head(tag, T_LIST);
        self.buf.push(T_INT);
        self.varint(items.len() as i64);
        for v in items {
            self.varint(*v);
        }
        self
    }

    pub fn str_map_owned(&mut self, tag: &str, items: &[(String, String)]) -> &mut Self {
        self.head(tag, T_MAP);
        self.buf.push(T_STR);
        self.buf.push(T_STR);
        self.varint(items.len() as i64);
        for (k, v) in items {
            self.raw_str(k);
            self.raw_str(v);
        }
        self
    }

    pub fn str_map(&mut self, tag: &str, items: &[(&str, &str)]) -> &mut Self {
        self.head(tag, T_MAP);
        self.buf.push(T_STR);
        self.buf.push(T_STR);
        self.varint(items.len() as i64);
        for (k, v) in items {
            self.raw_str(k);
            self.raw_str(v);
        }
        self
    }

    pub fn pair(&mut self, tag: &str, a: i64, b: i64) -> &mut Self {
        self.head(tag, T_PAIR);
        self.varint(a);
        self.varint(b);
        self
    }

    pub fn triple(&mut self, tag: &str, a: i64, b: i64, c: i64) -> &mut Self {
        self.head(tag, T_TRIPLE);
        self.varint(a);
        self.varint(b);
        self.varint(c);
        self
    }

    pub fn finish(self) -> Vec<u8> {
        self.buf
    }
}

// ---------------------------------------------------------------- decoder
// Generic decoder that renders any TDF body as an indented tree for logs.
// It never panics: on malformed data it stops and reports where.

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

type R<T> = Result<T, String>;

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    fn byte(&mut self) -> R<u8> {
        let b = *self.data.get(self.pos).ok_or_else(|| format!("eof at {}", self.pos))?;
        self.pos += 1;
        Ok(b)
    }

    fn peek(&self) -> Option<u8> {
        self.data.get(self.pos).copied()
    }

    fn take(&mut self, n: usize) -> R<&'a [u8]> {
        if self.pos + n > self.data.len() {
            return Err(format!("need {n} bytes at {}, have {}", self.pos, self.data.len() - self.pos));
        }
        let s = &self.data[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }

    pub fn varint(&mut self) -> R<i64> {
        let first = self.byte()?;
        let neg = first & 0x40 != 0;
        let mut v: u64 = (first & 0x3F) as u64;
        let mut shift = 6;
        let mut cont = first & 0x80 != 0;
        while cont {
            let b = self.byte()?;
            if shift < 64 {
                v |= ((b & 0x7F) as u64) << shift;
            }
            shift += 7;
            cont = b & 0x80 != 0;
        }
        Ok(if neg { -(v as i64) } else { v as i64 })
    }

    fn string(&mut self) -> R<String> {
        let n = self.varint()? as usize;
        let b = self.take(n)?;
        let b = b.strip_suffix(&[0]).unwrap_or(b);
        Ok(String::from_utf8_lossy(b).into_owned())
    }

    fn value(&mut self, ty: u8, depth: usize, out: &mut String) -> R<()> {
        let ind = "  ".repeat(depth);
        match ty {
            T_INT => out.push_str(&format!("{}\n", self.varint()?)),
            T_STR => out.push_str(&format!("{:?}\n", self.string()?)),
            T_BLOB => {
                let n = self.varint()? as usize;
                let b = self.take(n)?;
                out.push_str(&format!("blob[{n}] {}\n", hex(b)));
            }
            T_STRUCT => {
                out.push_str("{\n");
                self.fields(depth + 1, out, true)?;
                out.push_str(&format!("{ind}}}\n"));
            }
            T_LIST => {
                let sub = self.byte()?;
                let n = self.varint()?;
                out.push_str(&format!("list<{}>[{n}] [\n", type_name(sub)));
                for i in 0..n {
                    out.push_str(&format!("{ind}  [{i}] "));
                    self.value(sub, depth + 1, out)?;
                }
                out.push_str(&format!("{ind}]\n"));
            }
            T_MAP => {
                let kt = self.byte()?;
                let vt = self.byte()?;
                let n = self.varint()?;
                out.push_str(&format!("map<{},{}>[{n}] {{\n", type_name(kt), type_name(vt)));
                for _ in 0..n {
                    out.push_str(&format!("{ind}  key="));
                    self.value(kt, depth + 1, out)?;
                    out.push_str(&format!("{ind}  val="));
                    self.value(vt, depth + 1, out)?;
                }
                out.push_str(&format!("{ind}}}\n"));
            }
            T_UNION => {
                let key = self.byte()?;
                if key == UNION_UNSET {
                    out.push_str("union(unset)\n");
                } else {
                    out.push_str(&format!("union(key={key}) {{\n"));
                    self.field(depth + 1, out)?;
                    out.push_str(&format!("{ind}}}\n"));
                }
            }
            T_INTLIST => {
                let n = self.varint()?;
                let mut v = Vec::new();
                for _ in 0..n {
                    v.push(self.varint()?);
                }
                out.push_str(&format!("intlist {v:?}\n"));
            }
            T_PAIR => {
                let a = self.varint()?;
                let b = self.varint()?;
                out.push_str(&format!("pair({a}, {b})\n"));
            }
            T_TRIPLE => {
                let a = self.varint()?;
                let b = self.varint()?;
                let c = self.varint()?;
                out.push_str(&format!("triple({a}, {b}, {c})\n"));
            }
            T_FLOAT => {
                let b = self.take(4)?;
                out.push_str(&format!("{}\n", f32::from_be_bytes([b[0], b[1], b[2], b[3]])));
            }
            other => return Err(format!("unknown type 0x{other:02x} at {}", self.pos - 1)),
        }
        Ok(())
    }

    fn field(&mut self, depth: usize, out: &mut String) -> R<()> {
        let t = self.take(3)?;
        let tag = decode_tag([t[0], t[1], t[2]]);
        let ty = self.byte()?;
        out.push_str(&format!("{}{tag} ({}) = ", "  ".repeat(depth), type_name(ty)));
        self.value(ty, depth, out)
    }

    /// Fields until 0x00 (in a struct) or end of data (top level).
    fn fields(&mut self, depth: usize, out: &mut String, in_struct: bool) -> R<()> {
        // Blaze 3 structs may carry a leading 0x02 marker byte.
        if in_struct && self.peek() == Some(0x02) {
            self.pos += 1;
        }
        loop {
            match self.peek() {
                None if !in_struct => return Ok(()),
                None => return Err("eof inside struct".into()),
                Some(0) if in_struct => {
                    self.pos += 1;
                    return Ok(());
                }
                Some(_) => self.field(depth, out)?,
            }
        }
    }
}

/// Top-level field lookup helpers for reading requests.
impl<'a> Reader<'a> {
    /// Walk top-level fields; call f(tag, type, reader) positioned at the
    /// value. f returns true if it consumed the value, false to skip it.
    fn walk(&mut self, mut f: impl FnMut(&str, u8, &mut Reader<'a>) -> R<bool>) -> R<()> {
        while self.peek().is_some() {
            let t = self.take(3)?;
            let tag = decode_tag([t[0], t[1], t[2]]);
            let ty = self.byte()?;
            if !f(&tag, ty, self)? {
                let mut sink = String::new();
                self.value(ty, 0, &mut sink)?;
            }
        }
        Ok(())
    }
}

/// String field at top level, if present.
pub fn find_str(body: &[u8], want: &str) -> Option<String> {
    let mut out = None;
    let _ = Reader::new(body).walk(|tag, ty, r| {
        if tag == want && ty == T_STR && out.is_none() {
            out = Some(r.string()?);
            return Ok(true);
        }
        Ok(false)
    });
    out
}

/// Int field at top level, if present.
pub fn find_int(body: &[u8], want: &str) -> Option<i64> {
    let mut out = None;
    let _ = Reader::new(body).walk(|tag, ty, r| {
        if tag == want && ty == T_INT && out.is_none() {
            out = Some(r.varint()?);
            return Ok(true);
        }
        Ok(false)
    });
    out
}

/// list<int> field at top level (empty if absent).
pub fn find_int_list(body: &[u8], want: &str) -> Vec<i64> {
    let mut out = Vec::new();
    let _ = Reader::new(body).walk(|tag, ty, r| {
        if tag == want && ty == T_LIST {
            let sub = r.byte()?;
            let n = r.varint()?;
            for _ in 0..n {
                if sub == T_INT {
                    out.push(r.varint()?);
                } else {
                    let mut sink = String::new();
                    r.value(sub, 0, &mut sink)?;
                }
            }
            return Ok(true);
        }
        Ok(false)
    });
    out
}

/// list<string> field at top level (empty if absent).
pub fn find_str_list(body: &[u8], want: &str) -> Vec<String> {
    let mut out = Vec::new();
    let _ = Reader::new(body).walk(|tag, ty, r| {
        if tag == want && ty == T_LIST {
            let sub = r.byte()?;
            let n = r.varint()?;
            if sub != T_STR {
                let mut sink = String::new();
                for _ in 0..n {
                    r.value(sub, 0, &mut sink)?;
                }
                return Ok(true);
            }
            for _ in 0..n {
                out.push(r.string()?);
            }
            return Ok(true);
        }
        Ok(false)
    });
    out
}

/// Render a whole packet body as a readable tree; on error, include what was
/// decoded so far plus the error position.
pub fn pretty(body: &[u8]) -> String {
    let mut r = Reader::new(body);
    let mut out = String::new();
    if let Err(e) = r.fields(1, &mut out, false) {
        out.push_str(&format!("  !! decode stopped: {e}\n"));
    }
    out
}

pub fn type_name(t: u8) -> &'static str {
    match t {
        T_INT => "int",
        T_STR => "str",
        T_BLOB => "blob",
        T_STRUCT => "struct",
        T_LIST => "list",
        T_MAP => "map",
        T_UNION => "union",
        T_INTLIST => "intlist",
        T_PAIR => "pair",
        T_TRIPLE => "triple",
        T_FLOAT => "float",
        _ => "?",
    }
}

pub fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tag_roundtrip_matches_capture() {
        // From the live FIFA 13 capture: 8b 39 2b = "BSDK"
        assert_eq!(decode_tag([0x8b, 0x39, 0x2b]), "BSDK");
        assert_eq!(encode_tag("BSDK"), [0x8b, 0x39, 0x2b]);
        assert_eq!(decode_tag(encode_tag("IP")), "IP");
    }

    #[test]
    fn request_field_helpers() {
        let mut w = Writer::new();
        w.int("UID", 5).str("KEY", "FirstTimeFlag").str_list("LSID", &["A", "B"]);
        let b = w.finish();
        assert_eq!(find_str(&b, "KEY").as_deref(), Some("FirstTimeFlag"));
        assert_eq!(find_int(&b, "UID"), Some(5));
        assert_eq!(find_str_list(&b, "LSID"), vec!["A".to_string(), "B".to_string()]);
        assert_eq!(find_str(&b, "NOPE"), None);
    }

    #[test]
    fn varint_roundtrip() {
        for v in [0i64, 1, 63, 64, 127, 128, 10041, 2130706433, -1, -64, -100000] {
            let mut w = Writer::new();
            w.varint(v);
            let mut r = Reader::new(&w.buf);
            assert_eq!(r.varint().unwrap(), v, "value {v}");
        }
    }

    #[test]
    fn decodes_captured_redirector_request() {
        // Exact body of FIFA 13's first redirector request (after the 12-byte header).
        let body: Vec<u8> = "            8b392b01 0933 2e31392e332e3000 8b4a6d01 154a            616e203138203230313320 31383a31343a313900 8ecbb401 0746494641313300            8ecd30 0000 8f0b34 0004 8f3af501 0746            4946415043 00 8f697201 083132313737             303300 93392b01 09382e31382e332e30            00 96ed8001 0570726f6400 9b0a6406 7f            b2f8c000 93d5f2d60c ba1b6501 0d6669            66612d323031332d706300 c2c87401 08            57696e646f777300 c32be601 1273746 1            6e64617264536563757265 5f763300"
            .split_whitespace()
            .collect::<String>()
            .as_bytes()
            .chunks(2)
            .map(|c| u8::from_str_radix(std::str::from_utf8(c).unwrap(), 16).unwrap())
            .collect();
        let s = pretty(&body);
        assert!(!s.contains("!!"), "{s}");
        assert!(s.contains("BSDK (str) = \"3.19.3.0\""), "{s}");
        assert!(s.contains("\"standardSecure_v3\""), "{s}");
    }
}
