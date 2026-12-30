use super::budget::{self, Budget};
use super::diagnostic::{Failure, Location, R};
use std::collections::BTreeMap;

#[derive(Clone, Debug)]
pub enum Value {
    Null,
    Bool(bool),
    Int(i64),
    String(String),
    Array(Vec<Value>),
    Object(BTreeMap<String, Value>),
}
impl Value {
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool(_) => "boolean",
            Self::Int(_) => "integer",
            Self::String(_) => "string",
            Self::Array(_) => "array",
            Self::Object(_) => "object",
        }
    }
    pub fn as_str(&self) -> Option<&str> {
        if let Self::String(s) = self {
            Some(s)
        } else {
            None
        }
    }
    pub fn as_obj(&self) -> Option<&BTreeMap<String, Value>> {
        if let Self::Object(m) = self {
            Some(m)
        } else {
            None
        }
    }
    pub fn as_array(&self) -> Option<&[Value]> {
        if let Self::Array(a) = self {
            Some(a)
        } else {
            None
        }
    }
}
pub fn decimal(s: &str) -> bool {
    let t = s.strip_prefix('-').unwrap_or(s);
    if s == "0" {
        return true;
    }
    !t.is_empty() && matches!(t.as_bytes()[0], b'1'..=b'9') && t.bytes().all(|b| b.is_ascii_digit())
}
pub fn parse(bytes: &[u8], work: &mut Budget) -> R<Value> {
    let s = match std::str::from_utf8(bytes) {
        Ok(s) => {
            for i in 0..bytes.len() {
                work.charge(1, [0, 1, i, 0], Some(Location::Raw(i, i + 1)))?;
            }
            s
        }
        Err(e) => {
            let i = e.valid_up_to();
            for j in 0..=i {
                work.charge(1, [0, 1, j, 0], Some(Location::Raw(j, j + 1)))?;
            }
            return Err(Failure::new(
                "RAW.UTF8",
                [0, 1, i, 0],
                Some(Location::Raw(i, i + 1)),
            ));
        }
    };
    let mut p = Parser {
        s,
        i: 0,
        start: 0,
        work,
    };
    let v = p.value(0)?;
    p.ws()?;
    if p.i != s.len() {
        return p.unexpected();
    }
    p.event(1, p.i, 1, p.i, p.i)?;
    Ok(v)
}
struct Parser<'a, 'b> {
    s: &'a str,
    i: usize,
    start: usize,
    work: &'b mut Budget,
}
impl Parser<'_, '_> {
    fn peek(&self) -> Option<u8> {
        self.s.as_bytes().get(self.i).copied()
    }
    fn err(&self, rule: &'static str, visit: usize, check: usize, a: usize, b: usize) -> Failure {
        Failure::new(rule, [0, 2, visit, check], Some(Location::Raw(a, b)))
    }
    fn event(&mut self, n: usize, visit: usize, check: usize, a: usize, b: usize) -> R<()> {
        self.work
            .charge(n, [0, 2, visit, check], Some(Location::Raw(a, b)))
    }
    fn unexpected<T>(&mut self) -> R<T> {
        let i = self.i;
        let end = if i < self.s.len() { i + 1 } else { i };
        if i < self.s.len() {
            self.begin()?;
            self.byte()?;
        } else {
            self.event(1, i, 1, i, i)?;
        }
        Err(self.err("RAW.SYNTAX", i, 1, i, end))
    }
    fn ws(&mut self) -> R<()> {
        while matches!(self.peek(), Some(b' ' | b'\t' | b'\r' | b'\n')) {
            let i = self.i;
            self.event(1, i, 0, i, i + 1)?;
            self.i += 1;
        }
        Ok(())
    }
    fn begin(&mut self) -> R<()> {
        let i = self.i;
        if self.peek().is_none() {
            self.event(1, i, 1, i, i)?;
            return Err(self.err("RAW.SYNTAX", i, 1, i, i));
        }
        self.start = i;
        self.event(1, i, 0, i, i + 1)?;
        self.work.tokens += 1;
        if self.work.tokens > budget::TOKENS {
            return Err(self.err("LIMIT.TOKEN", i, 0, i, i + 1));
        }
        Ok(())
    }
    fn byte(&mut self) -> R<u8> {
        let i = self.i;
        let b = match self.peek() {
            Some(b) => b,
            None => {
                self.event(1, i, 1, i, i)?;
                return Err(self.err("RAW.SYNTAX", i, 1, i, i));
            }
        };
        self.event(1, i, 0, i, i + 1)?;
        if i - self.start >= budget::RAW_TOKEN {
            return Err(self.err("LIMIT.TOKEN", i, 0, i, i + 1));
        }
        self.i += 1;
        Ok(b)
    }
    fn punct(&mut self, want: u8) -> R<()> {
        self.ws()?;
        if self.peek() != Some(want) {
            return self.unexpected();
        }
        self.begin()?;
        self.byte()?;
        Ok(())
    }
    fn value(&mut self, depth: usize) -> R<Value> {
        self.ws()?;
        match self.peek() {
            Some(b'{') | Some(b'[') => {
                self.begin()?;
                let i = self.i;
                self.event(1, i, 0, i, i + 1)?;
                if depth >= budget::DEPTH {
                    return Err(self.err("LIMIT.DEPTH", i, 0, i, i + 1));
                }
                let b = self.byte()?;
                if b == b'{' {
                    self.object(depth + 1)
                } else {
                    self.array(depth + 1)
                }
            }
            Some(b'"') => self.string().map(Value::String),
            Some(b'0'..=b'9' | b'-' | b'+' | b'.') => self.number(),
            Some(b'a'..=b'z' | b'A'..=b'Z') => self.keyword(),
            _ => self.unexpected(),
        }
    }
    fn array(&mut self, d: usize) -> R<Value> {
        let mut a = Vec::new();
        self.ws()?;
        if self.peek() == Some(b']') {
            self.punct(b']')?;
            return Ok(Value::Array(a));
        }
        loop {
            a.push(self.value(d)?);
            self.ws()?;
            if self.peek() == Some(b']') {
                self.punct(b']')?;
                return Ok(Value::Array(a));
            }
            self.punct(b',')?;
        }
    }
    fn object(&mut self, d: usize) -> R<Value> {
        let mut m = BTreeMap::new();
        self.ws()?;
        if self.peek() == Some(b'}') {
            self.punct(b'}')?;
            return Ok(Value::Object(m));
        }
        loop {
            self.ws()?;
            if self.peek() != Some(b'"') {
                return self.unexpected();
            }
            let start = self.i;
            let k = self.string()?;
            let end = self.i;
            self.event(1, end - 1, 2, start, end)?;
            if !k.is_ascii() || m.contains_key(&k) {
                return Err(self.err("RAW.KEY", end - 1, 2, start, end));
            }
            self.punct(b':')?;
            let v = self.value(d)?;
            m.insert(k, v);
            self.ws()?;
            if self.peek() == Some(b'}') {
                self.punct(b'}')?;
                return Ok(Value::Object(m));
            }
            self.punct(b',')?;
        }
    }
    fn number(&mut self) -> R<Value> {
        self.begin()?;
        let a = self.i;
        while matches!(
            self.peek(),
            Some(b'0'..=b'9' | b'+' | b'-' | b'.' | b'e' | b'E')
        ) {
            self.byte()?;
        }
        let b = self.i;
        self.event(1, b, 1, a, b)?;
        let t = &self.s[a..b];
        if decimal(t) {
            if let Ok(n) = t.parse::<i64>() {
                if (-(1i64 << 53)..=(1i64 << 53)).contains(&n) {
                    return Ok(Value::Int(n));
                }
            }
        }
        Err(self.err("RAW.SYNTAX", b, 1, a, b))
    }
    fn keyword(&mut self) -> R<Value> {
        self.begin()?;
        let a = self.i;
        while matches!(self.peek(), Some(b'a'..=b'z' | b'A'..=b'Z')) {
            self.byte()?;
        }
        let b = self.i;
        self.event(1, b, 1, a, b)?;
        match &self.s[a..b] {
            "null" => Ok(Value::Null),
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => Err(self.err("RAW.SYNTAX", b, 1, a, b)),
        }
    }
    fn take_expected(&mut self, want: u8) -> R<()> {
        let i = self.i;
        let b = self.byte()?;
        if b != want {
            return Err(self.err("RAW.SYNTAX", i, 1, i, i + 1));
        }
        Ok(())
    }
    fn hex4(&mut self) -> R<u32> {
        let mut n = 0;
        for _ in 0..4 {
            let i = self.i;
            let b = self.byte()?;
            let d = match b {
                b'0'..=b'9' => b - b'0',
                b'a'..=b'f' => b - b'a' + 10,
                b'A'..=b'F' => b - b'A' + 10,
                _ => return Err(self.err("RAW.SYNTAX", i, 1, i, i + 1)),
            };
            n = n * 16 + u32::from(d);
        }
        Ok(n)
    }
    fn string(&mut self) -> R<String> {
        self.begin()?;
        self.byte()?;
        let mut out = String::new();
        loop {
            let a = self.i;
            let c = match self.peek() {
                None => {
                    self.event(1, a, 1, a, a)?;
                    return Err(self.err("RAW.SYNTAX", a, 1, a, a));
                }
                Some(b'"') => {
                    self.byte()?;
                    self.event(1, a, 1, self.start, self.i)?;
                    return Ok(out);
                }
                Some(0..=31) => {
                    self.byte()?;
                    return Err(self.err("RAW.SYNTAX", a, 1, a, a + 1));
                }
                Some(b'\\') => {
                    self.byte()?;
                    let i = self.i;
                    match self.byte()? {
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
                                self.take_expected(b'\\')?;
                                self.take_expected(b'u')?;
                                let low = self.hex4()?;
                                if !(0xdc00..=0xdfff).contains(&low) {
                                    return Err(self.err("RAW.SYNTAX", self.i - 1, 1, a, self.i));
                                }
                                n = 0x10000 + ((n - 0xd800) << 10) + low - 0xdc00;
                            }
                            char::from_u32(n)
                                .ok_or_else(|| self.err("RAW.SYNTAX", self.i - 1, 1, a, self.i))?
                        }
                        _ => return Err(self.err("RAW.SYNTAX", i, 1, i, i + 1)),
                    }
                }
                Some(_) => {
                    let c = self.s[a..].chars().next().expect("validated UTF8");
                    for _ in 0..c.len_utf8() {
                        self.byte()?;
                    }
                    c
                }
            };
            let b = self.i;
            self.event(1, b - 1, 0, a, b)?;
            if out.len() + c.len_utf8() > budget::STRING {
                return Err(self.err("LIMIT.STRING", b - 1, 0, a, b));
            }
            out.push(c);
        }
    }
}
