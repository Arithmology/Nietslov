use nietslov::{
    api, execute,
    goal::{discover_with_resources as solve, Answer, Certificate, Resources, DEFAULT_BUDGET},
};
use serde_json::json;

fn prove(p: &str, v: &str) -> Certificate {
    let limits = Resources::with_work(DEFAULT_BUDGET);
    let d = solve(p, limits);
    let c = d.certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Extremum{value,..} if value==v));
    assert!(c
        .verify_with_resources(Resources::with_work(d.work))
        .unwrap());
    assert!(c.lean_source().is_err());
    c
}

#[test]
fn determinant_checks_domain_orientation_and_attainment() {
    let q = &api::specification("construct").unwrap()["determinant_extremum_example"];
    let p = q["problem"].as_str().unwrap();
    let c = prove(p, "3");
    assert_eq!(json!(c), execute(q).unwrap()["certificate"]);
    prove(&p.replace("maximum", "minimum"), "-3");
    prove(&p.replace("0..1", "[-1,1]"), "16");
    prove(&p.replace("[t0,t1,t2,t3]", "[t2,t0,t1,t3]"), "3");
    for problem in [
        p.replace("maximum", "minimum"),
        p.replace("maximum", "where t0=0; maximum"),
        p.replace("[t0,t1", "[t1,t1"),
        p.replace("0..1", "0..2"),
    ] {
        let mut bad = c.clone();
        bad.problem = problem;
        assert!(!bad.verify());
    }
    let mut bad = c.clone();
    if let Answer::Extremum { example, value, .. } = &mut bad.answer {
        // Identity is a feasible, full-rank matrix but is not maximal.
        for i in 0..16 {
            example.insert(format!("t{i}"), usize::from(i % 5 == 0).to_string());
        }
        *value = "1".into();
    }
    assert!(!bad.verify());
    let small = Resources {
        table_bytes: 0,
        ..Resources::with_work(DEFAULT_BUDGET)
    };
    assert_eq!(
        bad.verify_with_resources(small).unwrap_err(),
        "table budget exhausted"
    );
    let mut old = c;
    old.answer = Answer::Value { value: "3".into() };
    assert!(old.verify());
}

#[test]
fn short_search_preserves_only_the_available_evidence() {
    let q = &api::specification("construct").unwrap()["determinant_extremum_example"];
    let p = q["problem"].as_str().unwrap();
    let limits = Resources::with_work(DEFAULT_BUDGET);
    let full = solve(p, limits);
    let mut small = limits;
    small.table_bytes = 0;
    let short = solve(p, small);
    assert_eq!(short.reason.as_deref(), Some("table budget exhausted"));
    assert!(short.certificate.is_none());
    assert!(short.partial.unwrap().verify(DEFAULT_BUDGET).unwrap());
    let c = full.certificate.unwrap();
    // The next normalized value already exceeds Hadamard here, so
    // excluding it needs work but no table of candidate prefixes.
    assert!(c.verify_with_resources(small).unwrap());
    assert!(c.verify_with_resources(Resources::with_work(0)).is_err());
    let tight = Resources {
        table_bytes: full.resources.unwrap().peak_table_bytes,
        work: full.work,
        ..limits
    };
    assert_eq!(solve(p, tight).certificate.unwrap().answer, c.answer);
    for one_less in [
        Resources {
            work: tight.work - 1,
            ..tight
        },
        Resources {
            table_bytes: tight.table_bytes - 1,
            ..tight
        },
    ] {
        assert!(solve(p, one_less).certificate.is_none());
    }
}
