use nietslov::transfer::{necessity, Necessity, System};

const BUDGET: usize = 1 << 20;

fn checked(t: &System) -> Necessity {
    let p = necessity(t, BUDGET).unwrap().unwrap();
    assert_eq!(p.check(t, BUDGET), Ok(Some(true)));
    p
}

#[test]
fn the_same_effect_count_can_require_different_distinctions() {
    // All four effects persist. Forgetting a quarter turn forces every
    // further turn to look alike. Forgetting a half turn leaves parity.
    let circle = checked(&vec![vec![1], vec![2], vec![3], vec![0]]);
    let flips = checked(&(0..4).map(|x| vec![x ^ 1, x ^ 2]).collect());
    assert_eq!(circle.words.len(), flips.words.len());
    assert_eq!(circle.pairs.len(), 6);
    assert_eq!(circle.pairs[0].if_equal, [0; 4]);
    assert!(circle.pairs[0].forces_constant);
    assert_eq!(circle.pairs[1].if_equal, [0, 1, 0, 1]);
    assert!(!circle.pairs[1].forces_constant);
    assert!(circle.pairs.iter().all(|d| d.erase.is_none()));
    assert!(flips
        .pairs
        .iter()
        .all(|d| !d.forces_constant && d.erase.is_none()));
}

#[test]
fn a_forced_difference_can_disappear_later() {
    let p = checked(&vec![vec![0], vec![0], vec![1], vec![2]]);
    assert_eq!(p.pairs[0].pair, [0, 1]);
    assert!(p.pairs[0].forces_constant);
    assert_eq!(p.words[p.pairs[0].erase.unwrap()], [0, 0, 0]);
    assert_eq!(p.pairs.last().unwrap().if_equal, [0, 1, 2, 2]);
}

#[test]
fn updating_a_record_does_not_require_precomposition() {
    // Left and right constant maps. A record can treat the empty
    // word and the first reset alike. The second reset still changes it.
    let p = checked(&vec![vec![0, 1], vec![0, 1]]);
    assert_eq!(p.pairs[0].if_equal, [0, 0, 1]);
    assert_eq!(p.pairs[0].erase, Some(1));
    assert!(p.pairs.iter().all(|d| !d.forces_constant));
}

#[test]
fn identity_copies_and_duplicate_buttons_create_no_extra_effects() {
    let p = checked(&vec![vec![0, 0], vec![1, 1]]);
    assert_eq!(p.words.len(), 1);
    assert!(p.pairs.is_empty());
    let p = checked(&vec![vec![1, 1], vec![0, 0]]);
    assert_eq!(p.words, [vec![], vec![0]]);
    assert_eq!(p.next, [vec![1, 1], vec![0, 0]]);
    assert!(p.pairs[0].forces_constant);
}

#[test]
fn replay_rejects_omissions_invented_merges_and_false_erasures() {
    let t = vec![vec![1], vec![2], vec![3], vec![0]];
    let p = checked(&t);
    for change in [
        |p: &mut Necessity| p.pairs[1].if_equal.fill(0),
        |p: &mut Necessity| p.pairs[2].forces_constant = false,
        |p: &mut Necessity| p.pairs[0].erase = Some(usize::MAX),
        |p: &mut Necessity| p.pairs[1].pair = [1, 0],
        |p: &mut Necessity| {
            p.pairs.pop();
        },
        |p: &mut Necessity| p.words[2].push(0),
        |p: &mut Necessity| p.next[0][0] = 0,
        |p: &mut Necessity| p.next[1][0] = usize::MAX,
        |p: &mut Necessity| p.next[2].clear(),
    ] {
        let mut bad = p.clone();
        change(&mut bad);
        assert_eq!(bad.check(&t, BUDGET), Ok(Some(false)));
    }
    assert_eq!(p.check(&vec![vec![0], vec![0]], BUDGET), Ok(Some(false)));
}

#[test]
fn no_answer_is_different_from_no_erasure() {
    let t = vec![vec![1], vec![0]];
    let p = checked(&t);
    for b in [0, 1, 4] {
        assert!(necessity(&t, b).unwrap().is_none());
        assert_eq!(p.check(&t, b), Ok(None));
    }
    for bad in [
        vec![],
        vec![vec![]],
        vec![vec![1]],
        vec![vec![0], vec![1, 0]],
    ] {
        assert!(necessity(&bad, BUDGET).is_err());
        assert!(p.check(&bad, BUDGET).is_err());
    }
}
