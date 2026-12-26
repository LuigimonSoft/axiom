//! Experimental differential evidence verifier. No provenance attestation.
use crate::axc1::{certificate_id, decode, hash, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Component, Path};

type R<T> = Result<T, String>;

fn field<'a>(v: &'a Value, k: &str) -> R<&'a Value> {
    match v {
        Value::Object(m) => m.get(k).ok_or_else(|| format!("missing {k}")),
        _ => Err("expected object".into()),
    }
}

fn string(v: &Value) -> R<&str> {
    match v {
        Value::String(s) => Ok(s),
        _ => Err("expected string".into()),
    }
}

fn array(v: &Value) -> R<&[Value]> {
    match v {
        Value::Array(a) => Ok(a),
        _ => Err("expected array".into()),
    }
}

fn number(v: &Value) -> R<usize> {
    match v {
        Value::Int(n) => usize::try_from(*n).map_err(|_| "invalid count".into()),
        _ => Err("expected integer".into()),
    }
}

fn read(root: &Path, name: &str) -> R<Vec<u8>> {
    let p = Path::new(name);
    if name.is_empty() || !p.components().all(|c| matches!(c, Component::Normal(_))) {
        return Err("unsafe path".into());
    }
    let root = root.canonicalize().map_err(|e| e.to_string())?;
    let path = root.join(p).canonicalize().map_err(|e| e.to_string())?;
    if !path.starts_with(&root) {
        return Err("path escapes root".into());
    }
    std::fs::read(path).map_err(|e| e.to_string())
}

fn rows(bytes: &[u8]) -> R<BTreeMap<usize, Value>> {
    let text = std::str::from_utf8(bytes).map_err(|e| e.to_string())?;
    let mut rows = BTreeMap::new();
    for line in text.lines() {
        let row = decode(line.as_bytes()).map_err(str::to_owned)?;
        let id = number(field(&row, "id")?)?;
        if rows.insert(id, row).is_some() {
            return Err("duplicate row id".into());
        }
    }
    Ok(rows)
}

fn outcome(row: &Value) -> R<(&str, &str)> {
    if let Value::Object(m) = row {
        if m.len() == 2 {
            if let Some(v) = m.get("ok") {
                let s = string(v)?;
                crate::wire::literal(s).map_err(str::to_owned)?;
                return Ok(("ok", s));
            }
            if let Some(v) = m.get("err") {
                let s = string(v)?;
                if matches!(
                    s,
                    "overflow" | "div_zero" | "bad_literal" | "out_of_range" | "bad_op"
                ) {
                    return Ok(("err", s));
                }
            }
        }
    }
    Err("invalid result row".into())
}

#[derive(Debug, PartialEq, Eq)]
pub struct Report {
    pub items: usize,
    pub comparisons: usize,
    pub divergences: usize,
}

pub fn verify_cross(root: &Path, raw: &[u8]) -> R<Report> {
    let cert = decode(raw).map_err(str::to_owned)?;
    if string(field(&cert, "enc")?)? != "axc/1"
        || string(field(&cert, "enc_rev")?)? != "1.2"
        || string(field(&cert, "hash_alg")?)? != "sha256"
        || string(field(&cert, "kind")?)? != "evidence-bundle"
        || string(field(field(&cert, "subject")?, "kind")?)? != "cross-check"
    {
        return Err("unsupported certificate".into());
    }
    if certificate_id(raw).map_err(str::to_owned)? != string(field(&cert, "id")?)? {
        return Err("certificate id mismatch".into());
    }
    for (key, path) in [
        ("enc_spec", "docs/AXC1-SPEC.md"),
        ("enc_vectors", "spec/axc1-vectors.json"),
    ] {
        if hash("file", &read(root, path)?).map_err(str::to_owned)? != string(field(&cert, key)?)? {
            return Err(format!("obsolete: {key}"));
        }
    }
    let mut inputs = BTreeMap::new();
    for input in array(field(&cert, "inputs")?)? {
        let role = string(field(input, "role")?)?;
        let bytes = read(root, string(field(input, "path")?)?)?;
        if hash("file", &bytes).map_err(str::to_owned)? != string(field(input, "hash")?)? {
            return Err(format!("input hash mismatch: {role}"));
        }
        let data = rows(&bytes)?;
        if data.len() != number(field(input, "count")?)? {
            return Err(format!("input count mismatch: {role}"));
        }
        if inputs.insert(role, data).is_some() {
            return Err("duplicate input role".into());
        }
    }
    let mut report = Report {
        items: 0,
        comparisons: 0,
        divergences: 0,
    };
    let mut ids = BTreeSet::new();
    for item in array(field(&cert, "evidence")?)? {
        let id = string(field(item, "id")?)?;
        if !ids.insert(id)
            || string(field(item, "method")?)? != "differential"
            || string(field(item, "level")?)? != "host-impl"
            || string(field(item, "result")?)? != "checked"
        {
            return Err("unsupported or duplicate evidence".into());
        }
        let get = |key| {
            let role = string(field(item, key)?)?;
            inputs
                .get(role)
                .ok_or_else(|| format!("unknown role: {role}"))
        };
        let cases_role = string(field(item, "cases")?)?;
        let left_role = string(field(item, "left")?)?;
        let right_role = string(field(item, "right")?)?;
        if cases_role == left_role || cases_role == right_role || left_role == right_role {
            return Err("evidence roles must be distinct".into());
        }
        let cases = get("cases")?;
        let left = get("left")?;
        let right = get("right")?;
        if cases.is_empty() || cases.keys().ne(left.keys()) || cases.keys().ne(right.keys()) {
            return Err(format!("row coverage mismatch: {id}"));
        }
        let mut divergences = 0;
        for (key, case) in cases {
            if let Value::Object(m) = case {
                for (name, value) in m {
                    match name.as_str() {
                        "id" => {
                            number(value)?;
                        }
                        "op" | "a" | "b" | "s" => {
                            string(value)?;
                        }
                        _ => return Err("invalid case field".into()),
                    }
                }
            }
            let op = string(field(case, "op")?)?;
            let a = string(field(case, "a")?)?;
            let b = match case {
                Value::Object(fields) => fields.get("b").map(string).transpose()?.unwrap_or(""),
                _ => return Err("expected case object".into()),
            };
            let actual_left = outcome(&left[key])?;
            let actual_right = outcome(&right[key])?;
            // Agreement is necessary but not sufficient: a forged, internally
            // consistent bundle must not turn wrong arithmetic into evidence.
            // Keep the two participant checks independent of their agreement.
            let expected = match crate::wire::eval(op, a, b) {
                Ok(value) => ("ok", value.to_string()),
                Err(error) => ("err", error.to_owned()),
            };
            if actual_left != (expected.0, expected.1.as_str()) {
                return Err(format!("arithmetic mismatch: {id}: left row {key}"));
            }
            if actual_right != (expected.0, expected.1.as_str()) {
                return Err(format!("arithmetic mismatch: {id}: right row {key}"));
            }
            if actual_left != actual_right {
                divergences += 1;
            }
        }
        let claim = field(item, "claim")?;
        if number(field(claim, "compared")?)? != cases.len()
            || number(field(claim, "divergences")?)? != divergences
        {
            return Err(format!("claim mismatch: {id}"));
        }
        report.items += 1;
        report.comparisons += cases.len();
        report.divergences += divergences;
    }
    if report.items == 0 {
        return Err("empty evidence".into());
    }
    Ok(report)
}

/// Canonical identity of exact artifact bytes, not an execution attestation.
pub fn artifact_identity(bytes: &[u8]) -> R<String> {
    hash("host-impl", bytes).map_err(str::to_owned)
}

/// Finalize an unsigned certificate by computing its content identity.
pub fn finalize_certificate(mut value: Value) -> R<Vec<u8>> {
    let Value::Object(ref mut fields) = value else {
        return Err("expected certificate object".into());
    };
    fields.remove("id");
    let raw = crate::axc1::encode(&value).map_err(str::to_owned)?;
    let id = certificate_id(&raw).map_err(str::to_owned)?;
    if let Value::Object(ref mut fields) = value {
        fields.insert("id".into(), Value::String(id));
    }
    crate::axc1::encode(&value).map_err(str::to_owned)
}

/// Inventory explicitly selected source files, ordered by relative path.
/// This does not establish completeness of the selected source set.
pub fn source_inventory(root: &Path, paths: &[&str]) -> R<Value> {
    let mut entries = BTreeMap::new();
    for &path in paths {
        if entries.contains_key(path) {
            return Err("duplicate source path".into());
        }
        let bytes = read(root, path)?;
        let digest = hash("file", &bytes).map_err(str::to_owned)?;
        let entry = Value::Object(BTreeMap::from([
            ("hash".into(), Value::String(digest)),
            ("path".into(), Value::String(path.into())),
        ]));
        entries.insert(path, entry);
    }
    if entries.is_empty() {
        return Err("empty source inventory".into());
    }
    Ok(Value::Array(entries.into_values().collect()))
}

/// Compare a recorded inventory with the current bytes of its listed files.
pub fn verify_source_inventory(root: &Path, inventory: &Value) -> R<()> {
    let paths = array(inventory)?
        .iter()
        .map(|entry| string(field(entry, "path")?))
        .collect::<R<Vec<_>>>()?;
    let actual = source_inventory(root, &paths)?;
    if crate::axc1::encode(&actual)? != crate::axc1::encode(inventory)? {
        return Err("source inventory mismatch".into());
    }
    Ok(())
}

/// Record target constants and the current executable's on-disk bytes.
/// Operator declarations are not independently authenticated.
pub fn execution_manifest(declared: BTreeMap<String, Value>) -> R<Value> {
    let executable = std::env::current_exe().map_err(|e| e.to_string())?;
    let bytes = std::fs::read(executable).map_err(|e| e.to_string())?;
    let target = Value::Object(BTreeMap::from([
        ("arch".into(), Value::String(std::env::consts::ARCH.into())),
        ("os".into(), Value::String(std::env::consts::OS.into())),
    ]));
    Ok(Value::Object(BTreeMap::from([
        (
            "artifact_hash".into(),
            Value::String(artifact_identity(&bytes)?),
        ),
        ("declared".into(), Value::Object(declared)),
        ("schema".into(), Value::String("execution-preview-1".into())),
        ("target".into(), target),
    ])))
}

fn probe(root: &Path, program: &str, args: &[&str]) -> R<String> {
    let output = std::process::Command::new(program)
        .args(args)
        .current_dir(root)
        .output()
        .map_err(|e| format!("{program}: {e}"))?;
    if !output.status.success() {
        return Err(format!("{program}: unsuccessful probe"));
    }
    String::from_utf8(output.stdout)
        .map(|s| s.trim_end().to_owned())
        .map_err(|e| e.to_string())
}

/// Observe the checkout and available tools, not the historical build.
pub fn observed_provenance(root: &Path) -> R<Value> {
    let commit = probe(root, "git", &["rev-parse", "--verify", "HEAD"])?;
    let status = probe(
        root,
        "git",
        &["status", "--porcelain=v1", "--untracked-files=all"],
    )?;
    let rustc = probe(root, "rustc", &["-Vv"])?;
    let cargo = probe(root, "cargo", &["-V"])?;
    Ok(Value::Object(BTreeMap::from([
        ("cargo".into(), Value::String(cargo)),
        ("commit".into(), Value::String(commit)),
        ("dirty".into(), Value::Bool(!status.is_empty())),
        ("rustc".into(), Value::String(rustc)),
        ("scope".into(), Value::String("runtime-observation".into())),
    ])))
}

/// Metadata embedded by Cargo at build time, not authenticated provenance.
pub fn build_metadata() -> Value {
    Value::Object(BTreeMap::from([
        (
            "dependency_scope".into(),
            Value::String("locked-resolution-not-compiled-units".into()),
        ),
        (
            "dependency_lock".into(),
            Value::String(
                include_str!(concat!(env!("OUT_DIR"), "/build-dependencies.lock")).into(),
            ),
        ),
        (
            "git_head".into(),
            Value::String(env!("AXIOM_BUILD_GIT_HEAD").into()),
        ),
        (
            "package_version".into(),
            Value::String(env!("CARGO_PKG_VERSION").into()),
        ),
        (
            "git_dirty".into(),
            match env!("AXIOM_BUILD_GIT_DIRTY") {
                "true" => Value::Bool(true),
                "false" => Value::Bool(false),
                _ => Value::Null,
            },
        ),
        (
            "git_dirty_scope".into(),
            Value::String("fixed-build-input-inventory".into()),
        ),
        (
            "source_inventory_sha256".into(),
            Value::String(include_str!(concat!(env!("OUT_DIR"), "/build-inputs.txt")).into()),
        ),
        (
            "scope".into(),
            Value::String("build-script-observation".into()),
        ),
        (
            "rustc".into(),
            Value::String(
                include_str!(concat!(env!("OUT_DIR"), "/build-rustc.txt"))
                    .trim_end()
                    .into(),
            ),
        ),
        (
            "target".into(),
            Value::String(env!("AXIOM_BUILD_TARGET").into()),
        ),
        (
            "host".into(),
            Value::String(env!("AXIOM_BUILD_HOST").into()),
        ),
        (
            "profile".into(),
            Value::String(env!("AXIOM_BUILD_PROFILE").into()),
        ),
        (
            "opt_level".into(),
            Value::String(env!("AXIOM_BUILD_OPT_LEVEL").into()),
        ),
        (
            "debug".into(),
            Value::String(env!("AXIOM_BUILD_DEBUG").into()),
        ),
    ]))
}

/// Runtime observations are descriptive, not authenticated.
fn allowed_environment_value(value: &str) -> bool {
    matches!(value, "C" | "POSIX" | "C.UTF-8" | "UTC" | "Etc/UTC")
}

fn runtime_environment(root: &Path) -> Value {
    let observed = |value: Option<String>| {
        let value = value.filter(|s| !s.is_empty());
        Value::Object(BTreeMap::from([
            (
                "status".into(),
                Value::String(
                    if value.is_some() {
                        "observed"
                    } else {
                        "unknown"
                    }
                    .into(),
                ),
            ),
            (
                "value".into(),
                value.map(Value::String).unwrap_or(Value::Null),
            ),
        ]))
    };
    let cpu = if cfg!(target_os = "macos") {
        probe(
            root,
            "/usr/sbin/sysctl",
            &["-n", "machdep.cpu.brand_string"],
        )
        .ok()
    } else if cfg!(target_os = "linux") {
        std::fs::read_to_string("/proc/cpuinfo")
            .ok()
            .and_then(|text| {
                text.lines().find_map(|line| {
                    let (key, value) = line.split_once(':')?;
                    if matches!(key.trim(), "model name" | "Hardware") {
                        Some(value.trim().to_owned())
                    } else {
                        None
                    }
                })
            })
    } else {
        None
    };
    let os = if cfg!(target_os = "macos") {
        probe(root, "/usr/bin/sw_vers", &["-productVersion"]).ok()
    } else if cfg!(target_os = "linux") {
        std::fs::read_to_string("/etc/os-release")
            .ok()
            .and_then(|text| {
                text.lines()
                    .find_map(|line| line.strip_prefix("PRETTY_NAME="))
                    .map(|value| value.trim_matches('"').to_owned())
            })
    } else {
        None
    };
    let mut environment = BTreeMap::new();
    for key in ["LANG", "LC_ALL", "LC_CTYPE", "TZ"] {
        let value = std::env::var(key)
            .ok()
            .filter(|s| allowed_environment_value(s));
        environment.insert(key.into(), observed(value));
    }
    Value::Object(BTreeMap::from([
        ("cpu_model".into(), observed(cpu)),
        ("os_version".into(), observed(os)),
        ("environment".into(), Value::Object(environment)),
        ("scope".into(), Value::String("runtime-observation".into())),
    ]))
}

/// Extend the execution manifest with explicitly scoped provenance.
pub fn execution_manifest_with_provenance(
    root: &Path,
    declared: BTreeMap<String, Value>,
) -> R<Value> {
    let mut manifest = execution_manifest(declared)?;
    if let Value::Object(ref mut fields) = manifest {
        fields.insert("observed".into(), observed_provenance(root)?);
        fields.insert("build".into(), build_metadata());
        fields.insert("runtime".into(), runtime_environment(root));
        fields.insert("schema".into(), Value::String("execution-preview-3".into()));
    }
    Ok(manifest)
}

fn validate_runtime(runtime: &Value) -> R<()> {
    let valid_observation = |value: &Value| -> bool {
        let Value::Object(fields) = value else {
            return false;
        };
        fields.len() == 2
            && match (fields.get("status"), fields.get("value")) {
                (Some(Value::String(status)), Some(Value::String(value))) => {
                    status == "observed" && !value.is_empty()
                }
                (Some(Value::String(status)), Some(Value::Null)) => status == "unknown",
                _ => false,
            }
    };
    if !matches!(runtime, Value::Object(fields) if fields.len() == 4)
        || string(field(runtime, "scope")?)? != "runtime-observation"
        || !valid_observation(field(runtime, "cpu_model")?)
        || !valid_observation(field(runtime, "os_version")?)
    {
        return Err("invalid runtime observation".into());
    }
    let environment = field(runtime, "environment")?;
    if !matches!(environment, Value::Object(fields) if fields.len() == 4) {
        return Err("invalid runtime environment".into());
    }
    for key in ["LANG", "LC_ALL", "LC_CTYPE", "TZ"] {
        let observation = field(environment, key)?;
        if !valid_observation(observation) {
            return Err("invalid environment observation".into());
        }
        if let Value::String(value) = field(observation, "value")? {
            if !allowed_environment_value(value) {
                return Err("invalid environment observation".into());
            }
        }
    }
    Ok(())
}

/// Explicit operator declarations. Unknown is never inferred from host observations.
pub fn unknown_declarations() -> Value {
    Value::Object(BTreeMap::from([
        ("processor".into(), Value::String("unknown".into())),
        ("os".into(), Value::String("unknown".into())),
        ("environment_type".into(), Value::String("unknown".into())),
        ("specification".into(), Value::String("unknown".into())),
    ]))
}

fn validate_declared(declared: &Value) -> R<()> {
    if !matches!(declared, Value::Object(fields) if fields.len() == 4) {
        return Err("invalid operator declaration".into());
    }
    for key in ["processor", "os", "specification"] {
        let value = string(field(declared, key)?)?;
        if value.is_empty() || value.len() > 256 || value.chars().any(char::is_control) {
            return Err(format!("invalid declaration: {key}"));
        }
    }
    let kind = string(field(declared, "environment_type")?)?;
    if !matches!(
        kind,
        "physical" | "virtual-machine" | "container" | "ci" | "unknown"
    ) {
        return Err("invalid declaration: environment_type".into());
    }
    Ok(())
}

/// Bind exact input and output bytes to a canonical execution manifest.
/// This establishes content integrity, not that execution actually occurred.
pub fn bind_execution(manifest: &Value, inputs: &[u8], results: &[u8]) -> R<Value> {
    let schema = string(field(manifest, "schema")?)?;
    if !matches!(
        schema,
        "execution-preview-1"
            | "execution-preview-2"
            | "execution-preview-3"
            | "execution-preview-4"
    ) {
        return Err("unsupported execution manifest".into());
    }
    if matches!(schema, "execution-preview-3" | "execution-preview-4") {
        validate_runtime(field(manifest, "runtime")?)?;
    }
    if schema == "execution-preview-4" {
        validate_declared(field(manifest, "declared")?)?;
    }
    string(field(manifest, "artifact_hash")?)?;
    let raw = crate::axc1::encode(manifest)?;
    let mut fields = BTreeMap::new();
    fields.insert("schema".into(), Value::String("binding-preview-1".into()));
    fields.insert("manifest".into(), manifest.clone());
    fields.insert(
        "manifest_hash".into(),
        Value::String(hash("execution", &raw)?),
    );
    fields.insert("inputs_hash".into(), Value::String(hash("file", inputs)?));
    fields.insert("results_hash".into(), Value::String(hash("file", results)?));
    Ok(Value::Object(fields))
}

/// Recompute the binding using independently supplied bytes and manifest.
pub fn verify_execution_binding(
    binding: &Value,
    manifest: &Value,
    inputs: &[u8],
    results: &[u8],
    artifact: &[u8],
) -> R<()> {
    let expected = artifact_identity(artifact)?;
    if string(field(manifest, "artifact_hash")?)? != expected {
        return Err("artifact mismatch".into());
    }
    let actual = bind_execution(manifest, inputs, results)?;
    if crate::axc1::encode(&actual)? != crate::axc1::encode(binding)? {
        return Err("execution binding mismatch".into());
    }
    Ok(())
}

/// Assemble an unsigned content-integrity certificate from supplied bytes.
/// No execution, semantic correctness or build provenance is attested.
pub fn produce_execution_certificate(
    root: &Path,
    paths: &[&str],
    manifest: &Value,
    inputs: &[u8],
    results: &[u8],
    artifact: &[u8],
) -> R<Vec<u8>> {
    let binding = bind_execution(manifest, inputs, results)?;
    verify_execution_binding(&binding, manifest, inputs, results, artifact)?;
    let inventory = source_inventory(root, paths)?;
    let mut fields = BTreeMap::new();
    fields.insert("enc".into(), Value::String("axc/1".into()));
    fields.insert("enc_rev".into(), Value::String("1.2".into()));
    fields.insert(
        "kind".into(),
        Value::String("execution-integrity-preview-1".into()),
    );
    fields.insert("binding".into(), binding);
    fields.insert("source_files".into(), inventory);
    fields.insert("approval".into(), Value::Null);
    fields.insert("execution_attested".into(), Value::Bool(false));
    finalize_certificate(Value::Object(fields))
}

/// Verify against externally supplied expectations, not certificate declarations.
/// Success means content integrity only; it is not execution attestation.
pub fn verify_execution_certificate(
    raw: &[u8],
    root: &Path,
    paths: &[&str],
    manifest: &Value,
    inputs: &[u8],
    results: &[u8],
    artifact: &[u8],
) -> R<()> {
    let cert = decode(raw)?;
    if crate::axc1::encode(&cert)? != raw {
        return Err("noncanonical certificate".into());
    }
    if string(field(&cert, "id")?)? != certificate_id(raw)? {
        return Err("certificate id mismatch".into());
    }
    if !matches!(&cert, Value::Object(fields) if fields.len() == 8)
        || string(field(&cert, "enc")?)? != "axc/1"
        || string(field(&cert, "enc_rev")?)? != "1.2"
        || string(field(&cert, "kind")?)? != "execution-integrity-preview-1"
        || !matches!(field(&cert, "approval")?, Value::Null)
        || !matches!(field(&cert, "execution_attested")?, Value::Bool(false))
    {
        return Err("unsupported certificate claims".into());
    }
    let inventory = source_inventory(root, paths)?;
    if crate::axc1::encode(&inventory)? != crate::axc1::encode(field(&cert, "source_files")?)? {
        return Err("source inventory mismatch".into());
    }
    verify_execution_binding(
        field(&cert, "binding")?,
        manifest,
        inputs,
        results,
        artifact,
    )
}

/// Evaluate JSONL arithmetic cases using the actual AXIOM core.
/// Output is canonical JSONL, ordered by numeric case identifier.
pub fn execute_cases(inputs: &[u8]) -> R<Vec<u8>> {
    let cases = rows(inputs)?;
    if cases.is_empty() {
        return Err("empty execution corpus".into());
    }
    let mut output = Vec::new();
    for (id, case) in cases {
        if let Value::Object(fields) = &case {
            for (key, value) in fields {
                match key.as_str() {
                    "id" => {
                        number(value)?;
                    }
                    "op" | "a" | "b" | "s" => {
                        string(value)?;
                    }
                    _ => return Err("invalid case field".into()),
                }
            }
        }
        let op = string(field(&case, "op")?)?;
        let a = string(field(&case, "a")?)?;
        let b = match &case {
            Value::Object(fields) => fields.get("b").map(string).transpose()?.unwrap_or(""),
            _ => return Err("expected case object".into()),
        };
        let (key, value) = match crate::wire::eval(op, a, b) {
            Ok(value) => ("ok", value.to_string()),
            Err(error) => ("err", error.to_owned()),
        };
        let row = Value::Object(BTreeMap::from([
            ("id".into(), Value::Int(id as i64)),
            (key.into(), Value::String(value)),
        ]));
        output.extend(crate::axc1::encode(&row)?);
        output.push(b'\n');
    }
    Ok(output)
}

/// Execute the corpus and bind the generated results to the current executable.
pub fn execute_and_certify(root: &Path, paths: &[&str], inputs: &[u8]) -> R<(Vec<u8>, Vec<u8>)> {
    execute_and_certify_declared(root, paths, inputs, unknown_declarations())
}

/// Create preview-4 evidence with explicit, unauthenticated operator declarations.
pub fn execute_and_certify_declared(
    root: &Path,
    paths: &[&str],
    inputs: &[u8],
    declared: Value,
) -> R<(Vec<u8>, Vec<u8>)> {
    validate_declared(&declared)?;
    let Value::Object(declarations) = declared else {
        return Err("invalid operator declaration".into());
    };
    let mut manifest = execution_manifest_with_provenance(root, declarations)?;
    if let Value::Object(fields) = &mut manifest {
        fields.insert("schema".into(), Value::String("execution-preview-4".into()));
    }
    let artifact = std::fs::read(std::env::current_exe().map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let results = execute_cases(inputs)?;
    let cert = produce_execution_certificate(root, paths, &manifest, inputs, &results, &artifact)?;
    Ok((results, cert))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn runtime_environment_value_contract() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        for key in ["LANG", "LC_ALL", "LC_CTYPE", "TZ"] {
            for (value, valid) in [
                ("C", true),
                ("POSIX", true),
                ("C.UTF-8", true),
                ("UTC", true),
                ("Etc/UTC", true),
                ("private-test-value", false),
                ("utc", false),
                (" C", false),
                ("", false),
            ] {
                let mut runtime = runtime_environment(root);
                let Value::Object(ref mut fields) = runtime else {
                    panic!("runtime object expected");
                };
                let Value::Object(environment) = fields.get_mut("environment").unwrap() else {
                    panic!("environment object expected");
                };
                environment.insert(
                    key.into(),
                    Value::Object(BTreeMap::from([
                        ("status".into(), Value::String("observed".into())),
                        ("value".into(), Value::String(value.into())),
                    ])),
                );
                assert_eq!(validate_runtime(&runtime).is_ok(), valid, "{key}: {value}");
            }
        }
    }

    #[cfg(unix)]
    #[test]
    fn source_inventory_confined_to_root() {
        use std::fs;
        use std::os::unix::fs::symlink;

        let temp = std::env::temp_dir().join(format!("axiom-inventory-{}", std::process::id()));
        fs::create_dir(&temp).unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(temp.clone());
        let root = temp.join("root");
        let other = temp.join("other");
        fs::create_dir(&root).unwrap();
        fs::create_dir(&other).unwrap();
        fs::write(root.join("local.txt"), b"test fixture").unwrap();
        fs::write(other.join("fixture.txt"), b"test fixture").unwrap();

        assert!(source_inventory(&root, &["local.txt"]).is_ok());
        symlink(other.join("fixture.txt"), root.join("file-link")).unwrap();
        symlink(&other, root.join("directory-link")).unwrap();
        for path in ["file-link", "directory-link/fixture.txt"] {
            assert_eq!(
                source_inventory(&root, &[path]).unwrap_err(),
                "path escapes root"
            );
        }
    }

    #[test]
    fn actual_execution_certificate() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let paths = ["Cargo.toml", "src/lib.rs"];
        let inputs = b"{\"id\":2,\"op\":\"div\",\"a\":\"1\",\"b\":\"0\"}\n{\"id\":1,\"op\":\"add\",\"a\":\"2\",\"b\":\"3\"}\n";
        let (results, raw) = execute_and_certify(root, &paths, inputs).unwrap();
        assert_eq!(
            results,
            b"{\"id\":1,\"ok\":\"5\"}\n{\"err\":\"div_zero\",\"id\":2}\n"
        );
        let cert = decode(&raw).unwrap();
        let manifest = field(field(&cert, "binding").unwrap(), "manifest").unwrap();
        let artifact = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        assert!(verify_execution_certificate(
            &raw, root, &paths, manifest, inputs, &results, &artifact,
        )
        .is_ok());
        assert!(execute_cases(b"").is_err());
        assert!(execute_cases(b"{}").is_err());
    }

    #[test]
    fn execution_certificate_verification() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let paths = ["Cargo.toml", "src/lib.rs"];
        let manifest = execution_manifest(BTreeMap::new()).unwrap();
        let artifact = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let raw =
            produce_execution_certificate(root, &paths, &manifest, b"input", b"output", &artifact)
                .unwrap();
        let verify = |raw: &[u8]| {
            verify_execution_certificate(
                raw, root, &paths, &manifest, b"input", b"output", &artifact,
            )
        };
        assert!(verify(&raw).is_ok());
        let mut noncanonical = raw.clone();
        noncanonical.push(b'\n');
        assert!(verify(&noncanonical).is_err());
        for (key, value) in [
            ("execution_attested", Value::Bool(true)),
            ("approval", Value::Bool(true)),
            ("enc_rev", Value::String("1.3".into())),
            (
                "source_files",
                source_inventory(root, &["Cargo.toml"]).unwrap(),
            ),
            (
                "binding",
                bind_execution(&manifest, b"forged", b"output").unwrap(),
            ),
            ("unexpected", Value::Null),
        ] {
            let mut cert = decode(&raw).unwrap();
            if let Value::Object(ref mut fields) = cert {
                fields.insert(key.into(), value);
            }
            let forged = finalize_certificate(cert).unwrap();
            assert!(verify(&forged).is_err(), "accepted forged {key}");
        }
    }

    #[test]
    fn execution_certificate_identity() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let manifest = execution_manifest(BTreeMap::new()).unwrap();
        let artifact = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let produce = |paths: &[&str], artifact: &[u8]| {
            produce_execution_certificate(root, paths, &manifest, b"input", b"output", artifact)
        };
        let raw = produce(&["Cargo.toml", "src/lib.rs"], &artifact).unwrap();
        let reordered = produce(&["src/lib.rs", "Cargo.toml"], &artifact).unwrap();
        assert_eq!(raw, reordered);
        let cert = decode(&raw).unwrap();
        let id = certificate_id(&raw).unwrap();
        assert_eq!(string(field(&cert, "id").unwrap()).unwrap(), id);
        assert!(matches!(field(&cert, "approval").unwrap(), Value::Null));
        assert!(produce(&["Cargo.toml"], b"other").is_err());
        assert!(produce(&[], &artifact).is_err());
    }

    #[test]
    fn execution_binding_identity() {
        let manifest = execution_manifest(BTreeMap::new()).unwrap();
        let artifact = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let binding = bind_execution(&manifest, b"input", b"output").unwrap();
        let verify = |m: &Value, i: &[u8], o: &[u8], a: &[u8]| {
            verify_execution_binding(&binding, m, i, o, a)
        };
        assert!(verify(&manifest, b"input", b"output", &artifact).is_ok());
        assert!(verify(&manifest, b"other", b"output", &artifact).is_err());
        assert!(verify(&manifest, b"input", b"other", &artifact).is_err());
        assert!(verify(&manifest, b"input", b"output", b"other").is_err());
        let mut declared = BTreeMap::new();
        declared.insert("note".into(), Value::String("changed".into()));
        let changed = execution_manifest(declared).unwrap();
        assert!(verify(&changed, b"input", b"output", &artifact).is_err());
    }

    #[test]
    fn provenance_identity() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let manifest = execution_manifest_with_provenance(root, BTreeMap::new()).unwrap();
        let build = field(&manifest, "build").unwrap();
        assert_eq!(build, &build_metadata());
        assert_eq!(
            string(field(build, "target").unwrap()).unwrap(),
            env!("AXIOM_BUILD_TARGET")
        );
        let observed = field(&manifest, "observed").unwrap();
        let commit = string(field(observed, "commit").unwrap()).unwrap();
        assert!(matches!(commit.len(), 40 | 64));
        assert!(commit.bytes().all(|b| b.is_ascii_hexdigit()));
        assert!(matches!(field(observed, "dirty").unwrap(), Value::Bool(_)));
        assert!(string(field(observed, "rustc").unwrap())
            .unwrap()
            .starts_with("rustc "));
        assert!(string(field(observed, "cargo").unwrap())
            .unwrap()
            .starts_with("cargo "));
        assert!(probe(root, "git", &["not-an-axiom-command"]).is_err());
    }

    #[test]
    fn execution_identity() {
        let manifest = execution_manifest(BTreeMap::new()).unwrap();
        let bytes = std::fs::read(std::env::current_exe().unwrap()).unwrap();
        let expected = artifact_identity(&bytes).unwrap();
        assert_eq!(
            string(field(&manifest, "artifact_hash").unwrap()).unwrap(),
            expected
        );
        let target = field(&manifest, "target").unwrap();
        assert_eq!(
            string(field(target, "arch").unwrap()).unwrap(),
            std::env::consts::ARCH
        );
        assert_eq!(
            string(field(target, "os").unwrap()).unwrap(),
            std::env::consts::OS
        );
        let raw = crate::axc1::encode(&manifest).unwrap();
        assert_eq!(crate::axc1::canonicalize(&raw).unwrap(), raw);
    }

    #[test]
    fn inventory_identity() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR"));
        let a = source_inventory(root, &["Cargo.toml", "src/lib.rs"]).unwrap();
        let b = source_inventory(root, &["src/lib.rs", "Cargo.toml"]).unwrap();
        assert_eq!(crate::axc1::encode(&a), crate::axc1::encode(&b));
        assert!(verify_source_inventory(root, &a).is_ok());
        assert!(source_inventory(root, &["Cargo.toml", "Cargo.toml"]).is_err());
        assert!(source_inventory(root, &["../Cargo.toml"]).is_err());
        assert!(source_inventory(root, &[]).is_err());
        let mut forged = a;
        if let Value::Array(entries) = &mut forged {
            if let Value::Object(entry) = &mut entries[0] {
                entry.insert("hash".into(), Value::String("false".into()));
            }
        }
        assert!(verify_source_inventory(root, &forged).is_err());
    }

    #[test]
    fn producer_identity() {
        let value = decode(br#"{"kind":"experimental","id":"stale"}"#).unwrap();
        let raw = finalize_certificate(value).unwrap();
        let parsed = decode(&raw).unwrap();
        let id = certificate_id(&raw).unwrap();
        assert_eq!(string(field(&parsed, "id").unwrap()).unwrap(), id);
        assert_eq!(finalize_certificate(parsed).unwrap(), raw);
        assert_ne!(artifact_identity(b"a"), artifact_identity(b"b"));
        assert!(finalize_certificate(Value::Null).is_err());
    }
}
