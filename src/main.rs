//! Human interface for the Rust library.
use nietslov::{research, wire, Result};
use serde_json::{json, Value};
use std::{
    env,
    io::{self, Read},
    path::Path,
    process::ExitCode,
};

fn parse(raw: &str) -> Result<Value> {
    let mut buffer = String::new();
    let text = if raw == "-" {
        io::stdin()
            .read_to_string(&mut buffer)
            .map_err(|e| e.to_string())?;
        &buffer
    } else {
        raw
    };
    serde_json::from_str(text).map_err(|e| e.to_string())
}

fn arguments(op: &str, args: &[String]) -> Result<Value> {
    match (op, args) {
        ("list", []) => Ok(json!({})),
        ("run", [name]) => Ok(json!({"name":name})),
        ("run", [name, flag, dir]) if flag == "--output" => Ok(json!({"name":name,"output":dir})),
        ("run", _) => Err("expected run NAME [--output DIR]".into()),
        ("decode", _) => {
            let mut request = json!({});
            let mut args = args;
            if let Some((first, rest)) = args.split_first() {
                if !first.starts_with("--") {
                    let v = parse(first)?;
                    if v.is_object() && rest.is_empty() {
                        return Ok(v);
                    }
                    request["observations"] = v;
                    args = rest;
                }
            }
            while let [flag, value, rest @ ..] = args {
                let key = flag
                    .strip_prefix("--")
                    .ok_or("expected --model, --relations or --live")?;
                if !matches!(key, "model" | "relations" | "live") || request.get(key).is_some() {
                    return Err(format!("invalid option {flag}"));
                }
                request[key] = parse(value)?;
                args = rest;
            }
            if !args.is_empty() {
                return Err("missing decode argument".into());
            }
            Ok(request)
        }
        (_, [raw]) => parse(raw),
        _ => Err(format!("expected {op} JSON or {op} -")),
    }
}
fn run() -> Result<()> {
    let argv: Vec<_> = env::args().skip(1).collect();
    let (cmd, args) = argv.split_first().ok_or("use nietslov --help")?;
    if cmd == "--version" {
        println!("nietslov {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }
    if cmd == "--help" || cmd == "-h" {
        println!("nietslov list\nnietslov run NAME [--output DIR]\nnietslov decode [ROWS] [--model MODEL] [--relations TABLES] [--live VALUES]\nnietslov OPERATION JSON|-");
        return Ok(());
    }
    let input = arguments(cmd, args)?;
    if !input.is_object() || input.get("operation").is_some() {
        return Err("expected an object of arguments".into());
    }
    let result = match cmd.as_str() {
        "list" => json!(research::CATALOG),
        "run" => research::run(
            input["name"].as_str().ok_or("expected experiment name")?,
            input["output"].as_str().map(Path::new),
        )?,
        _ => wire::solve(cmd, &input)?,
    };
    match cmd.as_str() {
        "list" => {
            for study in research::CATALOG {
                let requires = if study.requires.is_empty() {
                    "base".to_owned()
                } else {
                    study.requires.join(", ")
                };
                println!("{:<26} {} [{requires}]", study.name, study.title);
            }
        }
        "run" | "decode" => {
            for (key, v) in result.as_object().ok_or("expected an object")? {
                println!("{}  {v}", key.replace('_', " "));
            }
        }
        _ => println!("{result}"),
    }
    Ok(())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("nietslov: {e}");
            ExitCode::FAILURE
        }
    }
}
