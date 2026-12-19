use nietslov::{
    api, execute,
    goal::{discover, Certificate, DEFAULT_BUDGET},
};
use serde_json::{json, Value};

fn solve(problem: &str) -> Certificate {
    let d = discover(problem, DEFAULT_BUDGET);
    let c = d
        .certificate
        .unwrap_or_else(|| panic!("{problem}: {:?}", d.reason));
    assert!(c.verify(), "{problem}");
    assert_eq!(c.problem, problem);
    assert!(c.lean_source().is_ok());
    c
}

#[test]
fn check_reductions_against_the_input() {
    let spec = api::specification("construct").unwrap();
    for key in [
        "moments",
        "reciprocal_system",
        "square_forms",
        "interpolation",
        "symmetric_vertex",
        "radical_pairs",
        "section",
        "unit_fractions",
        "power_caps",
        "shared_quadratic",
        "trace_moments",
        "cancellation",
    ] {
        let req = &spec[format!("{key}_example")];
        let problem = req["problem"].as_str().unwrap();
        let c = solve(problem);
        assert_eq!(execute(req).unwrap()["certificate"], json!(c));
        assert!(discover(problem, 0).certificate.is_none());
        let mut bad = json!(c);
        match key {
            "moments" => bad["answer"]["example"]["a"] = json!("0"),
            "square_forms" => bad["composition"]["plan"] = json!("moments"),
            "symmetric_vertex" => bad["answer"]["example"]["b"] = json!("3"),
            "radical_pairs" => bad["answer"]["pairs"][1][1] = json!("0"),
            "cancellation" => bad["answer"]["values"][0] = json!("99"),
            "shared_quadratic" => bad["projection"]["quadratic"]["square"] = json!("1"),
            "unit_fractions" | "power_caps" => bad["answer"]["count"] = json!("0"),
            "section" => bad["answer"]["identity"] = Value::Null,
            _ => bad["answer"]["value"] = json!("0"),
        }
        let tampered: Certificate = serde_json::from_value(bad).unwrap();
        assert!(!tampered.verify(), "{key}");
        assert!(tampered.lean_source().is_err(), "{key}");
    }
}

#[test]
fn bounded_counts_agree_with_direct_enumeration() {
    for k in 0..=32 {
        let c = solve(&format!(
            "Count 3*a^2+a*b+2*b^2={k} over nonnegative integers"
        ));
        let count = (0..=6)
            .flat_map(|x| (0..=6).map(move |y| (x, y)))
            .filter(|&(x, y)| 3 * x * x + x * y + 2 * y * y == k)
            .count();
        assert_eq!(json!(c.answer)["count"], count.to_string());
    }
    for (m, n) in [(1, 1), (1, 2), (2, 3), (3, 4), (3, 1), (4, 1)] {
        let c = solve(&format!("Count {m}/{n}=1/v+1/u+1/w over positive integers"));
        // Unsorted exhaustive control. In these cases the least denominator
        // is at most 6 and the least positive remainder is 1/6.
        let mut count = 0;
        for a in 1..=42 {
            for b in 1..=42 {
                for c in 1..=42 {
                    count += usize::from(n * (a * b + b * c + c * a) == m * a * b * c);
                }
            }
        }
        assert_eq!(json!(c.answer)["count"], count.to_string());
    }
}

#[test]
fn branch_signs_and_domain_are_binding() {
    for problem in [
        "Determine 1/a+1/b+1/c given a+b+c=3; a^2+b^2+c^2=5; a^3+b^3+c^3=9 over the reals",
        "Model real a,b; a^2+b^2=25; a*b=12; find (a+b)^3",
        "Model real a,b; a^2+b^2=2; a*b=5; find (a+b)^6",
        "Model real a,b; a^2+a*b+b^2=1; a>0; minimum a",
        "Count x*y+x^2=0 over nonnegative integers",
        "Count x^2-y^2=0 over nonnegative integers",
        "Count 1/u+1/v+1/w=1/100000 over positive integers",
    ] {
        assert!(
            discover(problem, DEFAULT_BUDGET).certificate.is_none(),
            "{problem}"
        )
    }
    for k in 1i64..=6 {
        let problem = format!(
            "Model real a,b; a^2+b^2={}; a*b={}; find (a-b)^4",
            k * k + 4,
            k * 2
        );
        let c = solve(&problem);
        assert_eq!(json!(c.answer)["value"], (k - 2).pow(4).to_string());
    }
}

#[test]
fn shared_terms_cancel_without_losing_either_branch() {
    // The differences impose x = y = z+4. With x = t+2 the
    // remaining equation is 10t² = 10k².
    for k in 1..=12 {
        let v = 40 + 10 * k * k;
        let f = "2*x^2+3*y^2+5*z^2";
        let givens = format!("{f}={v}; {f}+x-y={v}; {f}+x-z-4={v}");
        let d = discover(&format!("Image x*y+z given {givens}"), 1024);
        let c = d.certificate.unwrap();
        assert!(c.verify());
        let values = [-k, k].map(|t| ((t + 2) * (t + 2) + t - 2).to_string());
        assert_eq!(json!(c.answer)["values"], json!(values));
        assert!(
            discover(&format!("Determine x*y+z given {givens}"), DEFAULT_BUDGET)
                .certificate
                .is_none()
        );
    }
}

#[test]
fn scaled_identity_keeps_the_rational_certificate() {
    let spec = api::specification("construct").unwrap();
    let problem = spec["cancellation_example"]["problem"].as_str().unwrap();
    let c = solve(problem);
    let source = c.lean_source().unwrap();
    let identity = source.lines().find(|s| s.contains("have ident :")).unwrap();
    assert!(!identity.contains('/'));
    assert!(c
        .projection
        .as_ref()
        .unwrap()
        .multipliers
        .iter()
        .flatten()
        .any(|(_, k)| k.contains('/')));
}
