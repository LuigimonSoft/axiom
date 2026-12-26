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
fn local_contract_vectors() {
    for input in [
        b"9007199254740993".as_slice(),
        b"-9007199254740993",
        b"null false",
        b"\x0cnull",
        b"\xef\xbb\xbfnull",
        b"\"\t\"",
        br#"{"\u00e9":1}"#,
        br#"{"a":1,"a":2}"#,
        br#""\udc00""#,
        br#""\ud800\u0041""#,
    ] {
        assert!(canonicalize(input).is_err(), "{input:?}");
    }
    for input in [b"9007199254740992".as_slice(), b"-9007199254740992"] {
        assert_eq!(canonicalize(input).unwrap(), input);
    }
    let nested = |depth| format!("{}null{}", "[".repeat(depth), "]".repeat(depth));
    let allowed = nested(64);
    assert_eq!(
        canonicalize(allowed.as_bytes()).unwrap(),
        allowed.as_bytes()
    );
    assert!(canonicalize(nested(65).as_bytes()).is_err());

    assert_eq!(canonicalize(br#""\u001B""#).unwrap(), br#""\u001b""#);
    assert_eq!(
        canonicalize(br#""\ud83d\ude00""#).unwrap(),
        "\"😀\"".as_bytes()
    );
    let non_ascii = Value::Object(std::collections::BTreeMap::from([(
        "é".into(),
        Value::Null,
    )]));
    assert!(axiom::axc1::encode(&non_ascii).is_err());
    let mut value = Value::Null;
    for _ in 0..64 {
        value = Value::Array(vec![value]);
    }
    assert_eq!(axiom::axc1::encode(&value).unwrap(), allowed.as_bytes());
    assert!(axiom::axc1::encode(&Value::Array(vec![value])).is_err());
}

#[test]
fn local_hash_reference() {
    // Expected values calculated with Python hashlib over AXC1 domain framing.
    for (domain, data, expected) in [
        (
            "cert",
            b"{}".as_slice(),
            "axc1-sha256:3ec491a26f40fe4f95ae644db8feda7d030f9d4fc71718a981ac9f6d55272fdd",
        ),
        (
            "file",
            b"{}",
            "axc1-sha256:813e4179508d86c8e3cac0881bdd1232810b25320988cf609038120d7094f526",
        ),
        (
            "file",
            b"abc",
            "axc1-sha256:b82db789a40771be7edb894a089c3139f7ffd4835357b13d0a35fb2825ca7727",
        ),
        (
            "file",
            b"",
            "axc1-sha256:a1787a7f32fb689c4a0568f1e2e2717982498dbc8ed988375509b89bdb522693",
        ),
    ] {
        assert_eq!(hash(domain, data).unwrap(), expected);
    }
    assert_eq!(
        certificate_id(br#"{"id":"ignored"}"#).unwrap(),
        "axc1-sha256:3ec491a26f40fe4f95ae644db8feda7d030f9d4fc71718a981ac9f6d55272fdd"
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
    check_reference_vectors(&raw);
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

#[test]
fn local_json_grammar_and_canonical_bytes() {
    for input in [
        b"+1".as_slice(),
        b"01",
        b"-01",
        b"1.0",
        b"1E0",
        b"[1,]",
        b"{\"a\":1,}",
        b"/*comment*/null",
        b"True",
        b"\"\\x41\"",
        b"\"\\u12\"",
        b"\"\\uZZZZ\"",
    ] {
        assert!(canonicalize(input).is_err(), "{input:?}");
    }
    for (input, expected) in [
        (
            b" \t\r\n[true,false,null,0] ".as_slice(),
            b"[true,false,null,0]".as_slice(),
        ),
        (br#"{"z":1,"\u0041":2,"a":3}"#, br#"{"A":2,"a":3,"z":1}"#),
        (br#""\/\u003c\u003e\u0026""#, br#""/<>&""#),
        (br#""\u0008\u0009\u000a\u000c\u000d""#, br#""\b\t\n\f\r""#),
        (br#""\u0000\u001F""#, br#""\u0000\u001f""#),
    ] {
        let bytes = canonicalize(input).unwrap();
        assert_eq!(bytes, expected);
        assert_eq!(canonicalize(&bytes).unwrap(), bytes);
    }
    assert_ne!(
        canonicalize(br#""\u00e9""#).unwrap(),
        canonicalize(br#""e\u0301""#).unwrap()
    );
}

#[test]
fn local_encoder_contract() {
    use axiom::axc1::encode;
    use std::collections::BTreeMap;

    for value in [i64::MIN, -9007199254740993, 9007199254740993, i64::MAX] {
        assert!(encode(&Value::Int(value)).is_err());
    }
    for value in [-9007199254740992i64, -1, 0, 1, 9007199254740992] {
        let bytes = encode(&Value::Int(value)).unwrap();
        assert_eq!(bytes, value.to_string().as_bytes());
        assert_eq!(decode(&bytes).unwrap(), Value::Int(value));
    }
    let mut value = Value::Null;
    for _ in 0..64 {
        value = Value::Object(BTreeMap::from([("a".into(), value)]));
    }
    let expected = format!("{}null{}", "{\"a\":".repeat(64), "}".repeat(64));
    assert_eq!(encode(&value).unwrap(), expected.as_bytes());
    assert_eq!(
        canonicalize(expected.as_bytes()).unwrap(),
        expected.as_bytes()
    );
    assert!(encode(&Value::Object(BTreeMap::from([("a".into(), value)]))).is_err());

    let value = Value::String("\u{7f}\u{2028}\u{2029}😀".into());
    let expected = "\"\u{7f}\u{2028}\u{2029}😀\"";
    assert_eq!(encode(&value).unwrap(), expected.as_bytes());
    assert_eq!(decode(expected.as_bytes()).unwrap(), value);
}

fn check_reference_vectors(raw: &[u8]) {
    let v = decode(raw).unwrap();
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
}

#[test]
fn bundled_tesela_vectors() {
    use sha2::{Digest, Sha256};
    let raw = include_bytes!("fixtures/tesela/axc1-vectors.json");
    assert_eq!(
        format!("{:x}", Sha256::digest(raw)),
        "5825bd775154c1d717c26a9ba4361bf6ef1fa08718b1dc3fbf0dd772c2470ef0"
    );
    check_reference_vectors(raw);
}
