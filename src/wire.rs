use crate::{evaluate, Operation};
pub fn literal(s: &str) -> Result<i64, &'static str> {
    let digits = s.strip_prefix('-').unwrap_or(s);
    if s != "0"
        && (digits.is_empty()
            || digits.starts_with('0')
            || !digits.bytes().all(|b| b.is_ascii_digit()))
    {
        return Err("bad_literal");
    }
    s.parse().map_err(|_| "out_of_range")
}
pub fn eval(op: &str, a: &str, b: &str) -> Result<i64, &'static str> {
    let operation = match op {
        "parse" => return literal(a),
        "add" => Operation::Add,
        "sub" => Operation::Sub,
        "mul" => Operation::Mul,
        "div" => Operation::Div,
        _ => return Err("bad_op"),
    };
    evaluate(operation, literal(a)?, literal(b)?).map_err(|e| match e {
        crate::ArithmeticError::Overflow => "overflow",
        crate::ArithmeticError::DivisionByZero => "div_zero",
    })
}
pub fn batch() -> std::io::Result<()> {
    use std::io::{BufRead, Write};
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for line in stdin.lock().lines() {
        let line = line?;
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 3 {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "expected three hex fields",
            ));
        }
        let decoded: Vec<String> = fields
            .iter()
            .map(|s| decode(s))
            .collect::<std::io::Result<_>>()?;
        match eval(&decoded[0], &decoded[1], &decoded[2]) {
            Ok(v) => writeln!(out, "ok\t{v}")?,
            Err(e) => writeln!(out, "err\t{e}")?,
        }
    }
    out.flush()
}
fn decode(s: &str) -> std::io::Result<String> {
    let invalid = || std::io::Error::new(std::io::ErrorKind::InvalidData, "invalid hex UTF-8");
    if s.len() % 2 != 0
        || !s
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    {
        return Err(invalid());
    }
    let bytes = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).map_err(|_| invalid()))
        .collect::<std::io::Result<Vec<_>>>()?;
    String::from_utf8(bytes).map_err(|_| invalid())
}
