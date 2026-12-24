use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Output, Stdio},
};

fn run(args: &[&str], input: &Value) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_nietslov"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    stdin.write_all(input.to_string().as_bytes()).unwrap();
    drop(stdin);
    child.wait_with_output().unwrap()
}

#[test]
fn a_command_succeeds_only_on_confirmed_evidence() {
    let report = nietslov::research::run("evidence-status", None).unwrap();
    let cases = report["cases"].as_array().unwrap();
    let count = |kind| cases.iter().filter(|c| c["evidence"] == kind).count();
    assert_eq!(["intact", "misapplied", "unfinished"].map(count), [7, 7, 2]);
    for case in cases {
        let operation = case["operation"].as_str().unwrap();
        let out = run(&[operation, "-"], &case["arguments"]);
        let status = i32::from(case["evidence"] != "intact");
        assert_eq!(out.status.code(), Some(status), "{case}");
        assert_eq!(case["expected_exit"], status);
        assert!(out.stderr.is_empty());
        let verdict: Value = serde_json::from_slice(&out.stdout).unwrap();
        assert_eq!(verdict["valid"], case["valid"]);

        // The agent completed the request, whatever the verdict.
        let mut request = case["arguments"].clone();
        request["operation"] = json!(operation);
        let out = run(&["agent"], &request);
        assert!(out.status.success());
        assert_eq!(
            serde_json::from_slice::<Value>(&out.stdout).unwrap(),
            json!({"ok":true,"result":verdict})
        );
    }
}

#[test]
fn unreadable_evidence_is_an_error_without_a_verdict() {
    let out = run(
        &["verify", "-"],
        &json!({"certificate":{"schema":"unknown"}}),
    );
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stdout.is_empty());
    assert!(out.stderr.starts_with(b"nietslov: "));
}
