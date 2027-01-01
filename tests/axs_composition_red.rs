use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

struct Scratch(PathBuf);

impl Scratch {
    fn new() -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let parent = std::env::temp_dir().canonicalize().unwrap();
        for _ in 0..1024 {
            let path = parent.join(format!(
                "axiom-composition-red-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("scratch creation: {e}"),
            }
        }
        panic!("scratch creation exhausted");
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn check(verb: &str, fixture: &str, source: &[u8], expected: &[u8]) {
    let scratch = Scratch::new();
    fs::create_dir(scratch.0.join("fixtures")).unwrap();
    fs::write(scratch.0.join(fixture), source).unwrap();
    let executable = PathBuf::from(env!("CARGO_BIN_EXE_axiom"));
    assert!(executable.is_absolute());
    let output = Command::new(executable)
        .current_dir(&scratch.0)
        .args([verb, fixture])
        .output()
        .unwrap();
    assert_eq!(
        (
            output.status.code(),
            output.stdout.as_slice(),
            output.stderr.as_slice()
        ),
        (Some(0), expected, b"".as_slice()),
        "{verb} {fixture}"
    );
}

#[test]
fn composition_p1_graph() {
    check(
        "graph",
        "fixtures/P1.axs",
        b"unit u input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} let s = checked.add a b let r = checked.mul s b return r end",
        concat!(r#"{"graph":{"effects":[],"inputs":[{"kind":"I64"},{"kind":"I64"}],"nodes":[{"args":[{"input":0},{"input":1}],"id":"s","op":"checked.add","type":{"kind":"I64"}},{"args":[{"node":"s"},{"input":1}],"id":"r","op":"checked.mul","type":{"kind":"I64"}}],"return":{"node":"r"},"return_type":{"err":{"kind":"ArithmeticError"},"kind":"Result","ok":{"kind":"I64"}},"schema":"axs-composition-preview-1","unit":"u"},"normalized_hash":"axc1-sha256:9b1df8c1af50a44d459f7f56f20873b5bd90a6058a18a9656521c9f8fb43029c","structural_hash":"axc1-sha256:fa825e1cf505293b5c791f8fa003541fc588b59cc400e984df6d5998e1487f55"}"#, "\n").as_bytes(),
    );
}

#[test]
fn composition_p3_lower() {
    check(
        "lower",
        "fixtures/P3.axs",
        b"unit u input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} let x = checked.add a a let y = checked.div b b let r = checked.sub x y return r end",
        br#"{"contract":"p0.2","effects":[],"inputs":["I64","I64"],"instructions":[{"args":[{"input":0},{"input":0}],"id":"x","op":"checked.add","type":"I64"},{"args":[{"input":1},{"input":1}],"id":"y","op":"checked.div","type":"I64"},{"args":[{"node":"x"},{"node":"y"}],"id":"r","op":"checked.sub","type":"I64"}],"return":{"node":"r"},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"u"}"#,
    );
}

#[test]
fn legacy_dbg02() {
    let graph = axiom::axs::parse(
        "unit u input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} return checked.add a b end",
    )
    .unwrap();
    assert_eq!(
        (format!("{graph:?}"), format!("{graph:#?}")),
        (
            "Graph { name: \"u\", operation: Add, operands: [A, B] }".to_owned(),
            "Graph {\n    name: \"u\",\n    operation: Add,\n    operands: [\n        A,\n        B,\n    ],\n}".to_owned(),
        )
    );
}
