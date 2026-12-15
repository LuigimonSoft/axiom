#![forbid(unsafe_code)]

use axiom::{evaluate, Operation};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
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
