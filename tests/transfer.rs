use nietslov::{
    execute,
    transfer::{discover, Conflict, System},
};
use serde_json::json;

const BUDGET: usize = 1 << 20;

fn pair() -> Vec<System> {
    vec![
        vec![vec![0], vec![0], vec![1]],
        vec![vec![0, 0], vec![0, 0], vec![0, 1]],
    ]
}

#[test]
fn composition_and_stable_coarsenings_survive_renaming() {
    let systems = pair();
    let report = discover(&systems, BUDGET).unwrap();
    assert!(report.finished);
    assert_eq!(report.links.len(), 2);
    for l in &report.links {
        l.check(&systems).unwrap().unwrap();
    }
    let full = &report.links[0];
    assert_eq!(full.backward.as_ref().unwrap()[0], [0, 0]);
    assert_eq!(report.links[1].left_classes, [0, 0, 1]);
    // Reverse the order of the systems, reverse the second system's
    // state IDs and swap its two action columns.
    let other = vec![vec![vec![1, 2], vec![2, 2], vec![2, 2]], systems[0].clone()];
    let renamed = discover(&other, BUDGET).unwrap();
    assert_eq!(renamed.links.len(), 2);
    let link = &renamed.links[0];
    assert_eq!(link.right_classes, [2, 1, 0]);
    assert_eq!(link.forward.as_ref().unwrap()[1], [0, 0]);
    assert_eq!(link.backward.as_ref().unwrap()[0], [0]);
    link.check(&other).unwrap().unwrap();
}

#[test]
fn replay_challenges_experiments_stability_and_every_start() {
    let systems = pair();
    let links = discover(&systems, BUDGET).unwrap().links;
    let mut bad = links[0].clone();
    bad.left_tests.clear();
    assert!(matches!(
        bad.check(&systems).unwrap(),
        Err(Conflict::Unreadable { system: 0, .. })
    ));
    let mut bad = links[1].clone();
    bad.left_classes = vec![0, 1, 1];
    assert!(matches!(
        bad.check(&systems).unwrap(),
        Err(Conflict::Unstable { system: 0, .. })
    ));
    let mut bad = links[0].clone();
    bad.backward.as_mut().unwrap()[0].pop();
    assert!(matches!(
        bad.check(&systems).unwrap(),
        Err(Conflict::Mismatch {
            from: 1,
            start: 2,
            ..
        })
    ));
    bad.backward.as_mut().unwrap()[0].push(7);
    assert!(bad.check(&systems).is_err());
}

#[test]
fn different_words_for_each_start_cannot_implement_a_swap() {
    let mut systems = vec![vec![vec![0, 1], vec![0, 1]], vec![vec![1, 0], vec![0, 0]]];
    for reverse in [false, true] {
        let report = discover(&systems, BUDGET).unwrap();
        assert_eq!(report.links.len(), 2);
        for mut link in report.links {
            assert_eq!(link.forward.is_none(), reverse);
            assert_eq!(link.backward.is_none(), !reverse);
            link.check(&systems).unwrap().unwrap();
            let obstruction = link.obstruction.as_ref().unwrap();
            assert_eq!(obstruction.action, 0);
            assert_eq!(obstruction.closed.len(), 3);
            assert!(!obstruction.closed.contains(&vec![1, 0]));
            for row in 0..3 {
                let mut changed = link.clone();
                changed.obstruction.as_mut().unwrap().closed.remove(row);
                assert!(matches!(
                    changed.check(&systems).unwrap(),
                    Err(Conflict::InvalidObstruction { .. })
                ));
            }
            link.obstruction.as_mut().unwrap().closed.push(vec![1, 0]);
            assert!(link.check(&systems).unwrap().is_err());
            link.obstruction = None;
            assert!(link.check(&systems).is_err());
        }
        systems.reverse();
    }
}

#[test]
fn reachability_and_matching_row_names_alone_are_insufficient() {
    let cycle: System = (0..9).map(|i| vec![(i + 1) % 9]).collect();
    for systems in [
        vec![cycle.clone(), cycle],
        vec![
            vec![vec![0, 1], vec![0, 2], vec![0, 0]],
            vec![vec![0, 1], vec![0, 2], vec![0, 1]],
        ],
    ] {
        let report = discover(&systems, BUDGET).unwrap();
        assert!(report.finished && report.links.is_empty());
    }
}

#[test]
fn incomplete_results_only_contain_replayable_links() {
    let systems = pair();
    let reports = (0..1000).map(|b| discover(&systems, b).unwrap());
    let mut partial = false;
    for r in reports {
        if r.finished {
            assert!(partial);
            return;
        }
        for l in r.links {
            partial = true;
            l.check(&systems).unwrap().unwrap();
        }
    }
    panic!("failed to finish the pair");
}

#[test]
fn rich_action_sets_keep_every_alignment() {
    // A cycle, a transposition and a collapse generate all 5^5 effects.
    let a: System = (0..5)
        .map(|x| vec![(x + 1) % 5, if x < 2 { 1 - x } else { x }, x.min(3)])
        .collect();
    let b = a
        .iter()
        .map(|r| r.iter().copied().rev().collect())
        .collect();
    let systems = [a, b];
    let report = discover(&systems, BUDGET).unwrap();
    assert!(report.finished);
    assert_eq!(report.links.len(), 120);
    for l in report.links {
        assert!(l.forward.is_some() && l.backward.is_some());
        l.check(&systems).unwrap().unwrap();
    }
}

#[test]
fn malformed_inputs_are_errors() {
    for bad in [vec![], vec![vec![]], vec![vec![0], vec![]], vec![vec![1]]] {
        assert!(discover(&[vec![vec![0]], bad], BUDGET).is_err());
    }
    assert!(discover(&pair()[..1], BUDGET).is_err());
    let link = discover(&pair(), BUDGET).unwrap().links.remove(0);
    assert!(
        execute(&json!({"operation":"transfer","systems":pair(),"link":link,"budget":1})).is_err()
    );
}
