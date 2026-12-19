use nietslov::{
    api, execute,
    goal::{discover, discover_direct, Answer, Certificate, Resources, DEFAULT_BUDGET},
    lean,
};
use serde_json::json;

const CIRCLE: &str = "Model real x,y; x^2+y^2=25; x>=5; find y";
const THROUGH: &str = "Model real x,y,z,v; x*y>=7; x*y<=7; z=x^2*y^2; v=3*z+2; maximum v";
const MIN: &str = "Model real x,y,z; x*y>=3; x*y<=3; z>=-1; z<=2; minimum x^2*y^2+z";
const MAX: &str = "Model real x,y,z; x*y>=3; x*y<=3; z>=-1; z<=2; maximum 2*x^2*y^2-3*z+1";

fn proved(p: &str, expected: &str) -> Certificate {
    assert!(discover_direct(p, DEFAULT_BUDGET).certificate.is_none());
    let d = discover(p, DEFAULT_BUDGET);
    assert!(d.work <= DEFAULT_BUDGET);
    let c = d.certificate.unwrap();
    assert_eq!(c.problem, p);
    assert_eq!(json!(c.answer)["value"], expected);
    assert!(c
        .verify_with_resources(Resources::with_work(d.work))
        .unwrap());
    assert!(c.verify_with_resources(Resources::with_work(0)).is_err());
    c
}

#[test]
fn follow_dependencies_and_prove_the_original_goal() {
    let c = proved(CIRCLE, "0");
    let r = &c.composition.as_ref().unwrap().reductions[0];
    assert_eq!(r.value, "5");
    assert_eq!(json!(r.terms), json!([[[1, 0], "1"]]));
    assert_eq!(
        proved(THROUGH, "149").composition.unwrap().reductions[0].value,
        "7"
    );
    let b = proved(MIN, "8");
    let steps = &b.composition.as_ref().unwrap().reductions;
    assert_eq!(steps.len(), 2);
    assert!(steps[0].projection.is_none() && steps[1].projection.is_some());
    assert!(b.projection.is_none());
    let spec = api::specification("construct").unwrap();
    for (name, cert) in [("backward_example", c), ("reduced_bound_example", b)] {
        assert_eq!(execute(&spec[name]).unwrap()["certificate"], json!(cert));
    }
    proved(MAX, "22");
    proved(
        "Model real x,y,z; 2*x*y>=6; 2*x*y<=6; z/2>=-1; z<=2; minimum x^2*y^2+z/2",
        "8",
    );
}

#[test]
fn reject_tampered_chains_and_unattained_endpoints() {
    let reject = |mut c: Certificate, edit: fn(&mut Certificate)| {
        edit(&mut c);
        assert!(!c.verify());
        assert!(c.lean_source().is_err());
    };
    let c = proved(MIN, "8");
    reject(c.clone(), |c| {
        c.problem = c.problem.replace("minimum", "maximum")
    });
    reject(c.clone(), |c| {
        c.composition.as_mut().unwrap().reductions.reverse()
    });
    reject(c.clone(), |c| {
        c.composition.as_mut().unwrap().reductions.clear()
    });
    reject(c.clone(), |c| {
        if let Answer::Extremum { weights, .. } = &mut c.answer {
            weights.last_mut().unwrap().1 = "-1".into();
        }
    });
    reject(c, |c| {
        if let Answer::Extremum { example, .. } = &mut c.answer {
            example.insert("z".into(), "0".into());
        }
    });
    reject(proved(THROUGH, "149"), |c| c.projection = None);
    for p in [
        MIN.replace("z>=", "z>"),
        MIN.replace("<=3", "<=2"),
        CIRCLE.replace(">=5", ">=4"),
        CIRCLE.replace(">=5", ">5"),
    ] {
        assert!(discover(&p, DEFAULT_BUDGET).certificate.is_none());
    }
    assert!(discover(MIN, 128).certificate.is_none());
}

#[test]
#[ignore = "requires Lean 4.37.1"]
fn external_replay_uses_only_original_assumptions() {
    for p in [CIRCLE, THROUGH, MIN, MAX] {
        let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
        assert!(lean::verify_goal(&c).unwrap());
    }
}
