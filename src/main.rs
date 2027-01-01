#![forbid(unsafe_code)]

use axiom::{evaluate, Operation};
use std::process::ExitCode;

// Create a new output directory so existing evidence is never overwritten.
fn certify(args: &[String]) -> Result<(), String> {
    use std::path::Path;
    let usage =
        "Usage: axiom certify ROOT CASES NEW_OUTPUT_DIR [--declare FILE] SOURCE [SOURCE ...]";
    if args.len() < 6 {
        return Err(usage.into());
    }
    let root = Path::new(&args[2]);
    let inputs = std::fs::read(&args[3]).map_err(|e| e.to_string())?;
    let output = Path::new(&args[4]);
    let (declared, start) = if args[5] == "--declare" {
        if args.len() < 8 {
            return Err(usage.into());
        }
        let raw = std::fs::read(&args[6]).map_err(|e| e.to_string())?;
        (axiom::axc1::decode(&raw)?, 7)
    } else {
        (axiom::evidence::unknown_declarations(), 5)
    };
    let paths: Vec<&str> = args[start..].iter().map(String::as_str).collect();
    let (results, certificate) =
        axiom::evidence::execute_and_certify_declared(root, &paths, &inputs, declared)?;
    std::fs::create_dir(output).map_err(|e| e.to_string())?;
    std::fs::write(output.join("cases.jsonl"), inputs).map_err(|e| e.to_string())?;
    std::fs::write(output.join("results.jsonl"), results).map_err(|e| e.to_string())?;
    std::fs::write(output.join("certificate.json"), certificate).map_err(|e| e.to_string())?;
    Ok(())
}

// Check the optional Cargo sidecar against the authenticated-by-content manifest.
fn verify_cargo_report(
    manifest: &axiom::axc1::Value,
    bundle: &std::path::Path,
    artifact: &[u8],
) -> Result<(), String> {
    use axiom::axc1::{decode, hash, Value};
    use sha2::{Digest, Sha256};
    fn field<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
        match value {
            Value::Object(fields) => fields.get(key),
            _ => None,
        }
    }
    let sidecar = bundle.join("cargo-report.json");
    let expected = field(manifest, "cargo_report_hash");
    let scope = field(manifest, "cargo_report_scope");
    let path = field(manifest, "cargo_report_executable");
    if expected.is_none() && scope.is_none() && path.is_none() {
        if sidecar.symlink_metadata().is_ok() {
            return Err("unbound cargo report".into());
        }
        return Ok(());
    }
    if scope != Some(&Value::String("ci-observation-unattested".into())) {
        return Err("unsupported cargo report scope".into());
    }
    let Some(Value::String(path)) = path else {
        return Err("missing cargo report executable path".into());
    };
    let raw = std::fs::read(sidecar).map_err(|_| "missing or unreadable cargo report")?;
    if expected != Some(&Value::String(hash("file", &raw)?)) {
        return Err("cargo report hash mismatch".into());
    }
    let report = decode(&raw).map_err(|_| "invalid cargo report JSON subset")?;
    if field(&report, "schema") != Some(&Value::String("cargo-observed-units-preview-1".into())) {
        return Err("unsupported cargo report schema".into());
    }
    let Some(Value::Array(units)) = field(&report, "units") else {
        return Err("missing cargo report units".into());
    };
    let digest = Value::String(format!("{:x}", Sha256::digest(artifact)));
    let mut matches = 0;
    for unit in units {
        let target = field(unit, "target").ok_or("missing cargo target")?;
        if field(target, "name") != Some(&Value::String("axiom".into()))
            || !matches!(field(target, "kind"), Some(Value::Array(kinds)) if kinds.contains(&Value::String("bin".into())))
        {
            continue;
        }
        let Some(Value::Array(outputs)) = field(unit, "artifacts") else {
            return Err("missing cargo artifacts".into());
        };
        for output in outputs {
            if field(output, "path") == Some(&Value::String(path.clone())) {
                matches += 1;
                if field(output, "sha256") != Some(&digest) {
                    return Err("cargo artifact record mismatch".into());
                }
            }
        }
    }
    if matches != 1 {
        return Err("cargo artifact record mismatch".into());
    }
    Ok(())
}

// Verify an existing bundle against explicitly supplied source and artifact bytes.
fn verify(args: &[String]) -> Result<(), String> {
    use axiom::axc1::{decode, Value};
    use std::path::Path;
    if args.len() < 6 {
        return Err("Usage: axiom verify ROOT EVIDENCE_DIR ARTIFACT SOURCE [SOURCE ...]".into());
    }
    let root = Path::new(&args[2]);
    let bundle = Path::new(&args[3]);
    let artifact = std::fs::read(&args[4]).map_err(|e| e.to_string())?;
    let paths: Vec<&str> = args[5..].iter().map(String::as_str).collect();
    let read = |name: &str| std::fs::read(bundle.join(name)).map_err(|e| e.to_string());
    let inputs = read("cases.jsonl")?;
    let results = read("results.jsonl")?;
    let raw = read("certificate.json")?;
    let cert = decode(&raw)?;
    let manifest = match &cert {
        Value::Object(fields) => match fields.get("binding") {
            Some(Value::Object(binding)) => binding.get("manifest"),
            _ => None,
        },
        _ => None,
    }
    .ok_or("missing execution manifest")?;
    axiom::evidence::verify_execution_certificate(
        &raw, root, &paths, manifest, &inputs, &results, &artifact,
    )?;
    verify_cargo_report(manifest, bundle, &artifact)?;
    if axiom::evidence::execute_cases(&inputs)? != results {
        return Err("arithmetic replay mismatch".into());
    }
    println!("integrity=checked replay=checked provenance=unattested");
    Ok(())
}

fn lower() -> ExitCode {
    use std::io::Write;

    let result = (|| -> Result<(), &'static str> {
        let mut args = std::env::args_os().skip(2);
        let file = args.next().ok_or("Usage: axiom lower FILE")?;
        if args.next().is_some() {
            return Err("Usage: axiom lower FILE");
        }
        let source = std::fs::read_to_string(file).map_err(|_| "axiom lower: input read failed")?;
        let graph = axiom::axs::parse(&source)?;
        let bytes = graph
            .lower_axir_p0()
            .map_err(|_| "axiom lower: lowering failed")?;
        let mut stdout = std::io::stdout().lock();
        stdout
            .write_all(&bytes)
            .and_then(|()| stdout.flush())
            .map_err(|_| "axiom lower: output write failed")
    })();
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            let _ = writeln!(std::io::stderr().lock(), "{err}");
            ExitCode::from(2)
        }
    }
}

mod axir;
mod axir_cli;

fn main() -> ExitCode {
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("axir")) {
        return axir_cli::run();
    }
    if std::env::args_os().nth(1).as_deref() == Some(std::ffi::OsStr::new("lower")) {
        return lower();
    }
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 2 && args[1] == "--version" {
        println!("axiom {}", env!("CARGO_PKG_VERSION"));
        return ExitCode::SUCCESS;
    }
    if matches!(args.get(1).map(String::as_str), Some("certify" | "verify")) {
        let result = if args[1] == "certify" {
            certify(&args)
        } else {
            verify(&args)
        };
        return match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(2)
            }
        };
    }
    if args.get(1).map(String::as_str) == Some("wire") && args.len() == 2 {
        return match axiom::wire::batch() {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(2)
            }
        };
    }
    if matches!(
        args.get(1).map(String::as_str),
        Some("run" | "graph" | "print")
    ) {
        let result = (|| -> Result<(), String> {
            let mode = &args[1];
            if (mode != "run" && args.len() != 3) || (mode == "run" && args.len() != 7) {
                return Err("Usage: axiom graph|print FILE | axiom run FILE --a A --b B".into());
            }
            let source = std::fs::read_to_string(&args[2]).map_err(|e| e.to_string())?;
            let graph = axiom::axs::parse(&source).map_err(str::to_owned)?;
            if mode == "graph" {
                println!("{}", graph.canonical());
                return Ok(());
            }
            if mode == "print" {
                print!("{}", graph.print());
                return Ok(());
            }
            if args[3] != "--a" || args[5] != "--b" {
                return Err("expected --a A --b B".into());
            }
            let a = axiom::wire::literal(&args[4]).map_err(str::to_owned)?;
            let b = axiom::wire::literal(&args[6]).map_err(str::to_owned)?;
            match graph.run(a, b) {
                Ok(v) => println!("{{\"ok\":\"{v}\"}}"),
                Err(e) => println!("{{\"error\":\"{}\"}}", e.code()),
            }
            Ok(())
        })();
        return match result {
            Ok(()) => ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("{e}");
                ExitCode::from(2)
            }
        };
    }
    if args.len() != 4 {
        eprintln!("Usage: axiom <add|sub|mul|div> <a> <b>");
        return ExitCode::from(2);
    }
    let op = match args[1].as_str() {
        "add" => Operation::Add,
        "sub" => Operation::Sub,
        "mul" => Operation::Mul,
        "div" => Operation::Div,
        _ => {
            eprintln!("Unknown operation");
            return ExitCode::from(2);
        }
    };
    let (a, b) = match axiom::wire::literal(&args[2])
        .and_then(|a| axiom::wire::literal(&args[3]).map(|b| (a, b)))
    {
        Ok(pair) => pair,
        Err(e) => {
            eprintln!("{e}");
            return ExitCode::from(2);
        }
    };
    match evaluate(op, a, b) {
        Ok(value) => println!("{{\"ok\":\"{value}\"}}"),
        Err(error) => println!("{{\"error\":\"{}\"}}", error.code()),
    }
    ExitCode::SUCCESS
}
