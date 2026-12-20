use nietslov::goal::{discover, discover_with_resources, Answer, Resources, DEFAULT_BUDGET};

fn grid(m: usize, n: usize) -> String {
    let names = (0..m * n)
        .map(|i| format!("b{}", (i + 5) % (m * n)))
        .collect::<Vec<_>>();
    let mut tests = vec![];
    for (i, s) in names.iter().enumerate() {
        for (j, t) in names.iter().enumerate().take(i) {
            if i / n == j / n || i % n == j % n {
                tests.push(format!("{s}!={t}"));
            }
        }
    }
    tests.reverse();
    format!(
        "Space {} in 7..{}; where {}; count",
        names.join(","),
        6 + n,
        tests.join(" & ")
    )
}

#[test]
fn assignments_keep_labels_on_all_three_axes() {
    for (m, n, expected) in [
        (3, 4, "576"),
        (3, 5, "66240"),
        (4, 5, "161280"),
        (5, 5, "161280"),
    ] {
        let p = grid(m, n);
        let c = discover(&p, DEFAULT_BUDGET).certificate.unwrap();
        assert!(matches!(&c.answer,Answer::Count{count} if count==expected));
        assert_eq!(c.verify_with_resources(Resources::default()), Ok(true));
        let short = Resources {
            table_bytes: 1,
            ..Resources::default()
        };
        assert!(discover_with_resources(&p, short).certificate.is_none());
        assert!(c.verify_with_resources(short).is_err());
    }
}

#[test]
fn every_edge_and_every_value_must_be_accounted_for() {
    let p = grid(4, 5);
    let mut c = discover(&p, DEFAULT_BUDGET).certificate.unwrap();
    let first = p
        .split_once("where ")
        .unwrap()
        .1
        .split_once(" & ")
        .unwrap()
        .0;
    for q in [
        p.replace(&format!("{first} & "), ""),
        p.replace(first, "b5!=b11"),
        p.replace("7..11", "7..12"),
        p.replace(first, "b5!=b5"),
    ] {
        c.problem = q;
        assert_ne!(c.verify_with_resources(Resources::default()), Ok(true));
    }
}
