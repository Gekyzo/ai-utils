use std::collections::BTreeMap;

use crate::color;

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Null,
    Bool(bool),
    Number(u64),
    String(String),
    List(Vec<Value>),
    Map(BTreeMap<String, Value>),
    OrderedMap(Vec<(String, Value)>),
}

impl Value {
    pub fn get(&self, key: &str) -> Option<&Value> {
        match self {
            Value::Map(map) => map.get(key),
            Value::OrderedMap(items) => items.iter().find(|(k, _)| k == key).map(|(_, v)| v),
            _ => None,
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        match self {
            Value::String(s) => Some(s),
            _ => None,
        }
    }
    pub fn as_list(&self) -> Option<&[Value]> {
        match self {
            Value::List(items) => Some(items),
            _ => None,
        }
    }
}

pub fn map(pairs: impl IntoIterator<Item = (impl Into<String>, Value)>) -> Value {
    Value::Map(pairs.into_iter().map(|(k, v)| (k.into(), v)).collect())
}
pub fn string(value: impl Into<String>) -> Value {
    Value::String(value.into())
}
pub fn strings(values: impl IntoIterator<Item = String>) -> Value {
    Value::List(values.into_iter().map(string).collect())
}
pub fn optional(value: Option<impl Into<String>>) -> Value {
    value.map(string).unwrap_or(Value::Null)
}

fn quoted(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn json(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(v) => v.to_string(),
        Value::Number(v) => v.to_string(),
        Value::String(v) => quoted(v),
        Value::List(items) => format!("[{}]", items.iter().map(json).collect::<Vec<_>>().join(",")),
        Value::Map(items) => format!(
            "{{{}}}",
            items
                .iter()
                .map(|(k, v)| format!("{}:{}", quoted(k), json(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
        Value::OrderedMap(items) => format!(
            "{{{}}}",
            items
                .iter()
                .map(|(k, v)| format!("{}:{}", quoted(k), json(v)))
                .collect::<Vec<_>>()
                .join(",")
        ),
    }
}

fn yaml_scalar(s: &str) -> String {
    if s.is_empty()
        || s.trim() != s
        || matches!(
            s.to_ascii_lowercase().as_str(),
            "null" | "true" | "false" | "yes" | "no" | "on" | "off" | ".nan" | ".inf" | "~"
        )
        || s.starts_with([
            '-', '?', ':', '#', '[', ']', '{', '}', '!', '&', '*', '|', '>', '@', '`', '"', '\'',
            '%',
        ])
        || s.contains([':', '#'])
        || s.chars().any(char::is_control)
        || s.parse::<f64>().is_ok()
    {
        quoted(s)
    } else {
        s.to_string()
    }
}

fn yaml_lines(
    value: &Value,
    depth: usize,
    out: &mut String,
    colored: bool,
    entry: bool,
    warning: bool,
) {
    let indent = "  ".repeat(depth);
    match value {
        Value::Map(items) => {
            yaml_map_lines(items.iter(), depth, out, colored, entry, warning, false)
        }
        Value::OrderedMap(items) => yaml_map_lines(
            items.iter().map(|(k, v)| (k, v)),
            depth,
            out,
            colored,
            entry,
            warning,
            false,
        ),
        Value::List(items) => {
            for item in items {
                match item {
                    Value::Map(m) if !m.is_empty() => {
                        yaml_map_lines(m.iter(), depth + 1, out, colored, entry, warning, true);
                    }
                    Value::OrderedMap(m) if !m.is_empty() => {
                        yaml_map_lines(
                            m.iter().map(|(k, v)| (k, v)),
                            depth + 1,
                            out,
                            colored,
                            entry,
                            warning,
                            true,
                        );
                    }
                    Value::List(l) if !l.is_empty() => {
                        out.push_str(&indent);
                        out.push('-');
                        out.push('\n');
                        yaml_lines(item, depth + 1, out, colored, false, warning);
                    }
                    _ => {
                        out.push_str(&indent);
                        out.push('-');
                        out.push(' ');
                        out.push_str(&color::muted(&yaml_inline(item), colored && warning));
                        out.push('\n');
                    }
                }
            }
        }
        _ => {
            out.push_str(&indent);
            out.push_str(&color::muted(&yaml_inline(value), colored && warning));
            out.push('\n');
        }
    }
}

fn yaml_map_lines<'a>(
    items: impl Iterator<Item = (&'a String, &'a Value)>,
    depth: usize,
    out: &mut String,
    colored: bool,
    entry: bool,
    warning: bool,
    list_item: bool,
) {
    let indent = "  ".repeat(depth);
    let list_indent = "  ".repeat(depth.saturating_sub(1));
    let mut first = true;
    for (key, item) in items {
        if list_item && first {
            out.push_str(&list_indent);
            out.push_str("- ");
        } else {
            out.push_str(&indent);
        }
        first = false;
        out.push_str(&yaml_scalar(key));
        out.push(':');
        match item {
            Value::Map(m) if !m.is_empty() => {
                out.push('\n');
                yaml_lines(item, depth + 1, out, colored, false, warning);
            }
            Value::OrderedMap(m) if !m.is_empty() => {
                out.push('\n');
                yaml_lines(item, depth + 1, out, colored, false, warning);
            }
            Value::List(l) if !l.is_empty() => {
                out.push('\n');
                yaml_lines(
                    item,
                    depth + 1,
                    out,
                    colored,
                    key == "entries",
                    warning || depth == 0 && key == "warnings",
                );
            }
            _ => {
                out.push(' ');
                let scalar = yaml_inline(item);
                if depth == 0
                    && key == "complete"
                    && let Value::Bool(v) = item
                {
                    out.push_str(&color::complete(*v, colored));
                } else if entry && key == "kind" {
                    out.push_str(&color::kind(&scalar, colored));
                } else if entry && key == "description" {
                    out.push_str(&color::muted(&scalar, colored));
                } else if warning
                    || depth == 0 && matches!(key.as_str(), "root" | "schema_version" | "warnings")
                {
                    out.push_str(&color::muted(&scalar, colored));
                } else {
                    out.push_str(&scalar);
                }
                out.push('\n');
            }
        }
    }
}
fn yaml_inline(value: &Value) -> String {
    match value {
        Value::Null => "null".into(),
        Value::Bool(v) => v.to_string(),
        Value::Number(v) => v.to_string(),
        Value::String(v) => yaml_scalar(v),
        Value::List(v) if v.is_empty() => "[]".into(),
        Value::Map(v) if v.is_empty() => "{}".into(),
        Value::OrderedMap(v) if v.is_empty() => "{}".into(),
        _ => unreachable!(),
    }
}
pub fn yaml(value: &Value) -> String {
    yaml_with_color(value, false)
}
pub fn yaml_with_color(value: &Value, colored: bool) -> String {
    let mut out = String::new();
    yaml_lines(value, 0, &mut out, colored, false, false);
    out
}

// Small strict JSON reader for package.json; output uses the same Value type.
pub fn parse_json(input: &str) -> Result<Value, String> {
    let mut p = Parser {
        input: input.as_bytes(),
        pos: 0,
    };
    let value = p.value()?;
    p.ws();
    if p.pos != p.input.len() {
        return Err("trailing JSON data".into());
    }
    Ok(value)
}
struct Parser<'a> {
    input: &'a [u8],
    pos: usize,
}
impl Parser<'_> {
    fn ws(&mut self) {
        while self
            .input
            .get(self.pos)
            .is_some_and(|b| b.is_ascii_whitespace())
        {
            self.pos += 1;
        }
    }
    fn take(&mut self, b: u8) -> bool {
        self.ws();
        if self.input.get(self.pos) == Some(&b) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn value(&mut self) -> Result<Value, String> {
        self.ws();
        match self.input.get(self.pos).copied() {
            Some(b'"') => Ok(string(self.string()?)),
            Some(b'{') => {
                self.pos += 1;
                let mut m = BTreeMap::new();
                if self.take(b'}') {
                    return Ok(Value::Map(m));
                }
                loop {
                    let k = self.string()?;
                    if !self.take(b':') {
                        return Err("expected colon".into());
                    }
                    if m.insert(k, self.value()?).is_some() {
                        return Err("duplicate JSON key".into());
                    }
                    if self.take(b'}') {
                        break;
                    }
                    if !self.take(b',') {
                        return Err("expected comma".into());
                    }
                }
                Ok(Value::Map(m))
            }
            Some(b'[') => {
                self.pos += 1;
                let mut v = Vec::new();
                if self.take(b']') {
                    return Ok(Value::List(v));
                }
                loop {
                    v.push(self.value()?);
                    if self.take(b']') {
                        break;
                    }
                    if !self.take(b',') {
                        return Err("expected comma".into());
                    }
                }
                Ok(Value::List(v))
            }
            Some(b't') if self.word(b"true") => Ok(Value::Bool(true)),
            Some(b'f') if self.word(b"false") => Ok(Value::Bool(false)),
            Some(b'n') if self.word(b"null") => Ok(Value::Null),
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => Err("invalid JSON value".into()),
        }
    }
    fn number(&mut self) -> Result<Value, String> {
        let start = self.pos;
        if self.input.get(self.pos) == Some(&b'-') {
            self.pos += 1;
        }
        match self.input.get(self.pos) {
            Some(b'0') => self.pos += 1,
            Some(b'1'..=b'9') => {
                self.pos += 1;
                while self.input.get(self.pos).is_some_and(u8::is_ascii_digit) {
                    self.pos += 1;
                }
            }
            _ => return Err("invalid number".into()),
        }
        if self.input.get(self.pos) == Some(&b'.') {
            self.pos += 1;
            if !self.input.get(self.pos).is_some_and(u8::is_ascii_digit) {
                return Err("invalid number".into());
            }
            while self.input.get(self.pos).is_some_and(u8::is_ascii_digit) {
                self.pos += 1;
            }
        }
        if matches!(self.input.get(self.pos), Some(b'e' | b'E')) {
            self.pos += 1;
            if matches!(self.input.get(self.pos), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            if !self.input.get(self.pos).is_some_and(u8::is_ascii_digit) {
                return Err("invalid number".into());
            }
            while self.input.get(self.pos).is_some_and(u8::is_ascii_digit) {
                self.pos += 1;
            }
        }
        Ok(string(
            std::str::from_utf8(&self.input[start..self.pos]).map_err(|_| "invalid number")?,
        ))
    }
    fn word(&mut self, word: &[u8]) -> bool {
        if self.input.get(self.pos..self.pos + word.len()) == Some(word) {
            self.pos += word.len();
            true
        } else {
            false
        }
    }
    fn string(&mut self) -> Result<String, String> {
        self.ws();
        if self.input.get(self.pos) != Some(&b'"') {
            return Err("expected string".into());
        }
        let start = self.pos;
        self.pos += 1;
        let mut escaped = false;
        while let Some(&b) = self.input.get(self.pos) {
            self.pos += 1;
            if b == b'"' && !escaped {
                let raw = std::str::from_utf8(&self.input[start..self.pos])
                    .map_err(|_| "invalid UTF-8 string")?;
                return decode_json_string(raw);
            }
            if b < 0x20 {
                return Err("control character in string".into());
            }
            escaped = b == b'\\' && !escaped;
        }
        Err("unterminated string".into())
    }
}
fn decode_json_string(raw: &str) -> Result<String, String> {
    let mut out = String::new();
    let mut chars = raw[1..raw.len() - 1].chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next().ok_or("invalid escape")? {
            '"' => out.push('"'),
            '\\' => out.push('\\'),
            '/' => out.push('/'),
            'b' => out.push('\u{8}'),
            'f' => out.push('\u{c}'),
            'n' => out.push('\n'),
            'r' => out.push('\r'),
            't' => out.push('\t'),
            'u' => {
                let mut hex = String::new();
                for _ in 0..4 {
                    hex.push(chars.next().ok_or("short Unicode escape")?);
                }
                let code = u16::from_str_radix(&hex, 16).map_err(|_| "invalid Unicode escape")?;
                if (0xD800..=0xDBFF).contains(&code) {
                    if chars.next() != Some('\\') || chars.next() != Some('u') {
                        return Err("missing low surrogate".into());
                    }
                    let mut low = String::new();
                    for _ in 0..4 {
                        low.push(chars.next().ok_or("short low surrogate")?);
                    }
                    let lo = u16::from_str_radix(&low, 16).map_err(|_| "invalid low surrogate")?;
                    if !(0xDC00..=0xDFFF).contains(&lo) {
                        return Err("invalid low surrogate".into());
                    }
                    out.push(
                        char::from_u32(
                            0x10000 + ((code as u32 - 0xD800) << 10) + lo as u32 - 0xDC00,
                        )
                        .ok_or("invalid codepoint")?,
                    );
                } else {
                    out.push(char::from_u32(code as u32).ok_or("invalid surrogate")?);
                }
            }
            _ => return Err("invalid escape".into()),
        }
    }
    Ok(out)
}
