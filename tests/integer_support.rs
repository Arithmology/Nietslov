use nietslov::goal::{discover, Answer, BoundIdentity as Id, ProjectionBound, DEFAULT_BUDGET};

#[test]
fn check_both_intermediate_roots_even_if_only_one_lifts() {
    let p = "Model natural x,y; 4*(2*x)*(2*x+1)*(4*x+1)=6*y^2; maximum x+y";
    let mut c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    for q in [
        p.replace("4*x+1", "4*x+2"),
        p.replace("6*y", "5*y"),
        p.replace("y^2", "y^3"),
        p.replace("maximum", "x<5; maximum"),
        p.replace("natural", "real"),
    ] {
        let mut bad = c.clone();
        bad.problem = q;
        assert!(!bad.verify())
    }
    let Answer::Extremum {
        value,
        identity:
            Some(Id::CompleteProjection {
                rule: ProjectionBound::SquareSum,
                second,
                ..
            }),
        ..
    } = &mut c.answer
    else {
        panic!()
    };
    assert_eq!(value, "152");
    *second = None;
    assert!(!c.verify());
}

#[test]
fn a_zero_support_requires_both_exclusion_and_attainment() {
    let p = "Model natural a,b,c; a>0; a^4+b^4=c^2; maximum b";
    let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    assert!(
        matches!(&c.answer,Answer::Extremum{value,identity:Some(Id::Support{fourth_powers:true}),..} if value=="0")
    );
    assert!(c.verify());
    for changed in [
        p.replace("a>0; ", ""),
        p.replace("b^4", "8*b^4"),
        p.replace("a^4", "a^2"),
        p.replace("natural", "real"),
        p.replace("maximum", "b>0; maximum"),
        p.replace("c^2", "2*c^2"),
    ] {
        let mut bad = c.clone();
        bad.problem = changed;
        assert!(!bad.verify());
    }
    let direct = discover("Model natural x,y; x*y=0; maximum 5*x*y", DEFAULT_BUDGET)
        .certificate
        .unwrap();
    assert!(direct.verify());
}
