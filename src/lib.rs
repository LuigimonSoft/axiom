#![forbid(unsafe_code)]

#[derive(Debug, PartialEq, Eq)]
pub enum ArithmeticError {
    Overflow,
    DivisionByZero,
}

impl ArithmeticError {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Overflow => "OVERFLOW",
            Self::DivisionByZero => "DIVISION_BY_ZERO",
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum Operation {
    Add,
    Sub,
    Mul,
    Div,
}

pub fn evaluate(op: Operation, a: i64, b: i64) -> Result<i64, ArithmeticError> {
    let result = match op {
        Operation::Add => a.checked_add(b),
        Operation::Sub => a.checked_sub(b),
        Operation::Mul => a.checked_mul(b),
        Operation::Div => {
            if b == 0 {
                return Err(ArithmeticError::DivisionByZero);
            }
            a.checked_div(b)
        }
    };
    result.ok_or(ArithmeticError::Overflow)
}

pub mod axc1;
pub mod axs;
pub mod evidence;
pub mod wire;
