#![forbid(unsafe_code)]

use axiom::{evaluate, Operation};
use std::process::ExitCode;

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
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
    let (Ok(a), Ok(b)) = (args[2].parse::<i64>(), args[3].parse::<i64>()) else {
        eprintln!("Invalid I64 input");
        return ExitCode::from(2);
    };
    match evaluate(op, a, b) {
        Ok(value) => println!("{{\"ok\":\"{value}\"}}"),
        Err(error) => println!("{{\"error\":\"{}\"}}", error.code()),
    }
    ExitCode::SUCCESS
}
