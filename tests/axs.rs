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
