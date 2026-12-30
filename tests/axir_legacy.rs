use axiom::axc1::{canonicalize, hash};

#[test]
fn axir_legacy_structural_identity() {
    let d = br#"{"contract":"p0.2","effects":[],"inputs":["I64"],"instructions":[],"return":{"input":0},"return_type":"Result<I64,ArithmeticError>","schema":"axir-p0-v1","unit":"dispatch_public"}"#;
    let d2 = br#"{
  "unit": "\u0064ispatch_public",
  "schema": "axir-p0-v1",
  "return_type": "Result<I64,ArithmeticError>",
  "return": {"input": 0},
  "instructions": [],
  "inputs": ["I64"],
  "effects": [],
  "contract": "p0.2"
}
"#;
    let expected = "axc1-sha256:e6361b367489512c3b400f6f1e3b04507667924303fcbeda2bf34bff7fff71b7";
    assert_eq!(d.len(), 179);
    for raw in [d.as_slice(), d2.as_slice()] {
        let canonical = canonicalize(raw).expect("legacy canonicalization");
        assert_eq!(canonical, d);
        assert_eq!(
            hash("axir.p0.structural", &canonical).expect("legacy hash"),
            expected
        );
    }
}
