use axiom::{axs::parse, ArithmeticError};
use std::{
    fs,
    path::PathBuf,
    process::Command,
    sync::atomic::{AtomicUsize, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};

const MIN: &str = "-9223372036854775808";
const MAX: &str = "9223372036854775807";
const STRUCTURAL: [(&str, usize, usize, &str); 16] = [
    (
        "add",
        0,
        0,
        "c4b61f79a567ac519ff656b0397666a2cba57335baf454d3ea59196464a04cb5",
    ),
    (
        "add",
        0,
        1,
        "4b90490f02d5e4d3657afd446eece630c1ed03617ed555e6e1350d6138e53550",
    ),
    (
        "add",
        1,
        0,
        "18fa564841041a769e74f57a2111d46cebf418547cbde04e5189625eb2781ecd",
    ),
    (
        "add",
        1,
        1,
        "db7cf17a2f87180667126ccd179a2e6f359774ce3099534bb816cc19e9623172",
    ),
    (
        "sub",
        0,
        0,
        "f25ec7691c57219487d9749cb3303576a1bebbc9d245a07e705fcdffd613bcdf",
    ),
    (
        "sub",
        0,
        1,
        "d94b1fa850955067b8e011283ce6ce060fe529747094cf96643c7ef721207ffa",
    ),
    (
        "sub",
        1,
        0,
        "5f25fcc6e256a5d450a59ec46a1ebb2a235deb027ed0cf601e1c66ee123be529",
    ),
    (
        "sub",
        1,
        1,
        "aa446e41dc4491ff5d111b8a1b9c557dd60dc9799b804b316cda2da0b5a03436",
    ),
    (
        "mul",
        0,
        0,
        "55f39a36e1f817764e1b857eafd131043cf469182ee216848a1cb1ab985b95e1",
    ),
    (
        "mul",
        0,
        1,
        "e5cad0693603e0822d66877d3085ac746e7cd80b796f32022292786cb1582695",
    ),
    (
        "mul",
        1,
        0,
        "3ac19d9a216948a8cc72e531add14fefda8bc9e79a1e640cbe0dbf7d55373969",
    ),
    (
        "mul",
        1,
        1,
        "d6528e9943358832deeaa44a80e8fd17fae2936d8d3c324a3235b21b36e3ee8d",
    ),
    (
        "div",
        0,
        0,
        "8abfe0918d1a430d3899436d773cf4763046c3bf50a32e22fbc8e51e2e3f4079",
    ),
    (
        "div",
        0,
        1,
        "5d8d5101c162b0493898ac304ed5d836a40058838c708afecba1723c2bddf5e5",
    ),
    (
        "div",
        1,
        0,
        "e6a439e99658ebc09d9bd2196cd5e574d8a40e593c322795bb1e1db1eed6f91e",
    ),
    (
        "div",
        1,
        1,
        "af079bea3c76c26ccfa735eeab4a36792fada394b2d61c3edd9010871775a565",
    ),
];

fn source(unit: &str, op: &str, a: usize, b: usize) -> String {
    let names = ["a", "b"];
    format!(
        "unit {unit} input a:I64 b:I64 output Result<I64,ArithmeticError> effects {{}} return checked.{op} {} {} end",
        names[a], names[b]
    )
}

fn expected_unit(unit: &str, op: &str, a: usize, b: usize) -> String {
    format!(
        r#"{{"contract":"p0.2","effects":[],"inputs":["I64","I64"],"instructions":[{{"args":[{{"input":{a}}},{{"input":{b}}}],"id":"result","op":"checked.{op}","type":"I64"}}],"return":{{"node":"result"}},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"{unit}"}}"#
    )
}

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir();
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            builder.mode(0o700);
        }
        for _ in 0..1024 {
            let serial = NEXT.fetch_add(1, Ordering::Relaxed);
            let path = root.join(format!(
                "axiom-axs-axir-{}-{nanos}-{serial}",
                std::process::id()
            ));
            match builder.create(&path) {
                Ok(()) => return Self(path),
                Err(err) if err.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(err) => panic!("cannot create scratch directory {path:?}: {err}"),
            }
        }
        panic!("scratch directory collision retry limit exceeded");
    }

    fn check(&self, id: &str, base: &[u8], input: Option<&str>, code: i32, stdout: &str) {
        let base_path = self.0.join(format!("{id}.base.json"));
        fs::write(&base_path, base).unwrap();
        let mut command = Command::new(env!("CARGO_BIN_EXE_axiom"));
        command.arg("axir");
        if let Some(input) = input {
            let input_path = self.0.join(format!("{id}.input.json"));
            fs::write(&input_path, input).unwrap();
            command.arg("evaluate").arg(&base_path).arg(input_path);
        } else {
            command.arg("validate").arg(&base_path);
        }
        let out = command.output().unwrap();
        assert_eq!(out.status.code(), Some(code), "{id}: exit");
        assert_eq!(out.stdout, stdout.as_bytes(), "{id}: stdout");
        assert!(out.stderr.is_empty(), "{id}: stderr: {:?}", out.stderr);
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn validate(scratch: &Scratch, id: &str, source: &str, expected: &str, digest: &str) {
    let actual = parse(source).unwrap().lower_axir_p0().unwrap();
    assert_eq!(actual, expected.as_bytes(), "{id}: canonical bytes");
    let stdout = format!(r#"{{"base_identity":"axc1-sha256:{digest}","valid":true}}"#);
    scratch.check(id, &actual, None, 0, &stdout);
}

#[test]
fn structural_and_parser_roster() {
    let scratch = Scratch::new();
    for (i, &(op, a, b, digest)) in STRUCTURAL.iter().enumerate() {
        let id = format!("S{:02}", i + 1);
        let expected = expected_unit("bridge", op, a, b);
        assert_eq!(expected.len(), 262, "{id}");
        validate(
            &scratch,
            &id,
            &source("bridge", op, a, b),
            &expected,
            digest,
        );
    }

    let base = source("bridge", "add", 0, 1);
    validate(
        &scratch,
        "C01",
        &base.replace(' ', "\t\n"),
        &expected_unit("bridge", "add", 0, 1),
        STRUCTURAL[1].3,
    );
    let long = "a".repeat(128);
    for (id, unit, digest) in [
        (
            "C02",
            "renamed",
            "86b8515df27cdb6f85142ea2e7df99e76a507107830d054e9deb7217cbe03f30",
        ),
        (
            "C03",
            "result",
            "1cd65c67af1f5d1eed028fa4b164fd8c82c357fd0a9193fbf713cbe1df57ad83",
        ),
        (
            "C04",
            long.as_str(),
            "d8c5b71189319ffdb71e185ab7f6176fbc126c246f340ccfad1a62d4046dc8ca",
        ),
    ] {
        validate(
            &scratch,
            id,
            &source(unit, "add", 0, 1),
            &expected_unit(unit, "add", 0, 1),
            digest,
        );
    }
    for (id, invalid, error) in [
        (
            "C05",
            base.replace("bridge", &"a".repeat(129)),
            "AXS_SYNTAX",
        ),
        ("C06", base.replace("bridge", "unit"), "AXS_SYNTAX"),
        ("C07", base.replace("bridge", "I64"), "AXS_SYNTAX"),
        ("C08", base.replace("bridge", "1bridge"), "AXS_SYNTAX"),
        (
            "C09",
            base.replace("checked.add", "checked.pow"),
            "AXS_UNKNOWN_OPERATION",
        ),
        (
            "C10",
            base.replace("checked.add a b", "checked.add a c"),
            "AXS_UNKNOWN_INPUT",
        ),
        (
            "C11",
            base.strip_suffix(" end").unwrap().to_owned(),
            "AXS_SYNTAX",
        ),
    ] {
        assert_eq!(parse(&invalid).unwrap_err(), error, "{id}");
    }
}

#[derive(Clone, Copy)]
enum Expected {
    Ok(&'static str),
    Overflow,
    Zero,
}

const EVALUATION: [(usize, &str, &str, Expected); 36] = {
    use Expected::{Ok, Overflow, Zero};
    [
        (1, "-7", "3", Ok("-14")),
        (2, "-7", "3", Ok("-4")),
        (3, "-7", "3", Ok("-4")),
        (4, "-7", "3", Ok("6")),
        (5, "-7", "3", Ok("0")),
        (6, "-7", "3", Ok("-10")),
        (7, "-7", "3", Ok("10")),
        (8, "-7", "3", Ok("0")),
        (9, "-7", "3", Ok("49")),
        (10, "-7", "3", Ok("-21")),
        (11, "-7", "3", Ok("-21")),
        (12, "-7", "3", Ok("9")),
        (13, "-7", "3", Ok("1")),
        (14, "-7", "3", Ok("-2")),
        (15, "-7", "3", Ok("0")),
        (16, "-7", "3", Ok("1")),
        (2, MAX, "0", Ok(MAX)),
        (2, MAX, "1", Overflow),
        (2, MIN, "-1", Overflow),
        (2, MIN, "0", Ok(MIN)),
        (6, MIN, "1", Overflow),
        (6, MAX, "-1", Overflow),
        (6, MIN, "0", Ok(MIN)),
        (6, MAX, "0", Ok(MAX)),
        (10, MAX, "1", Ok(MAX)),
        (10, MIN, "1", Ok(MIN)),
        (10, MIN, "-1", Overflow),
        (10, MAX, "2", Overflow),
        (10, MIN, "0", Ok("0")),
        (14, MIN, "-1", Overflow),
        (14, MIN, "1", Ok(MIN)),
        (14, MAX, "0", Zero),
        (14, "0", "0", Zero),
        (14, "7", "-3", Ok("-2")),
        (15, "0", "7", Zero),
        (13, "0", "7", Zero),
    ]
};

fn diagnostic(digest: &str, rule: &str, rank: u8) -> String {
    format!(
        r#"{{"actual_type":null,"assumptions":[],"base_identity":"axc1-sha256:{digest}","contract":"p0.2","counterexample":null,"dependencies":[],"expected_type":null,"first_error":0,"location":{{"doc":"base","pointer":"/instructions/0","space":"canonical"}},"message_key":"{rule}","node_id":"result","outcome_class":"PROGRAM_ERROR","phase":9,"preconditions":[],"rank":[0,9,0,{rank}],"rule_id":"{rule}","schema":"axir-diagnostic-v1","witness_status":"none"}}"#
    )
}

#[test]
fn evaluation_roster() {
    let scratch = Scratch::new();
    for (i, &(s, a, b, expected)) in EVALUATION.iter().enumerate() {
        let id = format!("E{:02}", i + 1);
        let (op, x, y, digest) = STRUCTURAL[s - 1];
        let graph = parse(&source("bridge", op, x, y)).unwrap();
        let base = graph.lower_axir_p0().unwrap();
        assert_eq!(base, expected_unit("bridge", op, x, y).as_bytes(), "{id}");
        let input = format!(r#"["{a}","{b}"]"#);
        let (code, stdout, expected_run) = match expected {
            Expected::Ok(value) => (
                0,
                format!(r#"{{"ok":"{value}"}}"#),
                Ok(value.parse::<i64>().unwrap()),
            ),
            Expected::Overflow => (
                2,
                diagnostic(digest, "EVAL.OVERFLOW", 1),
                Err(ArithmeticError::Overflow),
            ),
            Expected::Zero => (
                2,
                diagnostic(digest, "EVAL.DIV_ZERO", 0),
                Err(ArithmeticError::DivisionByZero),
            ),
        };
        scratch.check(&id, &base, Some(&input), code, &stdout);
        // Secondary check only: both paths share the checked arithmetic primitive.
        assert_eq!(
            graph.run(a.parse().unwrap(), b.parse().unwrap()),
            expected_run,
            "{id}: AXS run"
        );
    }
}
