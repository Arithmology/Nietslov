use nietslov::{execute, reduction::discover, wire, Nat};
use serde_json::json;

const MAP: [[u64; 2]; 2] = [[1, 0], [3, 2]];

#[test]
fn learns_from_a_prefix_and_reduces_later_starts() {
    let d = discover(&MAP, 100, 24, 24, 10000).unwrap();
    assert_eq!((d.through, d.drops, d.reduced), (100, 93, 5));
    assert_eq!(d.unresolved, [27]);
    let c = d.certificate.unwrap();
    assert_eq!(c.rules.len(), 4);
    let v = wire::reduction_certificate(&c);
    assert_eq!(wire::parse_reduction(&v).unwrap(), c);
    let from_cli =
        execute(&json!({"operation":"reduce","branches":MAP,"through":100,"depth":24,"extra":24}))
            .unwrap();
    assert_eq!(from_cli["certificate"], v);
    // 319 belongs to both rule 0 and rule 2. Prefer the earlier rule.
    let query = json!({"operation":"reduce","certificate":v,"starts":[27,319,47,63]});
    assert_eq!(
        execute(&query).unwrap(),
        json!([null, [0, 283], [1, 31], [2, 47]])
    );
    for r in &c.rules {
        let [d, e] = r.strides.clone().map(|x| u64::try_from(x).unwrap());
        for t in 0..100 {
            let [n, m] = [r.bases[0] + t * d, r.bases[1] + t * e];
            assert!(0 < m && m < n);
            let run = |x: u64, k| {
                (0..k).fold(x, |y, _| {
                    if y % 2 == 0 {
                        y / 2
                    } else {
                        (3 * y).div_ceil(2)
                    }
                })
            };
            assert_eq!(run(n, r.steps[0]), run(m, r.steps[1]));
        }
    }
}

#[test]
fn zero_paths_and_unequal_clocks() {
    let inc = [[1, 1]];
    let same = discover(&inc, 10, 2, 0, 100).unwrap();
    assert!(same.certificate.is_none());
    assert_eq!(same.unresolved.len(), 9);
    let later = discover(&inc, 10, 0, 1, 100).unwrap();
    let mut c = later.certificate.unwrap();
    assert_eq!(c.rules.len(), 1);
    assert_eq!(c.apply(&[u64::MAX]).unwrap(), [Some((0, u64::MAX - 1))]);
    c.rules[0].strides = [Nat::from(1u8) << 100, Nat::from(1u8) << 100];
    let encoded = wire::reduction_certificate(&c);
    assert_eq!(
        wire::parse_reduction(&encoded)
            .unwrap()
            .apply(&[2, 3])
            .unwrap(),
        [Some((0, 1)), None]
    );

    let constant = discover(&[[0, 0]; 3], 20, 1, 0, 100).unwrap();
    assert_eq!((constant.drops, constant.reduced), (0, 19));
    assert!(constant.certificate.unwrap().verify());
    let identity = discover(&[[1, 0]], 10, 4, 4, 100).unwrap();
    assert_eq!(identity.unresolved, (2..=10).collect::<Vec<_>>());
}

#[test]
fn invalid_inputs_budget_and_partial_work() {
    assert!(discover(&[], 4, 1, 1, 100).is_err());
    assert!(discover(&MAP, 4, usize::MAX, 1, 100).is_err());
    assert!(discover(&[[u64::MAX, 1]], 4, 1, 0, 100).is_err());
    let empty = discover(&MAP, 100, 24, 24, 0).unwrap();
    assert_eq!((empty.through, empty.work), (0, 0));
    let partial = discover(&[[1, 1]], 10, 0, 1, 7).unwrap();
    assert_eq!((partial.through, partial.work, partial.reduced), (3, 7, 2));
    assert!(partial.certificate.unwrap().verify());
    assert!(execute(
        &json!({"operation":"reduce","branches":MAP,"through":100,"depth":3,"starts":[1]})
    )
    .is_err());
}

#[test]
fn rejects_a_point_match_with_an_invalid_progression() {
    let c = discover(&MAP, 100, 24, 24, 10000)
        .unwrap()
        .certificate
        .unwrap();
    let v = wire::reduction_certificate(&c);
    let check =
        |cert: &serde_json::Value| execute(&json!({"operation":"verify","certificate":cert}));
    assert_eq!(check(&v).unwrap()["valid"], true);
    for (field, bad) in [
        ("steps", json!([0, 257])),
        ("bases", json!([4, 0])),
        ("strides", json!([10, 8])),
        ("strides", json!([9, 7])),
        ("strides", json!([9, 0])),
    ] {
        let mut w = v.clone();
        w["witness"]["rules"][0][field] = bad;
        assert_eq!(check(&w).unwrap()["valid"], false);
        assert!(execute(&json!({"operation":"lean_source","certificate":w})).is_err());
        assert!(execute(&json!({"operation":"reduce","certificate":w,"starts":[4]})).is_err());
    }
    let mut w = v;
    w["unexpected"] = json!(true);
    assert!(check(&w).is_err());
}

#[test]
#[ignore = "requires Lean 4.37.1 on PATH"]
fn lean_checks_the_million_start_experiment() {
    let report = nietslov::research::run("reductions", None).unwrap();
    assert_eq!(report["control"]["start"], 1215);
    assert_eq!(report["direct_misses"], 17083);
    assert_eq!(report["rounds"][0]["later_covered"], 8055);
    assert_eq!(report["rounds"][4]["rules"], 1146);
    assert_eq!(report["unresolved"].as_array().unwrap().len(), 5080);
}
