use nietslov::{
    api, execute,
    goal::{
        discover, Answer, BoundIdentity, Certificate, ProjectionBound as Rule, Resources,
        DEFAULT_BUDGET,
    },
};
use serde_json::json;

fn prove(p: &str, expected: &str, kind: Rule) -> Certificate {
    let d = discover(p, DEFAULT_BUDGET);
    let c = d.certificate.unwrap();
    assert!(matches!(&c.answer, Answer::Extremum {value,
        identity: Some(BoundIdentity::CompleteProjection {rule,..}),..}
        if value == expected && *rule == kind));
    assert!(c.verify_with_resources(Resources::with_work(256)).unwrap());
    assert!(c.verify_with_resources(Resources::with_work(0)).is_err());
    assert!(c.lean_source().is_err());
    assert!(discover(p, d.work - 1).certificate.is_none());
    c
}

#[test]
fn positive_roots_are_not_the_entire_natural_domain() {
    let q = &api::specification("construct").unwrap()["complete_projection_example"];
    let p = q["problem"].as_str().unwrap();
    let c = prove(p, "76", Rule::SignChanges);
    assert_eq!(json!(c), execute(q).unwrap()["certificate"]);
    prove(
        "Model natural x,y; x*(x^3-27)*(x^3-125)=0; y=x^2+2; minimum y+x",
        "2",
        Rule::SignChanges,
    );
    prove(
        "Model natural x,y; (x^2-4)*(x^2-9)=0; y=x^2; x>2; minimum y",
        "9",
        Rule::SignChanges,
    );
    for changed in [
        p.replace("natural", "integer"),
        p.replace("x,y", "x,y,z"),
        p.replace("125)", "125)*(x-8)"),
        p.replace("y=x^2+2", "y^2=x^2+2"),
        p.replace("maximum", "minimum"),
    ] {
        let mut bad = c.clone();
        bad.problem = changed;
        assert!(!bad.verify());
    }
}

#[test]
fn completeness_requires_distinct_checked_roots_before_filtering() {
    let p = "Model natural x,y; 3*x^4-2*y^2=1; maximum 4*x+y";
    let c = prove(p, "23", Rule::Quartic);
    prove(&p.replace("maximum", "x<3; maximum"), "5", Rule::Quartic);
    prove(
        "Model natural x,y; 7*x^8-5*y^6=2; maximum x+y",
        "2",
        Rule::Quartic,
    );
    for (rule, axis, first, second) in [
        (Rule::Quartic, 0, 3, None),
        (Rule::Quartic, 0, 3, Some(3)),
        (Rule::Quartic, 0, 2, Some(3)),
        (Rule::Quartic, 1, 1, Some(3)),
        (Rule::SignChanges, 0, 1, Some(3)),
    ] {
        let mut bad = c.clone();
        if let Answer::Extremum { identity, .. } = &mut bad.answer {
            *identity = Some(BoundIdentity::CompleteProjection {
                rule,
                axis,
                first,
                second,
            });
        }
        assert!(!bad.verify());
    }
    // A real solution and a large searched prefix do not prove completeness.
    let one = "Model natural x,y; 5*x^4-4*y^2=1; maximum x";
    assert!(discover(one, 2 * DEFAULT_BUDGET).certificate.is_none());
    let mut bad = c;
    if let Answer::Extremum { example, value, .. } = &mut bad.answer {
        example.insert("x".into(), "1".into());
        example.insert("y".into(), "1".into());
        *value = "5".into();
    }
    assert!(!bad.verify());
}

#[test]
fn shared_scale_and_zero_are_checked_separately() {
    let p = "Model natural d,a,b,c; 6*d+1=a^2; 12*d+1=b^2; 36*d+1=c^2; maximum a+b+c";
    let c = prove(p, "141", Rule::DiophantineTriple);
    prove(
        &p.replace("maximum a+b+c", "minimum a"),
        "1",
        Rule::DiophantineTriple,
    );
    for changed in [
        p.replace("12*d", "10*d"),
        p.replace("36*d", "36*d^2"),
        p.replace("6*d+1=a", "6*d+1=b"),
        p.replace("maximum", "d<=50; maximum"),
    ] {
        let mut bad = c.clone();
        bad.problem = changed;
        assert!(!bad.verify());
    }
}
