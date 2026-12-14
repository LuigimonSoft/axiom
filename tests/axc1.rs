use axiom::axc1::{canonicalize, certificate_id, decode, hash, Value};
use std::fs;
fn hex(s: &str) -> Vec<u8> {
    assert_eq!(s.len()%2,0);
    (0..s.len()).step_by(2).map(|i| u8::from_str_radix(&s[i..i+2],16).unwrap()).collect()
}
fn field<'a>(v: &'a Value, key: &str) -> &'a Value {
    match v { Value::Object(m) => &m[key], _ => panic!("object expected") }
}
fn string(v: &Value) -> &str {
    match v { Value::String(s) => s, _ => panic!("string expected") }
}
fn array(v: &Value) -> &[Value] {
    match v { Value::Array(a) => a, _ => panic!("array expected") }
}
#[test]
fn local_regressions() {
    for b in [b"{\"a\":1,\"\\u0061\":2}".as_slice(), b"-0", b"\"\\ud800\"", b"\"\xff\"", b"1e3"] {
        assert!(canonicalize(b).is_err());
    }
    assert_eq!(canonicalize(br#"{"z":0,"a":"\u2028"}"#).unwrap(), "{\"a\":\"\u{2028}\",\"z\":0}".as_bytes());
}
#[test]
#[ignore = "requires independent Tesela checkout; run explicitly"]
fn tesela_conformance() {
    let root = std::env::var("TESELA_ROOT").expect("set TESELA_ROOT");
    let raw = fs::read(format!("{root}/spec/axc1-vectors.json")).unwrap();
    let v = decode(&raw).unwrap();
    let vectors = array(field(&v,"vectors"));
    assert_eq!(vectors.len(),61);
    for t in vectors {
        let id = string(field(t,"id"));
        let input = hex(string(field(t,"input_hex")));
        let result = canonicalize(&input);
        if string(field(t,"result")) == "ok" {
            let bytes = result.unwrap_or_else(|e| panic!("{id}: {e}"));
            assert_eq!(bytes,hex(string(field(t,"canonical_hex"))),"{id}");
            assert_eq!(hash("cert",&bytes).unwrap(),string(field(t,"hash_cert")),"{id}");
            assert_eq!(canonicalize(&bytes).unwrap(),bytes,"{id}");
        } else {
            assert!(result.is_err(),"{id}");
        }
    }
    let hashes = array(field(&v,"hash_vectors"));
    assert_eq!(hashes.len(),7);
    for t in hashes {
        assert_eq!(hash(string(field(t,"domain")), &hex(string(field(t,"data_hex")))).unwrap(),string(field(t,"hash")));
    }
    let cert = fs::read(format!("{root}/crosscheck/cross-evidence.json")).unwrap();
    assert_eq!(certificate_id(&cert).unwrap(),"sha256:a157821cbd2dd4f1b237c55325a6c01b0abac2589f24eac021a8c889f03f96f8");
}
