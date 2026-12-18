use nietslov::{
    execute,
    transfer::spectrum::{discover, Spectrum, DEFAULT_BUDGET},
};
use serde_json::json;
use std::collections::BTreeSet;

fn run(t: Vec<Vec<usize>>) -> Spectrum {
    discover(&t, DEFAULT_BUDGET).unwrap().unwrap()
}

#[test]
fn different_sizes_can_both_be_indispensable() {
    let d = run((0..6)
        .map(|x| vec![x * 2 % 6, x * 3 % 6, x * 5 % 6])
        .collect());
    assert_eq!(d.words.len(), 6);
    assert_eq!(
        d.points.iter().map(|p| p.context.len()).collect::<Vec<_>>(),
        [3, 2]
    );
    assert_eq!(d.questions.as_ref().unwrap().basis.len(), 1);
    let known = d
        .apply(&[
            vec![Some(true), None, None],
            vec![Some(true), Some(true), None],
            vec![None; 3],
        ])
        .unwrap();
    assert_eq!(
        known,
        [
            Some(vec![Some(true), Some(false), Some(false)]),
            None,
            Some(vec![None, None, Some(false)])
        ]
    );
    assert!(d.apply(&[vec![None]]).is_err());
}

#[test]
fn irreversible_loss_can_leave_a_smaller_future_intact() {
    let d = run(vec![vec![0], vec![0], vec![1], vec![2]]);
    assert_eq!(d.points.len(), 3);
    let root = &d.points[0];
    assert_eq!(root.values, [0, 1, 2, 3]);
    assert_eq!(root.absorber, Some(3));
    assert_eq!(root.vanishing, [1, 2, 3]);
    assert_eq!(d.points[2].values, [0, 1, 1, 1]);
    assert_eq!(d.questions.unwrap().profiles, vec![vec![true]; 3]);
}

#[test]
fn no_test_from_reversibility_or_competing_resets() {
    for t in [vec![vec![1], vec![0]], vec![vec![0, 1], vec![0, 1]]] {
        let d = run(t);
        assert!(d
            .points
            .iter()
            .all(|p| p.absorber.is_none() && p.vanishing.is_empty()));
        assert!(d.questions.is_none());
        assert!(d.apply(&[]).is_err());
    }
    let inert = run(vec![vec![0], vec![1]]);
    assert!(inert.points.is_empty() && inert.questions.is_none());
}

#[test]
fn every_three_state_two_action_system_preserves_all_effects() {
    let mut counts = [0usize; 3];
    for mut code in 0..729 {
        let mut t = vec![vec![0; 2]; 3];
        for v in t.iter_mut().flatten() {
            *v = code % 3;
            code /= 3;
        }
        let d = run(t);
        let n = d.words.len();
        let tuples: BTreeSet<Vec<_>> = (0..n)
            .map(|i| d.points.iter().map(|p| p.values[i]).collect())
            .collect();
        assert_eq!(tuples.len(), n);
        for p in &d.points {
            let [a, b] = p.separates;
            assert_ne!(p.values[a], p.values[b]);
            // Independently check whether the word can occur inside
            // any return, using paths on the effect graph.
            let step = |i: usize, w: &[usize]| w.iter().fold(i, |j, &a| d.next[j][a]);
            let origin = *p
                .context
                .iter()
                .find(|&&x| {
                    d.words
                        .iter()
                        .map(|w| step(x, w))
                        .collect::<BTreeSet<_>>()
                        .len()
                        == p.context.len()
                })
                .unwrap();
            let can_return: Vec<_> = (0..n)
                .map(|x| d.words.iter().any(|w| step(x, w) == origin))
                .collect();
            for (i, w) in d.words.iter().enumerate() {
                assert_eq!(
                    p.vanishing.contains(&p.values[i]),
                    !p.context.iter().any(|&x| can_return[step(x, w)])
                );
            }
        }
        counts[0] += n;
        counts[1] += d.points.len();
        counts[2] += usize::from(d.questions.is_some());
    }
    assert!(counts.iter().all(|&x| x > 0));
}

#[test]
fn invalid_inputs_and_exhaustion_are_distinct() {
    for t in [
        vec![],
        vec![vec![]],
        vec![vec![1]],
        vec![vec![0; 65]],
        vec![vec![0], vec![0, 0]],
    ] {
        assert!(discover(&t, 0).is_err());
    }
    assert!(discover(&vec![vec![0; 64]], DEFAULT_BUDGET)
        .unwrap()
        .is_some());
    let z = execute(&json!({"operation":"spectrum","system":[[1],[0]],"budget":0})).unwrap();
    assert_eq!(z, json!({"finished":false,"spectrum":null,"answers":null}));
    assert!(execute(&json!({"operation":"spectrum","system":[[0]],"answers":[[]]})).is_err());
}
