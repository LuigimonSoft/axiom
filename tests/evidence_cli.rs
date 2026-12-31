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
            .env("LANG", "C")
            .env("TZ", "private-test-value")
            .env("AXIOM_TEST_SECRET", "must-not-be-recorded")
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
    // The CLI must actually emit the embedded build metadata.
    let fields = match manifest {
        axiom::axc1::Value::Object(fields) => fields,
        _ => panic!("manifest"),
    };
    assert_eq!(fields["build"], axiom::evidence::build_metadata());
    assert_eq!(fields["declared"], axiom::evidence::unknown_declarations());
    let Value::Object(build) = &fields["build"] else {
        panic!("build");
    };
    assert_eq!(
        build["package_version"],
        Value::String(env!("CARGO_PKG_VERSION").into())
    );
    assert!(fields.contains_key("observed"));
    use axiom::axc1::Value;
    assert_eq!(
        fields["schema"],
        Value::String("execution-preview-4".into())
    );
    let Value::Object(runtime) = &fields["runtime"] else {
        panic!("runtime");
    };
    assert_eq!(
        runtime["scope"],
        Value::String("runtime-observation".into())
    );
    for key in ["cpu_model", "os_version"] {
        let Value::Object(observation) = &runtime[key] else {
            panic!("observation");
        };
        match &observation["status"] {
            Value::String(status) if status == "observed" => {
                assert!(matches!(&observation["value"], Value::String(s) if !s.is_empty()));
            }
            Value::String(status) if status == "unknown" => {
                assert_eq!(observation["value"], Value::Null);
            }
            _ => panic!("invalid observation status"),
        }
    }
    let Value::Object(environment) = &runtime["environment"] else {
        panic!("environment");
    };
    assert_eq!(
        environment.keys().map(String::as_str).collect::<Vec<_>>(),
        vec!["LANG", "LC_ALL", "LC_CTYPE", "TZ"]
    );
    let Value::Object(lang) = &environment["LANG"] else {
        panic!("LANG");
    };
    assert_eq!(lang["value"], Value::String("C".into()));
    assert!(!String::from_utf8_lossy(&original).contains("must-not-be-recorded"));
    assert!(!String::from_utf8_lossy(&original).contains("private-test-value"));
    let Value::Object(tz) = &environment["TZ"] else {
        panic!("TZ");
    };
    assert_eq!(tz["value"], Value::Null);
    assert_eq!(tz["status"], Value::String("unknown".into()));

    let mut malformed = fields.clone();
    malformed.remove("runtime");
    assert!(axiom::evidence::bind_execution(&Value::Object(malformed), input, b"").is_err());
    let mut malformed = fields.clone();
    let mut bad_runtime = runtime.clone();
    bad_runtime.insert("cpu_model".into(), Value::Null);
    malformed.insert("runtime".into(), Value::Object(bad_runtime));
    assert!(axiom::evidence::bind_execution(&Value::Object(malformed), input, b"").is_err());
    let declarations = temp.join("declared.json");
    let declared_bundle = temp.join("declared-bundle");
    let declared = br#"{"processor":"Apple M4","os":"macOS test fixture","environment_type":"physical","specification":"axiom.arithmetic.test"}"#;
    fs::write(&declarations, declared).unwrap();
    let certify_declared = |destination: &Path| {
        Command::new(bin)
            .arg("certify")
            .arg(root)
            .arg(&cases)
            .arg(destination)
            .arg("--declare")
            .arg(&declarations)
            .arg("Cargo.toml")
            .output()
            .unwrap()
    };
    let created = certify_declared(&declared_bundle);
    assert!(created.status.success(), "{:?}", created);
    let raw = fs::read(declared_bundle.join("certificate.json")).unwrap();
    let Value::Object(certificate) = axiom::axc1::decode(&raw).unwrap() else {
        panic!("certificate");
    };
    let Value::Object(binding) = &certificate["binding"] else {
        panic!("binding");
    };
    let Value::Object(manifest_fields) = &binding["manifest"] else {
        panic!("manifest");
    };
    assert_eq!(
        manifest_fields["declared"],
        axiom::axc1::decode(declared).unwrap()
    );
    assert_eq!(certificate["execution_attested"], Value::Bool(false));
    let verified = Command::new(bin)
        .arg("verify")
        .arg(root)
        .arg(&declared_bundle)
        .arg(bin)
        .arg("Cargo.toml")
        .output()
        .unwrap();
    assert!(verified.status.success(), "{:?}", verified);
    let mut bad_manifest = manifest_fields.clone();
    let Value::Object(mut bad_declared) = bad_manifest["declared"].clone() else {
        panic!("declared");
    };
    bad_declared.insert("environment_type".into(), Value::String("invalid".into()));
    bad_manifest.insert("declared".into(), Value::Object(bad_declared));
    assert!(axiom::evidence::bind_execution(&Value::Object(bad_manifest), input, b"").is_err());
    let invalid_bundle = temp.join("invalid-declaration");
    fs::write(&declarations, b"{}").unwrap();
    let rejected = certify_declared(&invalid_bundle);
    assert_eq!(rejected.status.code(), Some(2));
    assert!(!invalid_bundle.exists());
    let version = Command::new(bin).arg("--version").output().unwrap();
    assert!(version.status.success());
    assert_eq!(
        String::from_utf8(version.stdout).unwrap(),
        concat!("axiom ", env!("CARGO_PKG_VERSION"), "\n")
    );
    // Verify against a separate source snapshot without modifying the checkout.
    let snapshot = temp.join("snapshot");
    fs::create_dir(&snapshot).unwrap();
    fs::copy(root.join("Cargo.toml"), snapshot.join("Cargo.toml")).unwrap();
    let verify_snapshot = || {
        Command::new(bin)
            .arg("verify")
            .arg(&snapshot)
            .arg(&bundle)
            .arg(bin)
            .arg("Cargo.toml")
            .output()
            .unwrap()
    };
    assert!(verify_snapshot().status.success());
    fs::write(snapshot.join("Cargo.toml"), b"modified source").unwrap();
    let rejected = verify_snapshot();
    assert_eq!(rejected.status.code(), Some(2));
    assert_eq!(rejected.stderr, b"source inventory mismatch\n");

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
    // Recompute hashes for an omitted result and ensure replay still rejects it.
    let raw = axiom::evidence::produce_execution_certificate(
        root,
        &["Cargo.toml"],
        manifest,
        input,
        b"",
        &artifact,
    )
    .unwrap();
    fs::write(bundle.join("results.jsonl"), b"").unwrap();
    fs::write(bundle.join("certificate.json"), raw).unwrap();
    let rejected = verify(Path::new(bin));
    assert_eq!(rejected.status.code(), Some(2));
    assert_eq!(rejected.stderr, b"arithmetic replay mismatch\n");

    // Duplicate identifiers must fail before an output directory is created.
    let duplicate = temp.join("duplicate");
    fs::write(&cases, [input.as_slice(), input.as_slice()].concat()).unwrap();
    let rejected = Command::new(bin)
        .arg("certify")
        .arg(root)
        .arg(&cases)
        .arg(&duplicate)
        .arg("Cargo.toml")
        .output()
        .unwrap();
    assert_eq!(rejected.status.code(), Some(2));
    assert_eq!(rejected.stderr, b"duplicate row id\n");
    assert!(!duplicate.exists());
}

#[test]
fn build_provenance_scope_contract() {
    use axiom::axc1::Value;
    let Value::Object(build) = axiom::evidence::build_metadata() else {
        panic!("build");
    };
    for (key, expected) in [
        ("scope", "build-script-observation"),
        ("dependency_scope", "locked-resolution-not-compiled-units"),
        ("git_dirty_scope", "fixed-build-input-inventory"),
        ("package_version", env!("CARGO_PKG_VERSION")),
    ] {
        assert_eq!(build[key], Value::String(expected.into()), "{key}");
    }
    assert!(matches!(build["git_dirty"], Value::Bool(_) | Value::Null));
    for key in [
        "dependency_lock",
        "source_inventory_sha256",
        "rustc",
        "target",
        "host",
        "profile",
        "opt_level",
        "debug",
    ] {
        assert!(
            matches!(&build[key], Value::String(s) if !s.is_empty()),
            "{key}"
        );
    }
}

#[test]
fn execution_binding_reference_contract() {
    use axiom::axc1::{decode, hash, Value};
    use axiom::evidence::bind_execution;

    let raw = br#"{"artifact_hash":"fixture","declared":{},"schema":"execution-preview-1"}"#;
    let manifest = decode(raw).unwrap();
    let inputs = b"input\n";
    let results = b"result\n";
    let Value::Object(binding) = bind_execution(&manifest, inputs, results).unwrap() else {
        panic!("binding");
    };
    assert_eq!(binding.len(), 5);
    assert_eq!(binding["schema"], Value::String("binding-preview-1".into()));
    assert_eq!(binding["manifest"], manifest);
    // Reference digests computed independently with Python hashlib and AXC1 framing.
    for (key, expected) in [
        (
            "manifest_hash",
            "axc1-sha256:43a53c20b91f18955672a97ec1db267fcf567281a1bea04bccf8cafec188b4f0",
        ),
        (
            "inputs_hash",
            "axc1-sha256:174e470292395c1617e355648bad4a7e7033a91af1cd7e32d96211f6cb6232ac",
        ),
        (
            "results_hash",
            "axc1-sha256:9fd2a611bda355cd8351c09ba5810c364e39a2f47a603cab7e5bb91a272f3327",
        ),
    ] {
        assert_eq!(binding[key], Value::String(expected.into()), "{key}");
    }
    for (key, domain, bytes) in [
        ("manifest_hash", "execution", raw.as_slice()),
        ("inputs_hash", "file", inputs.as_slice()),
        ("results_hash", "file", results.as_slice()),
    ] {
        assert_eq!(
            binding[key],
            Value::String(hash(domain, bytes).unwrap()),
            "{key}"
        );
    }
}

#[cfg(unix)]
#[test]
fn runtime_environment_cli_producer_contract() {
    use axiom::axc1::{decode, Value};
    use std::collections::BTreeMap;
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let bin = env!("CARGO_BIN_EXE_axiom");
    let temp = std::env::temp_dir().join(format!("axiom-runtime-{}", std::process::id()));
    fs::create_dir(&temp).unwrap();
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(temp.clone());
    let cases = temp.join("input.jsonl");
    fs::write(
        &cases,
        b"{\"id\":1,\"op\":\"add\",\"a\":\"2\",\"b\":\"3\"}\n",
    )
    .unwrap();

    let keys = ["LANG", "LC_ALL", "LC_CTYPE", "TZ"];
    let check = |name: &str, supplied: [Option<&OsStr>; 4], expected: [Option<&str>; 4]| {
        let bundle = temp.join(name);
        let mut command = Command::new(bin);
        for (key, value) in keys.into_iter().zip(supplied) {
            command.env_remove(key);
            if let Some(value) = value {
                command.env(key, value);
            }
        }
        let created = command
            .arg("certify")
            .arg(root)
            .arg(&cases)
            .arg(&bundle)
            .arg("Cargo.toml")
            .output()
            .unwrap();
        assert!(created.status.success(), "{name}: {created:?}");
        let raw = fs::read(bundle.join("certificate.json")).unwrap();
        let Value::Object(certificate) = decode(&raw).unwrap() else {
            panic!("certificate");
        };
        let Value::Object(binding) = &certificate["binding"] else {
            panic!("binding");
        };
        let Value::Object(manifest) = &binding["manifest"] else {
            panic!("manifest");
        };
        assert_eq!(
            manifest["schema"],
            Value::String("execution-preview-4".into())
        );
        let Value::Object(runtime) = &manifest["runtime"] else {
            panic!("runtime");
        };
        let observations = keys
            .into_iter()
            .zip(expected)
            .map(|(key, value)| {
                let (status, value) = match value {
                    Some(value) => ("observed", Value::String(value.into())),
                    None => ("unknown", Value::Null),
                };
                (
                    key.into(),
                    Value::Object(BTreeMap::from([
                        ("status".into(), Value::String(status.into())),
                        ("value".into(), value),
                    ])),
                )
            })
            .collect();
        assert_eq!(
            runtime["environment"],
            Value::Object(observations),
            "{name}"
        );
        let verified = Command::new(bin)
            .arg("verify")
            .arg(root)
            .arg(&bundle)
            .arg(bin)
            .arg("Cargo.toml")
            .output()
            .unwrap();
        assert!(verified.status.success(), "{name}: {verified:?}");
        assert_eq!(
            verified.stdout, b"integrity=checked replay=checked provenance=unattested\n",
            "{name}"
        );
    };

    let allowed = ["C.UTF-8", "C", "POSIX", "Etc/UTC"];
    check(
        "allowed",
        allowed.map(|value| Some(OsStr::new(value))),
        allowed.map(Some),
    );
    check("absent", [None; 4], [None; 4]);
    check(
        "disallowed",
        ["", "private-runtime-test", " C", "utc"].map(|value| Some(OsStr::new(value))),
        [None; 4],
    );
    check("non-utf8", [Some(OsStr::from_bytes(b"\xff")); 4], [None; 4]);
}

#[test]
fn runtime_observation_binding_schema_contract() {
    use axiom::axc1::{decode, Value};
    use axiom::evidence::bind_execution;
    use std::collections::BTreeMap;

    fn at<'a>(mut value: &'a mut Value, path: &[&str]) -> &'a mut Value {
        for key in path {
            let Value::Object(fields) = value else {
                panic!("fixture parent must be an object");
            };
            value = fields.get_mut(*key).unwrap();
        }
        value
    }

    fn object(value: &mut Value) -> &mut BTreeMap<String, Value> {
        let Value::Object(fields) = value else {
            panic!("fixture must be an object");
        };
        fields
    }

    let observation_paths: [&[&str]; 6] = [
        &["runtime", "cpu_model"],
        &["runtime", "os_version"],
        &["runtime", "environment", "LANG"],
        &["runtime", "environment", "LC_ALL"],
        &["runtime", "environment", "LC_CTYPE"],
        &["runtime", "environment", "TZ"],
    ];
    let runtime = decode(
        br#"{
            "cpu_model":{"status":"observed","value":"synthetic CPU"},
            "os_version":{"status":"observed","value":"synthetic OS"},
            "environment":{
                "LANG":{"status":"observed","value":"C"},
                "LC_ALL":{"status":"observed","value":"POSIX"},
                "LC_CTYPE":{"status":"observed","value":"C.UTF-8"},
                "TZ":{"status":"observed","value":"UTC"}
            },
            "scope":"runtime-observation"
        }"#,
    )
    .unwrap();
    let declared = decode(
        br#"{"processor":"unknown","os":"unknown","environment_type":"unknown","specification":"unknown"}"#,
    )
    .unwrap();
    let unknown = decode(br#"{"status":"unknown","value":null}"#).unwrap();
    let bind = |manifest: &Value| bind_execution(manifest, b"input\n", b"result\n");
    let mut modern = Vec::new();

    // Establish every positive control before deriving any invalid fixture.
    for version in 1..=4 {
        let mut fields = BTreeMap::from([
            ("artifact_hash".into(), Value::String("fixture".into())),
            (
                "schema".into(),
                Value::String(format!("execution-preview-{version}")),
            ),
        ]);
        if version >= 3 {
            fields.insert("runtime".into(), runtime.clone());
        }
        if version == 4 {
            fields.insert("declared".into(), declared.clone());
        }
        let manifest = Value::Object(fields);
        assert!(bind(&manifest).is_ok(), "preview{version}/positive");
        if version >= 3 {
            let mut all_unknown = manifest.clone();
            for path in observation_paths {
                *at(&mut all_unknown, path) = unknown.clone();
            }
            assert!(bind(&all_unknown).is_ok(), "preview{version}/all-unknown");
            modern.push((version, manifest));
        }
    }

    let pair_mutations = [
        ("observed-null", "value", Value::Null),
        ("observed-empty", "value", Value::String(String::new())),
        ("unknown-string", "status", Value::String("unknown".into())),
        ("bad-status", "status", Value::String("invalid".into())),
        ("status-type", "status", Value::Bool(true)),
        ("value-type", "value", Value::Bool(true)),
    ];
    let observation_keys: &[&str] = &["status", "value"];
    let containers: [(&[&str], &[&str]); 2] = [
        (
            &["runtime"],
            &["cpu_model", "os_version", "environment", "scope"],
        ),
        (
            &["runtime", "environment"],
            &["LANG", "LC_ALL", "LC_CTYPE", "TZ"],
        ),
    ];
    for (version, baseline) in modern {
        let reject = |manifest: &Value, path: &[&str], case: &str| {
            assert!(
                bind(manifest).is_err(),
                "preview{version}/{}/{case}",
                path.join("/")
            );
        };
        for path in observation_paths {
            for (case, key, value) in &pair_mutations {
                let mut changed = baseline.clone();
                object(at(&mut changed, path)).insert((*key).into(), (*value).clone());
                reject(&changed, path, case);
            }
        }
        for (path, keys) in containers
            .into_iter()
            .chain(observation_paths.map(|path| (path, observation_keys)))
        {
            let mut changed = baseline.clone();
            *at(&mut changed, path) = Value::Null;
            reject(&changed, path, "wrong-kind");

            let mut changed = baseline.clone();
            object(at(&mut changed, path)).insert("extra".into(), Value::Null);
            reject(&changed, path, "extra-key");

            for key in keys {
                let mut changed = baseline.clone();
                object(at(&mut changed, path)).remove(*key).unwrap();
                reject(&changed, path, &format!("missing-{key}"));

                let mut changed = baseline.clone();
                let fields = object(at(&mut changed, path));
                let old = fields.remove(*key).unwrap();
                fields.insert("extra".into(), old);
                reject(&changed, path, &format!("substitute-{key}"));
            }
        }
        let mut changed = baseline.clone();
        object(&mut changed).remove("runtime").unwrap();
        reject(&changed, &["runtime"], "missing");

        let scope = ["runtime", "scope"];
        for (case, value) in [
            ("wrong-label", Value::String("other".into())),
            ("wrong-type", Value::Bool(false)),
        ] {
            let mut changed = baseline.clone();
            *at(&mut changed, &scope) = value;
            reject(&changed, &scope, case);
        }
        for key in ["LANG", "LC_ALL", "LC_CTYPE", "TZ"] {
            let path = ["runtime", "environment", key, "value"];
            let mut changed = baseline.clone();
            *at(&mut changed, &path) = Value::String("private-fixture".into());
            reject(&changed, &path, "disallowed-value");
        }
    }
}
