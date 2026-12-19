use nietslov::{
    execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(s: &str) -> Certificate {
    let c = discover(s, DEFAULT_BUDGET).certificate.unwrap();
    assert_eq!(c.problem, s);
    assert!(c.verify());
    c
}

#[test]
fn normalization_keeps_the_scale_sign_and_task() {
    for (q, v) in [
        ("Calculate 3.125 - 2/7", "159/56"),
        ("Compute $-6^2+(-6)^2$.", "0"),
        ("Evaluate (1/7)^-2", "49"),
        (r"Evaluate $\frac{9}{4}\div(3/2)$.", "3/2"),
    ] {
        assert_eq!(solved(q).answer, Answer::Value { value: v.into() });
    }
    let expanded = solved("Expand (r-s)*(r+s)/6");
    assert_eq!(
        json!(expanded.answer),
        json!({"kind":"polynomial","variables":["r","s"],"terms":[[[0,2],"-1/6"],[[2,0],"1/6"]]})
    );
    assert!(discover("Evaluate (r-s)*(r+s)/6", DEFAULT_BUDGET)
        .certificate
        .is_none());
}

#[test]
fn lifted_coordinates_are_discovered_and_checked() {
    for (q, depth) in [
        ("Solve 7u-v=68; 2v=4", 0),
        ("Solve u*v=20; u*v-u=10", 1),
        ("Solve u*v=20; u^2*v=200", 2),
        ("Solve $u^2*v=200$ and $u*v=20$.", 2),
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        assert_eq!(d.trials.len(), depth + 1);
        let mut c = d.certificate.unwrap();
        assert_eq!(c.depth, depth);
        assert_eq!(
            json!(c.answer),
            json!({"kind":"unique","values":{"u":"10","v":"2"}})
        );
        assert!(c.verify());
        assert!(discover(q, d.work - 1).certificate.is_none());
        assert!(discover(q, d.work).certificate.is_some());
        if depth > 0 {
            c.depth -= 1;
            assert!(!c.verify());
            c.depth += 1;
        }
        c.answer = Answer::All;
        assert!(!c.verify());
        assert!(c.lean_source().is_err());
    }
}

#[test]
fn consistency_of_the_relaxation_alone_does_not_establish_existence() {
    assert_eq!(solved("Solve 2r=14; r^2=13").answer, Answer::Empty);
    assert_eq!(solved("Solve 8s=1; 8s=2").answer, Answer::Empty);
    assert_eq!(solved("Solve (p+q)^2=p^2+2*p*q+q^2").answer, Answer::All);
    let mut c = solved("Solve 2r=14");
    c.problem = "Solve r^2=49".into();
    assert!(!c.verify());
}

#[test]
fn unsupported_goals_domains_and_ambiguous_expressions_do_not_lose_conditions() {
    for q in [
        "Solve 2m=5 over integers",
        "Solve f(x)=7",
        "Solve a*b=12",
        "Solve 1/b=7",
        "Solve 1/(t-t)=0",
        "Solve t/t=1",
        "Solve 3u^2=7 over the integers",
        "Solve 5x+3y=1",
        "Evaluate 0^0",
        "Evaluate 1/0",
        "Evaluate 1/2, 5",
        "Find 3 and explain",
        "Solve x=1;",
        "Expand (a+b+c+d+e)^28",
        "Solve x=4 in Z",
        "Expand p^9999999999999999999999",
        "Solve x=2$; $x=3",
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        assert!(d.certificate.is_none(), "{q}");
        assert!(d.reason.is_some());
    }
    assert!(discover("Compute 4*8", 0).certificate.is_none());
}

#[test]
fn representation_is_selected_without_solving_hints() {
    let problem = "Solve e*f=72; e^2*f=864";
    let r = execute(&json!({"operation":"construct","problem":problem})).unwrap();
    assert_eq!(r["status"], "found");
    assert_eq!(r["answer"]["values"], json!({"e":"12","f":"6"}));
    let checked = execute(&json!({"operation":"verify","certificate":r["certificate"]})).unwrap();
    assert_eq!(checked["problem"], problem);
    assert_eq!(checked["answer"], r["answer"]);
    assert_eq!(checked["valid"], true);
    for arg in ["strategy", "answer", "depth", "terms"] {
        assert!(execute(&json!({"operation":"construct","problem":problem,(arg):"auto"})).is_err());
    }
}

#[test]
fn generated_systems_are_invariant_under_renaming_and_scaling() {
    for a in -4..=4 {
        for b in -3..=3 {
            if a == 0 || b == 0 {
                continue;
            }
            for scale in [-3, 2] {
                let q = format!("Solve {scale}*k*j={}; k*j^2={}", scale * a * b, a * a * b);
                let c = solved(&q);
                assert_eq!(
                    json!(c.answer)["values"],
                    json!({"j":a.to_string(),"k":b.to_string()})
                );
            }
        }
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_proves_the_original_equalities_in_both_directions() {
    for s in [
        "Solve q*r=35; r*q^2=175",
        "Solve 2r=14; r^2=13",
        "Expand (p+3*q)^3/9",
        "Evaluate -1.25/3",
    ] {
        assert!(lean::verify_goal(&solved(s)).unwrap());
    }
}

#[test]
fn the_requested_observation_can_be_unique_when_the_state_is_not() {
    let q = "Determine (r+s)^2 given r+s=13";
    let c = solved(q);
    assert_eq!(c.depth, 0);
    let mut old = c.clone();
    old.depth = 1;
    old.answer = Answer::Determined {
        value: "169".into(),
        example: [("r".into(), "0".into()), ("s".into(), "13".into())].into(),
    };
    assert!(old.verify());
    assert_eq!(json!(c.answer)["value"], "169");
    for s in [
        "Solve r+s=13",
        "Determine r-s given r+s=13",
        "Determine r given r=3; r=7",
        "Determine k given k^2=1",
    ] {
        assert!(discover(s, DEFAULT_BUDGET).certificate.is_none(), "{s}");
    }
    let mut altered = c;
    altered.problem = "Determine (r-s)^2 given r+s=13".into();
    assert!(!altered.verify());
}
