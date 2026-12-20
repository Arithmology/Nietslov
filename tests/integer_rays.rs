use nietslov::goal::{discover, Answer, BoundIdentity, DEFAULT_BUDGET};

#[test]
fn filters_scaling_lifting_and_replay() {
    for (p, want) in [
        (
            "Model natural x,y; y>=2; 89*x^2-84*y^2=20; minimum x+y",
            "4",
        ),
        (
            "Model natural y,x; 3*(x^2-15*y^2)=3; y>1; maximum 5-2*y",
            "-11",
        ),
        (
            "Model natural x,y; y>0; x^8-65535*y^2=1; minimum x+2*y",
            "6",
        ),
        ("Model natural a,b; a>0; b>0; a^2+1=5*b^2; minimum a*b", "2"),
    ] {
        let r = discover(p, DEFAULT_BUDGET);
        let mut c = r.certificate.unwrap();
        assert!(c.verify());
        assert!(discover(p, r.work - 1).certificate.is_none());
        let Answer::Extremum {
            value,
            identity: Some(BoundIdentity::Mediants),
            example,
            ..
        } = &mut c.answer
        else {
            panic!("{:?}", c.answer)
        };
        assert_eq!(value, want);
        *example.values_mut().next().unwrap() = "0".into();
        assert!(!c.verify());
    }
}

#[test]
fn no_relaxation_of_domain_norm_or_objective() {
    let p = "Model natural a,b; a>0; b>0; a^2+1=5*b^2; minimum a*b";
    let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    for changed in [
        p.replace("natural", "real"),
        p.replace("a^2+1", "a^2+3"),
        p.replace("minimum", "maximum"),
        p.replace("minimum", "b>1; minimum"),
        p.replace("a*b", "a-b"),
        p.replace("a^2+1", "a^2+a*b+1"),
    ] {
        let mut fake = c.clone();
        fake.problem = changed;
        assert!(!fake.verify());
    }
}
