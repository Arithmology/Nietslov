use nietslov::goal::{discover, Answer, BoundIdentity, Resources, DEFAULT_BUDGET};

const Q: &str = "Model real a,b,x,y; minimum (a*x-4)^2+(a*y+3)^2+(b*x-6)^2+(b*y-8)^2";

#[test]
fn an_attained_loss_can_still_be_suboptimal() {
    let r = discover(Q, DEFAULT_BUDGET);
    let mut c = r.certificate.unwrap();
    assert!(
        matches!(&c.answer,Answer::Extremum{value,identity:Some(BoundIdentity::RankFit{..}),..}if value=="25")
    );
    assert!(c
        .verify_with_resources(Resources::with_work(r.work))
        .is_ok());
    assert!(c.verify_with_resources(Resources::with_work(1)).is_err());
    assert!(discover(Q, 1).certificate.is_none());
    if let Answer::Extremum { value, example, .. } = &mut c.answer {
        *value = "100".into();
        for (x, q) in [("a", "1"), ("b", "0"), ("x", "4"), ("y", "-3")] {
            example.insert(x.into(), q.into());
        }
    }
    assert!(!c.verify());
}
#[test]
fn keep_all_product_pairs_and_the_original_domain() {
    let witness = discover(Q, DEFAULT_BUDGET).certificate.unwrap();
    for q in [
        Q.replace("b*y", "b*x"),
        Q.replace("b*y", "x*y"),
        Q.replace("+(b*x-6)^2", ""),
        Q.replace("minimum", "a>0; minimum"),
        Q.replace("minimum", "maximum"),
    ] {
        let mut changed = witness.clone();
        changed.problem = q;
        assert!(!changed.verify())
    }
}

#[test]
fn the_pairing_must_extend_across_the_whole_rectangle() {
    let q =
        "Model real a,b,c,d,e,f,g,h; minimum (a*e+b*f-3)^2+(a*g+b*h)^2+(c*e+d*f)^2+(c*g+d*h-5)^2";
    let c = discover(q, DEFAULT_BUDGET).certificate.unwrap();
    assert!(
        matches!(&c.answer,Answer::Extremum{value,identity:Some(BoundIdentity::RankFit{..}),..}if value=="0")
    );
    let mut changed = c;
    changed.problem = q.replace("c*g+d*h", "c*h+d*g");
    assert!(!changed.verify());
    assert!(!matches!(
        discover(&changed.problem, DEFAULT_BUDGET)
            .certificate
            .map(|v| v.answer),
        Some(Answer::Extremum {
            identity: Some(BoundIdentity::RankFit { .. }),
            ..
        })
    ));
}
