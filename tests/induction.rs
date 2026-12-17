use nietslov::{
    execute,
    induction::{extremes, forks, Conflict, Model, Space},
    Nat,
};
use serde_json::json;

fn sizes(m: &Model) -> (usize, usize) {
    let count = |v: &[usize]| v.iter().max().map_or(0, |x| x + 1);
    (count(&m.states), count(&m.actions))
}

#[test]
fn neither_hidden_states_nor_distinct_interactions_are_forced_alone() {
    let r = b"ABAC";
    let space = Space::discover(r, 100).unwrap().unwrap();
    let counts: Vec<_> = space
        .counts()
        .map(|(key, n)| (key, usize::try_from(n).unwrap()))
        .collect();
    assert_eq!(
        counts,
        [
            ((3, 2), 2),
            ((3, 3), 1),
            ((4, 1), 1),
            ((4, 2), 3),
            ((4, 3), 1)
        ]
    );
    assert_eq!(
        space.frontier().iter().map(sizes).collect::<Vec<_>>(),
        [(3, 2), (4, 1)]
    );
    let a = space.model(3, 2, &0u8.into()).unwrap();
    let b = space.model(3, 2, &1u8.into()).unwrap();
    assert_ne!(a, b);
    for m in [a, b] {
        assert!(m.check(r).unwrap().is_ok());
        assert_eq!(m.states[0], m.states[2]);
        assert_ne!(m.actions[0], m.actions[2]);
    }
    assert!(space.model(3, 2, &2u8.into()).is_none());
    assert!(space.model(3, 1, &0u8.into()).is_none());
    let both = Model {
        states: vec![7, 9, 7, 2],
        actions: vec![41; 3],
    };
    assert_eq!(both.check(r).unwrap(), Err(Conflict::Successor(0, 2)));
    assert_eq!(both.check(b"ABCC").unwrap(), Err(Conflict::Reading(0, 2)));
    assert!(both.check(b"AB").is_err());
}

#[test]
fn exact_extremes_survive_exhaustion_and_overlapping_suffixes() {
    let r = b"ABACAD";
    assert_eq!(forks(r), [vec![0, 2, 4]]);
    assert_eq!(forks(b"ABABACB"), [vec![0, 4]]);
    let limited =
        execute(&json!({"operation":"induce","readings":[0,1,0,2,0,3],"budget":0})).unwrap();
    assert_eq!(limited["finished"], false);
    assert_eq!(limited["forks"], json!([[0, 2, 4]]));
    assert_eq!(limited["extremes"], json!(extremes(r).unwrap()));
    assert!(limited.get("counts").is_none());
    assert!(Space::discover(r, 0).unwrap().is_none());
    assert_eq!(
        extremes(r).unwrap().iter().map(sizes).collect::<Vec<_>>(),
        [(4, 3), (6, 1)]
    );
    let space = Space::discover(r, 4096).unwrap().unwrap();
    assert_eq!(
        space.frontier().iter().map(sizes).collect::<Vec<_>>(),
        [(4, 3), (5, 2), (6, 1)]
    );
    let r = b"AABABABAB";
    let ends = extremes(r).unwrap();
    assert_eq!(ends[1].states, [0, 1, 2, 1, 2, 1, 2, 1, 2]);
    assert!(ends[1].check(r).unwrap().is_ok());
    let mut late = vec![0; 100_000];
    late.push(1);
    assert!(Space::discover(&late, 262144).unwrap().is_none());
    let ends = extremes(&late).unwrap();
    assert_eq!(
        ends.iter().map(sizes).collect::<Vec<_>>(),
        [(2, 2), (100_001, 1)]
    );
    assert!(ends.iter().all(|m| m.check(&late).unwrap().is_ok()));
}

#[test]
fn one_observation_has_no_interaction_and_renaming_changes_nothing() {
    assert!(Space::discover::<u8>(&[], 10).is_err());
    let space = Space::discover(&["only"], 1).unwrap().unwrap();
    assert_eq!(
        space.frontier(),
        [Model {
            states: vec![0],
            actions: vec![]
        }]
    );
    let query = |xs| {
        execute(&json!({"operation":"induce","readings":xs,"queries":[[3,2,1],[3,2,2]]})).unwrap()
    };
    let a = query(json!(["a", "b", "a", "c"]));
    assert_eq!(a, query(json!([[19],{"sensor":true},[19],null])));
    assert_eq!(a["models"][1], json!(null));
    let check = execute(&json!({"operation":"induce","readings":[2,1,2,3],"model":a["models"][0]}))
        .unwrap();
    assert_eq!(check["valid"], true);
    assert_eq!(check["rules"].as_array().unwrap().len(), 3);
    let fail = execute(&json!({
        "operation":"induce","readings":[2,1,2,3],
        "model":{"states":[0,1,0,2],"actions":[0,0,0]}
    }))
    .unwrap();
    assert_eq!(fail, json!({"valid":false,"conflict":{"successor":[0,2]}}));
}

#[test]
fn exact_addresses_can_exceed_u64_and_invalid_requests_fail() {
    let readings: Vec<_> = (0..41).collect();
    let space = Space::discover(&readings, 861).unwrap().unwrap();
    assert!(Space::discover(&readings, 860).unwrap().is_none());
    let count = space.counts().find(|&((_, k), _)| k == 12).unwrap().1;
    assert!(count > &Nat::from(u64::MAX));
    let address = count - 1u8;
    let m = space.model(41, 12, &address).unwrap();
    assert_eq!(sizes(&m), (41, 12));
    let index: serde_json::Value = serde_json::from_str(&address.to_string()).unwrap();
    let reply = execute(&json!({
        "operation":"induce","readings":readings, "queries":[[41,12,index]]
    }))
    .unwrap();
    assert_eq!(reply["models"][0], json!(m));
    for args in [
        json!({"operation":"induce","readings":[]}),
        json!({"operation":"induce","readings":[1],"queries":[[0,0,-1]]}),
        json!({"operation":"induce","readings":[1],"queries":[[1,0]]}),
        json!({"operation":"induce","readings":[1],"model":{"states":[0],"actions":[]},"budget":1}),
    ] {
        assert!(execute(&args).is_err());
    }
}
