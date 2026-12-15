use axiom::axc1::{canonicalize, certificate_id, decode, hash, Value};
use std::fs;
fn hex(s: &str) -> Vec<u8> {
    assert_eq!(s.len() % 2, 0);
    (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).unwrap())
        .collect()
}
fn field<'a>(v: &'a Value, key: &str) -> &'a Value {
    match v {
        Value::Object(m) => &m[key],
        _ => panic!("object expected"),
    }
}
fn string(v: &Value) -> &str {
    match v {
        Value::String(s) => s,
        _ => panic!("string expected"),
    }
}
fn array(v: &Value) -> &[Value] {
    match v {
        Value::Array(a) => a,
        _ => panic!("array expected"),
    }
}
#[test]
fn local_regressions() {
    for b in [
        b"{\"a\":1,\"\\u0061\":2}".as_slice(),
        b"-0",
        b"\"\\ud800\"",
        b"\"\xff\"",
        b"1e3",
    ] {
        assert!(canonicalize(b).is_err());
    }
    assert_eq!(
        canonicalize(br#"{"z":0,"a":"\u2028"}"#).unwrap(),
        "{\"a\":\"\u{2028}\",\"z\":0}".as_bytes()
    );
}
#[test]
#[ignore = "requires independent Tesela checkout; run explicitly"]
fn tesela_conformance() {
    let root = std::env::var("TESELA_ROOT").expect("set TESELA_ROOT");
    let raw = fs::read(format!("{root}/spec/axc1-vectors.json")).unwrap();
    use sha2::{Digest, Sha256};
    let spec = fs::read(format!("{root}/docs/AXC1-SPEC.md")).unwrap();
    assert_eq!(
        format!("{:x}", Sha256::digest(&spec)),
        "f597e1aafc4a88b500d6639878578e86cb267f86210c44d95b819f70a8c46088"
    );
    assert_eq!(
        format!("{:x}", Sha256::digest(&raw)),
        "5825bd775154c1d717c26a9ba4361bf6ef1fa08718b1dc3fbf0dd772c2470ef0"
    );
    let v = decode(&raw).unwrap();
    let vectors = array(field(&v, "vectors"));
    assert_eq!(vectors.len(), 61);
    for t in vectors {
        let id = string(field(t, "id"));
        let input = hex(string(field(t, "input_hex")));
        let result = canonicalize(&input);
        if string(field(t, "result")) == "ok" {
            let bytes = result.unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(bytes, hex(string(field(t, "canonical_hex"))), "{id}");
            assert_eq!(
                hash("cert", &bytes).unwrap(),
                string(field(t, "hash_cert")),
                "{id}"
            );
            assert_eq!(canonicalize(&bytes).unwrap(), bytes, "{id}");
        } else {
            assert!(result.is_err(), "{id}");
        }
    }
    let hashes = array(field(&v, "hash_vectors"));
    assert_eq!(hashes.len(), 7);
    for t in hashes {
        assert_eq!(
            hash(
                string(field(t, "domain")),
                &hex(string(field(t, "data_hex")))
            )
            .unwrap(),
            string(field(t, "hash"))
        );
    }
    let cert = fs::read(format!("{root}/crosscheck/cross-evidence.json")).unwrap();
    let report = axiom::evidence::verify_cross(std::path::Path::new(&root), &cert).unwrap();
    assert_eq!(report.items, 11);
    assert_eq!(report.comparisons, 357236);
    assert_eq!(report.divergences, 0);

    // Recomputing an ID is not a signature and must not bypass verification.
    let mut forged = decode(&cert).unwrap();
    if let Value::Object(ref mut fields) = forged {
        if let Value::Array(items) = fields.get_mut("evidence").unwrap() {
            if let Value::Object(item) = &mut items[0] {
                if let Value::Object(claim) = item.get_mut("claim").unwrap() {
                    claim.insert("compared".into(), Value::Int(1));
                }
            }
        }
    }
    let raw = axiom::axc1::encode(&forged).unwrap();
    let id = certificate_id(&raw).unwrap();
    if let Value::Object(ref mut fields) = forged {
        fields.insert("id".into(), Value::String(id));
    }
    let raw = axiom::axc1::encode(&forged).unwrap();
    let error = axiom::evidence::verify_cross(std::path::Path::new(&root), &raw).unwrap_err();
    assert_eq!(error, "claim mismatch: X1");

    adversarial_cross(&root, &cert);

    assert_eq!(
        certificate_id(&cert).unwrap(),
        "axc1-sha256:77593d3393649c71214121b64ec2a8d74e61f5430d9390d0417ebc01a63998e8"
    );
}

fn object_mut(v: &mut Value) -> &mut std::collections::BTreeMap<String, Value> {
    match v {
        Value::Object(m) => m,
        _ => panic!("object expected"),
    }
}

fn array_mut(v: &mut Value) -> &mut Vec<Value> {
    match v {
        Value::Array(a) => a,
        _ => panic!("array expected"),
    }
}

fn reidentify(v: &mut Value) -> Vec<u8> {
    let id = certificate_id(&axiom::axc1::encode(v).unwrap()).unwrap();
    object_mut(v).insert("id".into(), Value::String(id));
    axiom::axc1::encode(v).unwrap()
}

fn adversarial_cross(root: &str, cert: &[u8]) {
    let root = std::path::Path::new(root);
    for (key, value, expected) in [
        ("hash", "invalid", "input hash mismatch"),
        ("path", "../outside", "unsafe path"),
        ("role", "cases_axiom", "duplicate input role"),
    ] {
        let mut v = decode(cert).unwrap();
        let inputs = array_mut(object_mut(&mut v).get_mut("inputs").unwrap());
        object_mut(&mut inputs[0]).insert(key.into(), Value::String(value.into()));
        let raw = reidentify(&mut v);
        let err = axiom::evidence::verify_cross(root, &raw).unwrap_err();
        assert!(err.starts_with(expected), "{key}: {err}");
    }
    for (key, value, expected) in [
        (
            "right",
            "tesela_on_tesela",
            "evidence roles must be distinct",
        ),
        ("right", "unknown", "unknown role"),
        ("right", "axiom_linux_on_corpus", "row coverage mismatch"),
        ("result", "proved", "unsupported or duplicate evidence"),
    ] {
        let mut v = decode(cert).unwrap();
        let items = array_mut(object_mut(&mut v).get_mut("evidence").unwrap());
        object_mut(&mut items[0]).insert(key.into(), Value::String(value.into()));
        let raw = reidentify(&mut v);
        let err = axiom::evidence::verify_cross(root, &raw).unwrap_err();
        assert!(err.starts_with(expected), "{key}: {err}");
    }
}
