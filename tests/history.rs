use nietslov::{finite::Machine, history::History};

#[test]
fn repetition_can_leave_a_delayed_trace() {
    // All readings through two repetitions agree. The third reveals why
    // retaining a single occurrence cannot work.
    let m = Machine {
        start: 0,
        next: vec![vec![1], vec![2], vec![3], vec![3]],
        out: vec![0, 0, 0, 1],
    };
    let h = History::new(&m).unwrap();
    assert!(h.set_actions().is_empty());
    let witness = &h.witnesses()[0];
    assert_eq!(witness.left, [0, 0, 0]);
    assert_eq!(witness.right, [0, 0]);
    assert_eq!(h.record(&witness.left).unwrap().ordered, witness.left);
}

#[test]
fn remembering_only_the_first_action_defeats_both_candidates() {
    // Both actions are idempotent and stay absorbed once applied.
    let m = Machine {
        start: 0,
        next: vec![vec![2, 1], vec![1, 1], vec![2, 2]],
        out: vec![0, 1, 2],
    };
    let h = History::new(&m).unwrap();
    assert!(h.set_actions().is_empty());
    assert_eq!(h.witnesses().len(), 2);
    for w in h.witnesses() {
        assert_ne!(
            h.record(&w.left).unwrap().output,
            h.record(&w.right).unwrap().output
        );
    }
}

#[test]
fn closure_can_depend_on_the_ordered_remainder() {
    // Action 0 sets a bit. Action 1 toggles between live and paused.
    // Action 2 freezes a live state but leaves a paused one alone.
    let m = Machine {
        start: 0,
        next: vec![
            vec![1, 2, 4],
            vec![1, 3, 4],
            vec![3, 0, 2],
            vec![3, 1, 3],
            vec![4, 4, 4],
        ],
        out: vec![0, 1, 2, 3, 4],
    };
    let h = History::new(&m).unwrap();
    assert_eq!(h.set_actions(), [0]);
    assert_eq!(h.record(&[0, 1, 0, 1]).unwrap().ordered, [1, 1]);
    assert_eq!(h.record(&[2]).unwrap().closed, [0]);
    assert!(h.record(&[1, 2]).unwrap().closed.is_empty());
    assert_eq!(h.record(&[2, 1]).unwrap().closed, [0]);
    assert_eq!(h.record(&[0, 1, 0, 1]).unwrap().closed, [0]);
    assert!(h.record(&[3]).is_err());
}

#[test]
fn joint_effects_and_indistinguishable_states() {
    // Every pair absorbs the third action, although no singleton does.
    let m = Machine {
        start: 0,
        next: (0..8)
            .map(|x| (0..3).map(|a| x | (1 << a)).collect())
            .collect(),
        out: vec![0, 1, 1, 0, 1, 0, 0, 0],
    };
    let h = History::new(&m).unwrap();
    assert_eq!(h.set_actions(), [0, 1, 2]);
    for a in 0..3 {
        assert_eq!(h.record(&[a]).unwrap().closed, [a]);
        assert_eq!(h.record(&[a, (a + 1) % 3]).unwrap().closed, [0, 1, 2]);
    }
}

#[test]
fn only_reachable_behavior_counts_and_all_rows_must_be_well_formed() {
    let mut m = Machine {
        start: 1,
        next: vec![vec![2], vec![1], vec![0]],
        out: vec![0, 1, 2],
    };
    let h = History::new(&m).unwrap();
    assert_eq!(h.record(&[]).unwrap().closed, [0]);
    assert_eq!(h.classes(), [None, Some(0), None]);
    m.next[0][0] = 3;
    assert!(History::new(&m).is_err());
    m.next[0].clear();
    assert!(History::new(&m).is_err());
    m.next[1].clear();
    m.next[2].clear();
    assert!(History::new(&m).unwrap().set_actions().is_empty());
}

#[test]
fn every_small_history_replays_to_the_same_future_class() {
    // All two-state, three-action machines with distinguishable states.
    for table in 0..64 {
        let m = Machine {
            start: 0,
            next: (0..2)
                .map(|q| (0..3).map(|a| (table >> (3 * q + a)) & 1usize).collect())
                .collect(),
            out: [0, 1].to_vec(),
        };
        let h = History::new(&m).unwrap();
        for code in 0..81 {
            let word: Vec<_> = (0..4).map(|i| (code / 3usize.pow(i)) % 3).collect();
            let r = h.record(&word).unwrap();
            let mut replay = r.ordered.clone();
            replay.extend(r.closed);
            let restored = h.record(&replay).unwrap();
            assert_eq!(restored.output, r.output);
            assert_eq!(restored.ordered, r.ordered);
            assert_eq!(restored.closed, r.closed);
        }
    }
}
