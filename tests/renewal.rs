use nietslov::{execute, interactions::Discovery, renewal::discover};
use serde_json::json;

#[test]
fn the_current_anchor_can_exclude_the_original_start() {
    let report = discover(b"XABACA", Some(&[9, 0, 1, 1, 0]), 1000).unwrap();
    let a = report.access.unwrap();
    assert!(report.finished);
    assert_eq!(a.minimum, 4);
    assert_eq!(a.visits, [1, 3, 5]);
    assert_eq!(a.trials, [[1, 3], [3, 5]]);
    assert_eq!(a.order, [0, 1]);
    assert_eq!(a.challenge.unwrap(), [0, 0]);
    let l = report.learning.unwrap();
    assert!(matches!(l.inference, Discovery::Ask{word,..} if word==[0,0]));
    assert!(l.plan.is_none());
}

#[test]
fn equal_readings_can_disagree_about_return() {
    let report = discover(b"ABACA", Some(&[0, 1, 0, 1]), 1000).unwrap();
    let a = report.access.unwrap();
    assert_eq!((a.minimum, a.models), (4, 2));
    assert_eq!(a.visits, [4]);
    assert!(a.trials.is_empty() && a.through.is_none() && report.learning.is_none());
}

#[test]
fn replay_closure_tests_compositions_and_distinguishes_unseen_edges() {
    let a = discover(b"ABAABAB", Some(&[0, 0, 1, 1, 0, 0]), 1000)
        .unwrap()
        .access
        .unwrap();
    assert_eq!(a.models, 2);
    assert_eq!(a.through, Some(3));
    let fail = a.obstruction.unwrap();
    assert_eq!(fail.schedule, [0, 0]);
    assert_eq!(fail.step, 2);
    assert_eq!(fail.observed, Some(4));
    let b = discover(b"AAAA", Some(&[0, 1, 0]), 1000)
        .unwrap()
        .access
        .unwrap();
    assert_eq!(b.obstruction.unwrap().observed, None);
}

#[test]
fn a_new_observation_can_retire_the_only_trial() {
    let report = discover(b"ABABABA", None, 7).unwrap();
    assert!(report.learning.is_none());
    let a = report.access.unwrap();
    assert_eq!((a.minimum, a.through), (2, Some(6)));
    assert_eq!(a.visits, [0, 2, 4, 6]);
    assert_eq!(a.obstruction.unwrap().states, [0, 1, 2, 3, 4, 5, 6]);
    let b = discover(b"ABABABAC", None, 8).unwrap().access.unwrap();
    assert_eq!(b.minimum, 8);
    assert!(b.trials.is_empty());
    let c = discover(b"AABABA", None, 6).unwrap().access.unwrap();
    assert_eq!(c.through, Some(4));
    assert!(c.obstruction.unwrap().observed.is_some());
}

#[test]
fn a_trial_must_fit_the_intermediate_observations() {
    let x = execute(
        &json!({"operation":"renewal","readings":[0,1,1,0,1,1,1],"attempts":[0,0,1,0,1,1]}),
    )
    .unwrap();
    assert_eq!(x["learning"]["inference"]["status"], "ask");
    assert!(x["learning"]["evidence"]
        .as_array()
        .unwrap()
        .contains(&json!([1, 3])));
}

#[test]
fn recover_the_requested_probe_and_its_return_without_synthetic_data() {
    let tokens = [90, 90, 7, 90, 7, 7, 90, 90, 7, 7, 90, 7];
    let r = discover(b"ACABABACABACA", Some(&tokens), 10000).unwrap();
    let a = r.access.unwrap();
    let l = r.learning.unwrap();
    assert!(l
        .evidence
        .iter()
        .all(|&[i, j]| a.visits.contains(&i) && j <= tokens.len()));
    let Discovery::Hypothesis {
        challenge,
        machine,
        permissions,
        ..
    } = l.inference
    else {
        panic!()
    };
    assert_eq!(machine.out, b"ABC");
    assert!(permissions.iter().flatten().all(Option::is_none));
    assert_eq!(challenge, [7, 7, 7]);
    let word: Vec<_> = l
        .plan
        .unwrap()
        .iter()
        .flat_map(|&t| {
            let [i, j] = a.trials[t];
            &tokens[i..j]
        })
        .copied()
        .collect();
    assert_eq!(word, [7, 7, 7, 90]);
}

#[test]
fn invalid_inputs_and_partial_layers_never_certify_access() {
    assert!(discover(b"", None, 10).is_err());
    assert!(discover(b"AB", Some(&[]), 10).is_err());
    assert!(execute(&json!({"operation":"renewal","readings":[0,1],"attempts":[-1]})).is_err());
    let r = discover(b"ABACA", Some(&[0, 1, 0, 1]), 5).unwrap();
    assert!(!r.finished && r.access.is_none());
    let r = discover(b"ABACA", Some(&[0, 1, 1, 0]), 9).unwrap();
    assert!(!r.finished);
    let a = r.access.unwrap();
    assert_eq!(a.through, Some(a.minimum));
    assert!(a.obstruction.is_none());
}
