use nietslov::{finite, grid, linear, relation::*, Int, Nat, Rational};
use num_traits::{One, Zero};
use serde_json::json;
fn q(x: i32) -> Rational {
    Rational::from_integer(x.into())
}
#[test]
fn projection_and_membership() {
    let rows = vec![vec![q(0), q(3)], vec![q(2), q(0)], vec![q(1), q(2)]];
    let model = linear::factor(&rows, &[vec![q(7), q(5)]]).unwrap();
    assert_eq!(model.ports, [0, 1]);
    assert_eq!(model.queries, [Some(vec![q(5) / q(3), q(7) / q(2)])]);
    assert_eq!(
        linear::factor(&[vec![q(0), q(1)]], &[vec![q(1), q(1)]])
            .unwrap()
            .queries,
        [None]
    );
    assert!(linear::factor_mod(&[vec![Int::from(2)]], &[], &Int::from(4)).is_err());
    let kernel = linear::nullspace(&[vec![q(1), q(2), q(3)], vec![q(2), q(4), q(6)]]).unwrap();
    assert_eq!(
        kernel.basis,
        vec![vec![q(-2), q(1), q(0)], vec![q(-3), q(0), q(1)]]
    );
}
#[test]
fn graph_round_trips_and_validates_counts() {
    for width in 0..8u32 {
        let b = Nat::from(width);
        let expr = json!(["-", "x0", ["*", 2, "x1"]]);
        let graph = grid::index(&[b.clone(), b], &expr, None, None, false)
            .unwrap()
            .graph
            .unwrap();
        let mut count = Nat::zero();
        for x in 0..=width {
            for y in 0..=width {
                let point = [Nat::from(x), Nat::from(y)];
                let rank = graph.address(&point).unwrap();
                assert_eq!(rank.is_some(), x >= 2 * y);
                if let Some(i) = rank {
                    assert_eq!(graph.point(&i).unwrap(), point);
                    count += 1u32;
                }
            }
        }
        assert_eq!(&count, graph.count());
        assert!(graph.point(&count).is_err());
        assert!(grid::Graph::restore(
            2,
            graph.order().to_vec(),
            graph.nodes().to_vec(),
            graph.root(),
            count + 1u32
        )
        .is_err());
    }
    let limited = grid::index(&[Nat::one()], &json!("x0"), None, Some(0), true).unwrap();
    assert!(limited.graph.is_none());
}
#[test]
fn failure_preserves_projection_and_returns_minimal_witnesses() {
    let table = |i| {
        vec![
            Row::from([(Key::Site(i), q(0)), (Key::Hidden("a".into()), q(0))]),
            Row::from([(Key::Site(i), q(1)), (Key::Hidden("a".into()), q(1))]),
        ]
    };
    let mut d = Decoder::new(3, vec![table(0), table(2)]).unwrap();
    d.observe(&[q(1), q(0), q(1)]).unwrap();
    assert_eq!(d.observe(&[q(0), q(1), q(1)]).unwrap(), Some(0));
    assert_eq!(d.observe(&[q(0), q(4), q(1)]).unwrap(), Some(0));
    assert_eq!(d.ports(), [0]);
    assert_eq!(d.read(&[q(3)]).unwrap(), [q(3), q(0), q(3)]);
    let c = &d.conflicts()[0];
    assert_eq!(c.terms, vec![(0, q(0)), (2, q(1))]);
    for (i, row) in c.witnesses.iter().enumerate() {
        for (j, (site, x)) in c.terms.iter().enumerate() {
            assert_eq!(row[&Key::Site(*site)] == *x, i != j);
        }
    }
}
#[test]
fn constrained_subsets_agree_with_enumeration() {
    for mask in 0..128usize {
        let rows: Vec<Vec<_>> = (0..3)
            .map(|i| (0..6).map(|j| Nat::from((mask >> (i + j)) & 3)).collect())
            .collect();
        let low = vec![Nat::one(); 3];
        let high = vec![Nat::from(4u8); 3];
        let mut expected = Vec::new();
        for bits in 0..64 {
            let set: Vec<usize> = (0..6).filter(|&j| bits & (1 << j) != 0).collect();
            if rows.iter().all(|row| {
                let s: Nat = set.iter().map(|&j| &row[j]).sum();
                s >= low[0] && s <= high[0]
            }) {
                expected.push(set);
            }
        }
        expected.sort_unstable();
        assert_eq!(
            finite::supports(&rows, &low, Some(&high)).unwrap(),
            expected
        );
    }
}
#[test]
fn explicit_stack_handles_deep_search() {
    nietslov::experiments::depth().unwrap();
}

#[test]
fn string_labels_keep_input_order() {
    let solve = |op: &str, v: &serde_json::Value| nietslov::Session::default().call(op, v);
    let r = solve(
        "reachable",
        &json!({"graph":{"b":["a"],"a":["b"]},"starts":["b"]}),
    )
    .unwrap();
    assert_eq!(r, json!({"states":["b","a"],"distances":[0,1]}));
    assert_eq!(
        solve("cycles", &json!({"successor":{"b":"a","a":"b"}})).unwrap(),
        json!([["b", "a"]])
    );
}

#[test]
fn independent_columns_and_contradictory_bounds() {
    let v = |xs: &[u32]| xs.iter().copied().map(Nat::from).collect::<Vec<_>>();
    let rows = [
        v(&[0, 1, 0, 1, 0]),
        v(&[1, 0, 1, 0, 0]),
        v(&[0, 0, 0, 0, 0]),
    ];
    let mut expected = Vec::new();
    for x in [0, 2] {
        for y in [1, 3] {
            let mut pair = vec![x, y];
            pair.sort();
            expected.push(pair.clone());
            pair.push(4);
            expected.push(pair);
        }
    }
    expected.sort();
    assert_eq!(
        finite::supports(&rows, &v(&[1, 1, 0]), None).unwrap(),
        expected
    );
    assert!(finite::supports(&rows, &v(&[1, 1, 1]), None)
        .unwrap()
        .is_empty());
    assert!(
        finite::supports(&rows, &v(&[1, 2, 0]), Some(&v(&[1, 1, 0])))
            .unwrap()
            .is_empty()
    );
}

#[test]
fn fractional_intervals_and_primitives() {
    let x = json!(["-", ["*", "1/3", "x0"], "1/2"]);
    let r = grid::index(&[4u32.into()], &x, None, None, true).unwrap();
    assert_eq!(r.trace[0].interval, (-q(1) / q(2), q(5) / q(6)));
    let g = r.graph.unwrap();
    assert_eq!(g.count(), &Nat::from(3u32));
    assert_eq!(g.point(&Nat::zero()).unwrap(), [Nat::from(2u32)]);
    let t = nietslov::polynomial::PolynomialTest::new(&[4u32.into()], &x).unwrap();
    assert_eq!(
        t.terms(),
        &[(vec![0], Int::from(-3)), (vec![1], Int::from(2))]
    );
}

#[test]
fn disconnected_laws_keep_witness_order_and_detect_an_impossible_suffix() {
    // Each pair admits two choices, but later pairs do not depend on them.
    let mut tables = Vec::new();
    for i in 0..24 {
        let a = Key::Hidden(format!("a{i}"));
        let choices = vec![Row::from([(a.clone(), q(0))]), Row::from([(a, q(1))])];
        tables.extend([choices.clone(), choices]);
    }
    tables.push(vec![Row::from([(Key::Site(0), q(0))])]);
    let mut d = Decoder::new(1, tables.clone()).unwrap();
    assert_eq!(d.observe(&[q(1)]).unwrap(), Some(0));
    let witness = &d.conflicts()[0].witnesses[0];
    assert_eq!(witness.len(), 25);
    assert_eq!(witness.get_index(24).unwrap().0, &Key::Site(0));
    tables.push(vec![Row::from([(Key::Site(0), q(1))])]);
    assert!(Decoder::new(1, tables).is_err());
}
