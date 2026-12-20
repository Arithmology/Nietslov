use nietslov::goal::{discover, Answer, Resources, DEFAULT_BUDGET};

fn problem(split: bool) -> String {
    let names = (0..64).map(|i| format!("b{i}")).collect::<Vec<_>>();
    let mut rows = vec!["b15=1".to_string(), "b13=0".to_string()];
    for i in 0..16 {
        for j in i + 1..16 {
            let step = if split {
                i / 8 == j / 8 && (j == i + 1 || j == i + 7)
            } else {
                j == i + 1 || j == i + 15
            };
            let distance = (0..4)
                .rev()
                .map(|k| format!("(b{}-b{})^2", 4 * j + k, 4 * i + k))
                .collect::<Vec<_>>()
                .join("+");
            rows.push(format!("{}{distance}", if step { "1=" } else { "0<" }));
        }
    }
    format!(
        "Space {} in 0..1; where {}; count",
        names.join(","),
        rows.join(" & ")
    )
}

#[test]
fn labels_and_partially_fixed_coordinates_are_counted() {
    let p = problem(false);
    let r = discover(&p, DEFAULT_BUDGET);
    let c = r.certificate.unwrap();
    assert!(matches!(&c.answer,Answer::Count{count} if count=="10752"));
    assert_eq!(
        c.verify_with_resources(Resources::with_work(r.work)),
        Ok(true)
    );
    assert!(discover(&p, r.work - 1).certificate.is_none());
}

#[test]
fn local_matchings_must_agree_and_the_cycle_must_be_connected() {
    let p = problem(false);
    let t = "(b7-b3)^2+(b6-b2)^2";
    assert!(p.contains(t));
    let mut c = discover(&p, DEFAULT_BUDGET).certificate.unwrap();
    for q in [
        problem(true),
        p.replace(t, "(b7-b2)^2+(b6-b3)^2"),
        p.replace(t, "(b7-b2)^2+(b6-b2)^2"),
        p.replace("b15=1", "b15=1 & b5=1"),
        p.replace("b13=0", "b13=0 & b13=1"),
    ] {
        c.problem = q;
        assert_ne!(c.verify_with_resources(Resources::default()), Ok(true));
    }
}
