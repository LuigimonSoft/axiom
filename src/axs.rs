//! Experimental typed, pure AXS graph.
use crate::{evaluate, ArithmeticError, Operation};
use std::fmt;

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

#[derive(Clone, Debug)]
enum RefValue {
    Input(Input),
    Node(usize),
}

#[derive(Clone)]
struct Binding {
    name: String,
    value: BindingValue,
}

#[derive(Clone)]
enum BindingValue {
    Binary {
        operation: Operation,
        operands: [RefValue; 2],
    },
    Const(i64),
}

// Preserve the exact established compact and pretty binary Binding Debug.
impl fmt::Debug for Binding {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut debug = f.debug_struct("Binding");
        debug.field("name", &self.name);
        match &self.value {
            BindingValue::Binary {
                operation,
                operands,
            } => debug
                .field("operation", operation)
                .field("operands", operands),
            BindingValue::Const(value) => debug.field("literal", value),
        };
        debug.finish()
    }
}

#[derive(Clone, Debug)]
enum Body {
    Legacy {
        operation: Operation,
        operands: [Input; 2],
    },
    Composition {
        bindings: Vec<Binding>,
        result: usize,
    },
}

pub struct Graph {
    name: String,
    body: Body,
}

// Preserve the legacy derived-Debug spelling and field order explicitly.
impl fmt::Debug for Graph {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.body {
            Body::Legacy {
                operation,
                operands,
            } => f
                .debug_struct("Graph")
                .field("name", &self.name)
                .field("operation", operation)
                .field("operands", operands)
                .finish(),
            Body::Composition { bindings, result } => f
                .debug_struct("Graph")
                .field("name", &self.name)
                .field("bindings", bindings)
                .field("result", result)
                .finish(),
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

fn identifier_spelling(s: &str) -> bool {
    if s.is_empty() || s.len() > 128 {
        return false;
    }
    let mut b = s.bytes();
    matches!(b.next(), Some(c) if c.is_ascii_alphabetic() || c == b'_')
        && b.all(|c| c.is_ascii_alphanumeric() || c == b'_')
}

fn identifier(s: &str) -> bool {
    identifier_spelling(s)
        && !matches!(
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
}

fn operation(s: &str) -> Result<Operation, &'static str> {
    match s {
        "checked.add" => Ok(Operation::Add),
        "checked.sub" => Ok(Operation::Sub),
        "checked.mul" => Ok(Operation::Mul),
        "checked.div" => Ok(Operation::Div),
        _ => Err("AXS_UNKNOWN_OPERATION"),
    }
}

fn op_name(op: Operation) -> &'static str {
    match op {
        Operation::Add => "checked.add",
        Operation::Sub => "checked.sub",
        Operation::Mul => "checked.mul",
        Operation::Div => "checked.div",
    }
}

fn input(s: &str) -> Result<Input, &'static str> {
    match s {
        "a" => Ok(Input::A),
        "b" => Ok(Input::B),
        _ => Err("AXS_UNKNOWN_INPUT"),
    }
}

pub fn parse(source: &str) -> Result<Graph, &'static str> {
    let t: Vec<_> = source.split_whitespace().collect();
    if t.get(9) == Some(&"let") {
        parse_composition(&t)
    } else {
        parse_legacy(&t)
    }
}

fn parse_legacy(t: &[&str]) -> Result<Graph, &'static str> {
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
    let op = operation(t[10])?;
    Ok(Graph {
        name: t[1].into(),
        body: Body::Legacy {
            operation: op,
            operands: [input(t[11])?, input(t[12])?],
        },
    })
}

// Canonical decimal only, matching the signed I64 domain.
fn const_literal(s: &str) -> Result<i64, &'static str> {
    if s == "0" {
        return Ok(0);
    }
    let digits = s.strip_prefix('-').unwrap_or(s);
    if !matches!(digits.as_bytes().first().copied(), Some(b'1'..=b'9'))
        || !digits.bytes().all(|b| b.is_ascii_digit())
    {
        return Err("AXS_SYNTAX");
    }
    s.parse().map_err(|_| "AXS_SYNTAX")
}

fn parse_composition(t: &[&str]) -> Result<Graph, &'static str> {
    if t.len() < 22
        || t[0] != "unit"
        || !identifier(t[1])
        || t[2..9]
            != [
                "input",
                "a:I64",
                "b:I64",
                "output",
                "Result<I64,ArithmeticError>",
                "effects",
                "{}",
            ]
    {
        return Err("AXS_SYNTAX");
    }
    // Phase A: walk exactly five tokens for const.i64, six for all other
    // opcode spellings. Finish framing and spelling before any phase B error.
    let mut positions = Vec::new();
    let mut p = 9;
    while t.get(p) == Some(&"let") {
        if positions.len() == 64
            || t.get(p + 2) != Some(&"=")
            || !identifier_spelling(t.get(p + 1).copied().ok_or("AXS_SYNTAX")?)
        {
            return Err("AXS_SYNTAX");
        }
        let op = t.get(p + 3).ok_or("AXS_SYNTAX")?;
        let width = if *op == "const.i64" { 5 } else { 6 };
        if p + width > t.len() {
            return Err("AXS_SYNTAX");
        }
        positions.push(p);
        p += width;
    }
    let count = positions.len();
    let ret = p;
    if !(2..=64).contains(&count) || t.len() != ret + 3 || t[ret] != "return" || t[ret + 2] != "end"
    {
        return Err("AXS_SYNTAX");
    }

    // Phase B: reserved/duplicate, operation, then literal or left/right refs.
    let mut names: Vec<String> = Vec::with_capacity(count);
    let mut bindings: Vec<Binding> = Vec::with_capacity(count);
    for p in positions {
        let name = t[p + 1];
        if !identifier(name)
            || matches!(name, "let" | "a" | "b")
            || names.iter().any(|n| n.as_str() == name)
        {
            return Err("AXS_SYNTAX");
        }
        let value = if t[p + 3] == "const.i64" {
            BindingValue::Const(const_literal(t[p + 4])?)
        } else {
            let op = operation(t[p + 3])?;
            let resolve = |s: &str, prior: &[String]| -> Result<RefValue, &'static str> {
                if s == "a" {
                    Ok(RefValue::Input(Input::A))
                } else if s == "b" {
                    Ok(RefValue::Input(Input::B))
                } else if let Some(index) = prior.iter().position(|n| n.as_str() == s) {
                    Ok(RefValue::Node(index))
                } else {
                    Err("AXS_UNKNOWN_INPUT")
                }
            };
            let left = resolve(t[p + 4], &names)?;
            let right = resolve(t[p + 5], &names)?;
            BindingValue::Binary {
                operation: op,
                operands: [left, right],
            }
        };
        names.push(name.into());
        bindings.push(Binding {
            name: name.into(),
            value,
        });
    }
    // Phase C: return is a declared binding (never an input).
    let result = names
        .iter()
        .position(|n| n.as_str() == t[ret + 1])
        .ok_or("AXS_UNKNOWN_INPUT")?;
    // Phase D: reject every binding not in the backward dependency closure.
    let mut reachable = vec![false; count];
    let mut pending = vec![result];
    while let Some(i) = pending.pop() {
        if reachable[i] {
            continue;
        }
        reachable[i] = true;
        if let BindingValue::Binary { operands, .. } = &bindings[i].value {
            for r in operands {
                if let RefValue::Node(j) = r {
                    pending.push(*j);
                }
            }
        }
    }
    if reachable.iter().any(|v| !v) {
        return Err("AXS_SYNTAX");
    }
    Ok(Graph {
        name: t[1].into(),
        body: Body::Composition { bindings, result },
    })
}

impl Graph {
    pub fn run(&self, a: i64, b: i64) -> Result<i64, ArithmeticError> {
        let inputs = [a, b];
        match &self.body {
            Body::Legacy {
                operation,
                operands,
            } => evaluate(
                *operation,
                inputs[operands[0].index()],
                inputs[operands[1].index()],
            ),
            Body::Composition { bindings, result } => {
                let mut values: Vec<i64> = Vec::with_capacity(bindings.len());
                for binding in bindings {
                    let get = |r: &RefValue| match r {
                        RefValue::Input(i) => inputs[i.index()],
                        RefValue::Node(n) => values[*n],
                    };
                    let value = match &binding.value {
                        BindingValue::Const(value) => *value,
                        BindingValue::Binary {
                            operation,
                            operands,
                        } => evaluate(*operation, get(&operands[0]), get(&operands[1]))?,
                    };
                    values.push(value);
                }
                Ok(values[*result])
            }
        }
    }

    pub fn input_types(&self) -> [Type; 2] {
        [Type::I64; 2]
    }

    pub fn output_type(&self) -> Type {
        Type::ResultI64ArithmeticError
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

        match &self.body {
            Body::Legacy {
                operation,
                operands,
            } => {
                let args = operands
                    .iter()
                    .map(|i| object([("input", Value::Int(i.index() as i64))]))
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
                            ("op", string(op_name(*operation))),
                            ("type", string("I64")),
                        ])]),
                    ),
                    ("return", object([("node", string("result"))])),
                    ("return_type", string("Result<I64,ArithmeticError>")),
                    ("schema", string("axir-p0-v1")),
                    ("unit", string(&self.name)),
                ]))
            }
            Body::Composition { bindings, result } => {
                let instructions = bindings
                    .iter()
                    .map(|b| match &b.value {
                        BindingValue::Const(value) => object([
                            ("id", string(&b.name)),
                            ("literal", string(&value.to_string())),
                            ("op", string("const.i64")),
                            ("type", string("I64")),
                        ]),
                        BindingValue::Binary {
                            operation,
                            operands,
                        } => {
                            let args = operands
                                .iter()
                                .map(|r| match r {
                                    RefValue::Input(i) => {
                                        object([("input", Value::Int(i.index() as i64))])
                                    }
                                    RefValue::Node(n) => {
                                        object([("node", string(&bindings[*n].name))])
                                    }
                                })
                                .collect();
                            object([
                                ("args", Value::Array(args)),
                                ("id", string(&b.name)),
                                ("op", string(op_name(*operation))),
                                ("type", string("I64")),
                            ])
                        }
                    })
                    .collect();
                encode(&object([
                    ("contract", string("p0.2")),
                    ("effects", Value::Array(vec![])),
                    ("inputs", Value::Array(vec![string("I64"), string("I64")])),
                    ("instructions", Value::Array(instructions)),
                    (
                        "return",
                        object([("node", string(&bindings[*result].name))]),
                    ),
                    ("return_type", string("Result<I64,ArithmeticError>")),
                    ("schema", string("axir-p0-v1")),
                    ("unit", string(&self.name)),
                ]))
            }
        }
    }

    pub fn print(&self) -> String {
        match &self.body {
            Body::Legacy { operation, operands } => format!(
                "unit {}\ninput a:I64 b:I64\noutput Result<I64,ArithmeticError>\neffects {{}}\nreturn {} {} {}\nend\n",
                self.name,
                op_name(*operation),
                operands[0].name(),
                operands[1].name()
            ),
            Body::Composition { bindings, result } => {
                let mut out = format!(
                    "unit {}\ninput a:I64 b:I64\noutput Result<I64,ArithmeticError>\neffects {{}}\n",
                    self.name
                );
                for b in bindings {
                    let name = |r: &RefValue| match r {
                        RefValue::Input(i) => i.name().to_owned(),
                        RefValue::Node(n) => bindings[*n].name.clone(),
                    };
                    match &b.value {
                        BindingValue::Const(value) => {
                            out.push_str(&format!("let {} = const.i64 {}\n", b.name, value));
                        }
                        BindingValue::Binary {
                            operation,
                            operands,
                        } => {
                            out.push_str(&format!(
                                "let {} = {} {} {}\n",
                                b.name,
                                op_name(*operation),
                                name(&operands[0]),
                                name(&operands[1])
                            ));
                        }
                    }
                }
                out.push_str(&format!("return {}\nend\n", bindings[*result].name));
                out
            }
        }
    }

    fn projection(&self, normalized: bool) -> String {
        match &self.body {
            Body::Legacy {
                operation,
                operands,
            } => {
                let mut args = *operands;
                if normalized && matches!(*operation, Operation::Add | Operation::Mul) {
                    args.sort();
                }
                let unit = if normalized {
                    String::new()
                } else {
                    format!(",\"unit\":\"{}\"", self.name)
                };
                format!(
                    "{{\"effects\":[],\"inputs\":[{},{}],\"nodes\":[{{\"args\":[{},{}],\"op\":\"{}\",\"type\":{}}}],\"schema\":\"axs-preview-3\"{}}}",
                    Type::I64.canonical_json(),
                    Type::I64.canonical_json(),
                    args[0].index(),
                    args[1].index(),
                    op_name(*operation),
                    Type::ResultI64ArithmeticError.canonical_json(),
                    unit
                )
            }
            Body::Composition { bindings, result } => {
                let mut nodes = String::new();
                for (i, b) in bindings.iter().enumerate() {
                    if i > 0 {
                        nodes.push(',');
                    }
                    match &b.value {
                        BindingValue::Const(value) => nodes.push_str(&format!(
                            "{{\"id\":\"{}\",\"literal\":\"{}\",\"op\":\"const.i64\",\"type\":{}}}",
                            b.name,
                            value,
                            Type::I64.canonical_json()
                        )),
                        BindingValue::Binary {
                            operation,
                            operands,
                        } => {
                            let mut refs = operands.clone();
                            if normalized && matches!(*operation, Operation::Add | Operation::Mul) {
                                refs.sort_by_key(|r| ref_key(r, bindings));
                            }
                            let json = |r: &RefValue| match r {
                                RefValue::Input(input) => {
                                    format!("{{\"input\":{}}}", input.index())
                                }
                                RefValue::Node(n) => {
                                    format!("{{\"node\":\"{}\"}}", bindings[*n].name)
                                }
                            };
                            nodes.push_str(&format!(
                                "{{\"args\":[{},{}],\"id\":\"{}\",\"op\":\"{}\",\"type\":{}}}",
                                json(&refs[0]),
                                json(&refs[1]),
                                b.name,
                                op_name(*operation),
                                Type::I64.canonical_json()
                            ));
                        }
                    }
                }
                let unit = if normalized {
                    String::new()
                } else {
                    format!(",\"unit\":\"{}\"", self.name)
                };
                let schema = if bindings
                    .iter()
                    .any(|b| matches!(&b.value, BindingValue::Const(_)))
                {
                    "axs-composition-preview-2"
                } else {
                    "axs-composition-preview-1"
                };
                format!(
                    "{{\"effects\":[],\"inputs\":[{},{}],\"nodes\":[{}],\"return\":{{\"node\":\"{}\"}},\"return_type\":{},\"schema\":\"{}\"{}}}",
                    Type::I64.canonical_json(),
                    Type::I64.canonical_json(),
                    nodes,
                    bindings[*result].name,
                    Type::ResultI64ArithmeticError.canonical_json(),
                    schema,
                    unit
                )
            }
        }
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

fn ref_key(r: &RefValue, bindings: &[Binding]) -> (u8, usize, String) {
    match r {
        RefValue::Input(i) => (0, i.index(), String::new()),
        RefValue::Node(n) => (1, 0, bindings[*n].name.clone()),
    }
}
