use super::budget::{self, Budget};
use super::diagnostic::{self, Failure, Location, Rank, R};
use super::raw::Value;
use sha2::{Digest, Sha256};

struct Encoder<'a> {
    out: Vec<u8>,
    work: Option<&'a mut Budget>,
    rank: Rank,
    loc: Option<Location>,
    cap: usize,
    cap_rule: &'static str,
}
impl Encoder<'_> {
    fn charge(&mut self, n: usize) -> R<()> {
        if let Some(w) = self.work.as_deref_mut() {
            w.charge(n, self.rank, self.loc.clone())?;
        }
        Ok(())
    }
    fn bytes(&mut self, b: &[u8]) -> R<()> {
        for &x in b {
            self.charge(1)?;
            if self.out.len() == self.cap {
                return Err(Failure::new(self.cap_rule, self.rank, self.loc.clone()));
            }
            self.out.push(x);
        }
        Ok(())
    }
    fn quote(&mut self, s: &str) -> R<()> {
        self.bytes(b"\"")?;
        for c in s.chars() {
            match c {
                '"' => self.bytes(b"\\\"")?,
                '\\' => self.bytes(b"\\\\")?,
                '\x08' => self.bytes(b"\\b")?,
                '\x0c' => self.bytes(b"\\f")?,
                '\n' => self.bytes(b"\\n")?,
                '\r' => self.bytes(b"\\r")?,
                '\t' => self.bytes(b"\\t")?,
                '\0'..='\x1f' => self.bytes(format!("\\u{:04x}", c as u32).as_bytes())?,
                _ => {
                    let mut buf = [0; 4];
                    self.bytes(c.encode_utf8(&mut buf).as_bytes())?;
                }
            }
        }
        self.bytes(b"\"")
    }
    fn emit(&mut self, v: &Value) -> R<()> {
        self.charge(1)?;
        match v {
            Value::Null => self.bytes(b"null"),
            Value::Bool(true) => self.bytes(b"true"),
            Value::Bool(false) => self.bytes(b"false"),
            Value::Int(n) => self.bytes(n.to_string().as_bytes()),
            Value::String(s) => self.quote(s),
            Value::Array(a) => {
                self.bytes(b"[")?;
                for (i, v) in a.iter().enumerate() {
                    if i > 0 {
                        self.bytes(b",")?;
                    }
                    self.emit(v)?;
                }
                self.bytes(b"]")
            }
            Value::Object(m) => {
                self.bytes(b"{")?;
                for (i, (k, v)) in m.iter().enumerate() {
                    self.charge(1 + k.len())?;
                    if i > 0 {
                        self.bytes(b",")?;
                    }
                    self.quote(k)?;
                    self.bytes(b":")?;
                    self.emit(v)?;
                }
                self.bytes(b"}")
            }
        }
    }
}
pub fn serialize(
    v: &Value,
    work: &mut Budget,
    rank: Rank,
    loc: Option<Location>,
    cap: usize,
    rule: &'static str,
) -> R<Vec<u8>> {
    let mut e = Encoder {
        out: Vec::new(),
        work: Some(work),
        rank,
        loc,
        cap,
        cap_rule: rule,
    };
    e.emit(v)?;
    Ok(e.out)
}
pub fn emergency(f: &Failure) -> Vec<u8> {
    let mut e = Encoder {
        out: Vec::new(),
        work: None,
        rank: [4, 11, 0, 0],
        loc: None,
        cap: 4096,
        cap_rule: "LIMIT.PAYLOAD",
    };
    // Fixed envelope, not dependent on input data.
    if e.emit(&f.value(None)).is_err() {
        panic!("fixed emergency envelope fits");
    }
    e.out
}
pub fn base(v: &Value, work: &mut Budget) -> R<String> {
    base_sized(v, work).map(|(h, _)| h)
}
pub fn base_sized(v: &Value, work: &mut Budget) -> R<(String, usize)> {
    let rank = [0, 7, 0, 0];
    let b = serialize(
        v,
        work,
        rank,
        diagnostic::root(),
        budget::CANONICAL_UNIT,
        "LIMIT.CANONICAL",
    )?;
    // Only one supplied document exists in this executable.
    if b.len() > budget::CANONICAL_AGGREGATE {
        return Err(Failure::new("LIMIT.CANONICAL", [4, 7, 0, 0], None));
    }
    let domain = b"axir.p0.structural";
    let mut h = Sha256::new();
    let len = (b.len() as u64).to_be_bytes();
    for part in [
        &b"axc/1\0"[..],
        &domain[..],
        &b"\0"[..],
        &len[..],
        b.as_slice(),
    ] {
        for _ in part {
            work.charge(1, rank, diagnostic::root())?;
        }
        h.update(part);
    }
    Ok((format!("axc1-sha256:{:x}", h.finalize()), b.len()))
}
