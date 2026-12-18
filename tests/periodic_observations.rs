use nietslov::{
    api, execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str, expected: &str, work: usize) -> Certificate {
    let d = discover(q, work);
    assert_eq!(d.work, work, "{q}");
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(
        matches!(&c.answer,Answer::Value{value}|Answer::Count{count:value} if value==expected),
        "{c:?}"
    );
    assert!(c.verify());
    assert_eq!(c.problem, q);
    assert!(discover(q, work - 1).certificate.is_none());
    c
}

#[test]
fn the_range_does_not_determine_the_work() {
    let req = &api::specification("construct").unwrap()["periodic_example"];
    let result = execute(req).unwrap();
    let c = solved(req["problem"].as_str().unwrap(), "44445", 36);
    assert_eq!(result["certificate"], json!(c));
    assert_eq!(result["trials"][0]["index"]["states"], 36);
    solved(
        "Space n in 0..999999999999; where mod(n,8)<3 | mod(n,4)=0; count",
        "500000000000",
        8,
    );
    solved("Space a in 9..11; where mod(a,100003)=10; count", "1", 3);
    solved(
        "Space x in 0..100; where mod(x,2)=0 & mod(x,6)=1; count",
        "0",
        6,
    );
    solved("Model natural j; j<=100; mod(j,1)=0; count", "101", 1);
    solved(
        "Model natural j; j>=50; mod(j,100003)=51; minimum j",
        "51",
        2,
    );
    solved("Evaluate mod((41^511+3)*5^1234,119)", "81", 1);
}

#[test]
fn replay_rejects_spurious_witnesses_and_changed_conditions() {
    let mut c = solved(
        "Model natural t; t>30; mod(t,8)=2; mod(t,6)=4; minimum t",
        "34",
        4,
    );
    // 58 is admissible but is not the least such number.
    c.answer = Answer::Value { value: "58".into() };
    assert!(!c.verify());
    assert!(c.lean_source().is_err());
    let mut c = solved(
        "Model natural t; t>30; t<100; mod(t,8)=2; mod(t,6)=4; maximum t",
        "82",
        18,
    );
    c.problem = c.problem.replace("t<100", "t<82");
    assert!(!c.verify());
    let mut c = solved("Space x in 3..1002; where mod(x,4)=2; count", "250", 4);
    c.depth = 1;
    assert!(!c.verify());
    c.depth = 0;
    c.problem = c.problem.replace("1002", "1001");
    assert!(!c.verify());
}

#[test]
fn no_finite_window_is_assumed_and_no_condition_is_dropped() {
    for q in [
        "Model natural n; mod(n,5)=2; count",
        "Model natural n; mod(n,5)=0; maximum n",
        "Model natural n; mod(n,5)=1; n!=1; minimum n",
        "Model natural n; n>2 | mod(n,5)=0; minimum n",
        "Model natural n; n>2; n<3; mod(n,4)=3; minimum n",
        "Model natural n; mod(n,4)=1; mod(n,6)=4; minimum n",
        "Model natural n; mod(n,0)=1; minimum n",
        "Model natural n; mod(n,3/2)=1; minimum n",
        "Model real n; mod(n,9)=1; minimum n",
        "Model natural n; mod(n-4,9)=1; minimum n",
        "Space y in 1..900; where mod(y,9)>0 & mod(x,3)=1; count",
        "Space y in 1..900; where mod(y,9)>0 & y<5; count",
        "Space y in 1..900; where mod(y,9)>0; maximum y+1",
        "Evaluate mod((2^4096)^4096,7)",
        "Evaluate mod(5^500/2,11)",
        "Evaluate mod(5^500,0)",
        "Evaluate mod(5^500,7) + 1",
        "Evaluate mod(5^500,7) trailing",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_proves_full_counts_and_optimality() {
    for (q, v, work) in [
        (
            "Space j in 17..100016; where mod(j^2+2*j+1,12)=4 | mod(j,9)>7; count",
            "44445",
            36,
        ),
        ("Model natural u; u>=7; mod(u^2+1,5)=0; minimum u", "7", 1),
        (
            "Model natural t; t<100; mod(t,8)=2; mod(t,6)=4; maximum t",
            "82",
            18,
        ),
        ("Evaluate mod((41^511+3)*5^1234,119)", "81", 1),
    ] {
        assert!(lean::verify_goal(&solved(q, v, work)).unwrap(), "{q}");
    }
}
