use nietslov::{execute, lean, wire};
use serde_json::{json, Value};
use std::process::Command;

fn problem() -> Value {
    json!({"operation":"certify","seeds":[0],"updates":[["1/3",0],["1/3","2/3"]],"target":"1/4"})
}

#[test]
fn the_portable_claim_contains_only_exact_data() {
    let c = execute(&problem()).unwrap();
    assert_eq!(
        c,
        json!({
            "schema":"nietslov/affine-limit/v1",
            "problem":{"seeds":["0"],"updates":[["1/3","0"],["1/3","2/3"]],"target":"1/4"},
            "witness":{"interval":["0","1"],"points":["1/4","3/4"],"cycle":[1,0],"suffix":[]}
        })
    );
    let result = execute(&json!({"operation":"verify","certificate":c})).unwrap();
    assert_eq!(
        result,
        json!({"problem":c["problem"],"verifier":"native","valid":true})
    );
    for (field, bad) in [
        ("/problem/seeds", json!(["1/4"])),
        ("/problem/target", json!("1/3")),
        ("/problem/updates/0/1", json!("1/4")),
        ("/witness/interval/1", json!("3/4")),
        ("/witness/points", json!(["1/4"])),
        ("/witness/points", json!(["1/4", "3/4", "3/4"])),
        ("/witness/cycle", json!([0, 1])),
        ("/witness/cycle", json!([])),
        ("/witness/suffix", json!([2])),
    ] {
        let mut changed = c.clone();
        *changed.pointer_mut(field).unwrap() = bad;
        assert!(
            !wire::parse_certificate(&changed).unwrap().verify(),
            "{field}"
        );
    }
}

#[test]
fn unsupported_or_inconclusive_results_never_become_certificates() {
    for change in [
        json!({"budget":1}),
        json!({"target":"2/9"}),
        json!({"target":"1/6"}),
        json!({"target":"1/2","updates":[["2/3",0],["2/3","1/3"]]}),
    ] {
        let mut p = problem();
        p.as_object_mut()
            .unwrap()
            .extend(change.as_object().unwrap().clone());
        assert!(execute(&p).is_err());
    }
    let c = execute(&problem()).unwrap();
    for (field, bad) in [
        ("/schema", json!("v2")),
        ("/problem/target", json!("2/8")),
        ("/witness/points/0", json!("1/4\n#eval 0")),
    ] {
        let mut changed = c.clone();
        *changed.pointer_mut(field).unwrap() = bad;
        assert!(wire::parse_certificate(&changed).is_err());
    }
    let mut extra = c.clone();
    extra["valid"] = json!(true);
    assert!(wire::parse_certificate(&extra).is_err());
    assert!(execute(&json!({"operation":"verify","certificate":c,"verifier":"other"})).is_err());
}

#[test]
fn lean_is_optional_and_never_silently_substituted() {
    let c = execute(&problem()).unwrap().to_string();
    let run = |op, flag: &[&str]| {
        Command::new(env!("CARGO_BIN_EXE_nietslov"))
            .env("PATH", "")
            .arg(op)
            .args(flag)
            .arg(&c)
            .output()
            .unwrap()
    };
    assert!(run("verify", &["--verifier", "native"]).status.success());
    let file = run("lean_source", &["--raw"]);
    assert!(file.status.success());
    assert!(String::from_utf8(file.stdout)
        .unwrap()
        .contains("theorem certified : Limit problem"));
    let unavailable = run("verify", &["--verifier", "lean"]);
    assert!(!unavailable.status.success());
    assert!(String::from_utf8(unavailable.stderr)
        .unwrap()
        .contains(lean::TOOLCHAIN.trim()));
}

#[test]
#[ignore = "requires Lean 4.37.1 on PATH"]
fn lean_proves_the_original_claim_and_rejects_twisted_witnesses() {
    let report = nietslov::research::run("quarter", None).unwrap();
    assert_eq!(report["valid"], json!({"native":true,"lean":true}));
    let mut p = problem();
    p["target"] = json!("1/12");
    let c = execute(&p).unwrap();
    assert_eq!(c["witness"]["suffix"], json!([0]));
    let verify = |c: &Value| {
        execute(&json!({"operation":"verify","certificate":c,"verifier":"lean"})).unwrap()
    };
    assert_eq!(verify(&c)["valid"], true);
    let mut altered = c;
    altered["problem"]["seeds"] = json!(["1/12"]);
    assert_eq!(verify(&altered)["valid"], false);
}
