use nietslov::goal::{discover, Answer, Certificate, Resources, DEFAULT_BUDGET};

fn check(p: &str, expected: usize) -> Certificate {
    let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    assert!(matches!(&c.answer, Answer::Count {count} if *count==expected.to_string()));
    assert!(c.verify());
    c
}

#[test]
fn verify_every_cut_and_every_additional_condition() {
    let p = "Space e0,e1,e2,e3,e4,e5,e6,e7,e8,e9 in 0..1; where e0+e1+e2+e3+e4+e5+e6+e7+e8+e9=4 & \
        e0+e1+e2+e3>0 & e0+e4+e5+e6>0 & e1+e2+e3+e4+e5+e6>0 & e1+e4+e7+e8>0 & \
        e0+e2+e3+e4+e7+e8>0 & e0+e1+e5+e6+e7+e8>0 & e2+e3+e5+e6+e7+e8>0 & \
        e2+e5+e7+e9>0 & e0+e1+e3+e5+e7+e9>0 & e0+e2+e4+e6+e7+e9>0 & \
        e1+e3+e4+e6+e7+e9>0 & e1+e2+e4+e5+e8+e9>0 & e0+e3+e4+e5+e8+e9>0 & \
        e0+e1+e2+e6+e8+e9>0 & e3+e6+e8+e9>0; count";
    let c = check(p, 125);
    let mut tiny = Resources::with_work(DEFAULT_BUDGET);
    tiny.table_bytes = 1;
    assert!(c.verify_with_resources(tiny).is_err());
    // Deleting one cut admits 15 four-edge graphs on four vertices.
    for (q, n) in [
        (p.replace("e0+e1+e2+e3>0 & ", ""), 140),
        (p.replace("e0+e1+e2+e3>0", "e0+e1+e2+e3=1"), 64),
        (p.replace("e0+e1+e2+e3>0", "e0+e1+e2+e9>0"), 127),
        (p.replace("e0+e1+e2+e3>0", "e0+e1+e2+e2>0"), 109),
        (p.replace("=4", "=5"), 222),
        (p.replace("; count", " & e3=0; count"), 75),
        (p.replace("; count", " & e0+e1+e2+e3=4; count"), 1),
    ] {
        check(&q, n);
        let mut bad = c.clone();
        bad.problem = q;
        assert!(!bad.verify());
    }
}

#[test]
fn a_family_of_the_right_size_can_still_omit_cliques() {
    let p = "Space x0,x1,x2,x3,x4,x5,x6,x7,x8,x9,x10,x11,x12,x13,x14 in 0..1; where x0+x1+x5<3 & \
        x0+x1+x5>0 & x0+x2+x6<3 & x0+x2+x6>0 & x0+x3+x7<3 & x0+x3+x7>0 & x0+x4+x8<3 & \
        x0+x4+x8>0 & x1+x2+x9<3 & x1+x2+x9>0 & x1+x3+x10<3 & x1+x3+x10>0 & \
        x1+x4+x11<3 & x1+x4+x11>0 & x2+x3+x12<3 & x2+x3+x12>0 & x2+x4+x13<3 & \
        x2+x4+x13>0 & x3+x4+x14<3 & x3+x4+x14>0 & x5+x6+x9<3 & x5+x6+x9>0 & \
        x5+x7+x10<3 & x5+x7+x10>0 & x5+x8+x11<3 & x5+x8+x11>0 & x6+x7+x12<3 & \
        x6+x7+x12>0 & x6+x8+x13<3 & x6+x8+x13>0 & x7+x8+x14<3 & x7+x8+x14>0 & \
        x9+x10+x12<3 & x9+x10+x12>0 & x9+x11+x13<3 & x9+x11+x13>0 & x10+x11+x14<3 & \
        x10+x11+x14>0 & x12+x13+x14<3 & x12+x13+x14>0; count";
    let mut c = check(p, 0);
    let missing = p
        .replace("x0+x1+x5<3 & ", "")
        .replace("x12+x13+x14<3 & ", "");
    check(&missing, 34);
    let altered = p
        .replace("x0+x1+x5<3", "x0+x1+x6<3")
        .replace("x12+x13+x14<3", "x11+x13+x14<3");
    check(&altered, 22);
    c.problem = altered;
    assert!(!c.verify());
}
