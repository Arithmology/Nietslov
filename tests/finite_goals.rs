use nietslov::{
    execute,
    goal::{discover, Answer, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

#[test]
fn the_domain_changes_what_can_be_known() {
    let q = "Determine r*s given r+s=1";
    assert!(discover(q, DEFAULT_BUDGET).certificate.is_none());
    let integer = format!("{q} over nonnegative integers");
    let d = discover(&integer, DEFAULT_BUDGET);
    assert_eq!(d.trials.len(), 2);
    let mut c = d.certificate.unwrap();
    assert!(c.verify());
    assert_eq!(json!(c.answer)["value"], "0");
    c.problem = q.into();
    assert!(!c.verify());
    assert!(discover(&integer, d.work - 1).certificate.is_none());
    assert!(discover(&integer, d.work).certificate.is_some());
}

#[test]
fn bounds_and_complete_enumerations_must_be_justified() {
    for s in [
        "Count u-v=11 over nonnegative integers",
        "Count u*v=0 over nonnegative integers",
        "Determine r*s given r+s=2 over nonnegative integers",
        "Determine q given q=6 over 0..5",
        "Count m+n=2",
        "Count 1/h=1 over 0..3",
        "Count t=1 over 0..2.5",
        "Solve u=u over 0..256",
    ] {
        assert!(discover(s, DEFAULT_BUDGET).certificate.is_none(), "{s}");
    }
    let primes = discover("Count u*v=19 over nonnegative integers", DEFAULT_BUDGET);
    assert_eq!(json!(primes.certificate.unwrap().answer)["count"], "2");
    let req = json!({"operation":"construct","problem":"Solve 5h+7k=70 over nonnegative integers"});
    let d = execute(&req).unwrap();
    assert_eq!(d["answer"]["points"], json!([[0, 10], [7, 5], [14, 0]]));
    assert_eq!(d["trials"][0]["index"]["bounds"], json!([14, 10]));
    let mut cert = d["certificate"].clone();
    cert["answer"]["points"].as_array_mut().unwrap().remove(0);
    assert_eq!(
        execute(&json!({"operation":"verify","certificate":cert})).unwrap()["valid"],
        false
    );
}

#[test]
fn inferred_boxes_agree_with_complete_independent_enumeration() {
    for a in 1..=4 {
        for b in 1..=4 {
            for c in 0..=11 {
                let q = format!("Solve {a}u+{b}v={c} over nonnegative integers");
                let d = discover(&q, DEFAULT_BUDGET);
                let mut expected = vec![];
                for u in 0..=c {
                    for v in 0..=c {
                        if a * u + b * v == c {
                            expected.push(vec![u, v]);
                        }
                    }
                }
                assert_eq!(
                    d.certificate.unwrap().answer,
                    Answer::Points {
                        variables: vec!["u".into(), "v".into()],
                        points: expected
                    }
                );
            }
        }
    }
}

#[test]
fn large_count_stays_compressed() {
    let q = "Count u=u; v=v over 0..65535";
    let d = discover(q, DEFAULT_BUDGET);
    assert_eq!(json!(d.certificate.unwrap().answer)["count"], "4294967296");
    assert_eq!(d.work, 1);
}

#[test]
fn only_forced_integer_axes_can_shrink_the_counting_proof() {
    for (q, reduced) in [
        ("Count 3*a+b=21; c=2*a+1; d=c-b over 0..16", true),
        ("Count x+y=4; y-z=8; w=x+y over 0..12", true),
        ("Count 2*x+3*y=9; 5*z+2*w=11 over 0..12", false),
        ("Count x+y=4 over 0..4", false),
        ("Count x*y=6; z=x+y; w=y over 0..12", false),
    ] {
        let mut c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        let source = c.lean_source().unwrap();
        assert_eq!(source.contains("output = compact"), reduced, "{q}");
        assert!(source.contains("output.length = "));
        c.answer = Answer::Count {
            count: "999999".into(),
        };
        assert!(!c.verify());
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_rechecks_bounds_and_original_constraints() {
    for q in [
        "Count 3*a+b=21; c=2*a+1; d=c-b over 0..16",
        "Count 2*x+y=8; z=x+y; 2*w+v=12 over 0..10",
        "Count x+y=4; y-z=8; w=x+y over 0..12",
        "Count 5h+7k=70 over nonnegative integers",
        "Solve u^2+v^2=25 over 0..7",
        "Determine r*s given r+s=1 over nonnegative integers",
        "Count u+v=5; u*v=6 over nonnegative integers",
    ] {
        let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
        assert!(lean::verify_goal(&c).unwrap());
    }
}

#[test]
fn quadratic_sections_count_distinct_in_range_roots_on_any_axis() {
    for q in [
        "Count 2*x^2-y*x+z=0 over 0..26",
        "Count 0=2*x^2-y*x+z over 0..26",
    ] {
        let d = discover(q, DEFAULT_BUDGET);
        assert!(discover(q, d.work - 1).certificate.is_none());
        let mut c = d.certificate.unwrap();
        assert_eq!(json!(c.answer)["count"], "114");
        assert!(c.verify());
        c.answer = Answer::Count {
            count: "115".to_owned(),
        };
        assert!(!c.verify());
    }
}
