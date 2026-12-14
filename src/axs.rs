//! Experimental typed, pure, single-operation graph.
use crate::{evaluate, ArithmeticError, Operation};
#[derive(Debug)]
pub struct Graph {
    pub name: String,
    pub operation: Operation,
    pub operands: [usize; 2],
}
fn identifier(s: &str) -> bool {
    if s.len() > 128
        || matches!(
            s,
            "unit"
                | "input"
                | "output"
                | "effects"
                | "return"
                | "end"
                | "I64"
                | "Result"
                | "ArithmeticError"
        )
    {
        return false;
    }
    let mut b = s.bytes();
    matches!(b.next(), Some(c) if c.is_ascii_alphabetic() || c == b'_')
        && b.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}
pub fn parse(source: &str) -> Result<Graph, &'static str> {
    let t: Vec<_> = source.split_whitespace().collect();
    // Fixed grammar: unit NAME input a:I64 b:I64 output Result<I64,ArithmeticError> effects {} return checked.OP X Y end
    if t.len() != 14
        || t[0] != "unit"
        || !identifier(t[1])
        || t[2..10]
            != [
                "input",
                "a:I64",
                "b:I64",
                "output",
                "Result<I64,ArithmeticError>",
                "effects",
                "{}",
                "return",
            ]
        || t[13] != "end"
    {
        return Err("AXS_SYNTAX");
    }
    let operation = match t[10] {
        "checked.add" => Operation::Add,
        "checked.sub" => Operation::Sub,
        "checked.mul" => Operation::Mul,
        "checked.div" => Operation::Div,
        _ => return Err("AXS_UNKNOWN_OPERATION"),
    };
    let index = |s| match s {
        "a" => Ok(0),
        "b" => Ok(1),
        _ => Err("AXS_UNKNOWN_INPUT"),
    };
    Ok(Graph {
        name: t[1].into(),
        operation,
        operands: [index(t[11])?, index(t[12])?],
    })
}
impl Graph {
    pub fn run(&self, a: i64, b: i64) -> Result<i64, ArithmeticError> {
        let inputs = [a, b];
        evaluate(
            self.operation,
            inputs[self.operands[0]],
            inputs[self.operands[1]],
        )
    }
    pub fn canonical(&self) -> String {
        let op = match self.operation {
            Operation::Add => "add",
            Operation::Sub => "sub",
            Operation::Mul => "mul",
            Operation::Div => "div",
        };
        format!("{{\"schema\":\"axs-preview-1\",\"unit\":\"{}\",\"inputs\":[\"I64\",\"I64\"],\"nodes\":[{{\"op\":\"checked.{}\",\"args\":[{},{}],\"type\":\"Result<I64,ArithmeticError>\"}}],\"effects\":[]}}", self.name, op, self.operands[0], self.operands[1])
    }
}
