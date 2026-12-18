use nietslov::{
    execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

fn solved(q: &str) -> Certificate {
    let d = discover(q, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{q} {:?}", d.reason));
    assert_eq!(c.problem, q);
    assert!(c.verify());
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn the_search_does_not_scale_with_the_endpoint() {
    for upper in ["n", "2", "4", "1000", "1000000000000000000000"] {
        let q = format!("Sum 3j^2-5j+7 for j=4..{upper}");
        let d = discover(&q, DEFAULT_BUDGET);
        assert_eq!(d.work, 12);
        let c = solved(&q);
        assert_eq!(
            json!(c.answer)["coefficients"],
            json!(["-33", "5", "-1", "1"])
        );
        if upper == "n" {
            assert!(json!(c.answer)["value"].is_null());
        }
        if upper == "2" {
            assert_eq!(json!(c.answer)["value"], "0");
        }
        if upper == "4" {
            assert_eq!(json!(c.answer)["value"], "35");
        }
    }
}

#[test]
fn notation_preserves_scope_signed_terms_and_the_lower_endpoint() {
    for (q, v) in [
        (r"Evaluate $\sum_{i=1}^{9} i^2$.", "285"),
        (r"Find \sum_{j=2}^4 (2j+1)", "21"),
        ("Sum (k-2)/11 for k=0..2", "-3/11"),
        ("Sum 7 for k=4..3", "0"),
        ("Sum x-x for x=0..0", "0"),
        ("Sum 2 for i=0..0", "2"),
        ("Let f(t)=t^2. Sum f(t) for t=0..3", "14"),
        ("Sum x^12 for x=0..2", "4097"),
    ] {
        let c = solved(q);
        assert_eq!(json!(c.answer)["value"], v);
        let r = execute(&json!({"operation":"construct","problem":q})).unwrap();
        assert_eq!(r["certificate"], json!(c));
        assert_eq!(r["answer"]["value"], v);
    }
    let a = solved(r"Evaluate \sum_{i=2}^{n} (3i-1)");
    let b = solved("Sum 3t-1 for t=2..n");
    assert_eq!(a.answer, b.answer);
}

#[test]
fn replay_rejects_a_polynomial_that_only_fits_the_last_value() {
    let c = solved("Sum j^2 for j=1..5");
    assert_eq!(json!(c.answer)["value"], "55");
    for coefficients in [
        json!(["0", "11", "0", "0"]),
        json!(["0", "1/6", "1/2", "1/3", "0"]),
        json!(["1", "1/6", "1/2", "1/3"]),
        json!(["0", "1/0", "1/2", "1/3"]),
        json!(["0", "1/6", "1/2", "admit"]),
    ] {
        let mut v = json!(c);
        v["answer"]["coefficients"] = coefficients;
        let fake: Certificate = serde_json::from_value(v).unwrap();
        assert!(!fake.verify());
        assert!(fake.lean_source().is_err());
    }
    for field in ["value", "start", "upper", "below_start"] {
        let mut v = json!(c);
        v["answer"][field] = json!("14");
        let fake: Certificate = serde_json::from_value(v).unwrap();
        assert!(!fake.verify());
    }
    let mut fake = c;
    fake.problem = "Sum j^2 for j=2..5".into();
    assert!(!fake.verify());
}

#[test]
fn no_guesses_about_ambiguous_scopes_or_domains() {
    for q in [
        "Sum 2^k for k=1..n",
        "Sum 1/i for i=1..n",
        "Sum k^13 for k=1..n",
        "Sum k^2 for k=-2..3",
        "Sum k^2 for k=1..k",
        "Sum k for i=1..n",
        "Sum k for k=2..1.5",
        "Sum k, k^2 for k=1..9",
        "Sum k for k=1..n and prove convergence",
        "Sum 1 for k=0..∞",
        "If x=3, sum 2j for j=1..n",
        r"Find $\sum_{j=1}^n j+2$.",
        r"Evaluate \sum_{k=1}^10 k",
        r"Evaluate \sum_{i=0}^n i + \sum_{j=1}^n j",
        r"Evaluate \sum_{i=1}^{n} 3i in meters",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_proves_every_endpoint_and_checks_large_n_without_enumeration() {
    for q in [
        "Sum 3j^2-5j+7 for j=4..n",
        "Sum k^5 for k=1..1000000000000",
        "Sum 1/2 for k=4..2",
        "Sum k^12 for k=0..m",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap());
    }
}
