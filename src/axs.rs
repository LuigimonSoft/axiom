//! Experimental typed, pure, single-operation graph.
use crate::{evaluate, ArithmeticError, Operation};
#[derive(Debug)]
pub struct Graph {
    name: String,
    operation: Operation,
    operands: [Input; 2],
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Input {
    A,
    B,
}

impl Input {
    fn index(self) -> usize {
        match self {
            Self::A => 0,
            Self::B => 1,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Type {
    I64,
    ArithmeticError,
    ResultI64ArithmeticError,
}

impl Type {
    pub fn canonical_json(self) -> &'static str {
        match self {
            Self::I64 => r#"{"kind":"I64"}"#,
            Self::ArithmeticError => r#"{"kind":"ArithmeticError"}"#,
            Self::ResultI64ArithmeticError => {
                r#"{"err":{"kind":"ArithmeticError"},"kind":"Result","ok":{"kind":"I64"}}"#
            }
        }
    }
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
        "a" => Ok(Input::A),
        "b" => Ok(Input::B),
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
            inputs[self.operands[0].index()],
            inputs[self.operands[1].index()],
        )
    }
    pub fn input_types(&self) -> [Type; 2] {
        [Type::I64; 2]
    }

    pub fn output_type(&self) -> Type {
        Type::ResultI64ArithmeticError
    }

    fn op_name(&self) -> &'static str {
        match self.operation {
            Operation::Add => "checked.add",
            Operation::Sub => "checked.sub",
            Operation::Mul => "checked.mul",
            Operation::Div => "checked.div",
        }
    }

    /// Lower this parsed AXS graph to canonical AXIR P0.2 Unit bytes.
    ///
    /// Preserves the unit name and operand order, including repeated inputs.
    /// This is independent of the AXS structural and normalized projections.
    pub fn lower_axir_p0(&self) -> Result<Vec<u8>, &'static str> {
        use crate::axc1::{encode, Value};

        fn object<const N: usize>(entries: [(&str, Value); N]) -> Value {
            Value::Object(entries.into_iter().map(|(k, v)| (k.into(), v)).collect())
        }

        fn string(s: &str) -> Value {
            Value::String(s.into())
        }

        let args = self
            .operands
            .iter()
            .map(|input| object([("input", Value::Int(input.index() as i64))]))
            .collect();
        encode(&object([
            ("contract", string("p0.2")),
            ("effects", Value::Array(vec![])),
            ("inputs", Value::Array(vec![string("I64"), string("I64")])),
            (
                "instructions",
                Value::Array(vec![object([
                    ("args", Value::Array(args)),
                    ("id", string("result")),
                    ("op", string(self.op_name())),
                    ("type", string("I64")),
                ])]),
            ),
            ("return", object([("node", string("result"))])),
            ("return_type", string("Result<I64,ArithmeticError>")),
            ("schema", string("axir-p0-v1")),
            ("unit", string(&self.name)),
        ]))
    }

    pub fn print(&self) -> String {
        format!(
            "unit {}\ninput a:I64 b:I64\noutput Result<I64,ArithmeticError>\neffects {{}}\nreturn {} {} {}\nend\n",
            self.name,
            self.op_name(),
            self.operands[0].name(),
            self.operands[1].name()
        )
    }

    fn projection(&self, normalized: bool) -> String {
        let mut operands = self.operands;
        if normalized && matches!(self.operation, Operation::Add | Operation::Mul) {
            operands.sort();
        }
        let unit = if normalized {
            String::new()
        } else {
            format!(",\"unit\":\"{}\"", self.name)
        };
        format!(
            "{{\"effects\":[],\"inputs\":[{},{}],\"nodes\":[{{\"args\":[{},{}],\"op\":\"{}\",\"type\":{}}}],\"schema\":\"axs-preview-3\"{unit}}}",
            self.input_types()[0].canonical_json(),
            self.input_types()[1].canonical_json(),
            operands[0].index(),
            operands[1].index(),
            self.op_name(),
            self.output_type().canonical_json()
        )
    }

    pub fn structural_hash(&self) -> String {
        crate::axc1::hash("axs.structural", self.projection(false).as_bytes())
            .expect("constant valid domain")
    }

    pub fn normalized_hash(&self) -> String {
        crate::axc1::hash("axs.normalized", self.projection(true).as_bytes())
            .expect("constant valid domain")
    }

    pub fn canonical(&self) -> String {
        format!(
            "{{\"graph\":{},\"normalized_hash\":\"{}\",\"structural_hash\":\"{}\"}}",
            self.projection(false),
            self.normalized_hash(),
            self.structural_hash()
        )
    }
}
