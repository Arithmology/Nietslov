use nietslov::{
    api, execute,
    goal::{discover, Answer, BoundIdentity, Certificate, DEFAULT_BUDGET},
    Rational,
};
use serde_json::json;

fn prove(p: &str, expected: &str, theorem: bool) -> Certificate {
    let d = discover(p, DEFAULT_BUDGET);
    let c = d.certificate.unwrap();
    assert!(matches!(&c.answer, Answer::Extremum {value,
        identity: Some(BoundIdentity::RatioSum {shapiro}),..}
        if value == expected && *shapiro == theorem));
    assert!(c.verify());
    assert!(c.lean_source().is_err());
    assert!(discover(p, d.work - 1).certificate.is_none());
    c
}

#[test]
fn scaled_ratios_and_independent_components() {
    let q = &api::specification("construct").unwrap()["ratio_sum_example"];
    let p = q["problem"].as_str().unwrap();
    let c = prove(p, "9/2", false);
    assert_eq!(json!(c), execute(q).unwrap()["certificate"]);
    let both = p
        .replace("positive ", "positive u,v,f,g,")
        .replace("minimum ", "f*v=u; 2*g*u=v; minimum 4+f+g+g+");
    prove(&both, "21/2", false);
    for changed in [
        p.replace("positive", "nonnegative"),
        p.replace("3*s", "s"),
        p.replace("2*r", "2*s"),
        p.replace("c+b", "b+b"),
        p.replace("3*c", "3*b"),
        p.replace("3*c=", "3*c>"),
        p.replace("c+b", "b+r"),
        p.replace("minimum", "maximum"),
    ] {
        let mut bad = c.clone();
        bad.problem = changed;
        assert!(!bad.verify());
    }
}

fn cycle(n: usize, step: usize) -> String {
    let names = (0..n)
        .map(|i| format!("b{i},q{i}"))
        .collect::<Vec<_>>()
        .join(",");
    let rows = (0..n)
        .rev()
        .map(|i| format!("q{i}*(b{}+b{})=b{i}", (i + step) % n, (i + 1) % n))
        .collect::<Vec<_>>()
        .join("; ");
    let target = (0..n)
        .map(|i| format!("q{i}"))
        .collect::<Vec<_>>()
        .join("+");
    format!("Model positive {names}; {rows}; minimum {target}")
}

#[test]
fn recover_an_order_and_check_the_theorem_range() {
    let mut c = prove(&cycle(9, 2), "9/2", true);
    prove(&cycle(12, 2), "6", true);
    prove(&cycle(23, 2), "23/2", true);
    let mut bad = c.clone();
    if let Answer::Extremum { example, .. } = &mut bad.answer {
        example.insert("q1".to_string(), "1".into());
    }
    assert!(!bad.verify());
    bad = c.clone();
    if let Answer::Extremum { identity, .. } = &mut bad.answer {
        *identity = Some(BoundIdentity::RatioSum { shapiro: false });
    }
    assert!(!bad.verify());
    // This graph is still regular and has the same equal point.
    c.problem = cycle(9, 3);
    assert!(!c.verify());
    assert!(discover(&c.problem, DEFAULT_BUDGET).certificate.is_none());
    // Exact positive counterexamples found by independent coordinate descent.
    for xs in [
        &[
            858, 55, 861, 109, 809, 117, 758, 82, 736, 34, 755, 1, 805, 1,
        ][..],
        &[
            483, 278, 472, 165, 483, 69, 535, 1, 634, 1, 744, 1, 874, 1, 1018, 136, 1059, 340, 938,
            466, 752, 511, 569, 507, 413,
        ],
    ] {
        let n = xs.len();
        let sum: Rational = (0..n)
            .map(|i| Rational::new(xs[i].into(), (xs[(i + 1) % n] + xs[(i + 2) % n]).into()))
            .sum();
        assert!(sum < Rational::new(n.into(), 2.into()));
        assert!(discover(&cycle(n, 2), DEFAULT_BUDGET).certificate.is_none());
    }
}
