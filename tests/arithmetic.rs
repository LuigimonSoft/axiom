use axiom::{evaluate, ArithmeticError::*, Operation::*};

#[test]
fn ordinary_operations() {
    assert_eq!(evaluate(Add, 12, 4), Ok(16));
    assert_eq!(evaluate(Sub, 12, 4), Ok(8));
    assert_eq!(evaluate(Mul, 12, 4), Ok(48));
    assert_eq!(evaluate(Div, 12, 4), Ok(3));
}

#[test]
fn boundaries() {
    assert_eq!(evaluate(Add, i64::MAX, 1), Err(Overflow));
    assert_eq!(evaluate(Sub, i64::MIN, 1), Err(Overflow));
    assert_eq!(evaluate(Mul, i64::MIN, -1), Err(Overflow));
    assert_eq!(evaluate(Div, i64::MIN, -1), Err(Overflow));
    assert_eq!(evaluate(Div, 0, 0), Err(DivisionByZero));
    assert_eq!(evaluate(Div, i64::MIN, 0), Err(DivisionByZero));
    assert_eq!(evaluate(Div, -7, 3), Ok(-2));
    assert_eq!(evaluate(Div, 7, -3), Ok(-2));
}

#[test]
fn differential_i128() {
    let edges = [
        i64::MIN,
        i64::MIN + 1,
        -2,
        -1,
        0,
        1,
        2,
        i64::MAX - 1,
        i64::MAX,
    ];
    let check = |a: i64, b: i64| {
        let x = i128::from(a);
        let y = i128::from(b);
        for op in [Add, Sub, Mul, Div] {
            let expected = match op {
                Add => Ok(x + y),
                Sub => Ok(x - y),
                Mul => Ok(x * y),
                Div if y == 0 => Err(DivisionByZero),
                Div => Ok(x / y),
            }
            .and_then(|v| i64::try_from(v).map_err(|_| Overflow));
            assert_eq!(evaluate(op, a, b), expected, "{op:?} {a} {b}");
        }
    };
    for a in edges {
        for b in edges {
            check(a, b);
        }
    }
    let mut state = 42_u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as i64
    };
    for i in 0..10_000 {
        let a = next();
        let b = next();
        if i % 2 == 0 {
            check(a, b);
        } else {
            check(a, edges[i % edges.len()]);
        }
    }
}
