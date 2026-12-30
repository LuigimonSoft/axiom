use super::budget::Budget;
use super::diagnostic::{self, Failure, Location, R};
use super::raw::{decimal, Value};
use std::collections::{BTreeMap, VecDeque};

const UNIT_KEYS: &[&str] = &[
    "contract",
    "effects",
    "inputs",
    "instructions",
    "return",
    "return_type",
    "schema",
    "unit",
];
const CONST_KEYS: &[&str] = &["id", "literal", "op", "type"];
const BIN_KEYS: &[&str] = &["args", "id", "op", "type"];
fn valid_id(s: &str) -> bool {
    let b = s.as_bytes();
    !b.is_empty()
        && b.len() <= 128
        && (b[0].is_ascii_alphabetic() || b[0] == b'_')
        && b.iter().all(|c| c.is_ascii_alphanumeric() || *c == b'_')
        && !matches!(
            s,
            "unit" | "end" | "input" | "output" | "effects" | "return"
        )
}
fn instr_id(v: &Value) -> Option<&str> {
    v.as_obj()?.get("id")?.as_str().filter(|s| valid_id(s))
}
fn loc(p: &str) -> Option<Location> {
    Some(Location::Canonical(p.into()))
}
#[derive(Clone, Copy)]
enum Spec {
    Unit,
    Inputs,
    Instructions,
    Instr,
    Ref,
    Args,
    Effects,
    Contract,
    Schema,
    Id,
    I64,
    ReturnType,
    Op,
    Literal,
    Index,
}
struct Walker<'a> {
    work: &'a mut Budget,
    next: usize,
}
impl Walker<'_> {
    fn charge(
        &mut self,
        n: usize,
        visit: usize,
        check: usize,
        p: &str,
        node: Option<&str>,
    ) -> R<()> {
        self.work
            .charge(n, [0, 3, visit, check], loc(p))
            .map_err(|mut f| {
                f.node = node.map(str::to_owned);
                f
            })
    }
    fn fail(
        &self,
        rule: &'static str,
        visit: usize,
        check: usize,
        p: &str,
        node: Option<&str>,
    ) -> Failure {
        let mut f = Failure::new(rule, [0, 3, visit, check], loc(p));
        f.node = node.map(str::to_owned);
        f
    }
    fn keys(
        &mut self,
        m: &BTreeMap<String, Value>,
        keys: &[&str],
        i: usize,
        p: &str,
        node: Option<&str>,
    ) -> R<()> {
        let missing = keys
            .iter()
            .find(|&&k| !m.contains_key(k))
            .map(|k| diagnostic::pointer(p, k));
        self.charge(1, i, 1, missing.as_deref().unwrap_or(p), node)?;
        if let Some(q) = missing {
            return Err(self.fail("IR.MISSING", i, 1, &q, node));
        }
        let unknown = m
            .keys()
            .find(|k| !keys.contains(&k.as_str()))
            .map(|k| diagnostic::pointer(p, k));
        self.charge(1, i, 2, unknown.as_deref().unwrap_or(p), node)?;
        if let Some(q) = unknown {
            return Err(self.fail("IR.UNKNOWN", i, 2, &q, node));
        }
        Ok(())
    }
    fn visit(&mut self, v: &Value, spec: Spec, p: &str, parent_node: Option<&str>) -> R<()> {
        use Spec::*;
        let node = if matches!(spec, Instr) {
            instr_id(v)
        } else {
            parent_node
        };
        let i = self.next;
        self.next += 1;
        self.charge(1, i, 0, p, node)?;
        self.charge(1, i, 0, p, node)?;
        let expected = match spec {
            Unit | Instr | Ref => "object",
            Inputs | Instructions | Args | Effects => "array",
            Index => "integer",
            _ => "string",
        };
        if v.kind() != expected {
            let mut f = self.fail("IR.SHAPE", i, 0, p, node);
            f.expected = Some(expected);
            f.actual = Some(v.kind());
            return Err(f);
        }
        if let Some(m) = v.as_obj() {
            if matches!(spec, Ref)
                && (m.len() != 1 || !(m.contains_key("node") || m.contains_key("input")))
            {
                return Err(self.fail("IR.SHAPE", i, 0, p, node));
            }
            for k in m.keys() {
                self.charge(1 + k.len(), i, 1, p, node)?;
            }
            let fields: &[&str] = match spec {
                Unit => UNIT_KEYS,
                Instr => {
                    let op_path = diagnostic::pointer(p, "op");
                    let op = match m.get("op") {
                        None => {
                            self.charge(1, i, 1, &op_path, node)?;
                            return Err(self.fail("IR.MISSING", i, 1, &op_path, node));
                        }
                        Some(v) => v,
                    };
                    self.charge(1, i, 3, &op_path, node)?;
                    match op.as_str() {
                        Some("const.i64") => CONST_KEYS,
                        Some("checked.add" | "checked.sub" | "checked.mul" | "checked.div") => {
                            BIN_KEYS
                        }
                        _ => return Err(self.fail("IR.VALUE", i, 3, &op_path, node)),
                    }
                }
                Ref => {
                    if m.contains_key("input") {
                        &["input"]
                    } else {
                        &["node"]
                    }
                }
                _ => unreachable!(),
            };
            self.keys(m, fields, i, p, node)?;
            for (k, c) in m {
                let child = match (spec, k.as_str()) {
                    (Unit, "contract") => Contract,
                    (Unit, "effects") => Effects,
                    (Unit, "inputs") => Inputs,
                    (Unit, "instructions") => Instructions,
                    (Unit, "return") => Ref,
                    (Unit, "return_type") => ReturnType,
                    (Unit, "schema") => Schema,
                    (Unit, "unit") => Id,
                    (Instr, "id") => Id,
                    (Instr, "literal") => Literal,
                    (Instr, "op") => Op,
                    (Instr, "type") => I64,
                    (Instr, "args") => Args,
                    (Ref, "input") => Index,
                    (Ref, "node") => Id,
                    _ => unreachable!(),
                };
                self.visit(c, child, &diagnostic::pointer(p, k), node)?;
            }
        } else if let Some(a) = v.as_array() {
            let max = match spec {
                Inputs => Some(256),
                Instructions => Some(4096),
                _ => None,
            };
            if let Some(max) = max {
                self.charge(1, i, 4, p, node)?;
                if a.len() > max {
                    return Err(self.fail("LIMIT.COUNT", i, 4, p, node));
                }
            }
            let arity = match spec {
                Args => Some(2),
                Effects => Some(0),
                _ => None,
            };
            if let Some(n) = arity {
                self.charge(1, i, 7, p, node)?;
                if a.len() != n {
                    let mut f = self.fail("IR.SHAPE", i, 7, p, node);
                    f.expected = Some("array");
                    f.actual = Some("array");
                    return Err(f);
                }
            }
            let child = match spec {
                Inputs => I64,
                Instructions => Instr,
                Args => Ref,
                Effects => return Ok(()),
                _ => unreachable!(),
            };
            for (j, c) in a.iter().enumerate() {
                self.visit(c, child, &diagnostic::pointer(p, &j.to_string()), node)?;
            }
        } else if let Some(t) = v.as_str() {
            self.charge(1, i, 3, p, node)?;
            let ok = match spec {
                Contract => t == "p0.2",
                Schema => t == "axir-p0-v1",
                Id => valid_id(t),
                I64 => t == "I64",
                ReturnType => t == "Result<I64,ArithmeticError>",
                Op => matches!(
                    t,
                    "const.i64" | "checked.add" | "checked.sub" | "checked.mul" | "checked.div"
                ),
                Literal => decimal(t),
                _ => unreachable!(),
            };
            if !ok {
                return Err(self.fail("IR.VALUE", i, 3, p, node));
            }
            if matches!(spec, Literal) {
                self.charge(1, i, 4, p, node)?;
                if t.parse::<i64>().is_err() {
                    return Err(self.fail("IR.RANGE", i, 4, p, node));
                }
            }
        }
        Ok(())
    }
}

fn resolve(v: &Value, inputs: usize, ids: &BTreeMap<&str, usize>, prior: usize) -> Option<usize> {
    let m = v.as_obj()?;
    if let Some(Value::Int(n)) = m.get("input") {
        if *n >= 0 && (*n as u64) < inputs as u64 {
            Some(*n as usize)
        } else {
            None
        }
    } else {
        let ordinal = *ids.get(m.get("node")?.as_str()?)?;
        if ordinal < prior {
            Some(inputs + ordinal)
        } else {
            None
        }
    }
}

pub fn validate(v: &Value, work: &mut Budget) -> R<()> {
    let mut walker = Walker { work, next: 0 };
    walker.visit(v, Spec::Unit, "", None)?;
    let m = v.as_obj().expect("schema");
    let inputs = m["inputs"].as_array().expect("schema").len();
    let ins = m["instructions"].as_array().expect("schema");
    let n = ins.len();
    let mut ids = BTreeMap::new();
    for (i, instr) in ins.iter().enumerate() {
        let id = instr_id(instr).expect("schema");
        let p = format!("/instructions/{i}/id");
        work.charge(1, [0, 4, i, 0], loc(&p)).map_err(|mut f| {
            f.node = Some(id.into());
            f
        })?;
        if ids.insert(id, i).is_some() {
            let mut f = Failure::new("IR.ID.DUP", [0, 4, i, 0], loc(&p));
            f.node = Some(id.into());
            return Err(f);
        }
    }
    let mut edges = Vec::with_capacity(n + 1);
    for (i, instr) in ins.iter().enumerate() {
        let id = instr_id(instr).expect("schema");
        let mut e = Vec::new();
        if let Some(args) = instr.as_obj().expect("schema").get("args") {
            for (j, r) in args.as_array().expect("schema").iter().enumerate() {
                let p = format!("/instructions/{i}/args/{j}");
                let rank = [0, 5, i, j];
                work.charge(1, rank, loc(&p)).map_err(|mut f| {
                    f.node = Some(id.into());
                    f
                })?;
                match resolve(r, inputs, &ids, i) {
                    Some(x) => e.push(x),
                    None => {
                        let mut f = Failure::new("IR.REF.PRIOR", rank, loc(&p));
                        f.node = Some(id.into());
                        f.expected = Some("I64");
                        return Err(f);
                    }
                }
            }
        }
        edges.push(e);
    }
    work.charge(1, [0, 5, n, 0], loc("/return"))?;
    let ret = match resolve(&m["return"], inputs, &ids, n) {
        Some(x) => x,
        None => {
            let mut f = Failure::new("IR.REF.PRIOR", [0, 5, n, 0], loc("/return"));
            f.expected = Some("I64");
            return Err(f);
        }
    };
    edges.push(vec![ret]);
    // Vertex order: inputs, instructions, synthetic return. Preserve duplicate argument edges.
    let rank = [0, 6, 0, 1];
    let vertex_count = inputs + n + 1;
    let mut reverse = Vec::with_capacity(vertex_count);
    for i in 0..vertex_count {
        work.charge(1, rank, diagnostic::root())?;
        let e = if i < inputs {
            &[][..]
        } else {
            edges[i - inputs].as_slice()
        };
        let mut deps = Vec::with_capacity(e.len());
        for &x in e {
            work.charge(1, rank, diagnostic::root())?;
            deps.push(x);
        }
        reverse.push(deps);
    }
    let mut seen = vec![false; vertex_count];
    let mut q = VecDeque::new();
    seen[vertex_count - 1] = true;
    q.push_back(vertex_count - 1);
    while let Some(v) = q.pop_front() {
        work.charge(1, rank, diagnostic::root())?;
        for &x in &reverse[v] {
            work.charge(1, rank, diagnostic::root())?;
            if !seen[x] {
                seen[x] = true;
                q.push_back(x);
            }
        }
    }
    for (i, instr) in ins.iter().enumerate() {
        let p = format!("/instructions/{i}");
        let rank = [0, 6, i, 0];
        let id = instr_id(instr).expect("schema");
        work.charge(1, rank, loc(&p)).map_err(|mut f| {
            f.node = Some(id.into());
            f
        })?;
        if !seen[inputs + i] {
            let mut f = Failure::new("IR.UNUSED", rank, loc(&p));
            f.node = Some(id.into());
            return Err(f);
        }
    }
    Ok(())
}

// Reuse the existing instruction schema walker for patch old/new operands.
pub(crate) fn patch_instruction(v: &Value, p: &str, w: &mut Budget) -> R<()> {
    let mut walker = Walker { work: w, next: 0 };
    walker.visit(v, Spec::Instr, p, None)
}
