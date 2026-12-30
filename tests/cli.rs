use std::process::Command;

#[test]
fn json_protocol() {
    for (args, expected) in [
        (["add", "12", "4"], "{\"ok\":\"16\"}\n"),
        (
            ["add", "9223372036854775807", "0"],
            "{\"ok\":\"9223372036854775807\"}\n",
        ),
        (["div", "12", "0"], "{\"error\":\"DIVISION_BY_ZERO\"}\n"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_axiom"))
            .args(args)
            .output()
            .unwrap();
        assert!(output.status.success());
        assert_eq!(String::from_utf8(output.stdout).unwrap(), expected);
    }
}

#[test]
fn invalid_input() {
    let output = Command::new(env!("CARGO_BIN_EXE_axiom"))
        .args(["add", "9223372036854775808", "1"])
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(output.stdout.is_empty());
}

#[test]
fn canonical_literals_and_priority() {
    for (a, b, expected) in [
        ("+1", "007", "bad_literal"),
        ("-0", "1", "bad_literal"),
        ("9223372036854775808", "+1", "out_of_range"),
        ("1", "01", "bad_literal"),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_axiom"))
            .args(["add", a, b])
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(2));
        assert!(output.stdout.is_empty());
        assert_eq!(String::from_utf8(output.stderr).unwrap().trim(), expected);
    }
}

fn wire_input(input: &str) -> std::process::Output {
    use std::io::Write;
    use std::process::Stdio;

    let mut child = Command::new(env!("CARGO_BIN_EXE_axiom"))
        .arg("wire")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    child.wait_with_output().unwrap()
}

#[test]
fn wire_lowercase_hex_and_clean_rejection() {
    let valid = wire_input("6d756c\t2d31\t32\n");
    assert_eq!(valid.status.code(), Some(0));
    assert_eq!(valid.stdout, b"ok\t-2\n");
    assert!(valid.stderr.is_empty());

    for input in [
        "6D756C\t31\t32\n",
        "6D756c\t31\t32\n",
        "6d756C\t31\t32\n",
        "6d756c\t2D31\t32\n",
        "6d756\t31\t32\n",
        "6d756c\t3\t32\n",
        "6d756c\t31\t3\n",
        "6d756c\tgg\t32\n",
        "6d756c\tff\t32\n",
    ] {
        let output = wire_input(input);
        assert_eq!(output.status.code(), Some(2), "{input:?}");
        assert!(output.stdout.is_empty(), "{input:?}");
        assert_eq!(output.stderr, b"invalid hex UTF-8\n", "{input:?}");
    }
}

#[test]
fn wire_batch_response_contract() {
    let output = wire_input(concat!(
        "616464\t32\t33\n",
        "737562\t32\t33\n",
        "646976\t31\t30\n",
        "7061727365\t30\t\n",
        "756e6b6e6f776e\t31\t32\n",
        "616464\t3031\t32\n",
    ));
    assert_eq!(output.status.code(), Some(0));
    assert_eq!(
        output.stdout,
        b"ok\t5\nok\t-1\nerr\tdiv_zero\nok\t0\nerr\tbad_op\nerr\tbad_literal\n"
    );
    assert!(output.stderr.is_empty());

    for input in ["\n", "616464\t31\n", "616464\t31\t32\t33\n"] {
        let output = wire_input(input);
        assert_eq!(output.status.code(), Some(2), "{input:?}");
        assert!(output.stdout.is_empty(), "{input:?}");
        assert_eq!(output.stderr, b"expected three hex fields\n", "{input:?}");
    }
}

#[test]
fn axs_run_process_envelope() {
    use std::fs;
    use std::path::PathBuf;
    use std::process::Stdio;

    const A: &[u8] = b"unit addition\ninput a:I64 b:I64\noutput Result<I64,ArithmeticError>\neffects {}\nreturn checked.add a b\nend\n";
    const D: &[u8] = b"unit addition\ninput a:I64 b:I64\noutput Result<I64,ArithmeticError>\neffects {}\nreturn checked.div a b\nend\n";
    assert_eq!(A, include_bytes!("../examples/add.axm"));
    let dir = std::env::temp_dir().join(format!("axiom-run-envelope-{}", std::process::id()));
    fs::create_dir(&dir).expect("exclusive fixture directory");
    struct Cleanup(PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(dir.clone());
    let dir = fs::canonicalize(dir).expect("absolute fixture directory");
    let a_path = dir.join("a.axm");
    let d_path = dir.join("d.axm");
    fs::write(&a_path, A).expect("fixture A");
    fs::write(&d_path, D).expect("fixture D");
    type Case<'a> = (
        &'a str,
        &'a PathBuf,
        &'a str,
        &'a str,
        i32,
        &'a [u8],
        &'a [u8],
    );
    let cases: [Case<'_>; 5] = [
        ("RUN-01", &a_path, "12", "4", 0, b"{\"ok\":\"16\"}\n", b""),
        (
            "RUN-02",
            &a_path,
            "9223372036854775807",
            "1",
            0,
            b"{\"error\":\"OVERFLOW\"}\n",
            b"",
        ),
        (
            "RUN-03",
            &d_path,
            "12",
            "0",
            0,
            b"{\"error\":\"DIVISION_BY_ZERO\"}\n",
            b"",
        ),
        ("RUN-04", &a_path, "+1", "1", 2, b"", b"bad_literal\n"),
        (
            "RUN-05",
            &a_path,
            "9223372036854775808",
            "1",
            2,
            b"",
            b"out_of_range\n",
        ),
    ];
    let bin = fs::canonicalize(env!("CARGO_BIN_EXE_axiom")).expect("absolute binary");
    for (id, fixture, a, b, code, stdout, stderr) in cases {
        let output = Command::new(&bin)
            .arg("run")
            .arg(fixture)
            .args(["--a", a, "--b", b])
            .stdin(Stdio::null())
            .output()
            .unwrap_or_else(|error| panic!("{id}: launch failed: {error}"));
        assert_eq!(output.status.code(), Some(code), "{id}: exit");
        assert_eq!(output.stdout.as_slice(), stdout, "{id}: stdout");
        assert_eq!(output.stderr.as_slice(), stderr, "{id}: stderr");
    }
}
