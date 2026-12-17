use nietslov::transfer::{audit, discover, Audit, System, Verdict};
use serde_json::json;

const BUDGET: usize = 1 << 20;

fn cycle(n: usize, moves: &[usize]) -> System {
    (0..n)
        .map(|x| moves.iter().map(|a| (x + a) % n).collect())
        .collect()
}

#[test]
fn a_single_positionless_system_supplies_its_own_comparison() {
    let ts = [cycle(7, &[1])];
    let r = audit(&ts, BUDGET).unwrap();
    assert!(r.finished);
    assert_eq!(r.classes, [vec![0; 7]]);
    let a = &r.audits[0];
    assert_eq!(a.probes.len(), 1);
    assert_eq!(a.probes[0].collision.words, [vec![], vec![0]]);
    let Verdict::Recovered(m) = &a.verdict else {
        panic!()
    };
    assert_eq!(m.out.len(), 7);
    assert_eq!(m.next[6], [0]);
    assert_eq!(a.check(&ts, BUDGET), Ok(Some(true)));
}

#[test]
fn disconnected_copies_need_no_distinction() {
    let r = audit(&[vec![vec![0], vec![1], vec![2]]], BUDGET).unwrap();
    assert_eq!(r.classes, [vec![0; 3]]);
    assert!(r.audits[0].probes.is_empty());
    let Verdict::Recovered(m) = &r.audits[0].verdict else {
        panic!()
    };
    assert_eq!(m.next, [vec![0]]);
}

#[test]
fn a_new_action_breaks_a_universal_identity_without_marking_any_state() {
    for moves in [&[4, 8][..], &[4, 8, 1]] {
        let ts = [cycle(5, moves), cycle(10, moves)];
        assert!(discover(&ts, BUDGET).unwrap().links.is_empty());
        let r = audit(&ts, BUDGET).unwrap();
        assert!(r.finished);
        assert_eq!(r.classes, [vec![0; 5], vec![0; 10]]);
        for a in &r.audits {
            assert_eq!(a.check(&ts, BUDGET), Ok(Some(true)));
            if moves.len() == 3 && a.target == 1 && a.reference == 0 {
                let Verdict::Obstruction(w) = &a.verdict else {
                    panic!()
                };
                assert_eq!(w.words, [vec![], vec![2; 5]]);
                assert_eq!(w.endpoints, [0, 5]);
            } else {
                assert!(matches!(a.verdict, Verdict::Recovered(_)));
            }
        }
    }
}

#[test]
fn relabelling_both_alphabets_and_states_preserves_the_verdict() {
    let mut large = cycle(10, &[1, 8, 4]);
    large.reverse();
    for x in large.iter_mut().flatten() {
        *x = 9 - *x;
    }
    let ts = [large, cycle(5, &[8, 1, 4])];
    let r = audit(&ts, BUDGET).unwrap();
    let a = r
        .audits
        .iter()
        .find(|a| matches!(a.verdict, Verdict::Obstruction(_)))
        .unwrap();
    assert_eq!((a.target, a.reference), (0, 1));
    assert_eq!(a.check(&ts, BUDGET), Ok(Some(true)));
}

#[test]
fn composite_probes_can_expose_a_difference_that_buttons_cannot() {
    let ts = [
        vec![vec![2, 0], vec![3, 1], vec![2, 1], vec![3, 0]],
        cycle(2, &[1]),
    ];
    let r = audit(&ts, BUDGET).unwrap();
    let a = &r.audits[2];
    assert_eq!(a.probes[0].images, [vec![0, 1]]);
    assert!(matches!(a.verdict, Verdict::Recovered(_)));
    assert_eq!(a.check(&ts, BUDGET), Ok(Some(true)));
}

#[test]
fn replay_rejects_modified_probes_effects_and_false_identities() {
    let ts = [cycle(2, &[1]), cycle(4, &[1])];
    let r = audit(&ts, BUDGET).unwrap();
    let verify = |v| {
        let a: Audit = serde_json::from_value(v).unwrap();
        assert_eq!(a.check(&ts, BUDGET), Ok(Some(false)));
    };
    let good = json!(r.audits[1]);
    let mut v = good.clone();
    v["probes"][0]["images"][0] = json!([]);
    verify(v);
    let mut v = good.clone();
    v["probes"][0]["collision"]["endpoints"] = json!([1, 0]);
    verify(v);
    let mut v = good.clone();
    v["probes"] = json!([]);
    verify(v);
    let mut v = good.clone();
    v["verdict"]["recovered"]["out"][1] = json!([usize::MAX]);
    verify(v);
    let mut v = good;
    v["verdict"]["recovered"]["next"][0][0] = json!(0);
    verify(v);
    // At the four-cycle the altered identity still fails. On the
    // two-cycle one step now separates it, invalidating universality.
    let mut v = json!(r.audits[2]);
    v["probes"] = json!([]);
    v["verdict"]["obstruction"]["words"] = json!([[], [0]]);
    v["verdict"]["obstruction"]["endpoints"] = json!([0, 1]);
    verify(v);
}

#[test]
fn malformed_tables_and_incomplete_work_remain_distinct() {
    assert!(audit(&[], 0).is_err());
    assert!(audit(&[vec![vec![1]]], 0).is_err());
    let ts = [cycle(2, &[1]), cycle(4, &[1])];
    let mut partial = false;
    for budget in 0..1000 {
        let r = audit(&ts, budget).unwrap();
        if r.finished {
            assert!(partial);
            return;
        }
        for a in r.audits {
            partial = true;
            assert_eq!(a.check(&ts, 0), Ok(None));
            assert_eq!(a.check(&ts, BUDGET), Ok(Some(true)));
        }
    }
    panic!("audit never completed")
}
