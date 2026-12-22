//! F-01/C3 regression: content hashes and matching outputs do not prove arithmetic.
use axiom::axc1::{decode, hash, Value};
use axiom::evidence::{execute_cases, finalize_certificate, verify_cross};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

const COUNT: i64 = 7;

fn obj(fields: &[(&str, Value)]) -> Value {
    Value::Object(
        fields
            .iter()
            .map(|(key, value)| ((*key).to_owned(), value.clone()))
            .collect::<BTreeMap<_, _>>(),
    )
}

fn input(root: &Path, role: &str, bytes: &[u8]) -> Value {
    let name = format!("{role}.jsonl");
    fs::write(root.join(&name), bytes).unwrap();
    obj(&[
        ("role", Value::String(role.into())),
        ("path", Value::String(name)),
        ("hash", Value::String(hash("file", bytes).unwrap())),
        ("count", Value::Int(COUNT)),
    ])
}

fn certificate(root: &Path, cases: &[u8], left: &[u8], right: &[u8], differences: i64) -> Vec<u8> {
    let inputs = vec![
        input(root, "cases", cases),
        input(root, "left", left),
        input(root, "right", right),
    ];
    let item = obj(&[
        ("id", Value::String("F01".into())),
        ("method", Value::String("differential".into())),
        ("level", Value::String("host-impl".into())),
        ("result", Value::String("checked".into())),
        ("cases", Value::String("cases".into())),
        ("left", Value::String("left".into())),
        ("right", Value::String("right".into())),
        (
            "claim",
            obj(&[
                ("compared", Value::Int(COUNT)),
                ("divergences", Value::Int(differences)),
            ]),
        ),
    ]);
    finalize_certificate(obj(&[
        ("enc", Value::String("axc/1".into())),
        ("enc_rev", Value::String("1.2".into())),
        ("hash_alg", Value::String("sha256".into())),
        ("kind", Value::String("evidence-bundle".into())),
        (
            "subject",
            obj(&[("kind", Value::String("cross-check".into()))]),
        ),
        (
            "enc_spec",
            Value::String(
                hash("file", &fs::read(root.join("docs/AXC1-SPEC.md")).unwrap()).unwrap(),
            ),
        ),
        (
            "enc_vectors",
            Value::String(
                hash(
                    "file",
                    &fs::read(root.join("spec/axc1-vectors.json")).unwrap(),
                )
                .unwrap(),
            ),
        ),
        ("inputs", Value::Array(inputs)),
        ("evidence", Value::Array(vec![item])),
    ]))
    .unwrap()
}

#[test]
fn coherent_but_false_cross_evidence_is_rejected() {
    let unique = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("axiom-f01-{}-{unique}", std::process::id()));
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::create_dir_all(root.join("spec")).unwrap();
    fs::write(root.join("docs/AXC1-SPEC.md"), b"fixture AXC1 spec").unwrap();
    fs::write(root.join("spec/axc1-vectors.json"), b"fixture AXC1 vectors").unwrap();

    let cases = concat!(
        "{\"id\":1,\"op\":\"add\",\"a\":\"2\",\"b\":\"3\"}\n",
        "{\"id\":2,\"op\":\"mul\",\"a\":\"4\",\"b\":\"4\"}\n",
        "{\"id\":3,\"op\":\"sub\",\"a\":\"9223372036854775807\",\"b\":\"-1\"}\n",
        "{\"id\":4,\"op\":\"div\",\"a\":\"1\",\"b\":\"0\"}\n",
        "{\"id\":5,\"op\":\"parse\",\"a\":\"+1\"}\n",
        "{\"id\":6,\"op\":\"add\",\"a\":\"9223372036854775808\",\"b\":\"1\"}\n",
        "{\"id\":7,\"op\":\"unknown\",\"a\":\"+1\",\"b\":\"9223372036854775808\"}\n",
    );
    let correct = execute_cases(cases.as_bytes()).unwrap();
    let good = certificate(&root, cases.as_bytes(), &correct, &correct, 0);
    let report = verify_cross(&root, &good).unwrap();
    assert_eq!(
        (report.items, report.comparisons, report.divergences),
        (1, 7, 0)
    );

    // Every attacker variant has matching file hashes and a recomputed certificate ID.
    let valid = String::from_utf8(correct.clone()).unwrap();
    for (original, fabricated) in [
        ("\"id\":1,\"ok\":\"5\"", "\"id\":1,\"ok\":\"6\""),
        ("\"id\":2,\"ok\":\"16\"", "\"id\":2,\"ok\":\"17\""),
        ("\"err\":\"overflow\",\"id\":3", "\"id\":3,\"ok\":\"0\""),
        ("\"err\":\"div_zero\",\"id\":4", "\"id\":4,\"ok\":\"0\""),
        ("\"err\":\"bad_literal\",\"id\":5", "\"id\":5,\"ok\":\"1\""),
        (
            "\"err\":\"out_of_range\",\"id\":6",
            "\"err\":\"bad_literal\",\"id\":6",
        ),
        (
            "\"err\":\"bad_op\",\"id\":7",
            "\"err\":\"bad_literal\",\"id\":7",
        ),
    ] {
        assert!(valid.contains(original), "missing fixture: {original}");
        let fabricated_rows = valid.replacen(original, fabricated, 1);
        let false_bytes = fabricated_rows.as_bytes();
        let forged = certificate(&root, cases.as_bytes(), false_bytes, false_bytes, 0);
        assert!(
            verify_cross(&root, &forged)
                .unwrap_err()
                .starts_with("arithmetic mismatch: F01: left row "),
            "accepted matching false arithmetic for {original}",
        );
        // Even an honestly claimed divergence cannot certify a wrong participant.
        let asymmetric = certificate(&root, cases.as_bytes(), false_bytes, &correct, 1);
        assert!(
            verify_cross(&root, &asymmetric)
                .unwrap_err()
                .starts_with("arithmetic mismatch: F01: left row "),
            "accepted a false participant for {original}",
        );
        let reversed = certificate(&root, cases.as_bytes(), &correct, false_bytes, 1);
        assert!(
            verify_cross(&root, &reversed)
                .unwrap_err()
                .starts_with("arithmetic mismatch: F01: right row "),
            "accepted a false right participant for {original}",
        );
    }

    let mut unsupported = decode(&good).unwrap();
    if let Value::Object(fields) = &mut unsupported {
        fields.insert("enc_rev".into(), Value::String("1.3".into()));
    }
    let forged_revision = finalize_certificate(unsupported).unwrap();
    assert_eq!(
        verify_cross(&root, &forged_revision).unwrap_err(),
        "unsupported certificate"
    );
    fs::remove_dir_all(root).unwrap();
}
