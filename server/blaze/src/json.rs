//! A small JSON reader for the game's request bodies. It accepts what the
//! client sends; anything malformed gives `None`.

#[derive(Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Arr(Vec<Value>),
    Obj(Vec<(String, Value)>),
}

/// Deeper nesting than any request has; stops runaway recursion.
const MAX_DEPTH: usize = 16;

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Obj(fields) => fields.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }

    pub fn int(&self) -> Option<i64> {
        match self {
            Value::Num(n) => Some(*n as i64),
            _ => None,
        }
    }

    pub fn str(&self) -> Option<&str> {
        match self {
            Value::Str(s) => Some(s),
            _ => None,
        }
    }

    pub fn items(&self) -> &[Value] {
        match self {
            Value::Arr(v) => v,
            _ => &[],
        }
    }
}

pub fn parse(text: &str) -> Option<Value> {
    let mut rest = text.trim_start();
    let value = value(&mut rest, 0)?;
    rest.trim().is_empty().then_some(value)
}

fn eat(rest: &mut &str, c: char) -> bool {
    let t = rest.trim_start();
    match t.strip_prefix(c) {
        Some(after) => {
            *rest = after;
            true
        }
        None => false,
    }
}

fn value(rest: &mut &str, depth: usize) -> Option<Value> {
    if depth > MAX_DEPTH {
        return None;
    }
    *rest = rest.trim_start();
    if eat(rest, '{') {
        let mut fields = Vec::new();
        while !eat(rest, '}') {
            let key = string(rest)?;
            if !eat(rest, ':') {
                return None;
            }
            fields.push((key, value(rest, depth + 1)?));
            if !eat(rest, ',') {
                return eat(rest, '}').then_some(Value::Obj(fields));
            }
        }
        return Some(Value::Obj(fields));
    }
    if eat(rest, '[') {
        let mut items = Vec::new();
        while !eat(rest, ']') {
            items.push(value(rest, depth + 1)?);
            if !eat(rest, ',') {
                return eat(rest, ']').then_some(Value::Arr(items));
            }
        }
        return Some(Value::Arr(items));
    }
    if rest.starts_with('"') {
        return string(rest).map(Value::Str);
    }
    for (word, v) in [("true", Value::Bool(true)), ("false", Value::Bool(false)), ("null", Value::Null)] {
        if let Some(after) = rest.strip_prefix(word) {
            *rest = after;
            return Some(v);
        }
    }
    let end = rest.find(|c: char| !(c.is_ascii_digit() || "+-.eE".contains(c))).unwrap_or(rest.len());
    let number = rest[..end].parse().ok()?;
    *rest = &rest[end..];
    Some(Value::Num(number))
}

fn string(rest: &mut &str) -> Option<String> {
    *rest = rest.trim_start();
    let mut chars = rest.strip_prefix('"')?.char_indices();
    let mut out = String::new();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => {
                *rest = &rest[i + 2..];
                return Some(out);
            }
            '\\' => match chars.next()?.1 {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                'u' => {
                    let hex: String = (0..4).filter_map(|_| chars.next().map(|(_, c)| c)).collect();
                    out.push(char::from_u32(u32::from_str_radix(&hex, 16).ok()?).unwrap_or('?'));
                }
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_nested_requests() {
        let v = parse("{\"a\":[{\"id\":7,\"s\":\"x\\\"y\"}],\"b\":true, \"c\":null}").unwrap();
        assert_eq!(v.get("a").unwrap().items()[0].get("id").unwrap().int(), Some(7));
        assert_eq!(v.get("a").unwrap().items()[0].get("s").unwrap().str(), Some("x\"y"));
        assert_eq!(v.get("b"), Some(&Value::Bool(true)));
        for bad in ["{", "{\"a\"}", "[1,", "\"open", "{} extra", ""] {
            assert!(parse(bad).is_none(), "{bad}");
        }
        assert!(parse(&"[".repeat(100)).is_none());
    }
}
