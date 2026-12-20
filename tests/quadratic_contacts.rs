use nietslov::{
    api,
    goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET},
    lean,
};

fn triangle() -> String {
    api::specification("construct").unwrap()["quadratic_contacts_example"]["problem"]
        .as_str()
        .unwrap()
        .into()
}

#[test]
fn the_contacts_and_the_center_are_independently_checked() {
    let q = triangle();
    let result = discover(&q, DEFAULT_BUDGET);
    let c = result.certificate.unwrap();
    let Answer::Extremum {
        value,
        weights,
        identity: Some(BoundIdentity::Contacts),
        ..
    } = &c.answer
    else {
        panic!()
    };
    assert_eq!(value, "5");
    assert_eq!(weights.len(), 3);
    assert!(c
        .verify_with_resources(Resources::with_work(result.work - 1))
        .unwrap());
    assert!(c.verify_with_resources(Resources::with_work(0)).is_err());
    let short = discover(&q, result.work - 1);
    assert!(short.certificate.is_none() && short.partial.is_none());
    assert_eq!(short.reason.as_deref(), Some("budget exhausted"));
    assert_eq!(
        discover(&q, result.work).certificate.unwrap().answer,
        c.answer
    );
    for edit in 0..11 {
        let mut bad = c.clone();
        let Answer::Extremum {
            value,
            example,
            weights,
            ..
        } = &mut bad.answer
        else {
            panic!()
        };
        match edit {
            0 => *value = "4".into(),
            1 => {
                example.insert("x".into(), "1".into());
            }
            2 => weights[0].0 = usize::MAX,
            3 => {
                weights.pop();
            }
            4 => weights[1].1 = "-5/16".into(),
            5 => weights.swap(1, 2),
            6 => {
                weights[1].1 = "1/16".into();
                weights[2].1 = "9/16".into();
            }
            7 => bad.problem = q.replace("minimum", "maximum"),
            8 => bad.problem = q.replace("minimum", "x>0; minimum"),
            9 => bad.problem = q.replace("y^2<=", "y^2<"),
            _ => bad.problem = q.replace("(x-5)^2", "(x-5)^2+x*y"),
        }
        assert!(!bad.verify(), "{edit}");
        assert!(bad.lean_source().is_err());
    }
}

#[test]
fn a_nonnegative_radius_alone_can_leave_a_second_branch() {
    let q = "Model real x,r; r>=4; (x+2)^2<=(r-4)^2; (x-2)^2<=(r-4)^2; minimum r";
    let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Extremum{value,..} if value=="6"));
    // With r>=2, the center x=0 also works at r=2. A zero second
    // factor is insufficient for the claimed lower bound.
    for floor in ["r>=2", "r>=0", "r<=8"] {
        let mut bad = c.clone();
        bad.problem = q.replace("r>=4", floor);
        assert!(!bad.verify());
        let reply = discover(&bad.problem, DEFAULT_BUDGET);
        assert!(reply.certificate.is_none_or(
            |a| matches!(a.answer, Answer::Extremum{value,..} if value=="2"||value=="0")
        ));
    }
}

#[test]
fn redundant_centers_signed_observations_and_exact_tangency() {
    for p in [
        "Model real t,a,b; t>=1; 2*t^2>=2*((a+3)^2+(2*b-4)^2); t^2>=(a-3)^2+(2*b+4)^2; t^2>=a^2+4*b^2; maximum 6-2*t",
        "Model real b,t,a; t>=0; (a-3)^2+(2*b+4)^2<=t^2; (a-3)^2+(2*b+4)^2<=t^2; t^2>=a^2+6*a+4*b^2-16*b+25; maximum 6-2*t"
    ]{
        let c=discover(p,DEFAULT_BUDGET).certificate.unwrap();
        assert!(c.verify());
        assert!(matches!(c.answer,Answer::Extremum{value,..} if value=="-4"));
    }
}

#[test]
#[ignore = "requires pinned Lean"]
fn lean_checks_the_value_and_every_constraint() {
    for p in [
        triangle().as_str(),
        "Model real x,r; r>=2; r>=1; (x+2)^2<=(r-2)^2; (x-4)^2<=(r-1)^2; minimum r",
    ] {
        let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
        assert!(lean::verify_goal(&c).unwrap());
    }
}
