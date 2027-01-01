//! Public, expected-only composition acceptance roster.
//! Custody f92507a0017d9ea7e57a7ff738ef559e0035049d; all data literal.
//! CLI lower bytes are checked before use as input to AXIR.
use axiom::axs::{parse, Graph, Type};
use axiom::{axc1, ArithmeticError};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

const EXPECTED: &[u8] = include_bytes!("fixtures/axs_composition/expected.bin");
const EXE: &str = env!("CARGO_BIN_EXE_axiom");

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn number(&mut self) -> usize {
        let (head, tail) = self.0.split_at(4);
        self.0 = tail;
        u32::from_be_bytes(head.try_into().expect("fixture u32")) as usize
    }

    fn bytes(&mut self) -> &'a [u8] {
        let n = self.number();
        let (head, tail) = self.0.split_at(n);
        self.0 = tail;
        head
    }

    fn string(&mut self) -> &'a str {
        std::str::from_utf8(self.bytes()).expect("fixture UTF-8")
    }

    fn boolean(&mut self) -> bool {
        match self.number() {
            0 => false,
            1 => true,
            _ => panic!("fixture boolean"),
        }
    }

    fn command(&mut self) -> Cli<'a> {
        let count = self.number();
        let argv = (0..count).map(|_| self.string()).collect::<Vec<_>>();
        assert_eq!(argv.first(), Some(&"axiom"));
        Cli {
            argv,
            status: self.number() as i32,
            stdout: self.bytes(),
            stderr: self.bytes(),
        }
    }

    fn types(&mut self) -> Types<'a> {
        Types {
            inputs: [self.string(), self.string()],
            output: self.string(),
            input_json: [self.bytes(), self.bytes()],
            output_json: self.bytes(),
        }
    }
}

struct Cli<'a> {
    argv: Vec<&'a str>,
    status: i32,
    stdout: &'a [u8],
    stderr: &'a [u8],
}

struct Types<'a> {
    inputs: [&'a str; 2],
    output: &'a str,
    input_json: [&'a [u8]; 2],
    output_json: &'a [u8],
}

struct Positive<'a> {
    id: &'a str,
    path: &'a str,
    lower_path: &'a str,
    source: &'a str,
    printed: &'a str,
    structural_projection: &'a [u8],
    structural_hash: &'a str,
    normalized_hash: &'a str,
    envelope: &'a str,
    lower: &'a [u8],
    base_identity: &'a str,
    types: Types<'a>,
    commands: [Cli<'a>; 4],
}

struct Evaluation<'a> {
    id: &'a str,
    source_id: &'a str,
    path: &'a str,
    input: &'a [u8],
    operands: [&'a str; 2],
    result_kind: &'a str,
    result_value: &'a str,
    run: Cli<'a>,
    evaluate: Cli<'a>,
}

struct Negative<'a> {
    id: &'a str,
    path: &'a str,
    source: &'a str,
    error: &'a str,
    commands: [Cli<'a>; 4],
}

struct Identity<'a> {
    id: &'a str,
    arms: [&'a str; 2],
    relations: [bool; 4],
}

struct DebugControl<'a> {
    id: &'a str,
    source: &'a str,
    compact: &'a str,
    pretty: &'a str,
    types: Types<'a>,
}

struct Roster<'a> {
    positive: Vec<Positive<'a>>,
    evaluation: Vec<Evaluation<'a>>,
    negative: Vec<Negative<'a>>,
    identity: Vec<Identity<'a>>,
    debug: Vec<DebugControl<'a>>,
}

fn decode_roster() -> Roster<'static> {
    let mut r = Reader(
        EXPECTED
            .strip_prefix(b"AXS-B-FIXTURE-1\0")
            .expect("fixture signature"),
    );
    let n = r.number();
    assert_eq!(n, 23);
    let positive = (0..n)
        .map(|_| Positive {
            id: r.string(),
            path: r.string(),
            lower_path: r.string(),
            source: r.string(),
            printed: r.string(),
            structural_projection: r.bytes(),
            structural_hash: r.string(),
            normalized_hash: r.string(),
            envelope: r.string(),
            lower: r.bytes(),
            base_identity: r.string(),
            types: r.types(),
            commands: [r.command(), r.command(), r.command(), r.command()],
        })
        .collect();
    let n = r.number();
    assert_eq!(n, 17);
    let evaluation = (0..n)
        .map(|_| Evaluation {
            id: r.string(),
            source_id: r.string(),
            path: r.string(),
            input: r.bytes(),
            operands: [r.string(), r.string()],
            result_kind: r.string(),
            result_value: r.string(),
            run: r.command(),
            evaluate: r.command(),
        })
        .collect();
    let n = r.number();
    assert_eq!(n, 41);
    let negative = (0..n)
        .map(|_| Negative {
            id: r.string(),
            path: r.string(),
            source: r.string(),
            error: r.string(),
            commands: [r.command(), r.command(), r.command(), r.command()],
        })
        .collect();
    let n = r.number();
    assert_eq!(n, 11);
    let identity = (0..n)
        .map(|_| Identity {
            id: r.string(),
            arms: [r.string(), r.string()],
            relations: [r.boolean(), r.boolean(), r.boolean(), r.boolean()],
        })
        .collect();
    let n = r.number();
    assert_eq!(n, 17);
    let debug = (0..n)
        .map(|_| DebugControl {
            id: r.string(),
            source: r.string(),
            compact: r.string(),
            pretty: r.string(),
            types: r.types(),
        })
        .collect();
    assert!(r.0.is_empty(), "fixture trailing bytes");
    Roster {
        positive,
        evaluation,
        negative,
        identity,
        debug,
    }
}

struct Sandbox(PathBuf);

impl Sandbox {
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("clock")
            .as_nanos();
        let path = std::env::temp_dir().join(format!(
            "axiom-axs-composition-{}-{stamp}",
            std::process::id()
        ));
        fs::create_dir(&path).expect("new isolated directory");
        let sandbox = Self(path);
        fs::create_dir(sandbox.0.join("fixtures")).expect("isolated fixtures");
        sandbox
    }

    fn write(&self, path: &str, data: &[u8]) -> std::io::Result<()> {
        // All paths are immutable, synthetic names from the sealed roster.
        assert!(path.starts_with("fixtures/"));
        assert!(path["fixtures/".len()..]
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'.'));
        fs::write(self.0.join(path), data)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        if let Err(e) = fs::remove_dir_all(&self.0) {
            eprintln!("cleanup failed for isolated AXS fixture directory: {e}");
        }
    }
}

#[derive(Default)]
struct Report {
    failures: Vec<String>,
    attempted: usize,
    observed: usize,
    passed: usize,
    blocked: usize,
    outcomes: Vec<String>,
}

impl Report {
    fn check(&mut self, case: &str, label: &str, ok: bool) -> bool {
        if !ok {
            self.failures.push(format!("{case}/{label}: mismatch"));
        }
        ok
    }

    fn block(&mut self, case: &str, label: &str) {
        self.blocked += 1;
        self.outcomes.push(format!("{case}/{label}: BLOCKED"));
        self.failures
            .push(format!("{case}/{label}: BLOCKED prerequisite"));
    }

    fn write(&mut self, sandbox: &Sandbox, case: &str, path: &str, data: &[u8]) -> bool {
        match sandbox.write(path, data) {
            Ok(()) => true,
            Err(e) => {
                self.failures.push(format!("{case}/{path}: {e}"));
                false
            }
        }
    }

    fn command(&mut self, cwd: &Path, case: &str, c: &Cli<'_>) -> Option<Vec<u8>> {
        self.attempted += 1;
        let label = c.argv[1..].join(" ");
        let result = match Command::new(EXE)
            .args(&c.argv[1..])
            .current_dir(cwd)
            .output()
        {
            Ok(result) => result,
            Err(e) => {
                self.outcomes.push(format!("{case}/{label}: SPAWN_ERROR"));
                self.failures.push(format!("{case}/{label}: spawn: {e}"));
                return None;
            }
        };
        self.observed += 1;
        let status = self.check(
            case,
            &format!("{label}/status"),
            result.status.code() == Some(c.status),
        );
        let stdout = self.check(
            case,
            &format!("{label}/stdout"),
            result.stdout == c.stdout,
        );
        let stderr = self.check(
            case,
            &format!("{label}/stderr"),
            result.stderr == c.stderr,
        );
        self.outcomes.push(format!(
            "{case}/{label}: {} code={:?} stdout={}B stderr={}B",
            if status && stdout && stderr { "PASS" } else { "FAIL" },
            result.status.code(),
            result.stdout.len(),
            result.stderr.len()
        ));
        if status && stdout && stderr {
            self.passed += 1;
            Some(result.stdout)
        } else {
            None
        }
    }

    fn finish(self, expected: usize) {
        assert_eq!(self.attempted + self.blocked, expected);
        assert_eq!(self.outcomes.len(), expected);
        for outcome in &self.outcomes {
            println!("{outcome}");
        }
        println!(
            "AXS composition prospective roster: attempted={} observed={} passed={} blocked={} failures={}",
            self.attempted,
            self.observed,
            self.passed,
            self.blocked,
            self.failures.len()
        );
        assert!(self.failures.is_empty(), "\n{}", self.failures.join("\n"));
        assert_eq!(self.observed, expected);
        assert_eq!(self.passed, expected);
    }
}

fn check_types(report: &mut Report, id: &str, graph: &Graph, types: &Types<'_>) {
    report.check(id, "input type names", types.inputs == ["I64", "I64"]);
    report.check(
        id,
        "output type name",
        types.output == "ResultI64ArithmeticError",
    );
    report.check(id, "input types", graph.input_types() == [Type::I64; 2]);
    report.check(
        id,
        "output type",
        graph.output_type() == Type::ResultI64ArithmeticError,
    );
    let actual = graph.input_types().map(Type::canonical_json);
    report.check(
        id,
        "input type0 JSON",
        actual[0].as_bytes() == types.input_json[0],
    );
    report.check(
        id,
        "input type1 JSON",
        actual[1].as_bytes() == types.input_json[1],
    );
    report.check(
        id,
        "output type JSON",
        graph.output_type().canonical_json().as_bytes() == types.output_json,
    );
}

struct Actual {
    projection: Vec<u8>,
    normalized: String,
    lower: Vec<u8>,
    base_identity: String,
}

fn check_graph(
    report: &mut Report,
    id: &str,
    graph: &Graph,
    p: &Positive<'_>,
) -> Option<Actual> {
    check_types(report, id, graph, &p.types);
    let envelope = graph.canonical();
    report.check(id, "library envelope", envelope == p.envelope);
    report.check(
        id,
        "library structural digest",
        graph.structural_hash() == p.structural_hash,
    );
    let normalized = graph.normalized_hash();
    report.check(
        id,
        "library normalized digest",
        normalized == p.normalized_hash,
    );
    report.check(id, "library print", graph.print() == p.printed);
    let projection = match axc1::decode(envelope.as_bytes()) {
        Ok(axc1::Value::Object(mut map)) => match map.remove("graph") {
            Some(value) => axc1::encode(&value).ok(),
            None => None,
        },
        _ => None,
    };
    let correct_projection = report.check(
        id,
        "library structural projection",
        projection.as_deref() == Some(p.structural_projection),
    );
    let lower = graph.lower_axir_p0().ok();
    let correct_lower = report.check(id, "library lower", lower.as_deref() == Some(p.lower));
    let hash = lower
        .as_deref()
        .and_then(|b| axc1::hash("axir.p0.structural", b).ok());
    let correct_hash = report.check(
        id,
        "library AXIR identity",
        hash.as_deref() == Some(p.base_identity),
    );
    if correct_projection && correct_lower && correct_hash {
        Some(Actual {
            projection: projection.expect("checked projection"),
            normalized,
            lower: lower.expect("checked lower"),
            base_identity: hash.expect("checked identity"),
        })
    } else {
        None
    }
}

fn check_positive_library(report: &mut Report, p: &Positive<'_>) -> Option<Actual> {
    let graph = match parse(p.source) {
        Ok(g) => g,
        Err(e) => {
            report.failures.push(format!("{}/library parse: {e}", p.id));
            return None;
        }
    };
    let actual = check_graph(report, p.id, &graph, p);
    let printed = graph.print();
    let label = format!("{}/roundtrip", p.id);
    match parse(&printed) {
        Ok(roundtrip) => {
            let _ = check_graph(report, &label, &roundtrip, p);
        }
        Err(e) => report.failures.push(format!("{label}/parse: {e}")),
    }
    actual
}

fn check_evaluation_library(report: &mut Report, e: &Evaluation<'_>, p: &Positive<'_>) {
    let graph = match parse(p.source) {
        Ok(g) => g,
        Err(err) => {
            report.failures.push(format!("{}/library parse: {err}", e.id));
            return;
        }
    };
    let a = e.operands[0].parse::<i64>().expect("sealed signed decimal");
    let b = e.operands[1].parse::<i64>().expect("sealed signed decimal");
    let result = graph.run(a, b);
    let ok = match (e.result_kind, e.result_value, result) {
        ("Ok", expected, Ok(value)) => value.to_string() == expected,
        ("Err", "Overflow", Err(ArithmeticError::Overflow)) => true,
        ("Err", "DivisionByZero", Err(ArithmeticError::DivisionByZero)) => true,
        _ => false,
    };
    report.check(e.id, "library evaluation", ok);
}

#[test]
fn public_composition_acceptance() {
    let roster = decode_roster();
    let sandbox = Sandbox::new();
    let mut report = Report::default();
    let mut actual = BTreeMap::new();
    let mut ready = BTreeMap::new();
    for p in &roster.positive {
        if let Some(g) = check_positive_library(&mut report, p) {
            let _ = actual.insert(p.id, g);
        }
        if !report.write(&sandbox, p.id, p.path, p.source.as_bytes()) {
            for c in &p.commands {
                report.block(p.id, &c.argv[1..].join(" "));
            }
            let _ = ready.insert(p.id, false);
            continue;
        }
        let _ = report.command(&sandbox.0, p.id, &p.commands[0]);
        let _ = report.command(&sandbox.0, p.id, &p.commands[1]);
        let lower_ready = match report.command(&sandbox.0, p.id, &p.commands[2]) {
            Some(bytes) if bytes == p.lower => report.write(&sandbox, p.id, p.lower_path, &bytes),
            Some(_) => {
                report.check(p.id, "verified lower agrees with sealed lower", false);
                false
            }
            None => false,
        };
        let _ = ready.insert(p.id, lower_ready);
        if lower_ready {
            let _ = report.command(&sandbox.0, p.id, &p.commands[3]);
        } else {
            report.block(p.id, &p.commands[3].argv[1..].join(" "));
        }
    }
    for e in &roster.evaluation {
        let p = roster
            .positive
            .iter()
            .find(|p| p.id == e.source_id)
            .expect("sealed linked source");
        check_evaluation_library(&mut report, e, p);
        // Re-materialize exact sealed source if an earlier file write failed;
        // the earlier commands remain blocked. Never substitute sealed lower.
        let source_ok = report.write(&sandbox, e.id, p.path, p.source.as_bytes());
        if source_ok {
            let _ = report.command(&sandbox.0, e.id, &e.run);
        } else {
            report.block(e.id, &e.run.argv[1..].join(" "));
        }
        let input_ok = report.write(&sandbox, e.id, e.path, e.input);
        if input_ok && ready.get(e.source_id) == Some(&true) {
            let _ = report.command(&sandbox.0, e.id, &e.evaluate);
        } else {
            report.block(e.id, &e.evaluate.argv[1..].join(" "));
        }
    }
    for n in &roster.negative {
        report.check(
            n.id,
            "library parser error",
            matches!(parse(n.source), Err(e) if e == n.error),
        );
        if report.write(&sandbox, n.id, n.path, n.source.as_bytes()) {
            for c in &n.commands {
                let _ = report.command(&sandbox.0, n.id, c);
            }
        } else {
            for c in &n.commands {
                report.block(n.id, &c.argv[1..].join(" "));
            }
        }
    }
    for i in &roster.identity {
        if let (Some(a), Some(b)) = (actual.get(i.arms[0]), actual.get(i.arms[1])) {
            report.check(
                i.id,
                "identity relations",
                [
                    a.projection == b.projection,
                    a.normalized == b.normalized,
                    a.lower == b.lower,
                    a.base_identity == b.base_identity,
                ] == i.relations,
            );
        } else {
            report
                .failures
                .push(format!("{}/library relations: BLOCKED prerequisite", i.id));
        }
    }
    for d in &roster.debug {
        match parse(d.source) {
            Ok(graph) => {
                check_types(&mut report, d.id, &graph, &d.types);
                report.check(
                    d.id,
                    "legacy compact Debug",
                    format!("{graph:?}") == d.compact,
                );
                report.check(
                    d.id,
                    "legacy pretty Debug",
                    format!("{graph:#?}") == d.pretty,
                );
            }
            Err(e) => report.failures.push(format!("{}/legacy parse: {e}", d.id)),
        }
    }
    // 23*4 + 17*2 + 41*4. Debug controls are library-only;
    // the independent RED overlap P1 graph, P3 lower, DBG02 is not new coverage.
    report.finish(290);
}
