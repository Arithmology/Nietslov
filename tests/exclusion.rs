use nietslov::{
    exclusion::{Proof, System},
    execute, Rational as Q,
};
use serde_json::json;

fn q(n: i32, d: i32) -> Q {
    Q::new(n.into(), d.into())
}

#[test]
fn the_same_infinite_orbit_has_hits_gaps_and_unattainable_limits() {
    let seeds = [q(0, 1)];
    let actions = [(q(1, 3), q(0, 1)), (q(1, 3), q(2, 3))];
    let sys = System::new(&seeds, &actions).unwrap();
    let mut cases = [
        (
            q(2, 9),
            Proof::Hit {
                seed: 0,
                word: vec![1, 0],
            },
        ),
        (
            q(1, 6),
            Proof::Separated {
                points: vec![q(1, 6), q(1, 2)],
                bounds: vec![q(1, 18), q(1, 6)],
            },
        ),
        (
            q(1, 12),
            Proof::Limit {
                points: vec![q(1, 12), q(1, 4), q(3, 4)],
                cycle: vec![1, 0],
                suffix: vec![0],
            },
        ),
    ];
    for (t, p) in &cases {
        assert_eq!(sys.discover(t, 10).unwrap().as_ref(), Some(p));
        assert!(sys.verify(t, p));
    }
    for (t, p) in &mut cases {
        match p {
            Proof::Hit { word, .. } => word.reverse(),
            Proof::Separated { bounds, .. } => bounds[0] += q(1, 1000),
            Proof::Dense { .. } => unreachable!(),
            Proof::Limit { points, .. } => {
                points.pop();
            }
        }
        assert!(!sys.verify(t, p));
    }
}

#[test]
fn resets_reflections_multiple_seeds_and_integer_residues() {
    let seeds = [q(1, 2), q(3, 2)];
    let actions = [(q(0, 1), q(7, 2)), (q(-1, 1), q(0, 1))];
    let sys = System::new(&seeds, &actions).unwrap();
    for (t, seed, word) in [(3, 1, vec![]), (-7, 0, vec![0, 1]), (-3, 1, vec![1])] {
        let p = sys.discover(&q(t, 2), 16).unwrap().unwrap();
        assert_eq!(p, Proof::Hit { seed, word });
        assert!(sys.verify(&q(t, 2), &p));
    }
    for t in [q(0, 1), q(5, 2)] {
        let p = sys.discover(&t, 2).unwrap().unwrap();
        assert!(matches!(p, Proof::Separated { .. }) && sys.verify(&t, &p));
    }
    let shifts = [(q(1, 1), q(2, 3)), (q(1, 1), q(-4, 3))];
    let sys = System::new(&seeds[..1], &shifts).unwrap();
    let t = q(1, 6);
    let p = sys.discover(&t, 1).unwrap().unwrap();
    assert!(sys.verify(&t, &p));
    assert_eq!(
        p,
        Proof::Separated {
            points: vec![t],
            bounds: vec![q(1, 3)]
        }
    );
    assert!(System::new(&[], &shifts).is_err());
    assert!(System::new(&seeds, &[])
        .unwrap()
        .discover(&q(0, 1), 1)
        .unwrap()
        .is_some());
}

#[test]
fn a_contraction_is_needed_even_when_the_inverse_graph_has_a_cycle() {
    let seeds = [q(1, 1)];
    for (a, limit) in [(q(-1, 2), true), (q(-1, 1), false), (q(3, 1), false)] {
        let actions = [(a, q(0, 1)), (q(2, 1), q(0, 1))];
        let sys = System::new(&seeds, &actions).unwrap();
        let t = q(0, 1);
        let p = sys.discover(&t, 1).unwrap().unwrap();
        assert!(sys.verify(&t, &p));
        assert_eq!(matches!(p, Proof::Limit { .. }), limit);
        for cycle in [vec![], vec![1], vec![8]] {
            assert!(!sys.verify(
                &t,
                &Proof::Limit {
                    points: vec![t.clone()],
                    cycle,
                    suffix: vec![]
                }
            ));
        }
    }
}

#[test]
fn exhaustion_and_tampering_never_become_proofs() {
    let mut r = json!({"operation":"exclusion","seeds":[0],"updates":[["2/3",0],["2/3","1/3"],[0,"1/6"]],"target":"1/2","budget":64});
    assert_eq!(execute(&r).unwrap(), json!({"status":"unknown"}));
    r["updates"] = json!([["1/3", 0], ["1/3", "2/3"]]);
    r["budget"] = json!(0);
    assert_eq!(execute(&r).unwrap(), json!({"status":"unknown"}));
    r["budget"] = json!(null);
    for target in ["1/4", "1/2", "2/9"] {
        r["target"] = json!(target);
        r["proof"] = json!(null);
        assert!(execute(&r).is_err());
        r.as_object_mut().unwrap().remove("proof");
        r["proof"] = execute(&r).unwrap();
        assert_eq!(execute(&r).unwrap(), json!({"valid":true}));
        r["target"] = json!(0);
        assert_eq!(execute(&r).unwrap(), json!({"valid":false}));
    }
    for bad in [
        json!({"status":"unknown"}),
        json!({"status":"hit","seed":0,"word":[],"extra":1}),
    ] {
        r["proof"] = bad;
        assert!(execute(&r).is_err());
    }
    r["proof"] = json!({"status":"separated","points":["0"],"bounds":["0"]});
    assert_eq!(execute(&r).unwrap(), json!({"valid":false}));
    r["updates"] = json!([[1, "1/0"]]);
    assert!(execute(&r).is_err());
}

#[test]
fn dense_orbit_requires_both_coverage_and_arithmetic_exclusion() {
    let seeds = [q(0, 1)];
    for n in [3, 5, 7, 9, 11, 15, 21, 35] {
        for a in [n - 1, (n + 1) / 2] {
            let actions = [(q(a, n), q(0, 1)), (q(a, n), q(n - a, n))];
            let sys = System::new(&seeds, &actions).unwrap();
            let t = q(1, 2 * n * n);
            let proof = sys.discover(&t, 1).unwrap().unwrap();
            assert_eq!(
                proof,
                Proof::Dense {
                    points: vec![t.clone()],
                    divisor: 2.into()
                }
            );
            assert!(sys.verify(&t, &proof));
            assert!(!sys.verify(&q(3, 2), &proof));
            for bad in [0, 1, 2 * n, 13] {
                assert!(!sys.verify(
                    &t,
                    &Proof::Dense {
                        points: vec![t.clone()],
                        divisor: bad.into()
                    }
                ));
            }
        }
    }
    let mut r = json!({"operation":"exclusion","seeds":[0],"updates":[["2/3",0],["2/3","1/3"]],"target":"1/2"});
    r["proof"] = execute(&r).unwrap();
    assert_eq!(
        r["proof"],
        json!({"status":"limit","points":["1/2"],"divisor":2})
    );
    assert_eq!(execute(&r).unwrap(), json!({"valid":true}));
    r["updates"] = json!([["1/3", 0], ["1/3", "2/3"]]);
    assert_eq!(execute(&r).unwrap(), json!({"valid":false}));
    r["updates"] = json!([["2/3", 0], ["2/3", "1/3"], [0, "1/2"]]);
    assert_eq!(execute(&r).unwrap(), json!({"valid":false}));
}

#[test]
fn a_full_budget_still_allows_a_pending_witness() {
    // At 2, the first predecessor is the seed. The second would
    // overflow the table. The first is still a valid route.
    let seeds = [q(0, 1)];
    let actions = [(q(1, 1), q(2, 1)), (q(1, 1), q(1, 1))];
    let sys = System::new(&seeds, &actions).unwrap();
    let t = q(2, 1);
    let p = sys.discover(&t, 2).unwrap().unwrap();
    assert_eq!(
        p,
        Proof::Hit {
            seed: 0,
            word: vec![0]
        }
    );
    assert!(sys.verify(&t, &p));
}

#[test]
fn arithmetic_exclusion_propagates_through_multiple_predecessors() {
    let seeds = [q(0, 1)];
    for n in [3, 5, 7, 11] {
        let actions = [(q(n, n + 1), q(0, 1)), (q(n, n + 1), q(1, n + 1))];
        let sys = System::new(&seeds, &actions).unwrap();
        let t = q(n, 2 * (n + 1));
        assert!(sys.discover(&t, 1).unwrap().is_none());
        let proof = sys.discover(&t, 2).unwrap().unwrap();
        assert_eq!(
            proof,
            Proof::Dense {
                points: vec![t.clone(), q(1, 2)],
                divisor: n.into()
            }
        );
        assert!(sys.verify(&t, &proof));
        let broken = Proof::Dense {
            points: vec![t.clone()],
            divisor: n.into(),
        };
        assert!(!sys.verify(&t, &broken));
    }
}

#[test]
fn no_target_or_modulus_is_needed_to_exclude_whole_progressions() {
    let mut r = json!({"operation":"exclusion","seeds":[0],"updates":[[3,0],[3,1]]});
    let result = execute(&r).unwrap();
    let classes = result["classes"].as_array().unwrap();
    assert_eq!(
        classes
            .iter()
            .map(|c| c["modulus"].as_u64().unwrap())
            .collect::<Vec<_>>(),
        [3, 9, 27, 81]
    );
    assert_eq!(classes[3]["reachable"].as_array().unwrap().len(), 16);
    assert!(classes[3]["excluded"]
        .as_array()
        .unwrap()
        .contains(&json!(64)));
    r["proof"] = result;
    assert_eq!(execute(&r).unwrap(), json!({"valid":true}));
    r["updates"] = json!([[3, 0], [3, 1], [0, 2]]);
    assert_eq!(execute(&r).unwrap(), json!({"valid":false}));
    r.as_object_mut().unwrap().remove("proof");
    r["target"] = json!(64);
    assert_eq!(execute(&r).unwrap()["word"], json!([2, 1, 0, 1]));
    r["target"] = json!(null);
    r["budget"] = json!(4);
    assert_eq!(execute(&r).unwrap(), json!({"status":"unknown"}));
}

#[test]
fn reductions_respect_denominators_negative_signs_and_certificate_order() {
    let seeds = [q(0, 1)];
    let actions = [(q(-1, 3), q(-2, 3))];
    let sys = System::new(&seeds, &actions).unwrap();
    let proofs = sys.exclusions(5).unwrap();
    assert_eq!(proofs.len(), 1);
    let mut p = proofs[0].clone();
    assert_eq!((p.modulus, &p.excluded), (2, &vec![1]));
    assert!(sys.verify_residues(&p));
    p.modulus = 3;
    p.excluded.push(2);
    assert!(!sys.verify_residues(&p));
    p.modulus = usize::MAX;
    assert!(!sys.verify_residues(&p));
    let actions = [(q(3, 1), q(0, 1)), (q(3, 1), q(1, 1))];
    let sys = System::new(&seeds, &actions).unwrap();
    let mut p = sys.exclusions(5).unwrap().pop().unwrap();
    p.reachable.swap(0, 1);
    assert!(!sys.verify_residues(&p));
    p.reachable[0] = 0;
    assert!(!sys.verify_residues(&p));
    p.reachable = vec![0, 2];
    p.excluded = vec![1];
    assert!(!sys.verify_residues(&p));
    let actions = [(q(1, 1), q(1, 1))];
    assert!(System::new(&seeds, &actions)
        .unwrap()
        .exclusions(4096)
        .unwrap()
        .is_empty());
}
