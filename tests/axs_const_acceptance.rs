//! Finite public expected-only AXS const contract; no private oracle.
use sha2::{Digest, Sha256};
use std::fs;
use std::io::{Read, Result as IoResult};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const EXE: &str = env!("CARGO_BIN_EXE_axiom");
const MANIFEST: &[u8] = include_bytes!("fixtures/axs_const/expected.bin");
const OLD: &[u8] = include_bytes!("fixtures/axs_composition/expected.bin");
const LIMIT: usize = 256 * 1024;
const DEADLINE: Duration = Duration::from_secs(10);
const SEALS: [(&[u8], usize, &str); 5] = [
    (
        include_bytes!("fixtures/axs_const/seal-1.json"),
        8400,
        "c1f46af4dcf167aadcd281376b817a57c5ba6cf840073cd829ba10f841b48748",
    ),
    (
        include_bytes!("fixtures/axs_const/seal-2.json"),
        30410,
        "e2f17365b045439b46bfb5342f6b834e81760c62790d04b10f0c9a7be99f3ccc",
    ),
    (
        include_bytes!("fixtures/axs_const/seal-3.json"),
        35942,
        "b8d2599f48795183f3e930fd3294f7b9dc605989933a3822022ac5d5b2a8fb27",
    ),
    (
        include_bytes!("fixtures/axs_const/seal-4.json"),
        23166,
        "31664c3bdcb2a6b52d6b9105dead0ee04a20a8a8d49404c5d82f29c6f6ed8931",
    ),
    (
        include_bytes!("fixtures/axs_const/seal-5.json"),
        11589,
        "0d174e2ea84666a47167ec7b0bb36a53d5fa54836a850040d72d90c52241ed60",
    ),
];

fn check_pin(bytes: &[u8], size: usize, digest: &str) {
    assert_eq!(bytes.len(), size);
    assert_eq!(format!("{:x}", Sha256::digest(bytes)), digest);
}
struct Reader<'a>(&'a [u8]);
impl<'a> Reader<'a> {
    fn n(&mut self) -> usize {
        let (a, b) = self.0.split_at(4);
        self.0 = b;
        u32::from_be_bytes(a.try_into().expect("u32")) as usize
    }
    fn s(&mut self) -> &'a str {
        let n = self.n();
        let (a, b) = self.0.split_at(n);
        self.0 = b;
        std::str::from_utf8(a).expect("UTF8")
    }
    fn row(&mut self) -> Row<'a> {
        Row {
            id: self.s(),
            source: self.s(),
            a: self.s(),
            b: self.s(),
            expected: self.s(),
            baseline: self.s(),
        }
    }
}
struct Row<'a> {
    id: &'a str,
    source: &'a str,
    a: &'a str,
    b: &'a str,
    expected: &'a str,
    baseline: &'a str,
}
struct Temp(PathBuf);
impl Temp {
    fn new() -> Self {
        let t = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let p = std::env::temp_dir().join(format!("axiom-const-{}-{t}", std::process::id()));
        fs::create_dir(&p).expect("isolated temp");
        Self(p)
    }
}
impl Drop for Temp {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).expect("fixture cleanup");
    }
}
fn read_bound(r: impl Read) -> IoResult<Vec<u8>> {
    let mut v = Vec::new();
    r.take((LIMIT + 1) as u64).read_to_end(&mut v)?;
    Ok(v)
}
struct Outcome {
    status: i32,
    out: Vec<u8>,
    err: Vec<u8>,
}
impl Outcome {
    fn matches(&self, status: i32, out: &str, err: &str) -> bool {
        self.status == status && self.out == out.as_bytes() && self.err == err.as_bytes()
    }
}
fn call(dir: &Path, args: &[&str]) -> Outcome {
    // The only executable is Cargo's own local binary; arguments come from
    // this fixed test, not from a shell, environment parameter or external target.
    let mut child = Command::new(EXE)
        .args(args)
        .current_dir(dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("local axiom");
    let out = child.stdout.take().expect("stdout");
    let err = child.stderr.take().expect("stderr");
    let a = thread::spawn(move || read_bound(out));
    let b = thread::spawn(move || read_bound(err));
    let at = Instant::now();
    let (status, timeout) = loop {
        match child.try_wait().expect("local wait") {
            Some(s) => break (s, false),
            None if at.elapsed() >= DEADLINE => {
                let _ = child.kill();
                break (child.wait().expect("reap after timeout"), true);
            }
            None => thread::sleep(Duration::from_millis(10)),
        }
    };
    let out = a.join().expect("stdout join").expect("stdout read");
    let err = b.join().expect("stderr join").expect("stderr read");
    assert!(!timeout, "HOLD: local CLI timeout");
    assert!(
        out.len() <= LIMIT && err.len() <= LIMIT,
        "HOLD: output bound"
    );
    Outcome {
        status: status.code().expect("HOLD: no ordinary exit"),
        out,
        err,
    }
}
fn source_calls(dir: &Path, row: &Row<'_>) -> [Outcome; 4] {
    fs::write(dir.join("source.axs"), row.source.as_bytes()).expect("source");
    [
        call(dir, &["graph", "source.axs"]),
        call(dir, &["print", "source.axs"]),
        call(dir, &["lower", "source.axs"]),
        call(dir, &["run", "source.axs", "--a", row.a, "--b", row.b]),
    ]
}
fn classify_negative(dir: &Path, row: &Row<'_>, counts: &mut [usize; 3]) {
    let expected = format!("{}\n", row.expected);
    let baseline = format!("{}\n", row.baseline);
    for (verb, o) in ["graph", "print", "lower", "run"]
        .iter()
        .zip(source_calls(dir, row))
    {
        if o.matches(2, "", &expected) {
            counts[0] += 1;
            eprintln!("CONST_CONTROL {} {verb}", row.id);
        } else if expected != baseline && o.matches(2, "", &baseline) {
            counts[1] += 1;
            eprintln!("CONST_BASELINE_DIFFERENCE {} {verb}", row.id);
        } else {
            counts[2] += 1;
            eprintln!("HOLD {} {verb}", row.id);
        }
    }
}
fn graph_identity(graph: &str, key: &str) -> String {
    let needle = format!("\"{key}\":\"");
    let at = graph.rfind(&needle).expect("sealed identity") + needle.len();
    graph[at..].split('"').next().expect("value").to_owned()
}

#[test]
fn public_const_expected_only() {
    for (bytes, n, h) in SEALS {
        check_pin(bytes, n, h);
    }
    check_pin(
        OLD,
        153600,
        "25a5280fbc72065d558a3894d6c884450ce9e79067b07099d75ac22b70ecdfea",
    );
    check_pin(
        MANIFEST,
        43560,
        "76090262d9a5a7da1633d4783aaa892568dd2d415b5d21ddad535bf11e0e5402",
    );
    let mut r = Reader(
        MANIFEST
            .strip_prefix(b"AXS-CONST-PUBLIC-1\0")
            .expect("manifest signature"),
    );
    let dir = Temp::new();
    let mut neg = [0; 3]; // contract exact, predicted baseline difference, unclassified
    assert_eq!(r.n(), 30);
    for _ in 0..30 {
        classify_negative(&dir.0, &r.row(), &mut neg);
    }
    let mut valid = [0; 3];
    let mut axir = [0; 3]; // contract exact, NotRun, unclassified
    let mut identities = std::collections::BTreeMap::new();
    let mut roundtrip_fail = 0usize;
    assert_eq!(r.n(), 14);
    for _ in 0..14 {
        let row = r.row();
        let eval_exit = r.n() as i32;
        let input = r.s();
        let graph = r.s();
        let printed = r.s();
        let lowered = r.s();
        let validation = r.s();
        let run = r.s();
        let evaluation = r.s();
        let actual = source_calls(&dir.0, &row);
        let baseline = format!("{}\n", row.baseline);
        let mut exact = true;
        for ((verb, o), expected) in ["graph", "print", "lower", "run"]
            .iter()
            .zip(actual.iter())
            .zip([graph, printed, lowered, run])
        {
            if o.matches(0, expected, "") {
                valid[0] += 1;
                eprintln!("CONST_MATCH {} {verb}", row.id);
            } else if o.matches(2, "", &baseline) {
                valid[1] += 1;
                exact = false;
                eprintln!("CONST_BASELINE_DIFFERENCE {} {verb}", row.id);
            } else {
                valid[2] += 1;
                exact = false;
                eprintln!("HOLD {} {verb}", row.id);
            }
        }
        // The sealed lower bytes alone are not a claim of product lowering.
        // AXIR is invoked only after all four source calls match the contract.
        if exact {
            fs::write(dir.0.join("base.json"), &actual[2].out).expect("verified lower");
            fs::write(dir.0.join("input.json"), input.as_bytes()).expect("input");
            for (o, exit, expected) in [
                (
                    call(&dir.0, &["axir", "validate", "base.json"]),
                    0,
                    validation,
                ),
                (
                    call(&dir.0, &["axir", "evaluate", "base.json", "input.json"]),
                    eval_exit,
                    evaluation,
                ),
            ] {
                if o.matches(exit, expected, "") {
                    axir[0] += 1;
                } else {
                    axir[2] += 1;
                    eprintln!("HOLD {} AXIR", row.id);
                }
            }
            let parsed = axiom::axs::parse(printed);
            // Graph CLI uses println!(graph.canonical()); the exact
            // printed source must parse to the same canonical graph and print.
            match parsed {
                Ok(g) if g.print() == printed && format!("{}\n", g.canonical()) == graph => {}
                _ => {
                    roundtrip_fail += 1;
                }
            }
            identities.insert(
                row.id,
                (
                    graph_identity(graph, "structural_hash"),
                    graph_identity(graph, "normalized_hash"),
                ),
            );
        } else {
            axir[1] += 2;
        }
    }
    assert_eq!(r.n(), 1);
    let mut legacy = [0; 3];
    classify_negative(&dir.0, &r.row(), &mut legacy);
    assert_eq!(r.n(), 5);
    let mut relation_fail = 0usize;
    let mut relation_notrun = 0usize;
    for _ in 0..5 {
        let id = r.s();
        let a = r.s();
        let b = r.s();
        let structure = r.s();
        let normal = r.s();
        match (identities.get(a), identities.get(b)) {
            (Some(a), Some(b)) => {
                if (a.0 == b.0) != (structure == "same") || (a.1 == b.1) != (normal == "same") {
                    relation_fail += 1;
                    eprintln!("HOLD {id} identity");
                }
            }
            _ => relation_notrun += 1,
        }
    }
    assert!(r.0.is_empty(), "sealed EOF");
    eprintln!("AXS_CONST_PUBLIC negative={neg:?} valid={valid:?} axir={axir:?} legacy={legacy:?} relations_notrun={relation_notrun} relation_fail={relation_fail} roundtrip_fail={roundtrip_fail}");
    if neg == [92, 28, 0]
        && valid == [0, 56, 0]
        && axir == [0, 28, 0]
        && legacy == [4, 0, 0]
        && relation_notrun == 5
    {
        panic!("EXACT_HISTORICAL_RED: 84 causal differences, 96 controls, 28 AXIR NotRun");
    }
    assert_eq!(neg, [120, 0, 0], "HOLD or incomplete const negative");
    assert_eq!(valid, [56, 0, 0], "HOLD or incomplete const valid");
    assert_eq!(axir, [28, 0, 0], "HOLD or incomplete AXIR");
    assert_eq!(legacy, [4, 0, 0], "legacy const unchanged");
    assert_eq!(
        relation_notrun + relation_fail + roundtrip_fail,
        0,
        "identity/roundtrip"
    );
}

#[test]
fn binary_composition_debug_remains_literal() {
    let graph=axiom::axs::parse("unit u input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} let s = checked.add a b let r = checked.mul s b return r end").expect("sealed binary composition");
    assert_eq!(format!("{:?}",graph),"Graph { name: \"u\", bindings: [Binding { name: \"s\", operation: Add, operands: [Input(A), Input(B)] }, Binding { name: \"r\", operation: Mul, operands: [Node(0), Input(B)] }], result: 1 }");
    assert_eq!(format!("{:#?}",graph),"Graph {\n    name: \"u\",\n    bindings: [\n        Binding {\n            name: \"s\",\n            operation: Add,\n            operands: [\n                Input(\n                    A,\n                ),\n                Input(\n                    B,\n                ),\n            ],\n        },\n        Binding {\n            name: \"r\",\n            operation: Mul,\n            operands: [\n                Node(\n                    0,\n                ),\n                Input(\n                    B,\n                ),\n            ],\n        },\n    ],\n    result: 1,\n}");
}
