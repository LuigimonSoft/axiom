use axiom::{evaluate, ArithmeticError, Operation};

#[test]
fn arithmetic_contract() {
    let mut values: Vec<i64> = (-32..=32).collect();
    values.extend([i64::MIN, i64::MIN + 1, i64::MAX - 1, i64::MAX]);
    for a in values.iter().copied() {
        for b in values.iter().copied() {
            let x = i128::from(a);
            let y = i128::from(b);
            for op in [
                Operation::Add,
                Operation::Sub,
                Operation::Mul,
                Operation::Div,
            ] {
                let expected = match op {
                    Operation::Div if b == 0 => Err(ArithmeticError::DivisionByZero),
                    _ => {
                        let wide = match op {
                            Operation::Add => x + y,
                            Operation::Sub => x - y,
                            Operation::Mul => x * y,
                            Operation::Div => x / y,
                        };
                        i64::try_from(wide).map_err(|_| ArithmeticError::Overflow)
                    }
                };
                assert_eq!(evaluate(op, a, b), expected, "{op:?}: {a}, {b}");
            }
        }
    }
}
