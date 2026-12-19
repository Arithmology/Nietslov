use nietslov::{
    api, execute,
    goal::{discover, discover_with_resources, Answer, BoundDirection, BoundIdentity, Resources},
    lean,
};
use serde_json::json;

const RECIP: &str = "Count 1/a+1/b+1/c+1/d+1/e+1/f=1 over positive integers";
const VARIABLE: &str = "Model real a,b,c,d,e; a>0; b>0; c>0; d>0; a+b+c+d+e>0; find a+b+c+d+e";
const CONTROL: &str = "Model real x,y; x^2+y^2=41; x*y=20; x>0; minimum x^3+y^3";

#[test]
fn reciprocal_sections_recover_multiplicity_and_follow_resources() {
    let mut budget = Resources::with_work(20_000_000);
    budget.workers = std::num::NonZeroUsize::new(1);
    let d = discover_with_resources(RECIP, budget);
    assert!(d.resources.unwrap().peak_table_bytes > 0);
    let c = d.certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Count{count} if count=="2025462"));
    assert!(c.verify_with_resources(budget).unwrap());
    assert!(c.lean_source().is_err());
    let mut changed = c.clone();
    changed.answer = Answer::Count { count: "0".into() };
    assert!(!changed.verify_with_resources(budget).unwrap());
    let mut short = budget;
    short.work = d.work - 1;
    assert!(c.verify_with_resources(short).is_err());
    assert!(discover_with_resources(RECIP, short).certificate.is_none());
    budget.table_bytes = 0;
    for workers in [1, 3] {
        budget.workers = std::num::NonZeroUsize::new(workers);
        let direct = discover_with_resources(RECIP, budget);
        assert_eq!(direct.resources.unwrap().peak_table_bytes, 0);
        assert_eq!(direct.certificate.unwrap().answer, c.answer);
    }
    for p in [
        "Count 1/x+1/x+1/y+1/z=1 over positive integers",
        "Count 1/x+1/y+1/z+1/w=1; x=1 over positive integers",
    ] {
        assert!(discover(p, 2000).certificate.is_none());
    }
}

#[test]
fn broader_observations_and_failed_constant_proofs() {
    let r = discover(VARIABLE, 200_000).reduction_search.unwrap();
    assert!(r.samples > 8 && r.candidates > 16 && r.counterexample.is_some());
    let wide="Model real a,b,c,d,e,f,g,h,j; a>0; b>0; c>0; d>0; a+b+c+d+e+f+g+h+j>=0; find a+b+c+d+e+f+g+h+j";
    assert!(discover(wide, 200_000).reduction_search.unwrap().candidates > 16);
    for mode in ["minimum", "maximum"] {
        let text = CONTROL.replace("minimum", mode);
        let c = discover(&text, 200_000).certificate.unwrap();
        assert!(c.verify());
        assert!(
            matches!(&c.answer,Answer::Extremum{identity:Some(BoundIdentity::Constant),value,..} if value=="189")
        );
        let mut bad = c.clone();
        bad.problem = text.replace("x>0", "x!=0");
        assert!(!bad.verify());
        assert!(discover(&bad.problem, 200_000).certificate.is_none());
    }
}

#[test]
#[ignore = "requires Lean 4.37.1"]
fn constant_proofs_cover_both_directions() {
    for mode in ["minimum", "maximum"] {
        let c = discover(&CONTROL.replace("minimum", mode), 200_000)
            .certificate
            .unwrap();
        assert!(lean::verify_goal(&c).unwrap());
    }
}

#[test]
fn partial_bounds_never_impersonate_answers() {
    let p = "Space a,b,c,d,e,f,g,h,j in [-1,1]; minimum (a*b+c*d+e*f)^2+(g*h+j)^2";
    let d = discover(p, 128);
    assert!(d.certificate.is_none());
    let mut b = d.partial.unwrap();
    assert!(b.verify(128).unwrap());
    assert!(b.verify(0).is_err());
    let request = json!({"operation":"verify","certificate":b});
    assert_eq!(execute(&request).unwrap()["scope"], "bound");
    b.direction = BoundDirection::Upper;
    assert!(!b.verify(128).unwrap());
    b.direction = BoundDirection::Lower;
    b.problem = p.replace("[-1,1]", "[0,1]");
    assert!(!b.verify(128).unwrap());
    b.problem = p.into();
    b.steps.reverse();
    assert!(!b.verify(128).unwrap());
}

#[test]
fn asymmetric_terms_and_wrong_attainment_are_rejected() {
    let spec = api::specification("construct").unwrap();
    for field in ["capacity_example", "spectral_example"] {
        let v = execute(&spec[field]).unwrap();
        let mut c: nietslov::goal::Certificate =
            serde_json::from_value(v["certificate"].clone()).unwrap();
        assert!(c.verify());
        if let Answer::Extremum { example, .. } = &mut c.answer {
            *example.values_mut().next().unwrap() = "123".into();
        } else {
            panic!("missing extremum");
        }
        assert!(!c.verify());
        let mut bad = spec[field].clone();
        bad["problem"] = json!(format!("{}+1", bad["problem"].as_str().unwrap()));
        assert!(execute(&bad).unwrap()["certificate"].is_null());
    }
}
