use nietslov::{
    api, execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q}: {:?}", d.reason));
    assert_eq!(c.problem, q);
    assert!(c.verify());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none(), "{q}");
    c
}

#[test]
fn product_proves_both_signs_and_multiplicities() {
    let c = solved("Solve 3u^2=7");
    assert_eq!(
        json!(c.answer),
        json!({"kind":"square_preimages","variable":"u","center":"0","squares":[["7/3",1]]})
    );
    let repeated = solved("Solve ((x+1)^2-3)^2=0");
    assert_eq!(json!(repeated.answer)["squares"], json!([["3", 2]]));
    let c = solved("Let h(v)=v^2-6. Solve h(h(t))=3 for t");
    assert_eq!(json!(c.answer)["squares"], json!([["3", 1], ["9", 1]]));
    for (field, v) in [
        ("variable", json!("r")),
        ("center", json!("2")),
        ("squares", json!([["3", 1]])),
        ("squares", json!([["9", 1], ["3", 1]])),
        ("squares", json!([["3", 1], ["3", 1]])),
        ("squares", json!([["3", usize::MAX]])),
        ("squares", json!([["9/0", 1]])),
        ("squares", json!([["-3", 1], ["9", 1]])),
    ] {
        let mut bad = json!(c);
        bad["answer"][field] = v;
        let fake: Certificate = serde_json::from_value(bad).unwrap();
        assert!(!fake.verify());
        assert!(fake.lean_source().is_err());
    }
}

#[test]
fn the_domain_and_the_requested_variable_are_part_of_the_question() {
    assert_eq!(
        json!(solved("Solve 3u^2=7 over 0..9").answer)["points"],
        json!([])
    );
    for q in [
        "Real r,s have r+t=5 and rs=3. Find r+s.",
        "Determine r^4 given r^2=11",
        "Count 1/(x-1)=1/3 over positive integers",
        "Count 1/x+1/y=1/3 over nonnegative integers",
        "Count x/0=1 over positive integers",
        "Solve (x^2-3)*(x^2+2)=0",
        "Let h(r)=r^2. Solve h(z)=3 for v",
        "Model integer t; t^2=7; find t^4",
        "Model nonnegative t; t^2=7; t<0; find t^4",
        "Evaluate trace([[1,2],[3,4]]^0)",
        "Evaluate trace([[1,2],[3,4]]^32)",
        "Evaluate trace([[1,1/0],[2,3]]^2)",
        "Evaluate det([[1]]^2+[[1,0],[0,1]])",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
    let mut c = solved("Determine r^2+s^2 given r+s=8; rs=8 over the reals");
    assert_eq!(json!(c.answer)["value"], "48");
    c.problem = "Determine r^2+s^2 given r+s=8; r*s=8".into();
    assert!(!c.verify());
    let c = solved("Model nonnegative r; r^2=8; find r^4");
    let mut bad = json!(c);
    bad["projection"]["quadratic"]["coordinates"][0][1] = json!("-1/2");
    bad["answer"]["example"]["r"] = json!("0+(-1/2)*sqrt(32)");
    let fake: Certificate = serde_json::from_value(bad).unwrap();
    assert!(!fake.verify());
}

#[test]
fn positive_counts_and_traces_match_independent_controls() {
    assert_eq!(
        json!(solved("Count 1/x+1/y=0 over positive integers").answer)["count"],
        "0"
    );
    for n in 1..=12 {
        let c = solved(&format!("Count 1/x+1/y=1/{n} over positive integers"));
        let divisors = (1..=n * n).filter(|k| (n * n) % k == 0).count();
        assert_eq!(json!(c.answer)["count"], divisors.to_string());
    }
    for a in -3..=3 {
        for d in -2..=2 {
            let c = solved(&format!("Evaluate trace([[{a},3],[-2,{d}]]^3)"));
            let t: i32 = a + d;
            assert_eq!(
                json!(c.answer)["value"],
                (t.pow(3) - 3 * (a * d + 6) * t).to_string()
            );
        }
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn catalog_examples_and_guarded_lifts_replay() {
    let spec = api::specification("construct").unwrap();
    for key in [
        "inverse_example",
        "real_example",
        "trace_example",
        "positive_count_example",
    ] {
        let req = &spec[key];
        let c = solved(req["problem"].as_str().unwrap());
        assert_eq!(json!(c), execute(req).unwrap()["certificate"]);
        assert!(lean::verify_goal(&c).unwrap());
    }
    for q in ["Solve 3u^2=7", "Count a+b=8; a/b=3 over positive integers",
      "Model point X; point L=0,0; point R=6,0; nonnegative s; X.y=2; distance(X,L,s); distance(X,R,s); find X.x+X.y"]{
        assert!(lean::verify_goal(&solved(q)).unwrap(),"{q}");
    }
}
