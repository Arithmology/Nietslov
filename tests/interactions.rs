use nietslov::{
    execute,
    interactions::{discover, Discovery, Trial},
};
use serde_json::json;

fn trial(word: &[usize], reading: usize, permission: Option<bool>) -> Trial<usize> {
    Trial {
        word: word.to_vec(),
        reading,
        permission,
    }
}

#[test]
fn observed_effects_and_permissions_are_separate() {
    let mut trials = vec![trial(&[], 0, None)];
    assert!(matches!(discover(&trials).unwrap(), Discovery::NeedAttempt));
    trials.extend([trial(&[7], 0, None), trial(&[90], 0, None)]);
    let Discovery::Hypothesis {
        actions,
        permissions,
        challenge,
        ..
    } = discover(&trials).unwrap()
    else {
        panic!()
    };
    assert_eq!(actions, [vec![7, 90]]);
    assert_eq!(permissions, [vec![None]]);
    assert_eq!(challenge, [7, 7]);
    trials.push(trial(&[7], 0, Some(true)));
    let Discovery::Ask { word, permission } = discover(&trials).unwrap() else {
        panic!()
    };
    assert!(permission);
    assert_eq!(word, [90]);
    trials.push(trial(&[90], 0, Some(false)));
    let Discovery::Hypothesis {
        machine,
        actions,
        permissions,
        ..
    } = discover(&trials).unwrap()
    else {
        panic!()
    };
    assert_eq!(machine.out, [0]);
    assert_eq!(actions, [vec![7], vec![90]]);
    assert_eq!(permissions, [vec![Some(true), Some(false)]]);
}

#[test]
fn a_common_continuation_can_separate_equal_readings_by_permission_alone() {
    let mut trials = vec![
        trial(&[], 0, None),
        trial(&[5], 0, Some(true)),
        trial(&[5, 5], 0, Some(false)),
    ];
    let Discovery::Ask { word, permission } = discover(&trials).unwrap() else {
        panic!()
    };
    assert!(permission);
    assert_eq!(word, [5, 5, 5]);
    trials.push(trial(&word, 0, Some(true)));
    let Discovery::Hypothesis {
        machine,
        suffixes,
        permissions,
        ..
    } = discover(&trials).unwrap()
    else {
        panic!()
    };
    assert_eq!(machine.out, [0, 0]);
    assert_eq!(machine.next, [vec![1], vec![0]]);
    assert_eq!(suffixes, [vec![], vec![5]]);
    assert_eq!(permissions, [vec![Some(true)], vec![Some(false)]]);
}

#[test]
fn a_held_out_reading_forces_a_new_predictive_state() {
    let mut trials = vec![
        trial(&[], 1, None),
        trial(&[0], 1, None),
        trial(&[1], 0, None),
        trial(&[0, 0], 1, None),
        trial(&[0, 1], 0, None),
        trial(&[1, 0], 0, None),
        trial(&[1, 1], 1, None),
    ];
    let Discovery::Hypothesis { machine, .. } = discover(&trials).unwrap() else {
        panic!()
    };
    assert_eq!(machine.out.len(), 2);
    trials.push(trial(&[1, 0, 1], 0, None));
    for _ in 0..20 {
        match discover(&trials).unwrap() {
            Discovery::Ask { word, .. } => {
                assert!(!trials.iter().any(|t| t.word == word));
                let q = word.iter().fold(0, |x, &a| (2 * x + a) % 3);
                trials.push(trial(&word, usize::from(q == 0), None));
            }
            Discovery::Hypothesis {
                machine, suffixes, ..
            } => {
                assert_eq!(machine.out.len(), 3);
                assert_eq!(suffixes, [vec![], vec![1]]);
                assert_eq!(machine.next, [vec![0, 1], vec![2, 0], vec![1, 2]]);
                return;
            }
            Discovery::NeedAttempt => panic!(),
        }
    }
    panic!("failed to resolve the counterexample")
}

#[test]
fn contradictions_are_explicit_and_unobserved_tokens_are_never_invented() {
    assert!(discover(&[trial(&[], 1, Some(true))]).is_err());
    assert!(discover(&[trial(&[4], 0, Some(false)), trial(&[4], 0, Some(true))]).is_err());
    assert!(discover(&[trial(&[8], 0, None), trial(&[8], 3, None)]).is_err());
    let ask = execute(
        &json!({"operation":"interactions","trials":[{"word":[15],"reading":"missing reset"}]}),
    )
    .unwrap();
    assert_eq!(ask, json!({"status":"ask","word":[],"permission":false}));
    assert!(execute(
        &json!({"operation":"interactions","trials":[{"word":[1],"reading":0,"allowed":true}]})
    )
    .is_err());
}
