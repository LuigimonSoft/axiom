//! Typed execution core; caller must supply a validated unit and validated inputs.
use super::budget::Budget;
use super::diagnostic::{Failure, Location, R};

#[derive(Clone, Copy)]
pub enum Ref {
    Input(usize),
    Node(usize),
}
#[derive(Clone, Copy)]
pub enum Op {
    Add,
    Sub,
    Mul,
    Div,
}
#[derive(Clone, Copy)]
pub enum Expr {
    Const(i64),
    Binary(Op, Ref, Ref),
}
pub struct Instruction {
    pub id: String,
    pub expr: Expr,
}
pub struct Graph {
    pub inputs: usize,
    pub instructions: Vec<Instruction>,
    pub ret: Ref,
}

fn resolve(r: Ref, inputs: &[i64], values: &[i64]) -> R<i64> {
    match r {
        Ref::Input(i) => inputs.get(i),
        Ref::Node(i) => values.get(i),
    }
    .copied()
    .ok_or_else(|| Failure::minimal("INTERNAL.FAILURE"))
}

pub fn evaluate(graph: &Graph, inputs: &[i64], work: &mut Budget) -> R<i64> {
    if inputs.len() != graph.inputs {
        return Err(Failure::minimal("INTERNAL.FAILURE"));
    }
    let mut values = Vec::with_capacity(graph.instructions.len());
    for (i, instruction) in graph.instructions.iter().enumerate() {
        let loc = Some(Location::Canonical(format!("/instructions/{i}")));
        work.charge(1, [0, 9, i, 0], loc.clone()).map_err(|mut f| {
            f.node = Some(instruction.id.clone());
            f
        })?;
        let failure = |rule, check| {
            let mut f = Failure::new(rule, [0, 9, i, check], loc.clone());
            f.node = Some(instruction.id.clone());
            f
        };
        let value = match instruction.expr {
            Expr::Const(v) => v,
            Expr::Binary(op, a, b) => {
                let a = resolve(a, inputs, &values)?;
                let b = resolve(b, inputs, &values)?;
                let operation = match op {
                    Op::Add => axiom::Operation::Add,
                    Op::Sub => axiom::Operation::Sub,
                    Op::Mul => axiom::Operation::Mul,
                    Op::Div => axiom::Operation::Div,
                };
                axiom::evaluate(operation, a, b).map_err(|error| match error {
                    axiom::ArithmeticError::DivisionByZero => failure("EVAL.DIV_ZERO", 0),
                    axiom::ArithmeticError::Overflow => failure("EVAL.OVERFLOW", 1),
                })?
            }
        };
        values.push(value);
    }
    resolve(graph.ret, inputs, &values)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn public_dependency_chain() {
        let graph = Graph {
            inputs: 3,
            instructions: vec![
                Instruction {
                    id: "sum".into(),
                    expr: Expr::Binary(Op::Add, Ref::Input(0), Ref::Input(1)),
                },
                Instruction {
                    id: "quotient".into(),
                    expr: Expr::Binary(Op::Div, Ref::Node(0), Ref::Input(2)),
                },
            ],
            ret: Ref::Node(1),
        };
        assert_eq!(
            evaluate(&graph, &[5, 7, 3], &mut Budget::default()).ok(),
            Some(4)
        );
        let f = evaluate(&graph, &[i64::MAX, 1, 0], &mut Budget::default())
            .err()
            .unwrap();
        assert_eq!(f.rule, "EVAL.OVERFLOW");
        assert_eq!(f.rank, Some([0, 9, 0, 1]));
        let f = evaluate(&graph, &[5, 7, 0], &mut Budget::default())
            .err()
            .unwrap();
        assert_eq!(f.rule, "EVAL.DIV_ZERO");
        assert_eq!(f.rank, Some([0, 9, 1, 0]));
    }
}
