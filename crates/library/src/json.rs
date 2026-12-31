use std::collections::BTreeMap;
use std::fmt;

const MAX_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    Str(String),
    Array(Vec<Json>),
    Object(BTreeMap<String, Json>),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JsonError {
    pub message: String,
    pub offset: usize,
}

impl JsonError {
    fn new(message: impl Into<String>, offset: usize) -> Self {
        Self {
            message: message.into(),
            offset,
        }
    }
}

impl fmt::Display for JsonError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at byte {}", self.message, self.offset)
    }
}

impl std::error::Error for JsonError {}

impl Json {
    pub fn parse(input: &str) -> Result<Self, JsonError> {
        let mut parser = Parser {
            bytes: input.as_bytes(),
            pos: 0,
            depth: 0,
        };
        parser.skip_ws();
        let value = parser.parse_value()?;
        parser.skip_ws();
        if parser.pos != parser.bytes.len() {
            return Err(JsonError::new("unexpected trailing data", parser.pos));
        }
        Ok(value)
    }

    pub fn to_json_string(&self) -> String {
        let mut out = String::new();
        self.write_into(&mut out, false, 0);
        out
    }

    pub fn to_json_pretty(&self) -> String {
        let mut out = String::new();
        self.write_into(&mut out, true, 0);
        out
    }

    pub fn as_bool(&self) -> Option<bool> {
        match self {
            Self::Bool(b) => Some(*b),
            _ => None,
        }
    }

    pub fn as_i64(&self) -> Option<i64> {
        match self {
            Self::Int(n) => Some(*n),
            Self::Float(f) if f.is_finite() && f.fract() == 0.0 => {
                if *f >= i64::MIN as f64 && *f < (i64::MAX as f64) {
                    Some(*f as i64)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    pub fn as_f64(&self) -> Option<f64> {
        match self {
            Self::Int(n) => Some(*n as f64),
            Self::Float(f) if f.is_finite() => Some(*f),
            _ => None,
        }
    }

    pub fn as_str(&self) -> Option<&str> {
        match self {
            Self::Str(s) => Some(s.as_str()),
            _ => None,
        }
    }

    pub fn as_array(&self) -> Option<&[Json]> {
        match self {
            Self::Array(items) => Some(items.as_slice()),
            _ => None,
        }
    }

    pub fn as_object(&self) -> Option<&BTreeMap<String, Json>> {
        match self {
            Self::Object(map) => Some(map),
            _ => None,
        }
    }

    pub fn get(&self, key: &str) -> Option<&Json> {
        self.as_object()?.get(key)
    }

    fn write_into(&self, out: &mut String, pretty: bool, indent: usize) {
        match self {
            Self::Null => out.push_str("null"),
            Self::Bool(true) => out.push_str("true"),
            Self::Bool(false) => out.push_str("false"),
            Self::Int(n) => out.push_str(&n.to_string()),
            Self::Float(f) => {
                if f.is_finite() {
                    out.push_str(&format_f64(*f));
                } else {
                    out.push_str("null");
                }
            }
            Self::Str(s) => write_escaped_string(s, out),
            Self::Array(items) => {
                if items.is_empty() {
                    out.push_str("[]");
                    return;
                }
                out.push('[');
                if pretty {
                    out.push('\n');
                }
                for (i, item) in items.iter().enumerate() {
                    if pretty {
                        push_indent(out, indent + 1);
                    }
                    item.write_into(out, pretty, indent + 1);
                    if i + 1 < items.len() {
                        out.push(',');
                    }
                    if pretty {
                        out.push('\n');
                    }
                }
                if pretty {
                    push_indent(out, indent);
                }
                out.push(']');
            }
            Self::Object(map) => {
                if map.is_empty() {
                    out.push_str("{}");
                    return;
                }
                out.push('{');
                if pretty {
                    out.push('\n');
                }
                for (i, (k, v)) in map.iter().enumerate() {
                    if pretty {
                        push_indent(out, indent + 1);
                    }
                    write_escaped_string(k, out);
                    if pretty {
                        out.push_str(": ");
                    } else {
                        out.push(':');
                    }
                    v.write_into(out, pretty, indent + 1);
                    if i + 1 < map.len() {
                        out.push(',');
                    }
                    if pretty {
                        out.push('\n');
                    }
                }
                if pretty {
                    push_indent(out, indent);
                }
                out.push('}');
            }
        }
    }
}

fn push_indent(out: &mut String, level: usize) {
    for _ in 0..level {
        out.push_str("  ");
    }
}

fn format_f64(f: f64) -> String {
    if f == 0.0 {
        return "0".to_string();
    }
    let s = f.to_string();
    if s.contains('.') || s.contains('e') || s.contains('E') {
        s
    } else {
        format!("{s}.0")
    }
}

fn write_escaped_string(s: &str, out: &mut String) {
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\u{08}' => out.push_str("\\b"),
            '\u{0C}' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                use std::fmt::Write;
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
}

struct Parser<'a> {
    bytes: &'a [u8],
    pos: usize,
    depth: usize,
}

impl<'a> Parser<'a> {
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<u8> {
        let b = self.bytes.get(self.pos).copied()?;
        self.pos += 1;
        Some(b)
    }

    fn skip_ws(&mut self) {
        while let Some(b) = self.peek() {
            if matches!(b, b' ' | b'\t' | b'\r' | b'\n') {
                self.pos += 1;
            } else {
                break;
            }
        }
    }

    fn expect_literal(&mut self, lit: &[u8]) -> Result<(), JsonError> {
        let start = self.pos;
        if self.bytes.get(start..start + lit.len()) == Some(lit) {
            self.pos += lit.len();
            Ok(())
        } else {
            Err(JsonError::new("invalid literal", start))
        }
    }

    fn parse_value(&mut self) -> Result<Json, JsonError> {
        self.skip_ws();
        match self.peek() {
            Some(b'n') => {
                self.expect_literal(b"null")?;
                Ok(Json::Null)
            }
            Some(b't') => {
                self.expect_literal(b"true")?;
                Ok(Json::Bool(true))
            }
            Some(b'f') => {
                self.expect_literal(b"false")?;
                Ok(Json::Bool(false))
            }
            Some(b'"') => self.parse_string().map(Json::Str),
            Some(b'[') => self.parse_array(),
            Some(b'{') => self.parse_object(),
            Some(b'-' | b'0'..=b'9') => self.parse_number(),
            Some(_) => Err(JsonError::new("unexpected character", self.pos)),
            None => Err(JsonError::new("unexpected end of input", self.pos)),
        }
    }

    fn enter_container(&mut self) -> Result<(), JsonError> {
        if self.depth >= MAX_DEPTH {
            return Err(JsonError::new("nesting depth exceeded", self.pos));
        }
        self.depth += 1;
        Ok(())
    }

    fn parse_array(&mut self) -> Result<Json, JsonError> {
        self.enter_container()?;
        self.pos += 1; // '['
        let mut items = Vec::new();
        self.skip_ws();
        if self.peek() == Some(b']') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(Json::Array(items));
        }
        loop {
            let val = self.parse_value()?;
            items.push(val);
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b']') => {
                    self.depth -= 1;
                    return Ok(Json::Array(items));
                }
                _ => return Err(JsonError::new("expected ',' or ']'", self.pos)),
            }
        }
    }

    fn parse_object(&mut self) -> Result<Json, JsonError> {
        self.enter_container()?;
        self.pos += 1; // '{'
        let mut map = BTreeMap::new();
        self.skip_ws();
        if self.peek() == Some(b'}') {
            self.pos += 1;
            self.depth -= 1;
            return Ok(Json::Object(map));
        }
        loop {
            self.skip_ws();
            if self.peek() != Some(b'"') {
                return Err(JsonError::new("expected string key", self.pos));
            }
            let key = self.parse_string()?;
            self.skip_ws();
            if self.next() != Some(b':') {
                return Err(JsonError::new("expected ':'", self.pos));
            }
            let val = self.parse_value()?;
            map.insert(key, val);
            self.skip_ws();
            match self.next() {
                Some(b',') => continue,
                Some(b'}') => {
                    self.depth -= 1;
                    return Ok(Json::Object(map));
                }
                _ => return Err(JsonError::new("expected ',' or '}'", self.pos)),
            }
        }
    }

    fn parse_string(&mut self) -> Result<String, JsonError> {
        self.pos += 1; // opening '"'
        let mut out = String::new();
        let mut chunk_start = self.pos;

        while let Some(b) = self.peek() {
            match b {
                b'"' => {
                    let s = std::str::from_utf8(&self.bytes[chunk_start..self.pos])
                        .map_err(|_| JsonError::new("invalid UTF-8 in string", chunk_start))?;
                    out.push_str(s);
                    self.pos += 1;
                    return Ok(out);
                }
                b'\\' => {
                    let s = std::str::from_utf8(&self.bytes[chunk_start..self.pos])
                        .map_err(|_| JsonError::new("invalid UTF-8 in string", chunk_start))?;
                    out.push_str(s);
                    self.pos += 1; // skip '\'
                    let esc = self
                        .next()
                        .ok_or_else(|| JsonError::new("unterminated escape", self.pos))?;
                    match esc {
                        b'"' => out.push('"'),
                        b'\\' => out.push('\\'),
                        b'/' => out.push('/'),
                        b'b' => out.push('\u{08}'),
                        b'f' => out.push('\u{0C}'),
                        b'n' => out.push('\n'),
                        b'r' => out.push('\r'),
                        b't' => out.push('\t'),
                        b'u' => {
                            let ch = self.parse_unicode_escape()?;
                            out.push(ch);
                        }
                        _ => return Err(JsonError::new("invalid escape sequence", self.pos)),
                    }
                    chunk_start = self.pos;
                }
                c if c < 0x20 => {
                    return Err(JsonError::new("unescaped control character", self.pos));
                }
                _ => {
                    self.pos += 1;
                }
            }
        }

        Err(JsonError::new("unterminated string", self.pos))
    }

    fn parse_hex4(&mut self) -> Result<u16, JsonError> {
        let start = self.pos;
        let slice = self
            .bytes
            .get(start..start + 4)
            .ok_or_else(|| JsonError::new("short \\u escape", start))?;
        let mut val: u16 = 0;
        for &b in slice {
            let d = match b {
                b'0'..=b'9' => (b - b'0') as u16,
                b'a'..=b'f' => (b - b'a' + 10) as u16,
                b'A'..=b'F' => (b - b'A' + 10) as u16,
                _ => return Err(JsonError::new("invalid hex digit in \\u escape", start)),
            };
            val = (val << 4) | d;
        }
        self.pos += 4;
        Ok(val)
    }

    fn parse_unicode_escape(&mut self) -> Result<char, JsonError> {
        let err_pos = self.pos;
        let first = self.parse_hex4()?;
        if (0xD800..=0xDBFF).contains(&first) {
            if self.bytes.get(self.pos..self.pos + 2) != Some(b"\\u") {
                return Err(JsonError::new("missing low surrogate", self.pos));
            }
            self.pos += 2;
            let second = self.parse_hex4()?;
            if !(0xDC00..=0xDFFF).contains(&second) {
                return Err(JsonError::new("invalid low surrogate", err_pos));
            }
            let code = 0x10000 + (((first - 0xD800) as u32) << 10) + ((second - 0xDC00) as u32);
            char::from_u32(code).ok_or_else(|| JsonError::new("invalid code point", err_pos))
        } else if (0xDC00..=0xDFFF).contains(&first) {
            Err(JsonError::new("unexpected low surrogate", err_pos))
        } else {
            char::from_u32(first as u32)
                .ok_or_else(|| JsonError::new("invalid code point", err_pos))
        }
    }

    fn parse_number(&mut self) -> Result<Json, JsonError> {
        let start = self.pos;
        let mut is_float = false;

        if self.peek() == Some(b'-') {
            self.pos += 1;
        }
        match self.peek() {
            Some(b'0') => {
                self.pos += 1;
            }
            Some(b'1'..=b'9') => {
                while matches!(self.peek(), Some(b'0'..=b'9')) {
                    self.pos += 1;
                }
            }
            _ => return Err(JsonError::new("invalid number", start)),
        }
        if self.peek() == Some(b'.') {
            is_float = true;
            self.pos += 1;
            let frac_start = self.pos;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            if self.pos == frac_start {
                return Err(JsonError::new("missing fraction digits", start));
            }
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            is_float = true;
            self.pos += 1;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.pos += 1;
            }
            let exp_start = self.pos;
            while matches!(self.peek(), Some(b'0'..=b'9')) {
                self.pos += 1;
            }
            if self.pos == exp_start {
                return Err(JsonError::new("missing exponent digits", start));
            }
        }

        let slice = std::str::from_utf8(&self.bytes[start..self.pos])
            .map_err(|_| JsonError::new("invalid number", start))?;
        if !is_float && let Ok(n) = slice.parse::<i64>() {
            return Ok(Json::Int(n));
        }
        let f = slice
            .parse::<f64>()
            .map_err(|_| JsonError::new("invalid number", start))?;
        if !f.is_finite() {
            return Err(JsonError::new("number out of range", start));
        }
        Ok(Json::Float(f))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trip_primitives_and_containers() {
        let raw = r#"{
            "null": null,
            "bool_t": true,
            "bool_f": false,
            "int": 42,
            "neg_int": -1234567890123,
            "float": 1.5,
            "exp": 1.25e2,
            "arr": [1, "two", false, null],
            "nested": {"a": 1, "b": []}
        }"#;
        let parsed = Json::parse(raw).expect("valid json");
        assert_eq!(parsed.get("null"), Some(&Json::Null));
        assert_eq!(parsed.get("bool_t").and_then(Json::as_bool), Some(true));
        assert_eq!(parsed.get("bool_f").and_then(Json::as_bool), Some(false));
        assert_eq!(parsed.get("int").and_then(Json::as_i64), Some(42));
        assert_eq!(
            parsed.get("neg_int").and_then(Json::as_i64),
            Some(-1_234_567_890_123)
        );
        assert_eq!(parsed.get("float").and_then(Json::as_f64), Some(1.5));
        assert_eq!(parsed.get("exp").and_then(Json::as_f64), Some(125.0));

        let compact = parsed.to_json_string();
        let pretty = parsed.to_json_pretty();
        assert_eq!(Json::parse(&compact).expect("compact reparses"), parsed);
        assert_eq!(Json::parse(&pretty).expect("pretty reparses"), parsed);
    }

    #[test]
    fn unicode_escapes_and_surrogates() {
        let raw = r#"{"am":"አማርኛ","ko":"한국어","esc":"\u12A0\u121B\u122D\u129B","emoji":"\uD83D\uDE00","ctrl":"a\nb\tc\"d\\e\/f\u0007"}"#;
        let parsed = Json::parse(raw).expect("valid unicode json");
        assert_eq!(parsed.get("am").and_then(Json::as_str), Some("አማርኛ"));
        assert_eq!(parsed.get("ko").and_then(Json::as_str), Some("한국어"));
        assert_eq!(parsed.get("esc").and_then(Json::as_str), Some("አማርኛ"));
        assert_eq!(parsed.get("emoji").and_then(Json::as_str), Some("😀"));
        assert_eq!(
            parsed.get("ctrl").and_then(Json::as_str),
            Some("a\nb\tc\"d\\e/f\u{0007}")
        );

        let serialized = parsed.to_json_string();
        assert!(serialized.contains("አማርኛ"));
        assert!(serialized.contains("한국어"));
        assert!(serialized.contains("😀"));
        assert_eq!(Json::parse(&serialized).expect("reparse"), parsed);
    }

    #[test]
    fn non_finite_float_serializes_as_null() {
        assert_eq!(Json::Float(f64::NAN).to_json_string(), "null");
        assert_eq!(Json::Float(f64::INFINITY).to_json_string(), "null");
        assert_eq!(Json::Float(f64::NEG_INFINITY).to_json_string(), "null");
    }

    #[test]
    fn malformed_inputs_never_panic() {
        let bad_cases = [
            "",
            "   ",
            "{",
            "[",
            "[1,]",
            "{\"a\":1,}",
            "{a:1}",
            "01",
            "-",
            "1.",
            "1e",
            "\"unterminated",
            "\"bad\\xescape\"",
            "\"\\u12\"",
            "\"\\uZZZZ\"",
            "\"\\uD83D\"",
            "\"\\uD83D\\u0041\"",
            "\"\\uDE00\"",
            "\"raw\nnewline\"",
            "true false",
            "nul",
            "tru",
            "fals",
        ];
        for case in bad_cases {
            assert!(Json::parse(case).is_err(), "expected error for: {case:?}");
        }

        let deep = "[".repeat(MAX_DEPTH + 10) + &"]".repeat(MAX_DEPTH + 10);
        assert!(Json::parse(&deep).is_err());
    }
}
