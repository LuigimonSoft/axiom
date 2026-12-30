//! B2-T2 structural patch mode. No evaluate or symbolic proof in this request.
use super::{
    budget::{self, Budget},
    diagnostic::{self, Failure, Location, Rank, R},
    evaluate::{Expr, Graph, Ref},
    identity,
    raw::{self, Value},
    request, schema,
};
use std::collections::{BTreeSet, VecDeque};

const GLOBALS: [&str; 9] = [
    "/contract",
    "/effects",
    "/inputs",
    "/instructions",
    "/return",
    "/return_type",
    "/schema",
    "/unit",
    "@limits/p0.2",
];
const KEYS: [&str; 12] = [
    "assumptions",
    "base_identity",
    "contract",
    "edits",
    "evidence_refs",
    "expected_candidate_identity",
    "intent",
    "preconditions",
    "read_set",
    "requested_review",
    "schema",
    "write_set",
];
fn loc(p: &str) -> Option<Location> {
    Some(Location::Canonical(p.into()))
}
fn stage(s: usize, c: usize) -> Rank {
    [1, 10, s, c]
}
fn fail(rule: &'static str, s: usize, c: usize, p: &str) -> Failure {
    Failure::new(rule, stage(s, c), loc(p))
}
fn event(w: &mut Budget, s: usize, c: usize, p: &str) -> R<()> {
    w.charge(1, stage(s, c), loc(p))
}
fn shape(p: &str) -> Failure {
    fail("PATCH.SHAPE", 0, 0, p)
}
fn internal() -> Failure {
    Failure::minimal("INTERNAL.FAILURE")
}
fn get<'a>(v: &'a Value, k: &str) -> R<&'a Value> {
    v.as_obj().and_then(|m| m.get(k)).ok_or_else(internal)
}
fn arr(v: &Value) -> R<&[Value]> {
    v.as_array().ok_or_else(internal)
}
fn string(v: &Value) -> R<&str> {
    v.as_str().ok_or_else(internal)
}
fn keys(v: &Value, ks: &[&str], p: &str, w: &mut Budget) -> R<()> {
    let m = v.as_obj().ok_or_else(|| shape(p))?;
    for k in m.keys() {
        w.charge(1 + k.len(), stage(0, 0), loc(p))?;
    }
    for k in ks {
        if !m.contains_key(*k) {
            return Err(shape(&diagnostic::pointer(p, k)));
        }
    }
    for k in m.keys() {
        if !ks.contains(&k.as_str()) {
            return Err(shape(&diagnostic::pointer(p, k)));
        }
    }
    Ok(())
}
fn hash(s: &str) -> bool {
    s.strip_prefix("axc1-sha256:").is_some_and(|t| {
        t.len() == 64
            && t.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}
fn instr(v: &Value, p: &str, w: &mut Budget) -> R<()> {
    schema::patch_instruction(v, p, w).map_err(|mut f| {
        if let Some(r) = f.rank.as_mut() {
            r[0] = 1;
        }
        if !f.rule.starts_with("LIMIT.") {
            f.rule = "PATCH.SHAPE";
            f.rank = Some(stage(0, 0));
            f.expected = None;
            f.actual = None;
            f.node = None;
        }
        f
    })
}
fn envelope(p: &Value, w: &mut Budget) -> R<()> {
    event(w, 0, 0, "")?;
    keys(p, &KEYS, "", w)?;
    for k in KEYS {
        let v = get(p, k)?;
        let path = format!("/{k}");
        event(w, 0, 0, &path)?;
        match k {
            "schema"
            | "contract"
            | "requested_review"
            | "intent"
            | "base_identity"
            | "expected_candidate_identity" => {
                let ok = match k {
                    "schema" => v.as_str() == Some("axir-patch-v1"),
                    "contract" => v.as_str() == Some("p0.2"),
                    "requested_review" => v.as_str() == Some("independent"),
                    "intent" => matches!(v.as_str(), Some("repair" | "equivalence_candidate")),
                    "base_identity" => v.as_str().is_some_and(hash),
                    _ => matches!(v, Value::Null) || v.as_str().is_some_and(hash),
                };
                if !ok {
                    return Err(shape(&path));
                }
            }
            "edits" => {
                let a = v.as_array().ok_or_else(|| shape(&path))?;
                if a.is_empty() {
                    return Err(shape(&path));
                }
                if a.len() > 64 {
                    return Err(Failure::new("LIMIT.COUNT", [1, 3, 0, 4], loc(&path)));
                }
                for (i, e) in a.iter().enumerate() {
                    let q = format!("{path}/{i}");
                    event(w, 0, 0, &q)?;
                    keys(e, &["new", "old", "path"], &q, w)?;
                    instr(get(e, "new")?, &format!("{q}/new"), w)?;
                    instr(get(e, "old")?, &format!("{q}/old"), w)?;
                    if get(e, "path")?.as_str().is_none() {
                        return Err(shape(&format!("{q}/path")));
                    }
                }
            }
            "assumptions" | "preconditions" => {
                for (i, f) in v.as_array().ok_or_else(|| shape(&path))?.iter().enumerate() {
                    let q = format!("{path}/{i}");
                    event(w, 0, 0, &q)?;
                    keys(f, &["expected", "facet", "status"], &q, w)?;
                    if get(f, "facet")?.as_str().is_none() {
                        return Err(shape(&format!("{q}/facet")));
                    }
                    if !matches!(
                        get(f, "status")?.as_str(),
                        Some("checked" | "assumed" | "unknown")
                    ) {
                        return Err(shape(&format!("{q}/status")));
                    }
                }
            }
            _ => {
                for (i, x) in v.as_array().ok_or_else(|| shape(&path))?.iter().enumerate() {
                    let q = format!("{path}/{i}");
                    event(w, 0, 0, &q)?;
                    if x.as_str().is_none() {
                        return Err(shape(&q));
                    }
                }
            }
        }
    }
    Ok(())
}
fn equal(a: &Value, b: &Value, w: &mut Budget, r: Rank, p: &str) -> R<bool> {
    let a = identity::serialize(a, w, r, loc(p), usize::MAX, "LIMIT.CANONICAL")?;
    let b = identity::serialize(b, w, r, loc(p), usize::MAX, "LIMIT.CANONICAL")?;
    w.charge(a.len() + b.len(), r, loc(p))?;
    Ok(a == b)
}
fn family(v: &Value) -> R<bool> {
    Ok(string(get(v, "op")?)? == "const.i64")
}
fn path_index(p: &str, n: usize) -> Option<usize> {
    let t = p.strip_prefix("/instructions/")?;
    if t.is_empty() || (t.len() > 1 && t.starts_with('0')) || !t.bytes().all(|b| b.is_ascii_digit())
    {
        return None;
    }
    t.parse::<usize>().ok().filter(|&i| i < n)
}
fn refs(e: Expr) -> Vec<Ref> {
    match e {
        Expr::Const(_) => vec![],
        Expr::Binary(_, a, b) => vec![a, b],
    }
}
fn vertex(r: Ref, n: usize) -> usize {
    match r {
        Ref::Input(i) => i,
        Ref::Node(i) => n + i,
    }
}
fn cwork(w: &mut Budget, n: usize) -> R<()> {
    w.charge(n, stage(5, 0), diagnostic::root())
}
fn facet(s: &mut BTreeSet<String>, v: String, w: &mut Budget) -> R<()> {
    cwork(w, 1 + v.len())?;
    s.insert(v);
    Ok(())
}
fn walk(adj: &[Vec<usize>], seeds: &[usize], w: &mut Budget) -> R<Vec<bool>> {
    let mut seen = vec![false; adj.len()];
    let mut q = VecDeque::new();
    for &i in seeds {
        if !seen[i] {
            seen[i] = true;
            q.push_back(i);
        }
    }
    while let Some(i) = q.pop_front() {
        cwork(w, 1)?;
        for &j in &adj[i] {
            cwork(w, 1)?;
            if !seen[j] {
                seen[j] = true;
                q.push_back(j);
            }
        }
    }
    Ok(seen)
}
// Astra reverse-user cone, but separate FIFO traversals for each graph.
// Vertex order inputs, instructions, synthetic return. Do not walk a union graph.
fn closure(g: &Graph, edits: &[usize], set: &mut BTreeSet<String>, w: &mut Budget) -> R<()> {
    let n = g.inputs;
    let end = n + g.instructions.len();
    let mut users = vec![vec![]; end + 1];
    let mut parents = vec![vec![]; end + 1];
    for (i, parent_edges) in parents.iter_mut().enumerate() {
        cwork(w, 1)?;
        let rs = if i < n {
            vec![]
        } else if i == end {
            vec![g.ret]
        } else {
            refs(g.instructions[i - n].expr)
        };
        for r in rs {
            cwork(w, 1)?;
            let j = vertex(r, n);
            users[j].push(i);
            parent_edges.push(j);
        }
    }
    let seeds: Vec<_> = edits.iter().map(|i| n + i).collect();
    let affected = walk(&users, &seeds, w)?;
    let seeds: Vec<_> = affected
        .iter()
        .enumerate()
        .filter_map(|(i, &b)| if b { Some(i) } else { None })
        .collect();
    let deps = walk(&parents, &seeds, w)?;
    for (i, &b) in deps.iter().enumerate() {
        if b {
            facet(
                set,
                if i < n {
                    format!("/inputs/{i}")
                } else if i == end {
                    "/return".into()
                } else {
                    format!("/instructions/{}", i - n)
                },
                w,
            )?;
        }
    }
    Ok(())
}
fn strings(s: &BTreeSet<String>) -> Value {
    Value::Array(s.iter().map(|x| diagnostic::s(x)).collect())
}
fn limits() -> Value {
    diagnostic::obj([
        ("raw_unit", Value::Int(2097152)),
        ("canonical_unit", Value::Int(1048576)),
        ("raw_patch", Value::Int(262144)),
        ("canonical_patch", Value::Int(131072)),
        ("raw_input", Value::Int(65536)),
        ("canonical_input", Value::Int(65536)),
        ("raw_aggregate", Value::Int(3145728)),
        ("canonical_aggregate", Value::Int(2097152)),
        ("diagnostic", Value::Int(65536)),
        ("witness", Value::Int(16384)),
        ("depth", Value::Int(32)),
        ("tokens", Value::Int(131072)),
        ("string", Value::Int(4096)),
        ("raw_token", Value::Int(24576)),
        ("index", Value::Int(9007199254740992)),
        ("inputs", Value::Int(256)),
        ("instructions", Value::Int(4096)),
        ("edits", Value::Int(64)),
        ("id", Value::Int(128)),
        ("work", Value::Int(16777216)),
    ])
}
fn project(v: &Value, f: &str) -> R<Value> {
    if f == "@limits/p0.2" {
        return Ok(limits());
    }
    if f == "/instructions" {
        let ids = arr(get(v, "instructions")?)?
            .iter()
            .map(|i| get(i, "id").cloned())
            .collect::<R<Vec<_>>>()?;
        return Ok(Value::Array(ids));
    }
    if let Some((field, i)) = f.strip_prefix('/').and_then(|s| s.split_once('/')) {
        let index = i.parse::<usize>().map_err(|_| internal())?;
        return arr(get(v, field)?)?
            .get(index)
            .cloned()
            .ok_or_else(internal);
    }
    get(v, f.strip_prefix('/').ok_or_else(internal)?).cloned()
}
fn facts(base: &Value, p: &Value, read: &BTreeSet<String>, w: &mut Budget) -> R<()> {
    event(w, 6, 0, "")?;
    let mut ordinal = 0;
    for k in ["assumptions", "preconditions"] {
        let mut previous: Option<&str> = None;
        for (i, f) in arr(get(p, k)?)?.iter().enumerate() {
            ordinal += 1;
            let q = format!("/{k}/{i}");
            event(w, 6, ordinal, &q)?;
            let facet = string(get(f, "facet")?)?;
            if previous.is_some_and(|prev| prev >= facet)
                || !read.contains(facet)
                || get(f, "status")?.as_str() != Some("checked")
            {
                return Err(fail("PATCH.PRECONDITION", 6, ordinal, &q));
            }
            if !equal(
                &project(base, facet)?,
                get(f, "expected")?,
                w,
                stage(6, ordinal),
                &q,
            )? {
                return Err(fail("PATCH.PRECONDITION", 6, ordinal, &q));
            }
            previous = Some(facet);
        }
    }
    Ok(())
}
fn copied(v: &Value, w: &mut Budget) -> R<()> {
    event(w, 4, 0, "")?;
    match v {
        Value::Array(a) => {
            for x in a {
                copied(x, w)?;
            }
        }
        Value::Object(m) => {
            for x in m.values() {
                copied(x, w)?;
            }
        }
        _ => {}
    }
    Ok(())
}
fn transaction(
    base: &[u8],
    delta: &[u8],
    w: &mut Budget,
    base_hash: &mut Option<String>,
) -> R<Value> {
    w.charge(1, [4, 0, 0, 0], None)?;
    if base.len().saturating_add(delta.len()) > budget::RAW_AGGREGATE {
        return Err(Failure::new("LIMIT.RAW", [4, 0, 0, 0], None));
    }
    for (doc, len, cap) in [(0, base.len(), budget::RAW_UNIT), (1, delta.len(), 262144)] {
        w.charge(1, [doc, 0, 0, 0], diagnostic::root())?;
        if len > cap {
            return Err(Failure::new(
                "LIMIT.RAW",
                [doc, 0, 0, 0],
                diagnostic::root(),
            ));
        }
    }
    let original = raw::parse(base, w)?;
    schema::validate(&original, w)?;
    let (h, size) = identity::base_sized(&original, w)?;
    *base_hash = Some(h.clone());
    let p = raw::parse(delta, w).map_err(|mut f| {
        if let Some(r) = f.rank.as_mut() {
            r[0] = 1;
        }
        f
    })?;
    envelope(&p, w)?;
    let bytes = identity::serialize(
        &p,
        w,
        [1, 7, 0, 0],
        diagnostic::root(),
        131072,
        "LIMIT.CANONICAL",
    )?;
    if size + bytes.len() > budget::CANONICAL_AGGREGATE {
        return Err(Failure::new("LIMIT.CANONICAL", [4, 7, 1, 0], None));
    }
    event(w, 1, 0, "")?;
    event(w, 1, 1, "/base_identity")?;
    if string(get(&p, "base_identity")?)? != h {
        return Err(fail("PATCH.STALE", 1, 1, "/base_identity"));
    }
    let edits = arr(get(&p, "edits")?)?;
    let old = arr(get(&original, "instructions")?)?;
    let n = edits.len();
    let mut indices = Vec::with_capacity(n);
    event(w, 2, 0, "")?;
    for (i, e) in edits.iter().enumerate() {
        let q = format!("/edits/{i}/path");
        event(w, 2, 1 + i, &q)?;
        indices.push(
            path_index(string(get(e, "path")?)?, old.len())
                .ok_or_else(|| fail("PATCH.CONFLICT", 2, 1 + i, &q))?,
        );
    }
    for i in 0..n {
        let q = format!("/edits/{i}/path");
        event(w, 2, 1 + n + i, &q)?;
        if i > 0 && indices[i - 1] >= indices[i] {
            return Err(fail("PATCH.CONFLICT", 2, 1 + n + i, &q));
        }
    }
    for (i, e) in edits.iter().enumerate() {
        let q = format!("/edits/{i}/new");
        event(w, 2, 1 + 2 * n + i, &q)?;
        let a = &old[indices[i]];
        let b = get(e, "new")?;
        if family(a)? != family(b)?
            || string(get(a, "id")?)? != string(get(b, "id")?)?
            || string(get(a, "type")?)? != string(get(b, "type")?)?
        {
            return Err(fail("PATCH.CONFLICT", 2, 1 + 2 * n + i, &q));
        }
    }
    event(w, 3, 0, "")?;
    for (i, e) in edits.iter().enumerate() {
        let q = format!("/edits/{i}/old");
        event(w, 3, 1 + i, &q)?;
        if !equal(&old[indices[i]], get(e, "old")?, w, stage(3, 1 + i), &q)? {
            return Err(fail("PATCH.OLD", 3, 1 + i, &q));
        }
    }
    event(w, 4, 0, "")?;
    copied(&original, w)?;
    let mut candidate = original.clone();
    let rows = match &mut candidate {
        Value::Object(m) => match m.get_mut("instructions") {
            Some(Value::Array(a)) => a,
            _ => return Err(internal()),
        },
        _ => return Err(internal()),
    };
    for (i, e) in edits.iter().enumerate() {
        let v = get(e, "new")?;
        copied(v, w)?;
        rows[indices[i]] = v.clone();
    }
    schema::validate(&candidate, w).map_err(|mut f| {
        if let Some(r) = f.rank.as_mut() {
            r[0] = 3;
        }
        if !f.rule.starts_with("LIMIT.") {
            f.rule = "PATCH.CANDIDATE";
        }
        f.expected = None;
        f.actual = None;
        f
    })?;
    let (ch, _) = identity::base_sized(&candidate, w).map_err(|mut f| {
        if let Some(r) = f.rank.as_mut() {
            r[0] = 3;
        }
        f
    })?;
    event(w, 5, 0, "")?;
    cwork(w, 8 * (old.len() + 1))?;
    let a = request::graph(&original)?;
    let b = request::graph(&candidate)?;
    let mut read = BTreeSet::new();
    let mut write = BTreeSet::new();
    for k in GLOBALS {
        facet(&mut read, k.into(), w)?;
    }
    closure(&a, &indices, &mut read, w)?;
    closure(&b, &indices, &mut read, w)?;
    for i in &indices {
        facet(&mut write, format!("/instructions/{i}"), w)?;
    }
    for (check, k, set) in [(1, "read_set", &read), (2, "write_set", &write)] {
        let q = format!("/{k}");
        event(w, 5, check, &q)?;
        if !equal(&strings(set), get(&p, k)?, w, stage(5, check), &q)? {
            return Err(fail("PATCH.CLOSURE", 5, check, &q));
        }
    }
    facts(&original, &p, &read, w)?;
    event(w, 7, 0, "")?;
    event(w, 7, 1, "/expected_candidate_identity")?;
    if let Some(expected) = get(&p, "expected_candidate_identity")?.as_str() {
        if expected != ch {
            return Err(fail("PATCH.IDENTITY", 7, 1, "/expected_candidate_identity"));
        }
    }
    Ok(diagnostic::obj([
        ("base_identity", diagnostic::s(&h)),
        ("candidate", candidate),
        ("candidate_identity", diagnostic::s(&ch)),
        ("disposition", diagnostic::s("STRUCTURAL_CANDIDATE")),
    ]))
}
pub fn run(base: &[u8], delta: &[u8]) -> (Vec<u8>, i32) {
    let mut w = Budget::default();
    let mut h = None;
    let (v, rank, location, cap, code) = match transaction(base, delta, &mut w, &mut h) {
        Ok(v) => (v, [4, 11, 0, 0], None, usize::MAX, 0),
        Err(mut f) => {
            if f.rule == "LIMIT.WORK" {
                f.expected = None;
                f.actual = None;
            }
            (
                f.value(h.as_deref()),
                f.rank.unwrap_or([4, 11, 0, 0]),
                f.location.as_deref().cloned(),
                budget::DIAGNOSTIC,
                2,
            )
        }
    };
    match identity::serialize(&v, &mut w, rank, location, cap, "LIMIT.PAYLOAD") {
        Ok(bytes) => (bytes, code),
        Err(f) => (identity::emergency(&Failure::minimal(f.rule)), 2),
    }
}
