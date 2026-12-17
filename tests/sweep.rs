use nietslov::{
    sweep::{successor_sweep, Objective, Sweep},
    Nat, Session,
};
use serde_json::json;
use std::collections::{BTreeSet, HashMap};

#[test]
fn product_partitions_match_direct_enumeration() {
    let a = vec![vec![2, 0, 9], vec![2, 0, 9], vec![3, 0, 2], vec![3, 1, 1]];
    let b = vec![
        vec![0, 7, usize::MAX],
        vec![0, 6, usize::MAX],
        vec![1, 6, 0],
    ];
    let mut s = Sweep::new(vec![a.clone(), b.clone()]).unwrap();
    let mut live: Vec<_> = a
        .iter()
        .flat_map(|x| b.iter().map(move |y| (x, y)))
        .collect();
    for q in 0..=3 {
        assert_eq!(s.remaining(), Nat::from(live.len()));
        assert_eq!(
            s.behaviors(),
            Nat::from(live.iter().collect::<BTreeSet<_>>().len())
        );
        for p in 0..3 {
            let mut buckets = HashMap::new();
            for (x, y) in &live {
                *buckets.entry((x[p], y[p])).or_insert(0usize) += 1;
            }
            let split = s.split(p).unwrap();
            assert_eq!(split.worst, Nat::from(*buckets.values().max().unwrap()));
            assert_eq!(
                split.sum_squares,
                Nat::from(buckets.values().map(|n| n * n).sum::<usize>())
            );
        }
        if q < 3 {
            s.observe(q, &[a[0][q], b[0][q]]).unwrap();
            live.retain(|(x, y)| x[q] == a[0][q] && y[q] == b[0][q]);
        }
    }
    assert_eq!(s.resolved().unwrap(), [a[0].as_slice(), b[0].as_slice()]);
    assert_eq!(s.remaining(), Nat::from(2u8));
    assert!(s.next_probe(Objective::Mean).is_none());
}

#[test]
fn arbitrary_precision_and_atomic_batches() {
    let mut session = Session::default();
    let start = session
        .execute(&json!({"operation":"sweep","factors":vec![vec![vec![0],vec![1]];180]}))
        .unwrap();
    assert_eq!(
        start["remaining"].to_string(),
        (Nat::from(1u8) << 180usize).to_string()
    );
    assert_eq!(start["probe"]["worst"], 1);
    assert_eq!(start["probe"]["sum_squares"], start["remaining"]);
    let mut batch = json!({"operation":"sweep","model":"current","observations":[[0,vec![1;180]],[0,vec![0;180]]]});
    assert!(session.execute(&batch).is_err());
    batch["observations"] = json!([]);
    assert_eq!(session.execute(&batch).unwrap(), start);
    for args in [
        json!({"factors":[]}),
        json!({"factors":[[[0],[]]]}),
        json!({"factors":[[[0]],[]]}),
        json!({"model":"current","objective":"random"}),
        json!({"model":"current","observations":[[0,[]]]}),
    ] {
        assert!(session.call("sweep", &args).is_err());
    }
}

fn behaviors(n: usize) -> BTreeSet<Vec<usize>> {
    // Characterize the functions by all of their fixed sets, independently
    // of decomposition into cycles and trees.
    (0..n.pow(n as u32))
        .map(|code| {
            let valid: Vec<_> = (0..1usize << n)
                .filter(|x| {
                    (0..n).all(|i| {
                        let j = code / n.pow(i as u32) % n;
                        x >> i & 1 <= x >> j & 1
                    })
                })
                .collect();
            (0..1usize << n)
                .map(|s| {
                    valid
                        .iter()
                        .filter(|&&x| x & s == s)
                        .fold((1 << n) - 1, |a, x| a & x)
                })
                .collect()
        })
        .collect()
}

#[test]
fn conditional_counts_match_every_four_site_behavior() {
    let worlds = behaviors(4);
    assert_eq!(worlds.len(), 185);
    for probes in [[0, 3, 5, 6], [1, 2, 4, 8]] {
        let mut transcripts = BTreeSet::new();
        for row in &worlds {
            let mut history = vec![];
            transcripts.insert(history.clone());
            for p in probes {
                history.push((p, row[p]));
                transcripts.insert(history.clone());
            }
        }
        for h in transcripts {
            let live: Vec<_> = worlds
                .iter()
                .filter(|w| h.iter().all(|&(q, a)| w[q] == a))
                .cloned()
                .collect();
            let table = Sweep::new(vec![live.clone()]).unwrap();
            for p in 0..16 {
                let outcome = successor_sweep(4, &h, Some(&[p]), Objective::Worst).unwrap();
                let n = outcome.remaining;
                let s = outcome.split;
                if n == 1 {
                    assert_eq!(
                        outcome.resolved.unwrap(),
                        [live[0][1], live[0][2], live[0][4], live[0][8]]
                    );
                }
                assert_eq!(n as usize, live.len());
                assert_eq!(s, (n > 1).then(|| table.split(p).unwrap()));
            }
        }
    }
}

#[test]
fn scale_and_unsatisfiable_histories() {
    let outcome = successor_sweep(14, &[], None, Objective::Worst).unwrap();
    assert_eq!(outcome.remaining, 2_931_372_103_465_148);
    let s = outcome.split.unwrap();
    assert_eq!(s.probe, 31);
    assert_eq!(s.worst, Nat::from(27_673_147_380_364u64));
    // Each singleton settles alone but their union grows. Possible for
    // general closure, impossible for the union of forward orbits.
    assert!(successor_sweep(3, &[(1, 1), (2, 2), (3, 7)], None, Objective::Mean).is_err());
    assert!(successor_sweep(3, &[(0, 1)], None, Objective::Mean).is_err());
    assert!(successor_sweep(3, &[(1, 2)], None, Objective::Mean).is_err());
    assert!(successor_sweep(3, &[], Some(&[]), Objective::Mean).is_err());
    assert!(successor_sweep(15, &[], None, Objective::Mean).is_err());
    let mut session = Session::default();
    let x = session
        .call("successor_sweep", &json!({"sites":3,"probes":[[]]}))
        .unwrap();
    assert_eq!(x["probe"]["status"], "unresolved");
}

#[test]
fn ranking_and_resumption_respect_the_declared_family() {
    // The 4/4 split minimizes the worst case. The 5/1/1/1 split minimizes the mean.
    let rows = vec![
        vec![0, 0],
        vec![0, 0],
        vec![0, 0],
        vec![1, 0],
        vec![1, 1],
        vec![1, 2],
        vec![1, 3],
        vec![0, 0],
    ];
    let mut session = Session::default();
    let start = session.call("sweep", &json!({"factors":[rows]})).unwrap();
    assert_eq!(start["probe"]["column"], 0);
    assert_eq!(start["probe"]["worst"], 4);
    let mean = session
        .call("sweep", &json!({"model":"current","objective":"mean"}))
        .unwrap();
    assert_eq!(mean["probe"]["column"], 1);
    assert_eq!(mean["probe"]["sum_squares"], 28);
    let partial = session
        .call(
            "sweep",
            &json!({"model":"current","observations":[[1,[0]]],"column":1}),
        )
        .unwrap();
    assert_eq!(partial["probe"]["status"], "unresolved");
    let end = session
        .call(
            "sweep",
            &json!({"model":"current","observations":[[0,[0]]]}),
        )
        .unwrap();
    assert_eq!(
        end,
        json!({"remaining":4,"behaviors":1,"resolved":[[0,0]],"probe":{"status":"complete"}})
    );
    let end = session
        .call(
            "successor_sweep",
            &json!({"sites":3,"observations":[[[0],[0,1]],[[1],[1]],[[2],[2]]]}),
        )
        .unwrap();
    assert_eq!(end["resolved"], json!([[0, 1], [1], [2]]));
}
