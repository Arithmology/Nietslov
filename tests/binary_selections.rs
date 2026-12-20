use nietslov::goal::{discover, Answer, Certificate, Resources, DEFAULT_BUDGET};

fn check(p: &str, value: u32) -> Certificate {
    let c = discover(p, DEFAULT_BUDGET).certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Value{value:v} if *v==value.to_string()));
    assert!(c.verify());
    c
}

#[test]
fn product_capacity_requires_the_actual_pairs() {
    let p = "Space x0,x1,x2,x3,x4,x5,x6,x7,x8,x9,x10,x11,x12,x13,x14 in 0..1; where \
        x0*x5+x1*x6+x2*x7+x3*x8+x4*x9<=1 & x0*x10+x1*x11+x2*x12+x3*x13+x4*x14<=1 & \
        x5*x10+x6*x11+x7*x12+x8*x13+x9*x14<=1; maximum \
        x0+x1+x2+x3+x4+x5+x6+x7+x8+x9+x10+x11+x12+x13+x14";
    let c = check(p, 8);
    let mut tiny = Resources::with_work(DEFAULT_BUDGET);
    tiny.table_bytes = 1;
    assert!(c.verify_with_resources(tiny).is_err());
    check(&p.replace("<=1", "<2"), 8);
    for (q, v) in [
        (p.replace("x0*x5", "x0*x1"), 9),
        (p.replace("x0*x5", "x1*x6"), 9),
        (p.replace("<=1", "<=2"), 10),
        (p.replace("; maximum", " & x0+x1+x2+x3+x4=1; maximum"), 7),
    ] {
        check(&q, v);
        let mut bad = c.clone();
        bad.problem = q;
        assert!(!bad.verify());
    }
}

#[test]
fn an_unmet_requirement_must_survive_branching() {
    let names = (0..15).map(|i| format!("v{i}")).collect::<Vec<_>>();
    let edges = (0..14)
        .map(|i| format!("1>=v{i}+v{}", i + 1))
        .collect::<Vec<_>>()
        .join(" & ");
    let p = format!(
        "Space {} in 0..1; where {edges} & 0<v0+v1; maximum {}",
        names.join(","),
        names.join("+")
    );
    let mut c = check(&p, 8);
    for cond in ["v0+v14<=1", "v1+v3>=1", "v3+v5=1"] {
        c.problem = p.replace("; maximum", &format!(" & {cond}; maximum"));
        check(&c.problem, 7);
        assert!(!c.verify());
    }
    let q = p.replace("; maximum", " & v1>=1 & v2>=1; maximum");
    assert!(discover(&q, DEFAULT_BUDGET).certificate.is_none());
}
