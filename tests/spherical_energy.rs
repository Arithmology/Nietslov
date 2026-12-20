use nietslov::{
    api,
    goal::{discover, Answer, Resources},
};
#[test]
fn replay_binds_every_edge_exponent_and_budget() {
    let q = &api::specification("construct").unwrap()["energy_example"];
    let p = q["problem"].as_str().unwrap();
    let r = discover(p, 500000);
    let c = r.certificate.unwrap();
    assert!(matches!(&c.answer,Answer::GramExtremum{value,..} if value=="3+1/sqrt(8)+3/sqrt(6)"));
    assert!(c
        .verify_with_resources(Resources::with_work(r.work))
        .unwrap());
    assert!(c
        .verify_with_resources(Resources::with_work(r.work - 1))
        .is_err());
    let short = discover(p, r.work - 1);
    assert!(short.certificate.is_none() && short.reason.as_deref() == Some("budget exhausted"));
    assert!(c.lean_source().is_err());
    for edit in 0..3 {
        let mut bad = c.clone();
        let Answer::GramExtremum { value, gram } = &mut bad.answer else {
            unreachable!()
        };
        match edit {
            0 => *value = "0".into(),
            1 => gram[0][0] = "0".into(),
            _ => gram.pop().map(drop).unwrap(),
        }
        assert!(!bad.verify());
    }
    let parts = p.split("; ").collect::<Vec<_>>();
    for bad in [
        p.replace("u0^2", "u0^3"),
        p.replace("u0^2", "u1^2"),
        p.replace("nonnegative ", "real "),
        p.replace("; minimum ", "; u0>10; minimum "),
        p.replace("u0+", "u0^2+"),
        p.replace(&format!("; {}", parts[2]), ""),
        p.replace("=2;", "=3;").replacen("=3;", "=2;", 1),
    ] {
        assert_ne!(p, bad);
        let mut altered = c.clone();
        altered.problem = bad.clone();
        assert!(!altered.verify(), "{bad}");
        assert!(discover(&bad, 500000).certificate.is_none(), "{bad}");
    }
}
