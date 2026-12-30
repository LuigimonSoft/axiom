use super::{
    budget::{self, Budget},
    diagnostic::{self, Failure, Location, R},
    evaluate::{self, Expr, Graph, Instruction, Op, Ref},
    identity,
    raw::{self, Value},
    schema,
};
use std::collections::BTreeMap;

fn internal() -> Failure {
    Failure::minimal("INTERNAL.FAILURE")
}
pub(crate) fn graph(v: &Value) -> R<Graph> {
    let m = v.as_obj().ok_or_else(internal)?;
    let inputs = m["inputs"].as_array().ok_or_else(internal)?.len();
    let mut ids = BTreeMap::new();
    let reference = |v: &Value, ids: &BTreeMap<String, usize>| -> R<Ref> {
        let m = v.as_obj().ok_or_else(internal)?;
        if let Some(Value::Int(i)) = m.get("input") {
            return usize::try_from(*i).map(Ref::Input).map_err(|_| internal());
        }
        let id = m.get("node").and_then(Value::as_str).ok_or_else(internal)?;
        ids.get(id).copied().map(Ref::Node).ok_or_else(internal)
    };
    let mut instructions = Vec::new();
    for v in m["instructions"].as_array().ok_or_else(internal)? {
        let n = v.as_obj().ok_or_else(internal)?;
        let id = n["id"].as_str().ok_or_else(internal)?.to_owned();
        let op = n["op"].as_str().ok_or_else(internal)?;
        let expr = if op == "const.i64" {
            Expr::Const(
                n["literal"]
                    .as_str()
                    .ok_or_else(internal)?
                    .parse()
                    .map_err(|_| internal())?,
            )
        } else {
            let op = match op {
                "checked.add" => Op::Add,
                "checked.sub" => Op::Sub,
                "checked.mul" => Op::Mul,
                "checked.div" => Op::Div,
                _ => return Err(internal()),
            };
            let a = n["args"].as_array().ok_or_else(internal)?;
            Expr::Binary(op, reference(&a[0], &ids)?, reference(&a[1], &ids)?)
        };
        ids.insert(id.clone(), instructions.len());
        instructions.push(Instruction { id, expr });
    }
    Ok(Graph {
        inputs,
        instructions,
        ret: reference(&m["return"], &ids)?,
    })
}

pub(crate) fn input_values(v: &Value, n: usize, w: &mut Budget) -> R<Vec<i64>> {
    let rank = [2, 8, 0, 0];
    w.charge(1, rank, diagnostic::root())?;
    let a = match v.as_array() {
        Some(a) if a.len() == n => a,
        _ => {
            let mut f = Failure::new("INPUT.ARITY", rank, diagnostic::root());
            f.expected = Some("array");
            f.actual = Some(v.kind());
            return Err(f);
        }
    };
    let mut out = Vec::with_capacity(n);
    for (i, v) in a.iter().enumerate() {
        let loc = Some(Location::Canonical(format!("/{i}")));
        let rank = [2, 8, i + 1, 0];
        w.charge(1, rank, loc.clone())?;
        let s = v
            .as_str()
            .filter(|s| raw::decimal(s))
            .ok_or_else(|| Failure::new("INPUT.GRAMMAR", rank, loc.clone()))?;
        let rank = [2, 8, i + 1, 1];
        w.charge(1, rank, loc.clone())?;
        out.push(
            s.parse()
                .map_err(|_| Failure::new("INPUT.RANGE", rank, loc))?,
        );
    }
    Ok(out)
}

pub fn run(base: &[u8], input: &[u8]) -> (Vec<u8>, i32) {
    let mut w = Budget::default();
    let mut hash = None;
    let result = (|| -> R<Value> {
        w.charge(1, [4, 0, 0, 0], None)?;
        if base.len().saturating_add(input.len()) > budget::RAW_AGGREGATE {
            return Err(Failure::new("LIMIT.RAW", [4, 0, 0, 0], None));
        }
        for (doc, len, cap) in [(0, base.len(), budget::RAW_UNIT), (2, input.len(), 65536)] {
            let rank = [doc, 0, 0, 0];
            w.charge(1, rank, diagnostic::root())?;
            if len > cap {
                return Err(Failure::new("LIMIT.RAW", rank, diagnostic::root()));
            }
        }
        let v = raw::parse(base, &mut w)?;
        schema::validate(&v, &mut w)?;
        let (h, size) = identity::base_sized(&v, &mut w)?;
        hash = Some(h);
        let i = raw::parse(input, &mut w).map_err(|mut f| {
            if let Some(r) = f.rank.as_mut() {
                r[0] = 2;
            }
            f
        })?;
        let b = identity::serialize(
            &i,
            &mut w,
            [2, 7, 0, 0],
            diagnostic::root(),
            65536,
            "LIMIT.CANONICAL",
        )?;
        if size + b.len() > budget::CANONICAL_AGGREGATE {
            return Err(Failure::new("LIMIT.CANONICAL", [4, 7, 2, 0], None));
        }
        let g = graph(&v)?;
        let inputs = input_values(&i, g.inputs, &mut w)?;
        let value = evaluate::evaluate(&g, &inputs, &mut w)?;
        Ok(diagnostic::obj([("ok", diagnostic::s(&value.to_string()))]))
    })();
    let (value, rank, loc, cap, code) = match result {
        Ok(v) => (v, [4, 11, 0, 0], None, usize::MAX, 0),
        Err(f) => (
            f.value(hash.as_deref()),
            f.rank.unwrap_or([4, 11, 0, 0]),
            f.location.as_deref().cloned(),
            budget::DIAGNOSTIC,
            2,
        ),
    };
    match identity::serialize(&value, &mut w, rank, loc, cap, "LIMIT.PAYLOAD") {
        Ok(b) => (b, code),
        Err(f) => (identity::emergency(&Failure::minimal(f.rule)), 2),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const BASE:&[u8]=br#"{"contract":"p0.2","effects":[],"inputs":["I64","I64"],"instructions":[{"args":[{"input":0},{"input":1}],"id":"sum","op":"checked.add","type":"I64"}],"return":{"node":"sum"},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"public_sum"}"#;
    #[test]
    fn public_end_to_end() {
        assert_eq!(run(BASE, br#"["5","7"]"#), (br#"{"ok":"12"}"#.to_vec(), 0));
        for (input, rule, rank) in [
            (
                br#"["9223372036854775807","1"]"#.as_slice(),
                "EVAL.OVERFLOW",
                [0, 9, 0, 1],
            ),
            (br#"["01","7"]"#.as_slice(), "INPUT.GRAMMAR", [2, 8, 1, 0]),
        ] {
            let (bytes, code) = run(BASE, input);
            assert_eq!(code, 2);
            let v = raw::parse(&bytes, &mut Budget::default()).ok().unwrap();
            let m = v.as_obj().unwrap();
            assert_eq!(m["rule_id"].as_str(), Some(rule));
            assert_eq!(
                m["base_identity"].as_str(),
                identity::base(
                    &raw::parse(BASE, &mut Budget::default()).ok().unwrap(),
                    &mut Budget::default()
                )
                .ok()
                .as_deref()
            );
            let actual = m["rank"].as_array().unwrap();
            assert_eq!(actual.len(), 4);
            for (v, n) in actual.iter().zip(rank) {
                assert!(matches!(v,Value::Int(i) if *i==n));
            }
            if rule == "EVAL.OVERFLOW" {
                assert!(matches!(m["first_error"], Value::Int(0)));
            } else {
                assert!(matches!(m["first_error"], Value::Null));
            }
        }
    }
}
