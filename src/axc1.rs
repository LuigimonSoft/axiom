//! Strict AXC/1 revision 1.2 decoder and canonical encoder.
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}
type R<T> = Result<T, &'static str>;
const LIMIT: i64 = 1 << 53;

pub fn decode(bytes: &[u8]) -> R<Value> {
    let s = std::str::from_utf8(bytes).map_err(|_| "utf8")?;
    let mut p = Parser { s, i: 0 };
    let v = p.value(0)?;
    p.ws();
    if p.i != s.len() {
        return Err("trailing");
    }
    Ok(v)
}
struct Parser<'a> {
    s: &'a str,
    i: usize,
}
impl Parser<'_> {
    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.i).copied()
    }
    fn ws(&mut self) {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            self.i += 1;
        }
    }
    fn take(&mut self, b: u8) -> bool {
        if self.peek() == Some(b) {
            self.i += 1;
            true
        } else {
            false
        }
    }
    fn expect(&mut self, b: u8) -> R<()> {
        if self.take(b) {
            Ok(())
        } else {
            Err("syntax")
        }
    }
    fn word(&mut self, w: &str, v: Value) -> R<Value> {
        if self.s[self.i..].starts_with(w) {
            self.i += w.len();
            Ok(v)
        } else {
            Err("syntax")
        }
    }
    fn value(&mut self, depth: usize) -> R<Value> {
        self.ws();
        match self.peek() {
            Some(b'n') => self.word("null", Value::Null),
            Some(b't') => self.word("true", Value::Bool(true)),
            Some(b'f') => self.word("false", Value::Bool(false)),
            Some(b'"') => self.string().map(Value::String),
            Some(b'-' | b'0'..=b'9') => self.integer(),
            Some(b'[' | b'{') if depth >= 64 => Err("depth"),
            Some(b'[') => {
                self.i += 1;
                let mut a = Vec::new();
                self.ws();
                if !self.take(b']') {
                    loop {
                        a.push(self.value(depth + 1)?);
                        self.ws();
                        if self.take(b']') {
                            break;
                        }
                        self.expect(b',')?;
                    }
                }
                Ok(Value::Array(a))
            }
            Some(b'{') => {
                self.i += 1;
                let mut m = BTreeMap::new();
                self.ws();
                if !self.take(b'}') {
                    loop {
                        self.ws();
                        let k = self.string()?;
                        if !k.is_ascii() || m.contains_key(&k) {
                            return Err("key");
                        }
                        self.ws();
                        self.expect(b':')?;
                        m.insert(k, self.value(depth + 1)?);
                        self.ws();
                        if self.take(b'}') {
                            break;
                        }
                        self.expect(b',')?;
                    }
                }
                Ok(Value::Object(m))
            }
            _ => Err("syntax"),
        }
    }
    fn integer(&mut self) -> R<Value> {
        let start = self.i;
        self.take(b'-');
        while matches!(self.peek(), Some(b'0'..=b'9')) {
            self.i += 1;
        }
        let n = crate::wire::literal(&self.s[start..self.i])?;
        if !(-LIMIT..=LIMIT).contains(&n) {
            return Err("integer range");
        }
        Ok(Value::Int(n))
    }
    fn hex4(&mut self) -> R<u32> {
        let mut n = 0;
        for _ in 0..4 {
            let b = self.peek().ok_or("escape")?;
            let d = match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                b'A'..=b'F' => b - b'A' + 10,
                _ => return Err("escape"),
            };
            self.i += 1;
            n = n * 16 + u32::from(d);
        }
        Ok(n)
    }
    fn string(&mut self) -> R<String> {
        self.expect(b'"')?;
        let mut out = String::new();
        loop {
            match self.peek().ok_or("string")? {
                b'"' => {
                    self.i += 1;
                    return Ok(out);
                }
                0..=31 => return Err("control"),
                b'\\' => {
                    self.i += 1;
                    let b = self.peek().ok_or("escape")?;
                    self.i += 1;
                    out.push(match b {
                        b'"' => '"',
                        b'\\' => '\\',
                        b'/' => '/',
                        b'b' => '\x08',
                        b'f' => '\x0c',
                        b'n' => '\n',
                        b'r' => '\r',
                        b't' => '\t',
                        b'u' => {
                            let mut n = self.hex4()?;
                            if (0xd800..=0xdbff).contains(&n) {
                                self.expect(b'\\')?;
                                self.expect(b'u')?;
                                let low = self.hex4()?;
                                if !(0xdc00..=0xdfff).contains(&low) {
                                    return Err("surrogate");
                                }
                                n = 0x10000 + ((n - 0xd800) << 10) + low - 0xdc00;
                            }
                            char::from_u32(n).ok_or("scalar")?
                        }
                        _ => return Err("escape"),
                    });
                }
                _ => {
                    let c = self.s[self.i..].chars().next().ok_or("string")?;
                    self.i += c.len_utf8();
                    out.push(c);
                }
            }
        }
    }
}
fn quote(s: &str, out: &mut String) {
    use std::fmt::Write;
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\x08' => out.push_str("\\b"),
            '\x0c' => out.push_str("\\f"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0'..='\x1f' => {
                write!(out, "\\u{:04x}", c as u32).expect("String write");
            }
            _ => out.push(c),
        }
    }
    out.push('"');
}
fn emit(v: &Value, out: &mut String, depth: usize) -> R<()> {
    match v {
        Value::Null => out.push_str("null"),
        Value::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Value::Int(n) => {
            if !(-LIMIT..=LIMIT).contains(n) {
                return Err("integer range");
            }
            out.push_str(&n.to_string());
        }
        Value::String(s) => quote(s, out),
        Value::Array(a) => {
            if depth >= 64 {
                return Err("depth");
            }
            out.push('[');
            for (i, v) in a.iter().enumerate() {
                if i != 0 {
                    out.push(',');
                }
                emit(v, out, depth + 1)?;
            }
            out.push(']');
        }
        Value::Object(m) => {
            if depth >= 64 {
                return Err("depth");
            }
            out.push('{');
            for (i, (k, v)) in m.iter().enumerate() {
                if !k.is_ascii() {
                    return Err("key");
                }
                if i != 0 {
                    out.push(',');
                }
                quote(k, out);
                out.push(':');
                emit(v, out, depth + 1)?;
            }
            out.push('}');
        }
    }
    Ok(())
}
pub fn encode(v: &Value) -> R<Vec<u8>> {
    let mut out = String::new();
    emit(v, &mut out, 0)?;
    Ok(out.into_bytes())
}
pub fn canonicalize(bytes: &[u8]) -> R<Vec<u8>> {
    encode(&decode(bytes)?)
}
pub fn hash(domain: &str, data: &[u8]) -> R<String> {
    if !domain.is_ascii() {
        return Err("domain");
    }
    let mut h = Sha256::new();
    h.update(b"axc/1\0");
    h.update(domain.as_bytes());
    h.update(b"\0");
    h.update((data.len() as u64).to_be_bytes());
    h.update(data);
    Ok(format!("axc1-sha256:{:x}", h.finalize()))
}
pub fn certificate_id(bytes: &[u8]) -> R<String> {
    let mut v = decode(bytes)?;
    match &mut v {
        Value::Object(m) => {
            m.remove("id");
        }
        _ => return Err("certificate object"),
    }
    hash("cert", &encode(&v)?)
}
