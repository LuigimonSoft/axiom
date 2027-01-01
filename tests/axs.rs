use axiom::{axs::parse, wire::eval};
#[test]
fn graph() {
    let g = parse(include_str!("../examples/add.axm")).unwrap();
    assert_eq!(g.run(12, 4), Ok(16));
    assert!(g.run(i64::MAX, 1).is_err());
    assert!(parse("unit broken").is_err());
    assert!(parse(&include_str!("../examples/add.axm").replace("add a b", "add a c")).is_err());
}
#[test]
fn wire_errors() {
    for s in ["-0", "+1", "01", "１２３", "", "1\n"] {
        assert_eq!(eval("parse", s, ""), Err("bad_literal"));
    }
    assert_eq!(
        eval("parse", "9223372036854775808", ""),
        Err("out_of_range")
    );
    assert_eq!(eval("div", "-9223372036854775808", "-1"), Err("overflow"));
    assert_eq!(eval("mul", "-1", "-9223372036854775808"), Err("overflow"));
    assert_eq!(eval("bad", "x", "x"), Err("bad_op"));
}

#[test]
fn semantic_identity() {
    let source = include_str!("../examples/add.axm");
    let a = parse(source).unwrap();
    let b = parse(&source.replace("add a b", "add b a")).unwrap();
    assert_ne!(a.structural_hash(), b.structural_hash());
    assert_eq!(a.normalized_hash(), b.normalized_hash());
    for op in ["mul", "sub", "div"] {
        let left = parse(&source.replace("add a b", &format!("{op} a b"))).unwrap();
        let right = parse(&source.replace("add a b", &format!("{op} b a"))).unwrap();
        assert_ne!(left.structural_hash(), right.structural_hash());
        assert_eq!(
            left.normalized_hash() == right.normalized_hash(),
            op == "mul"
        );
    }
    let renamed = parse(&format!(
        "unit renamed\n{}",
        source.split_once('\n').unwrap().1
    ))
    .unwrap();
    assert_ne!(a.structural_hash(), renamed.structural_hash());
    assert_eq!(a.normalized_hash(), renamed.normalized_hash());
    let roundtrip = parse(&a.print()).unwrap();
    assert_eq!(a.canonical(), roundtrip.canonical());
    assert_eq!(a.print(), roundtrip.print());
    assert_eq!(
        axiom::axc1::canonicalize(a.canonical().as_bytes()).unwrap(),
        a.canonical().as_bytes()
    );
}

#[test]
fn preview3_identity_reference() {
    let source = include_str!("../examples/add.axm").replace("add a b", "add b a");
    let graph = parse(&source).unwrap();
    let projection = r#"{"effects":[],"inputs":[{"kind":"I64"},{"kind":"I64"}],"nodes":[{"args":[1,0],"op":"checked.add","type":{"err":{"kind":"ArithmeticError"},"kind":"Result","ok":{"kind":"I64"}}}],"schema":"axs-preview-3","unit":"addition"}"#;
    let normalized_projection = r#"{"effects":[],"inputs":[{"kind":"I64"},{"kind":"I64"}],"nodes":[{"args":[0,1],"op":"checked.add","type":{"err":{"kind":"ArithmeticError"},"kind":"Result","ok":{"kind":"I64"}}}],"schema":"axs-preview-3"}"#;
    let structural = "axc1-sha256:402a52769b74f43d3168175880b3818f45aa8732704f6706a9988866abad2f80";
    let normalized = "axc1-sha256:7cb106e4b6104742e108b5b07523d0a2b801b2e6dabbde7db9b554cfc34607b2";
    assert_eq!(
        axiom::axc1::hash("axs.normalized", normalized_projection.as_bytes()).unwrap(),
        normalized
    );
    assert_eq!(graph.structural_hash(), structural);
    assert_eq!(graph.normalized_hash(), normalized);
    assert_eq!(
        graph.canonical(),
        format!(
            "{{\"graph\":{projection},\"normalized_hash\":\"{normalized}\",\"structural_hash\":\"{structural}\"}}"
        )
    );
}

#[test]
fn identifier_length_boundary() {
    let source = include_str!("../examples/add.axm");
    assert!(parse(&source.replace("addition", &"a".repeat(128))).is_ok());
    assert_eq!(
        parse(&source.replace("addition", &"a".repeat(129))).unwrap_err(),
        "AXS_SYNTAX"
    );
}

#[test]
fn legacy_parser_compound_error_precedence() {
    for (id, source, expected) in [
        (
            "extra_and_unknown_op",
            "unit u input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} return checked.pow a b end extra",
            "AXS_SYNTAX",
        ),
        (
            "bad_end_and_unknown_op",
            "unit u input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} return checked.pow a b stop",
            "AXS_SYNTAX",
        ),
        (
            "bad_end_and_invalid_operand",
            "unit u input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} return checked.add a c stop",
            "AXS_SYNTAX",
        ),
        (
            "unknown_op_and_invalid_operands",
            "unit u input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} return checked.pow c d end",
            "AXS_UNKNOWN_OPERATION",
        ),
    ] {
        assert_eq!(parse(source).unwrap_err(), expected, "{id}");
    }
}
