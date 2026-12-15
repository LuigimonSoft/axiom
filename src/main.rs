#![forbid(unsafe_code)]

use axiom::{evaluate, Operation};
use std::process::ExitCode;

// Create a new output directory so existing evidence is never overwritten.
fn certify(args: &[String]) -> Result<(), String> {
    use std::path::Path;
    if args.len() < 6 {
        return Err("Usage: axiom certify ROOT CASES NEW_OUTPUT_DIR SOURCE [SOURCE ...]".into());
    }
    let root = Path::new(&args[2]);
    let inputs = std::fs::read(&args[3]).map_err(|e| e.to_string())?;
    let output = Path::new(&args[4]);
    let paths: Vec<&str> = args[5..].iter().map(String::as_str).collect();
    let (results, certificate) = axiom::evidence::execute_and_certify(root, &paths, &inputs)?;
    std::fs::create_dir(output).map_err(|e| e.to_string())?;
    std::fs::write(output.join("cases.jsonl"), inputs).map_err(|e| e.to_string())?;
    std::fs::write(output.join("results.jsonl"), results).map_err(|e| e.to_string())?;
    std::fs::write(output.join("certificate.json"), certificate).map_err(|e| e.to_string())?;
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
    if axiom::evidence::execute_cases(&inputs)? != results {
        return Err("arithmetic replay mismatch".into());
    }
    println!("integrity=checked replay=checked provenance=unattested");
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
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
