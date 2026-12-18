use nietslov::{
    execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(c.verify());
    assert_eq!(c.problem, q);
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn the_observation_can_be_constant_on_a_plane() {
    let q = "If a+b+c=3, what is (2a+2b+2c)^4?";
    let d = discover(q, DEFAULT_BUDGET);
    assert_eq!(d.trials.len(), 1);
    assert_eq!(d.trials[0].parameters, Some(2));
    assert_eq!(d.trials[0].coordinates, 4);
    assert_eq!(d.work, 5);
    let c = solved(q);
    assert_eq!(json!(c.answer)["value"], "1296");
    for q in [
        "Determine (2a+2b+2c)^4 given a+b+c=3",
        "Find (2a+2b+2c)^4 when a+b+c=3",
        "Given a+b+c=3, calculate (2a+2b+2c)^4.",
        "Let f(t)=(2t)^4. Compute f(a+b+c) where a+b+c=3",
    ] {
        assert_eq!(solved(q).answer, c.answer);
    }
    let different = discover("If a+b+c=3, what is (2a+2b-2c)^4?", DEFAULT_BUDGET);
    assert_eq!(different.trials.len(), 1);
    assert!(different.certificate.is_none());
}

#[test]
fn scope_composition_and_exact_values() {
    for (q, v) in [
        ("Let f(t)=t+2 and g(x)=f(x)^2. Evaluate g(f(5))", "81"),
        ("Let f(t)=t^5. Find f(t) given 2t=1", "1/32"),
        ("Let f(x)=x^3. If x+y=4, what is f(x+y)?", "64"),
        ("Define h(u)=2u-3. Find h(h(-7))", "-37"),
        ("What is the value of $-3^2$?", "-9"),
        (r"Given $3r+s=7$, find $\frac{(3r+s)^4}{5}$.", "2401/5"),
        ("Evaluate p^5 at p=-2", "-32"),
        ("Let h(t)=t^5. Determine h(r+s) given r+s=1 over 0..4", "1"),
    ] {
        assert_eq!(json!(solved(q).answer)["value"], v);
    }
    let c = solved("Let f(t)=t^2-5. Solve f(z)=4");
    assert_eq!(json!(c.answer)["roots"], json!([["-3", 1], ["3", 1]]));
}

#[test]
fn incomplete_ambiguous_or_partial_inputs_are_not_rewritten() {
    for q in [
        "If a=2, find a given a=3",
        "If a=2, find a in feet",
        "If x+y=4, what is x? Show the steps.",
        "What is 4 modulo 3?",
        "Let f(x)=2. Evaluate f(1/0)",
        "Let f(x)=x. Evaluate f(3)/0",
        "Let f(t)=f(t)+1. Evaluate f(3)",
        "Let f(x)=x+y. Find f(4)",
        "Let f(t)=t and f(x)=x+1. Evaluate f(2)",
        "Let f(x)=x+1. Find f",
        "Let f(x)=x+1. Find f(1) and f(2)",
        "Let f(x)=1/x. Find f(3)",
        "Let f(x)=x+x. Find f(f(f(f(f(f(f(f(f(f(0))))))))))",
        "Find u^4 when u=1 and u=3",
        "If x=3, expand y^2",
        "If x+y=5, find x-y",
        "If a^2=9, find a^5",
        "Find p^2 given p/q=7",
        "Let f(x)=x. Solve f(z)=2 over positive integers",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn replay_binds_both_the_declaration_and_the_givens() {
    let q = "Let f(t)=t^4-2t. Find f(b+c) given b+c=5";
    let c = solved(q);
    let response = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(json!(c), response["certificate"]);
    assert_eq!(response["answer"]["value"], "615");
    for problem in [
        q.replace("-2t", "+2t"),
        q.replace("=5", "=7"),
        q.replace("f(b+c)", "f(b-c)"),
    ] {
        let mut altered = c.clone();
        altered.problem = problem;
        assert!(!altered.verify());
        assert!(altered.lean_source().is_err());
    }
    let mut altered = c;
    if let Answer::Determined { example, .. } = &mut altered.answer {
        example.insert("b".into(), "17".into());
    }
    assert!(!altered.verify());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_rechecks_the_composed_polynomial_and_existence() {
    for q in [
        "If a+b+c=3, what is (2a+2b+2c)^4?",
        "Let f(t)=t^5. Find f(t) given 2t=1",
        "Let f(t)=t^2-5. Solve f(z)=4",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap());
    }
}
