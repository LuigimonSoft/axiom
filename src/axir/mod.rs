mod budget;
mod diagnostic;
mod evaluate;
mod identity;
mod patch_v1;
mod raw;
mod request;
mod schema;

use budget::Budget;
use diagnostic::{Failure, R};

fn validate(bytes: &[u8], work: &mut Budget) -> R<String> {
    work.charge(1, [4, 0, 0, 0], None)?;
    if bytes.len() > budget::RAW_AGGREGATE {
        return Err(Failure::new("LIMIT.RAW", [4, 0, 0, 0], None));
    }
    work.charge(1, [0, 0, 0, 0], diagnostic::root())?;
    if bytes.len() > budget::RAW_UNIT {
        return Err(Failure::new("LIMIT.RAW", [0, 0, 0, 0], diagnostic::root()));
    }
    let v = raw::parse(bytes, work)?;
    schema::validate(&v, work)?;
    identity::base(&v, work)
}
pub(super) fn response(bytes: &[u8]) -> (Vec<u8>, i32) {
    let mut work = Budget::default();
    let result = validate(bytes, &mut work);
    let base = match &result {
        Ok(h) => Some(h.as_str()),
        Err(_) => None,
    };
    let err = match &result {
        Ok(h) => {
            let v = diagnostic::obj([
                ("valid", raw::Value::Bool(true)),
                ("base_identity", diagnostic::s(h)),
            ]);
            match identity::serialize(
                &v,
                &mut work,
                [4, 11, 0, 0],
                None,
                usize::MAX,
                "LIMIT.PAYLOAD",
            ) {
                Ok(b) => return (b, 0),
                Err(f) => return (identity::emergency(&Failure::minimal(f.rule)), 2),
            }
        }
        Err(f) => f.clone(),
    };
    let rank = err.rank.unwrap_or([4, 11, 0, 0]);
    match identity::serialize(
        &err.value(base),
        &mut work,
        rank,
        err.location.as_deref().cloned(),
        budget::DIAGNOSTIC,
        "LIMIT.PAYLOAD",
    ) {
        Ok(b) => (b, 2),
        Err(f) => (identity::emergency(&Failure::minimal(f.rule)), 2),
    }
}
pub(super) fn evaluate_request(base: &[u8], input: &[u8]) -> (Vec<u8>, i32) {
    request::run(base, input)
}
pub(super) fn patch_request(base: &[u8], patch: &[u8]) -> (Vec<u8>, i32) {
    patch_v1::run(base, patch)
}
pub(super) fn emergency_response() -> Vec<u8> {
    identity::emergency(&Failure::minimal("INTERNAL.FAILURE"))
}
pub(super) const READ_LIMIT: usize = budget::RAW_AGGREGATE + 1;
