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
    assert!(c.verify());
    assert_eq!(c.problem, q);
    assert_eq!(discover(q, d.work).certificate.unwrap().answer, c.answer);
    assert!(discover(q, d.work - 1).certificate.is_none());
    c
}

#[test]
fn derivative_binds_the_original_variable_and_point() {
    let q = "Let f(t)=t^3-7t+2. Find f'(3).";
    let c = solved(q);
    let result = execute(&json!({"operation":"construct","problem":q})).unwrap();
    assert_eq!(result["certificate"], json!(c));
    assert_eq!(
        result["answer"],
        json!({"kind":"derivative","variable":"t","coefficients":["-7","0","3"],"at":"3","value":"20"})
    );
    for (q, cs) in [
        ("Differentiate 7/3 with respect to t", vec!["0"]),
        ("Differentiate f(x)=x^3-x", vec!["-1", "0", "3"]),
        ("Differentiate x-x", vec!["0"]),
        (
            "Find the derivative of (s^2-5s+8)/7 at s=-3/2.",
            vec!["-5/7", "2/7"],
        ),
        (
            r"Evaluate $\frac{d}{dx}(x^4+3x^2-9)$.",
            vec!["0", "6", "0", "4"],
        ),
        ("Let f(t)=t^2. Find f'(x)", vec!["0", "2"]),
        (
            "Differentiate x^12 at x=1",
            vec!["0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "0", "12"],
        ),
    ] {
        assert_eq!(json!(solved(q).answer)["coefficients"], json!(cs), "{q}");
    }
}

#[test]
fn constant_and_oriented_bounds() {
    let c = solved("Integrate t^2-2t+1");
    assert_eq!(
        json!(c.answer),
        json!({"kind":"antiderivative","variable":"t","coefficients":["0","1","-1","1/3"],"arbitrary_constant":true})
    );
    for (q, v) in [
        (r"Evaluate \(\int_0^1 x^2 dx\)", "1/3"),
        ("Integrate (x+2)^2 from -1 to 3", "124/3"),
        ("Integrate (x+2)^2 from 3 to -1", "-124/3"),
        ("Integrate x^5 from -2 to 2", "0"),
        ("Integrate x^12 from 0 to 1", "1/13"),
        ("Integrate 1 dx from 1/2 to 1/2", "0"),
        ("Integrate (x-x) from -5 to 2", "0"),
        ("Let f(t)=t^3. Integrate f(x) from -1/2 to 0", "-1/64"),
        (r"Evaluate $\int_{-2}^{3} (2x+1)\,dx$.", "10"),
        (r"Compute $\int_0^1 x^2 dx$.", "1/3"),
    ] {
        assert_eq!(json!(solved(q).answer)["value"], v, "{q}");
    }
}

#[test]
fn no_variable_method_or_endpoint_can_disappear() {
    for q in [
        "Integrate 1/x from -1 to 1",
        "Integrate x^2 with respect to y",
        "Integrate x^2 from 0",
        "Integrate x^2 from 0 to 1 and explain",
        "Integrate x^2 from 0 to 1/0",
        "Integrate 3",
        "Integrate x*y",
        "Integrate x^13",
        "Differentiate x^2 at y=1",
        "Differentiate (x+y)^2",
        "Differentiate y(t)=t^3 at x=2",
        "Differentiate 2x at x=2 using the limit definition",
        "Differentiate x^2; y=3",
        "Given x=3, differentiate x^2",
        "Evaluate f'(3)",
        "Let f(t)=t. Find f'(3) + 2",
        "Let f(t)=t. Find f'(u+1)",
        r"Evaluate $\int_0^2 x^2 dy$",
        r"Evaluate $\int_0^2 x^2$",
        r"Evaluate $\int_0^12 x^2 dx$",
        r"Compute $\frac{d}{dx}x^2+5$",
        r"Evaluate $\int_0^1 x^2 dx+3$",
    ] {
        assert!(discover(q, DEFAULT_BUDGET).certificate.is_none(), "{q}");
    }
}

#[test]
fn a_value_alone_cannot_replace_the_identity() {
    for q in [
        "Integrate x^3 from -1 to 1",
        "Integrate x^3",
        "Differentiate x^3 at x=2",
    ] {
        let c = solved(q);
        let mut v = json!(c);
        if v["answer"]["kind"] == "integral" {
            // The wrong primitive below has exactly the same endpoint difference.
            v["answer"]["primitive"][2] = json!("1");
        } else {
            v["answer"]["coefficients"][0] = json!("2");
        }
        let fake: Certificate = serde_json::from_value(v).unwrap();
        assert!(!fake.verify());
        assert!(fake.lean_source().is_err());
    }
    let mut c = solved("Integrate t from 0 to 1");
    c.problem = "Integrate t from 1 to 0".into();
    assert!(!c.verify());
}

#[test]
#[ignore = "requires pinned Lean"]
fn analytic_claims_cover_the_whole_polynomial() {
    for q in [
        "Differentiate 7/3 with respect to t",
        "Let f(t)=t^3-7t+2. Find f'(3).",
        "Differentiate choose(6,2)*u^3 at u=2",
        "Integrate x^3-1/3",
        "Integrate x^12 from 0 to 1",
        "Integrate x^4 from 2 to -2",
        "Integrate x^4 from 1/2 to 1/2",
    ] {
        assert!(lean::verify_goal(&solved(q)).unwrap(), "{q}");
    }
}
