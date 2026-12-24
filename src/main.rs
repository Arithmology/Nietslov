//! Human interface for the Rust library.
use nietslov::{api, Result, Session};
use serde_json::{json, Value};
use std::{
    env,
    io::{self, BufRead, Read, Write},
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
    api::parse_request(text)
}

fn arguments(op: &str, args: &[String]) -> Result<Value> {
    match (op, args) {
        ("list" | "describe", []) => Ok(json!({})),
        ("describe", [name]) if !name.starts_with('{') && name != "-" => Ok(json!({"name":name})),
        ("run", [name]) => Ok(json!({"name":name})),
        ("run", [name, flag, dir]) if flag == "--output" => Ok(json!({"name":name,"output":dir})),
        ("run", _) => Err("expected run NAME [--output DIR]".into()),
        ("verify", [flag, verifier, raw]) if flag == "--verifier" => {
            Ok(json!({"certificate":parse(raw)?,"verifier":verifier}))
        }
        ("lean_source", [flag, raw]) if flag == "--raw" => Ok(json!({"certificate":parse(raw)?})),
        ("manifest" | "compile_manifest", [raw, flags @ ..]) => {
            let text = if raw == "-" {
                io::read_to_string(io::stdin()).map_err(|e| e.to_string())?
            } else if raw.trim_start().starts_with('{') {
                raw.clone()
            } else {
                std::fs::read_to_string(raw).map_err(|e| e.to_string())?
            };
            if flags.is_empty() && text.trim_start().starts_with('{') {
                if let Ok(v) = serde_json::from_str::<Value>(&text) {
                    if v.get("manifest").is_some() {
                        return api::parse_request(&text);
                    }
                }
            }
            match flags {
                [] => Ok(json!({"manifest":text})),
                [flag, n] if flag == "--budget" => Ok(json!({"manifest":text,"budget":parse(n)?})),
                _ => Err("expected manifest FILE [--budget N]".into()),
            }
        }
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
fn response(session: &mut Session, text: &str) -> Value {
    let result = api::parse_request(text).and_then(|req| session.execute(&req));
    match result {
        Ok(value) => {
            let mut answer = json!({"ok":true});
            answer["result"] = value;
            answer
        }
        Err(error) => json!({"ok":false,"error":error}),
    }
}

fn agent(stream: bool) -> Result<ExitCode> {
    let mut session = Session::default();
    let mut input = io::stdin().lock();
    let mut output = io::stdout().lock();
    let mut text = String::new();
    loop {
        text.clear();
        let size = if stream {
            input.read_line(&mut text)
        } else {
            input.read_to_string(&mut text)
        }
        .map_err(|e| e.to_string())?;
        if stream && size == 0 {
            return Ok(ExitCode::SUCCESS);
        }
        let reply = response(&mut session, &text);
        serde_json::to_writer(&mut output, &reply).map_err(|e| e.to_string())?;
        output
            .write_all(b"\n")
            .and_then(|_| output.flush())
            .map_err(|e| e.to_string())?;
        if !stream {
            return Ok(if reply["ok"] == true {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
    }
}
fn run() -> Result<ExitCode> {
    let argv: Vec<_> = env::args().skip(1).collect();
    let (cmd, args) = argv.split_first().ok_or("use nietslov --help")?;
    let help = |s: &str| matches!(s, "-h" | "--help");
    if cmd == "--version" {
        println!("nietslov {}", env!("CARGO_PKG_VERSION"));
    } else if help(cmd) {
        println!("nietslov describe [OPERATION]");
        #[cfg(feature = "research")]
        println!("nietslov list\nnietslov run NAME [--output DIR]");
        println!("nietslov decode [ROWS] [--model MODEL] [--relations TABLES] [--live VALUES]\nnietslov OPERATION JSON|-\nnietslov agent [--jsonl]");
        let spec = api::describe();
        let names = spec["operations"]
            .as_object()
            .unwrap()
            .keys()
            .cloned()
            .collect::<Vec<_>>();
        println!("\nOperations\n{}", names.join(", "));
    } else if cmd == "agent" {
        return match args {
            [] => agent(false),
            [arg] if arg == "--jsonl" => agent(true),
            [arg] if help(arg) => {
                println!("Read one JSON request from stdin. With --jsonl keep one session and read one request per line. Start with {{\"operation\":\"describe\"}}.");
                Ok(ExitCode::SUCCESS)
            }
            _ => Err("expected agent [--jsonl]".into()),
        };
    } else if matches!(args,[arg] if help(arg)) {
        let spec = api::specification(cmd)?;
        println!(
            "{}",
            serde_json::to_string_pretty(spec).map_err(|e| e.to_string())?
        );
    } else {
        let input = arguments(cmd, args)?;
        if !input.is_object() || input.get("operation").is_some() {
            return Err("expected an object of arguments".into());
        }
        let result = Session::default().call(cmd, &input)?;
        match cmd.as_str() {
            "list" => {
                for study in result.as_array().ok_or("expected a catalog")? {
                    let requires = study["requires"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(Value::as_str)
                        .collect::<Vec<_>>();
                    let label = if requires.is_empty() {
                        "base".to_owned()
                    } else {
                        requires.join(", ")
                    };
                    println!(
                        "{:<26} {} [{label}]",
                        study["name"].as_str().unwrap(),
                        study["title"].as_str().unwrap()
                    );
                }
            }
            "lean_source" if args.first().is_some_and(|s| s == "--raw") => {
                print!("{}", result.as_str().ok_or("expected Lean source")?);
            }
            "run" | "decode" => {
                for (key, v) in result.as_object().ok_or("expected an object")? {
                    println!("{}  {v}", key.replace('_', " "));
                }
            }
            _ => {
                println!("{result}");
                // A verdict on supplied evidence. False rejects it and null
                // leaves it unchecked, so only true succeeds.
                if result.get("valid").is_some_and(|v| *v != true) {
                    return Ok(ExitCode::FAILURE);
                }
            }
        }
    }
    Ok(ExitCode::SUCCESS)
}
fn main() -> ExitCode {
    match run() {
        Ok(code) => code,
        Err(e) => {
            eprintln!("nietslov: {e}");
            ExitCode::FAILURE
        }
    }
}
