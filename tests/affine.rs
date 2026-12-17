use nietslov::{affine::discover, execute, Nat};
use serde_json::json;

#[test]
fn infinite_register_becomes_a_reusable_six_state_machine() {
    let mut request =
        json!({"operation":"affine","seeds":[0],"updates":[[3,0],[3,1]],"below":[1,64],"budget":9});
    let result = execute(&request).unwrap();
    assert_eq!(
        result["intervals"],
        json!([[0, 1], [1, 2], [3, 7], [8, 21], [22, 64], [64, null]])
    );
    assert_eq!(
        result["machine"]["next"],
        json!([[0, 1], [2, 2], [3, 3], [4, 4], [5, 5], [5, 5]])
    );
    let history = execute(
        &json!({"operation":"history","machine":result["machine"],"words":[[1,0,0,0],[1,0,0,0,0]]}),
    )
    .unwrap();
    assert_eq!(history["records"][0]["output"], json!([false, true]));
    assert_eq!(history["records"][1]["output"], json!([false, false]));
    assert_eq!(history["set_actions"], json!([]));
    request["budget"] = json!(8);
    assert_eq!(
        execute(&request).unwrap(),
        json!({"finished":false,"machine":null})
    );
}

#[test]
fn every_small_mixed_update_preserves_every_state_and_threshold() {
    let mut seeds: Vec<Nat> = (0usize..=12).map(Nat::from).collect();
    seeds.push(Nat::from(1u8) << 200);
    for a in 0usize..4 {
        for b in 0usize..5 {
            let actions = [
                (a.into(), b.into()),
                (0u8.into(), 3u8.into()),
                (2u8.into(), 0u8.into()),
            ];
            let below = [12u8.into(), 0u8.into(), 5u8.into(), 5u8.into()];
            let model = discover(&seeds, &actions, &below, 13).unwrap().unwrap();
            let contains = |q: usize, x: &Nat| {
                let (lo, hi) = &model.intervals[q];
                lo <= x && hi.as_ref().is_none_or(|t| x < t)
            };
            for (x, &q) in seeds.iter().zip(&model.starts) {
                assert!(contains(q, x));
                assert_eq!(model.machine.out[q], below.each_ref().map(|t| x < t));
                for (i, (a, b)) in actions.iter().enumerate() {
                    assert!(contains(model.machine.next[q][i], &(a * x + b)));
                }
            }
        }
    }
}

#[test]
fn huge_boundaries_are_exact_and_exhaustion_is_explicit() {
    let huge = Nat::from(1u8) << 512usize;
    let seed = [Nat::default()];
    let threshold = [huge.clone()];
    let double = [(2u8.into(), 0u8.into()), (2u8.into(), 1u8.into())];
    let m = discover(&seed, &double, &threshold, 514).unwrap().unwrap();
    assert_eq!(m.intervals.len(), 514);
    assert_eq!(m.intervals.last(), Some(&(huge, None)));
    assert!(
        discover(&seed, &[(1u8.into(), 1u8.into())], &threshold, 514)
            .unwrap()
            .is_none()
    );
    assert!(discover(&seed, &[], &[], 0).unwrap().is_none());
    assert!(discover(&[], &[], &[], 1).is_err());
    assert_eq!(
        discover(&seed, &double, &[], 1)
            .unwrap()
            .unwrap()
            .machine
            .next,
        [vec![0, 0]]
    );
    for bad in [json!([[1]]), json!([[1, -1]]), json!([[1, 0, 1]])] {
        assert!(
            execute(&json!({"operation":"affine","seeds":[0],"updates":bad,"below":[1]})).is_err()
        );
    }
}
