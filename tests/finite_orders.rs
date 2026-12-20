use nietslov::{
    api,
    goal::{discover, Answer},
};

fn check(p: &str, x: i64) {
    let d = discover(p, 2_000_000);
    let mut c = d.certificate.unwrap_or_else(|| panic!("{:?}", d.reason));
    assert_eq!(
        c.answer,
        Answer::Value {
            value: x.to_string()
        }
    );
    assert!(c.verify());
    c.answer = Answer::Value {
        value: (x + 1).to_string(),
    };
    assert!(!c.verify());
}

#[test]
fn no_inferred_transitivity_when_a_forbidden_corner_is_missing() {
    let q = api::specification("construct").unwrap()["finite_order_example"]["problem"]
        .as_str()
        .unwrap()
        .to_string();
    check(&q, 0);
    check(&q.replace("x02+x23-x03>=0", "x01+x12-x02>=0"), -1);
    check(
        &q.replace("x03", "(1-x03)")
            .replacen("x02,(1-x03),", "x02,x03,", 1),
        0,
    );
    let contradiction = q.replace("x01=1", "x01=1 & x01=0");
    assert_eq!(
        discover(&contradiction, 2_000_000).reason.as_deref(),
        Some("empty conditioning space")
    );
}

#[test]
fn two_cheaper_disjoint_cycles_do_not_make_a_tour() {
    let edges: Vec<_> = (0..5)
        .flat_map(|i| (0..5).map(move |j| (i, j)))
        .filter(|&(i, j)| i != j)
        .collect();
    let sum = |f: &dyn Fn(usize, usize) -> bool| {
        edges
            .iter()
            .filter(|&&(a, b)| f(a, b))
            .map(|(a, b)| format!("x{a}{b}"))
            .collect::<Vec<_>>()
            .join("+")
    };
    let mut rows = vec![];
    for i in 0..5 {
        rows.push(format!("{}=1", sum(&|a, _| a == i)));
        rows.push(format!("{}=1", sum(&|_, b| b == i)));
    }
    let cut = |s: usize| format!("{}>=1", sum(&|a, b| s >> a & 1 == 1 && s >> b & 1 == 0));
    rows.extend((1..31).map(cut));
    let names = sum(&|_, _| true).replace('+', ",");
    let target = sum(&|a, b| (a < 2) != (b < 2));
    let p = format!(
        "Space {names} in 0..1; where {}; minimum {target}",
        rows.join(" & ")
    );
    check(&p, 2);
    // Drop both directions of the same cut while preserving row count.
    check(&p.replace(&cut(3), &cut(1)).replace(&cut(28), &cut(2)), 0);
    check(&p.replace("minimum", "maximum"), 4);
}
