use nietslov::{
    goal::{Answer, Resources},
    manifest::Manifest,
};
use serde_json::json;
fn array(r: usize, c: usize, extra: bool) -> Manifest {
    let n = r * c;
    let mut rows = vec![];
    for i in 0..n * n {
        for j in 0..i {
            if i / n == j / n
                || i % n == j % n
                || (i / n / r == j / n / r && i % n / c == j % n / c)
            {
                rows.push(format!("f({})!=f({})", n * n - i, n * n - j));
            }
        }
    }
    if extra {
        rows.push(format!("f(1)!=f({})", n * n));
    }
    Manifest::from_value(&json!({"version":1,"given":{"J":format!("1..{}",n*n)},
        "unknowns":{"f":{"type":"function","from":"J","to":format!("1..{n}")}},
        "constraints":rows,"goal":{"count":"all"}}))
    .unwrap()
}
#[test]
fn blocks_and_their_transpose_have_equal_multiplicity() {
    for (r, c) in [(2, 3), (3, 2)] {
        let m = array(r, c, false);
        let d = m.discover(2_000_000).unwrap();
        let c = d.certificate().unwrap();
        assert!(matches!(&c.proof.answer,Answer::Count{count} if count=="28200960"));
        assert!(c
            .verify_against(&m, Some(Resources::with_work(d.result.work)))
            .unwrap());
        let short = Resources::with_work(d.result.work - 1);
        assert!(m
            .discover_with_resources(short)
            .unwrap()
            .certificate()
            .is_none());
        assert!(c.verify_against(&m, Some(short)).is_err());
    }
}
#[test]
fn changing_an_edge_breaks_the_incidence_system() {
    let m = array(2, 3, true);
    let d = m.discover(2_000_000).unwrap();
    assert!(
        !matches!(d.certificate().map(|x|x.proof.answer),Some(Answer::Count{count})if count=="28200960")
    );
}
