use nietslov::goal::{discover, discover_with_resources, Answer, Resources, DEFAULT_BUDGET};

const PAIR: &str =
    "Space z0,z1,z2,z3,z4,z5,z6,z7,z8,z9,z10,z11,z12,z13,z14,z15,z16,z17 in 0..1; where \
    z0+z1+z2=1 & z3+z4+z5=1 & z6+z7+z8=1 & z9+z10+z11=1 & z12+z13+z14=1 & z15+z16+z17=1 & \
    z0*z9+z1*z12+z2*z15=z9*z0+z10*z3+z11*z6 & z0*z10+z1*z13+z2*z16=z9*z1+z10*z4+z11*z7 & \
    z0*z11+z1*z14+z2*z17=z9*z2+z10*z5+z11*z8; count";
fn small() -> Resources {
    Resources {
        table_bytes: 8192,
        ..Resources::default()
    }
}

#[test]
fn propagate_each_direction_and_implicit_zero() {
    let c = discover_with_resources(PAIR, small()).certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Count{count} if count=="297"));
    for (p, n) in [
        (PAIR.replace("z0*z9+", ""), "216"),
        (PAIR.replace("z9*z0+", ""), "216"),
        (PAIR.replace("z0*z9", "z0*z1"), "216"),
        (PAIR.replace("z0*z9", "z0*z0"), "243"),
        (PAIR.replace("z0*z9", "z9*z0"), "297"),
    ] {
        let d = discover_with_resources(&p, small()).certificate.unwrap();
        assert!(matches!(&d.answer,Answer::Count{count} if count==n));
        assert_eq!(
            d.answer,
            discover(&p, DEFAULT_BUDGET).certificate.unwrap().answer
        );
        let mut changed = c.clone();
        changed.problem = p;
        assert_eq!(changed.verify_with_resources(small()), Ok(n == "297"));
    }
}

#[test]
fn a_sum_with_repeated_branches_can_exceed_one() {
    for (p, n) in [
        (PAIR.replace("z1*z12", "z0*z12"), "234"),
        (PAIR.replace("z0*z9", "z1*z12"), "198"),
        (PAIR.replace("z0+z1+z2=1", "z0+z1+z2=2"), "72"),
    ] {
        assert!(discover_with_resources(&p, small()).certificate.is_none());
        let c = discover(&p, DEFAULT_BUDGET).certificate.unwrap();
        assert!(matches!(&c.answer,Answer::Count{count} if count==n));
    }
}
