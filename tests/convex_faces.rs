use nietslov::goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET};

const Q: &str = "Model real u,v; u+2*v>=8; u<=1; minimum u^2+v^2";

#[test]
fn replay_uses_the_submitted_face_and_checks_the_signed_multipliers() {
    let d = discover(Q, DEFAULT_BUDGET);
    let mut c = d.certificate.unwrap();
    assert!(
        matches!(&c.answer, Answer::Extremum { value, identity: Some(BoundIdentity::Tangent), weights,.. }
        if value == "53/4" && weights == &[(0,"7/2".into()),(1,"3/2".into())])
    );
    // Reversing the active set preserves its proof. Searching again would
    // reproduce the original order.
    if let Answer::Extremum { weights, .. } = &mut c.answer {
        weights.reverse();
    }
    assert!(c
        .verify_with_resources(Resources::with_work(d.work))
        .is_ok());
    assert!(c.verify_with_resources(Resources::with_work(1)).is_err());
    assert!(discover(Q, 1).certificate.is_none());
    for i in 0..5 {
        let mut bad = c.clone();
        if let Answer::Extremum {
            weights, example, ..
        } = &mut bad.answer
        {
            match i {
                0 => weights[0].0 = usize::MAX,
                1 => weights[0].1 = "0".into(),
                2 => weights.clear(),
                3 => weights[0].0 = weights[1].0,
                _ => {
                    example.insert("v".into(), "4".into());
                }
            }
        }
        assert!(!bad.verify());
    }
}

#[test]
fn stationarity_on_the_wrong_side_is_insufficient() {
    let mut c = discover(Q, DEFAULT_BUDGET).certificate.unwrap();
    // Same wall and point, but reversing this inequality admits the
    // shorter vector (8/5,16/5). The wall multiplier would be negative.
    c.problem = Q.replace("u<=1", "u>=1");
    if let Answer::Extremum { weights, .. } = &mut c.answer {
        weights[1].1 = "-3/2".into();
    }
    assert!(!c.verify());
    for p in [
        Q.replace("u<=1", "u<1"),
        Q.replace("u<=1", "u^2<=1"),
        Q.replace("u^2+v^2", "u^2+v^2+4*u*v"),
    ] {
        let mut changed = c.clone();
        changed.problem = p;
        if let Answer::Extremum { weights, .. } = &mut changed.answer {
            weights[1].1 = "3/2".into();
        }
        assert!(!changed.verify());
    }
}

#[test]
fn a_single_square_preserves_the_existing_projection_budget() {
    // One curvature direction cannot define a definite form in three variables.
    let p = "Model nonnegative u,v,w; u+v+w=5; minimum 3*(u+v+w)^2";
    let c = discover(p, 1_579).certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Extremum {value,identity:None,..} if value=="75"));
    assert!(c.verify());
}
