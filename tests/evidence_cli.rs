use std::fs;
use std::path::Path;
use std::process::Command;

#[test]
fn evidence_cli_roundtrip_and_tampering() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let bin = env!("CARGO_BIN_EXE_axiom");
    let temp = std::env::temp_dir().join(format!("axiom-evidence-{}", std::process::id()));
    fs::create_dir(&temp).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(temp.clone());
    let cases = temp.join("input.jsonl");
    let bundle = temp.join("bundle");
    let input = b"{\"id\":1,\"op\":\"add\",\"a\":\"2\",\"b\":\"3\"}\n";
    fs::write(&cases, input).unwrap();
    let certify = || {
        Command::new(bin)
            .arg("certify")
            .arg(root)
            .arg(&cases)
            .arg(&bundle)
            .arg("Cargo.toml")
            .output()
            .unwrap()
    };
    let verify = |artifact: &Path| {
        Command::new(bin)
            .arg("verify")
            .arg(root)
            .arg(&bundle)
            .arg(artifact)
            .arg("Cargo.toml")
            .output()
            .unwrap()
    };
    let created = certify();
    assert!(created.status.success(), "{:?}", created);
    let original = fs::read(bundle.join("certificate.json")).unwrap();
    assert!(!certify().status.success());
    assert_eq!(fs::read(bundle.join("certificate.json")).unwrap(), original);
    let valid = verify(Path::new(bin));
    assert!(valid.status.success(), "{:?}", valid);
    assert_eq!(
        valid.stdout,
        b"integrity=checked replay=checked provenance=unattested\n"
    );
    for name in ["cases.jsonl", "results.jsonl", "certificate.json"] {
        let path = bundle.join(name);
        let saved = fs::read(&path).unwrap();
        fs::write(&path, b"{}\n").unwrap();
        assert!(!verify(Path::new(bin)).status.success(), "{name}");
        fs::write(&path, saved).unwrap();
    }
    let fake = temp.join("fake-artifact");
    fs::write(&fake, b"not the executable").unwrap();
    assert!(!verify(&fake).status.success());

    // A self-consistent certificate with a false result must fail replay.
    let cert = axiom::axc1::decode(&original).unwrap();
    let manifest = match &cert {
        axiom::axc1::Value::Object(fields) => match &fields["binding"] {
            axiom::axc1::Value::Object(binding) => &binding["manifest"],
            _ => panic!("binding"),
        },
        _ => panic!("certificate"),
    };
    let forged = b"{\"id\":1,\"ok\":\"6\"}\n";
    let artifact = fs::read(bin).unwrap();
    let raw = axiom::evidence::produce_execution_certificate(
        root,
        &["Cargo.toml"],
        manifest,
        input,
        forged,
        &artifact,
    )
    .unwrap();
    fs::write(bundle.join("results.jsonl"), forged).unwrap();
    fs::write(bundle.join("certificate.json"), raw).unwrap();
    let rejected = verify(Path::new(bin));
    assert_eq!(rejected.status.code(), Some(2));
    assert_eq!(rejected.stderr, b"arithmetic replay mismatch\n");
}
