use nietslov::goal::{discover, Answer, DEFAULT_BUDGET};

fn check(p: &str, expected: u32) {
    let r = discover(p, DEFAULT_BUDGET);
    let mut c = r.certificate.unwrap();
    assert_eq!(
        c.answer,
        Answer::Count {
            count: expected.to_string()
        }
    );
    assert!(c.verify());
    assert!(discover(p, r.work - 1).certificate.is_none());
    c.answer = Answer::Count {
        count: (expected + 1).to_string(),
    };
    assert!(!c.verify());
}

#[test]
fn permutations_and_filters() {
    let p = "Space a,b,c in 1..96; where a^2+b^2+c^2=3*a*b*c; count";
    check(p, 34);
    check(&p.replace("; count", " & a<=b & b<=c; count"), 7);
    check("Space u in 1..5; v in 4..70; w in 1..5; where 42*u*v*w=14*(w*w+v*v+u*u) & (v>w | u=v); count",6);
}

#[test]
fn every_generator_must_be_mandatory() {
    let p = "Space x,y,z in 1..100000; where x^2+y^2+z^2=3*x*y*z; count";
    let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    for changed in [
        p.replace("1..", "0.."),
        p.replace("3*x", "4*x"),
        p.replace("3*x*y*z", "3*x*y*y"),
        p.replace("=3", "<=3"),
        p.replace("; count", " | x=1; count"),
        p.replace("; count", " & x!=y; count"),
        p.replace("x^2+", "2*x^2+"),
    ] {
        let mut fake = c.clone();
        fake.problem = changed;
        assert!(!fake.verify());
    }
}
