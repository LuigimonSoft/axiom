use super::raw::Value;
use std::collections::BTreeMap;
pub type Rank = [usize; 4];
#[derive(Clone)]
pub enum Location {
    Raw(usize, usize),
    Canonical(String),
}
#[derive(Clone)]
pub struct Failure(Box<FailureData>);

#[derive(Clone)]
pub struct FailureData {
    pub rule: &'static str,
    pub rank: Option<Rank>,
    pub location: Option<Location>,
    pub node: Option<String>,
    pub expected: Option<&'static str>,
    pub actual: Option<&'static str>,
    pub emergency: bool,
}

impl std::ops::Deref for Failure {
    type Target = FailureData;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for Failure {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

pub type R<T> = Result<T, Failure>;
pub fn s(x: &str) -> Value {
    Value::String(x.into())
}
pub fn obj<const N: usize>(pairs: [(&str, Value); N]) -> Value {
    Value::Object(
        pairs
            .into_iter()
            .map(|(k, v)| (k.into(), v))
            .collect::<BTreeMap<_, _>>(),
    )
}
pub fn root() -> Option<Location> {
    Some(Location::Canonical(String::new()))
}
pub fn pointer(parent: &str, child: &str) -> String {
    format!("{}/{}", parent, child.replace('~', "~0").replace('/', "~1"))
}
impl Failure {
    pub fn new(rule: &'static str, rank: Rank, location: Option<Location>) -> Self {
        Self(Box::new(FailureData {
            rule,
            rank: Some(rank),
            location,
            node: None,
            expected: None,
            actual: None,
            emergency: false,
        }))
    }
    pub fn minimal(rule: &'static str) -> Self {
        Self(Box::new(FailureData {
            rule,
            rank: None,
            location: None,
            node: None,
            expected: None,
            actual: None,
            emergency: true,
        }))
    }
    pub fn value(&self, base: Option<&str>) -> Value {
        let opt = |x: Option<&str>| x.map(s).unwrap_or(Value::Null);
        let doc = match self.rank.map(|r| r[0]) {
            Some(1) => "patch",
            Some(2) => "input",
            Some(3) => "candidate",
            Some(4) => "request",
            _ => "base",
        };
        let loc = match &self.location {
            Some(Location::Raw(a, b)) => obj([
                ("doc", s(doc)),
                ("space", s("raw")),
                ("start", Value::Int(*a as i64)),
                ("end", Value::Int(*b as i64)),
            ]),
            Some(Location::Canonical(p)) => obj([
                ("doc", s(doc)),
                ("space", s("canonical")),
                ("pointer", s(p)),
            ]),
            None => Value::Null,
        };
        let class = if self.rule.starts_with("LIMIT.") {
            "RESOURCE_EXHAUSTED"
        } else if self.rule == "INTERNAL.FAILURE" {
            "INTERNAL_FAILURE"
        } else if self.rule.starts_with("EVAL.") {
            "PROGRAM_ERROR"
        } else if self.rule.starts_with("INPUT.") || doc == "input" {
            "INVALID_INPUT"
        } else if self.rule.starts_with("PATCH.") || doc == "patch" || doc == "candidate" {
            "PATCH_REJECTED"
        } else {
            "INVALID_IR"
        };
        obj([
            ("schema", s("axir-diagnostic-v1")),
            ("contract", s("p0.2")),
            ("rule_id", s(self.rule)),
            ("message_key", s(self.rule)),
            (
                "phase",
                self.rank
                    .map(|r| Value::Int(r[1] as i64))
                    .unwrap_or(Value::Null),
            ),
            (
                "rank",
                self.rank
                    .map(|r| Value::Array(r.iter().map(|&n| Value::Int(n as i64)).collect()))
                    .unwrap_or(Value::Null),
            ),
            ("outcome_class", s(class)),
            (
                "base_identity",
                opt(if self.emergency { None } else { base }),
            ),
            ("node_id", opt(self.node.as_deref())),
            ("location", loc),
            ("expected_type", opt(self.expected)),
            ("actual_type", opt(self.actual)),
            ("dependencies", Value::Array(vec![])),
            ("assumptions", Value::Array(vec![])),
            ("preconditions", Value::Array(vec![])),
            (
                "first_error",
                if self.rule.starts_with("EVAL.") {
                    self.rank
                        .map(|r| Value::Int(r[2] as i64))
                        .unwrap_or(Value::Null)
                } else {
                    Value::Null
                },
            ),
            ("counterexample", Value::Null),
            (
                "witness_status",
                s(if self.emergency && class == "RESOURCE_EXHAUSTED" {
                    "omitted_limit"
                } else {
                    "none"
                }),
            ),
        ])
    }
}
