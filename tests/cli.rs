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
