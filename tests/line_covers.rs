use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::json;
fn decl(h: usize, w: usize, op: &str, rhs: i32, drop_one: bool) -> Manifest {
    let n = h * w;
    let mut rows = vec![];
    for i in 0..n {
        let s = (0..n)
            .filter(|&j| {
                let (x, y) = (i / w, i % w);
                let (a, b) = (j / w, j % w);
                x == a || y == b || x + y == a + b || x + b == a + y
            })
            .map(|j| format!("s({})", j + 1))
            .collect::<Vec<_>>()
            .join("+");
        rows.push(format!("{s}{op}{rhs}"));
    }
    if drop_one {
        rows.pop();
    }
    Manifest::from_value(&json!({"version":1,"given":{"J":format!("1..{n}")},
        "unknowns":{"s":{"type":"function","from":"J","to":"0..1"}},
        "constraints":rows,"goal":{"minimum":"sum(i in J: s(i))"}}))
    .unwrap()
}
#[test]
fn tight_rectangle_is_checked_instead_of_assumed() {
    for (op, b) in [(">", 0), (">=", 1)] {
        for (h, w, v) in [(7, 7, 4), (6, 7, 4), (11, 11, 5)] {
            let input = decl(h, w, op, b, false);
            let r = input.discover(50_000_000).unwrap();
            let c = r.certificate().unwrap();
            assert!(matches!(&c.proof.answer,Answer::Value{value} if *value==v.to_string()));
            assert!(c
                .verify_against(&input, Some(Resources::with_work(r.result.work)))
                .unwrap());
            let short = Resources::with_work(r.result.work - 1);
            assert!(c.verify_against(&input, Some(short)).is_err());
            assert!(input
                .discover_with_resources(short)
                .unwrap()
                .certificate()
                .is_none());
        }
    }
}
#[test]
fn a_weaker_row_or_missing_site_cannot_enable_a_wide_cover() {
    for (op, rhs, drop) in [
        (">=", 0, false),
        (">", 1, false),
        (">=", 1, true),
        ("=", 1, false),
    ] {
        assert!(decl(16, 17, op, rhs, drop)
            .discover(100_000)
            .unwrap()
            .certificate()
            .is_none());
    }
}
