use nietslov::{
    execute,
    goal::{discover, Answer, Certificate, DEFAULT_BUDGET},
    lean, Int, Rational,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert!(c.verify());
    assert_eq!(c.problem, q);
    assert_eq!(d.root_search.unwrap().remaining_degree, 0);
    assert!(discover(q, d.work - 1).certificate.is_none());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    c
}

#[test]
fn signed_rational_roots_on_expanded_inputs() {
    for a in -3..=3 {
        for b in -3..=3 {
            for sign in [-1, 1] {
                let q = format!(
                    "Solve {}*t^2+({})*t+({})=0",
                    6 * sign,
                    -sign * (3 * a + 2 * b),
                    sign * a * b
                );
                let mut roots = [
                    Rational::new(Int::from(a), 2.into()),
                    Rational::new(Int::from(b), 3.into()),
                ];
                roots.sort();
                let [r, s] = roots;
                let expected = if r == s {
                    vec![(r.to_string(), 2)]
                } else {
                    vec![(r.to_string(), 1), (s.to_string(), 1)]
                };
                assert_eq!(
                    solved(&q).answer,
                    Answer::Roots {
                        variable: "t".into(),
                        roots: expected
                    }
                );
            }
        }
    }
}

#[test]
fn exact_product_including_scale_and_repeated_roots() {
    let q = "Factor -(4x+1)^3*(2x-7)/19";
    let c = solved(q);
    assert_eq!(
        json!(c.answer),
        json!({"kind":"factors","variable":"x","scalar":"-1/19",
        "factors":[{"linear":"4","constant":"1","multiplicity":3},{"linear":"2","constant":"-7","multiplicity":1}]})
    );
    for field in ["linear", "constant", "multiplicity", "scalar"] {
        let mut v = json!(c);
        match field {
            "scalar" => v["answer"]["scalar"] = json!("1/19"),
            "multiplicity" => v["answer"]["factors"][0][field] = json!(2),
            _ => v["answer"]["factors"][0][field] = json!("0"),
        };
        let fake: Certificate = serde_json::from_value(v).unwrap();
        assert!(!fake.verify());
        assert!(fake.lean_source().is_err());
    }
}

#[test]
fn reject_subset_duplicate_wrong_task_and_unsafe_input() {
    let c = solved("Solve 3u^2=3");
    assert_eq!(json!(c.answer)["roots"], json!([["-1", 1], ["1", 1]]));
    for roots in [
        json!([["1", 1]]),
        json!([["-1", 1], ["1", 2]]),
        json!([["-1", 1], ["-1", 1], ["1", 1]]),
        json!([["1/0", 1]]),
        json!([["v0", 1]]),
    ] {
        let mut fake = c.clone();
        fake.answer = Answer::Roots {
            variable: "u".into(),
            roots: serde_json::from_value(roots).unwrap(),
        };
        assert!(!fake.verify());
        assert!(fake.lean_source().is_err());
    }
    let mut fake = c;
    fake.problem = "Factor 3u^2-3".into();
    assert!(!fake.verify());
    fake.problem = "Solve 3u^2=3 over 0..10".into();
    assert!(!fake.verify());
}

#[test]
fn keep_the_original_domain_and_require_completeness() {
    let d = discover("Solve (x-13)*(x^2+2)=0", DEFAULT_BUDGET);
    assert!(d.certificate.is_none());
    let t = d.root_search.unwrap();
    assert_eq!((t.candidates, t.remaining_degree), (1, 2));
    for q in [
        "Factor v^2-2",
        "Factor 0",
        "Factor x-x",
        "Factor x+y",
        "Factor x^2/3-3 over the integers",
        "Solve u^2=4 over 0..7 over the reals",
        "Solve x^2=4 over the reals over the complex numbers",
        "Factor z^13-1",
        "Solve x^2=100000000000000000000000000",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
    let response =
        execute(&json!({"operation":"construct","problem":"Solve x^2=4 over 0..7"})).unwrap();
    assert_eq!(response["answer"]["points"], json!([[2]]));
    assert!(response.get("root_search").is_none());
    assert!(discover("Solve x^2=4", 0).certificate.is_none());
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_checks_product_and_solution_equivalence() {
    for q in [
        "Solve 6j^2+j=2 over the reals",
        "Solve y^4=4*y^2",
        "Factor -(4x+1)^3*(2x-7)/19",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap());
    }
}
