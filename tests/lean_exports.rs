//! Whether a proof can be exported is a property of the certificate.
//! The answer cannot depend on the Lean installed on this machine.
use nietslov::{api, execute, lean};
use serde_json::{json, Value};
use std::{
    io::Write,
    process::{Command, Stdio},
};

fn solved(request: &Value) -> Value {
    let found = execute(request).unwrap();
    assert_eq!(found["status"], "found", "{request}");
    found["certificate"].clone()
}

// Ask for a Lean check on a machine that has no Lean.
fn refusal(certificate: &Value) -> String {
    let request = json!({"operation":"verify","verifier":"lean","certificate":certificate});
    let mut child = Command::new(env!("CARGO_BIN_EXE_nietslov"))
        .arg("agent")
        .env("PATH", "")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(request.to_string().as_bytes())
        .unwrap();
    let output = child.wait_with_output().unwrap();
    let reply: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(reply["ok"], false, "{reply}");
    reply["error"].as_str().unwrap().into()
}

#[test]
fn every_closed_measure_says_it_has_no_export() {
    let examples = api::specification("manifest").unwrap();
    let mut requests = [
        "spherical_example",
        "volume_example",
        "cyclic_example",
        "order_example",
        "enumeration_example",
        "character_example",
        "cut_example",
        "joint_integral_example",
        "cycle_index_example",
    ]
    .map(|name| examples[name].clone())
    .to_vec();
    // Two more kinds have no worked example.
    requests.push(
        json!({"operation":"manifest","manifest":{"version":1,"goal":{"measure":{
        "domain":{"vertex_sets":{"grid":[2,2]}},"probability":{"connected_sides":["west","east"]}}}}}),
    );
    requests.push(
        json!({"operation":"manifest","budget":1000000,"manifest":{"version":1,
        "given":{"J":"1..13"},"unknowns":{"w":{"type":"vectors","count":13,"dimension":12}},
        "constraints":[{"forall":{"a":"J"},"require":"norm2(w(a))=3"}],
        "goal":{"minimum":"sum(a in J,b in J where b>a: 1/distance2(w(a),w(b)))"}}}),
    );
    for request in requests {
        let c = solved(&request);
        let native = json!({"operation":"verify","certificate":c,"budget":1000000});
        assert_eq!(execute(&native).unwrap()["valid"], true, "{request}");
        let expected = "closed measure has no Lean export";
        let source = json!({"operation":"lean_source","certificate":c});
        assert_eq!(execute(&source).unwrap_err(), expected, "{request}");
        assert_eq!(refusal(&c), expected, "{request}");
    }
}

#[test]
fn a_missing_lean_is_reported_only_where_lean_could_help() {
    let examples = api::specification("construct").unwrap();
    let c = solved(&examples["principal_minors_example"]);
    assert_eq!(refusal(&c), "ordered polynomial bound has no Lean export");
    // Native replay never stands in for the pinned Lean.
    let mut c =
        solved(&json!({"operation":"construct","problem":"Determine (r+s)^2 given r+s=13"}));
    assert!(refusal(&c).contains(lean::TOOLCHAIN.trim()));
    c["answer"]["value"] = json!("170");
    assert_eq!(refusal(&c), "answer does not follow");
}

#[test]
fn a_refusal_does_not_wait_for_a_replay() {
    let examples = api::specification("construct").unwrap();
    let names: Vec<_> = (0..300).map(|i| format!("x{i}")).collect();
    let once: Vec<_> = names
        .chunks(3)
        .map(|s| format!("{}=1", s.join("+")))
        .collect();
    let cover = json!({"operation":"construct","problem":format!(
        "Space {} in 0..1; where {}; count", names.join(","), once.join(" & "))});
    let determinant = "factored search has no Lean export";
    for (request, reason) in [
        (&examples["vieta_descent_example"], "Lean table limit"),
        (&examples["determinant_extremum_example"], determinant),
        (&cover, "Lean table limit"),
        // This table has a proof, so its replay comes first.
        (&examples["edge_counts_example"], "budget exhausted"),
    ] {
        let c = solved(request);
        // One unit of work is too little to replay any of these answers.
        let mut request = json!({"operation":"verify","certificate":c,"budget":1});
        assert_eq!(execute(&request).unwrap_err(), "budget exhausted");
        request["operation"] = json!("lean_source");
        assert_eq!(execute(&request).unwrap_err(), reason);
    }
}
