use nietslov::{api, execute, Session};
use serde_json::{json, Value};
use std::io::Write;
use std::process::{Command, Stdio};

fn agent(input: &str, stream: bool) -> (bool, Vec<Value>) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_nietslov"));
    cmd.arg("agent");
    if stream {
        cmd.arg("--jsonl");
    }
    let mut child = cmd
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(input.as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let responses = String::from_utf8(output.stdout)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect();
    (output.status.success(), responses)
}

#[test]
fn discovery_examples_work_in_a_fresh_agent_and_in_the_library() {
    let catalog = api::describe();
    let specs = catalog["operations"].as_object().unwrap();
    for (name, spec) in specs {
        let request = &spec["example"];
        assert_eq!(request["operation"], *name);
        let expected = execute(request).unwrap();
        let (ok, replies) = agent(&request.to_string(), false);
        assert!(ok, "{name} returned {replies:?}");
        assert_eq!(replies, [json!({"ok":true,"result":expected})], "{name}");
    }
}

#[test]
fn graph_queries_are_reusable_and_scoped() {
    let mut session = Session::default();
    let read = json!({"operation":"access","graph":"current","queries":[{"point":[3,0]},{"address":7},{"point":[0,5]}]});
    let build = json!({"operation":"index","bounds":[3,5],"expr":["-","x1",["*",2,"x0"]]});
    let mut graph = session.execute(&build).unwrap()["graph"].take();
    assert_eq!(graph["count"], 12);
    assert_eq!(session.execute(&read).unwrap(), json!([null, [0, 5], 7]));
    assert!(execute(&read).is_err());
    let mut fresh = Session::default();
    fresh
        .execute(&json!({"operation":"prepare","graph":graph}))
        .unwrap();
    graph["count"] = json!(11);
    assert!(fresh
        .execute(&json!({"operation":"prepare","graph":graph}))
        .is_err());
    assert_eq!(fresh.execute(&read).unwrap(), json!([null, [0, 5], 7]));
    let mut limited = build;
    limited["budget"] = json!(0);
    assert!(fresh.execute(&limited).unwrap()["graph"].is_null());
    assert!(fresh.execute(&read).is_err());
}

#[test]
fn decoder_updates_are_atomic_and_reuse_conflicts() {
    let mut session = Session::default();
    session
        .execute(
            &json!({"operation":"decode","sites":2,"relations":[[{"0":1,"1":1},{"0":0,"1":0}]]}),
        )
        .unwrap();
    let reject = json!({"operation":"decode","model":"current","observations":[[0,1]]});
    let first = session.execute(&reject).unwrap();
    assert_eq!(first["rejected"], json!([[0, 0]]));
    assert_eq!(session.execute(&reject).unwrap(), first);
    let request =
        json!({"operation":"matches","terms":first["conflicts"][0]["terms"],"values":[0,1]});
    assert_eq!(execute(&request).unwrap(), true);
    for bad in [
        json!({"operation":"decode","model":"current","observations":[[1,1],[1]]}),
        json!({"operation":"decode","model":"current","observations":[[1,1]],"live":[]}),
    ] {
        assert!(session.execute(&bad).is_err());
        assert_eq!(session.execute(&reject).unwrap(), first);
    }
    let learned = session
        .execute(&json!({"operation":"decode","model":"current","observations":[[1,1]],"live":[3]}))
        .unwrap();
    assert_eq!(learned["values"], json!(["3", "3"]));
}

#[test]
fn errors_are_structured_and_do_not_desynchronize_streams() {
    for raw in [
        "{",
        "[]",
        r#"{"operation":"list","typo":1}"#,
        r#"{"operation":"decode","sites":18446744073709551615}"#,
        r#"{"operation":"run","name":"../unknown"}"#,
        r#"{"operation":"index","bounds":[1]}"#,
    ] {
        let (ok, replies) = agent(raw, false);
        assert!(!ok);
        assert_eq!(replies.len(), 1);
        assert_eq!(replies[0]["ok"], false);
        assert!(replies[0]["error"].is_string());
    }
    let (ok, lines) = agent("{\n{\"operation\":\"cycles\",\"successor\":[1,0]}\n", true);
    assert!(ok);
    assert_eq!(lines.len(), 2);
    assert_eq!(lines[0]["ok"], false);
    assert_eq!(lines[1], json!({"ok":true,"result":[[0,1]]}));
}

#[test]
fn exact_numbers_cross_json_without_a_float_round_trip() {
    let request = r#"{"operation":"decode","observations":[[1,0.1,10000000000000000000000000000000000000001]],"live":["1/3"]}"#;
    let (ok, output) = agent(request, false);
    assert!(ok);
    assert_eq!(
        output[0]["result"]["values"],
        json!(["1/3", "1/30", "10000000000000000000000000000000000000001/3"])
    );
}
