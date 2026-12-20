use nietslov::goal::{discover, Answer, Resources, DEFAULT_BUDGET};

#[test]
fn feasible_stationary_points_are_not_global_proofs() {
    let problem = "Model real x,y; x^2+y^2=1; maximum x^2+2*y^2";
    let mut c = discover(problem, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    let Answer::NormalizedExtremum {
        value,
        direction,
        squared_norm,
        ..
    } = &mut c.answer
    else {
        panic!()
    };
    *value = "1".into();
    direction.insert("x".into(), "1".into());
    direction.insert("y".into(), "0".into());
    *squared_norm = "1".into();
    assert!(!c.verify());
    // Zero diagonal with a nonzero off-diagonal cannot be semidefinite.
    c.problem = "Model real x,y; x^2+y^2=1; maximum x^2+x*y".into();
    assert!(!c.verify());
}

#[test]
fn same_section_in_different_coordinates() {
    for s in [
        "Model real a,b,c; a+b=0; a^2+b^2+c^2=2; maximum (3*b*c)^2",
        "Model real c,b,a; 4=2*c^2+2*b^2+2*a^2; 7*a+7*b=0; maximum (3*c*b)^2",
        "Model real u,v,w; v+w=0; 2*u^2+2*(v+w)^2+v^2=2; maximum (3*u*v)^2",
    ] {
        let d = discover(s, DEFAULT_BUDGET);
        let mut c = d.certificate.unwrap();
        assert!(c.verify());
        assert!(c.lean_source().is_err());
        assert!(c.verify_with_resources(Resources::with_work(0)).is_err());
        assert!(discover(s, d.work - 1).certificate.is_none());
        let Answer::NormalizedExtremum {
            value, companion, ..
        } = &mut c.answer
        else {
            panic!()
        };
        assert_eq!(value, "9/2");
        assert!(companion.take().is_some());
        assert!(!c.verify());
    }
}

#[test]
fn preserve_every_constraint_and_the_declared_domain() {
    let mut c = discover("Model real x,y; x^2+y^2=1; maximum 2*x*y", DEFAULT_BUDGET)
        .certificate
        .unwrap();
    for s in [
        "Model real x,y; x^2+y^2=1; x=0; maximum 2*x*y",
        "Model real x,y; x^2+y^2=1; y<0; x>0; maximum 2*x*y",
        "Model integer x,y; x^2+y^2=1; maximum 2*x*y",
        "Model real x,y; x^2+y^2=1; x+y=1; maximum 2*x*y",
        "Model real x,y; x^2+y^2=1; x*y=0; maximum 2*x*y",
        "Model real x,y; x^2+y^2=1; maximum 2*x*y+1",
        "Model real x,y; x^2+y^2=1; minimum 2*x*y",
    ] {
        c.problem = s.to_string();
        assert!(!c.verify(), "{s}");
    }
}

#[test]
fn long_sums_keep_their_final_term_and_the_lowering_budget() {
    let base = "Model real x,y; x^2+y^2=1; maximum ";
    let s = format!("{base}{}-y^2", "(1/3)*x*y+".repeat(60));
    let p = format!("{base}{}(-1)*y^2", "(1/3)*x*y+".repeat(60));
    // Both have an irrational maximum. A dropped tail would return 10.
    for q in [
        s,
        p,
        format!("{base}{}0", "x*y+".repeat(600)),
        format!("{base}{}unknown", "x*y+".repeat(60)),
    ] {
        assert!(discover(&q, DEFAULT_BUDGET).certificate.is_none());
    }
    let q = format!("{base}{}(2/3)*x*y", "(1/3)*x*y+".repeat(60));
    let c = discover(&q, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    assert!(matches!(c.answer,Answer::NormalizedExtremum{value,..} if value=="31/3"));
}
