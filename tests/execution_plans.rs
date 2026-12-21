#[path = "../experiments/bracelet.rs"]
mod bracelet;
use nietslov::{
    goal::{discover, discover_with_resources as solve, Answer, Resources, DEFAULT_BUDGET},
    linear,
    sweep::{Objective, Sweep},
    Nat, Rational,
};

#[test]
fn more_work_cannot_disable_a_proved_orbit_scan() {
    let problem = &bracelet::question(13, 7, 1);
    let c = discover(problem, DEFAULT_BUDGET).certificate.unwrap();
    let expected = bracelet::control(13, 7, 1).0.to_string();
    assert!(matches!(&c.answer,Answer::Count{count} if count==&expected));
    let alternate = bracelet::alternate(13, 7, 1);
    assert_eq!(
        discover(&alternate, DEFAULT_BUDGET)
            .certificate
            .unwrap()
            .answer,
        c.answer
    );
    assert!(c.verify());
    for work in [13usize.pow(4) - 1, 13usize.pow(4)] {
        let limits = Resources {
            table_bytes: 4096,
            workers: std::num::NonZeroUsize::new(1),
            work,
        };
        let r = solve(problem, limits);
        assert_eq!(r.certificate.unwrap().answer, c.answer);
        assert!(c.verify_with_resources(limits).unwrap());
    }
}

#[test]
fn integer_execution_keeps_lean_and_the_original_request() {
    let q = "Space a,b,c,d,e,f,g,h in 1..4; where a=b & c=d & e=f & g=h; count";
    for s in [q.to_owned(), format!("{q:<1025}")] {
        let d = solve(&s, Resources::default());
        let c = d.certificate.unwrap();
        assert_eq!(c.problem, s);
        assert_eq!(
            c.answer,
            Answer::Count {
                count: "256".into()
            }
        );
        assert_eq!(d.work, 80);
        assert!(c.verify());
        assert!(c
            .lean_source_with_resources(Resources::with_work(100000))
            .is_ok());
        assert!(discover(&s, d.work - 1).certificate.is_none());
    }
    let goal = "Space x,y in [-1,1,1]; where x=y; expectation max(x,y)";
    let c = discover(goal, DEFAULT_BUDGET).certificate.unwrap();
    assert_eq!(
        c.answer,
        Answer::Value {
            value: "3/5".into()
        }
    );
    assert!(c.lean_source().is_ok());
    let pairs = "Space a,b,c,d in 1..8; where a=b & c=d; count";
    let d = discover(pairs, 144);
    assert_eq!(d.work, 144);
    assert_eq!(
        d.certificate.unwrap().answer,
        Answer::Count { count: "64".into() }
    );
    let large = "Space x in [1000000]; where x>0; sum x^12";
    let c = discover(large, DEFAULT_BUDGET).certificate.unwrap();
    assert_eq!(
        c.answer,
        Answer::Value {
            value: format!("1{}", "0".repeat(72))
        }
    );
    assert!(c.verify());
    assert!(
        discover("Space x in 0..4; where x>0; sum 1/x", DEFAULT_BUDGET)
            .certificate
            .is_none()
    );
}

#[test]
fn retaining_an_optimizer_respects_both_budgets_and_ties() {
    let ids = (0..16)
        .map(|i| format!("x{i}"))
        .collect::<Vec<_>>()
        .join(",");
    let sum = (0..16)
        .step_by(2)
        .map(|i| format!("x{i}*x{}", i + 1))
        .collect::<Vec<_>>()
        .join("+");
    for extra in ["", "where x0>=0; "] {
        for (verb, v) in [("maximum", "8"), ("maximizer", "8"), ("minimizer", "0")] {
            let q = format!("Space {ids} in 0..1; {extra}{verb} {sum}");
            let r = solve(&q, Resources::default());
            let mut c = r.certificate.unwrap();
            assert!(c.verify());
            assert_eq!(r.work, 48);
            let limits = Resources {
                work: r.work,
                table_bytes: r.resources.unwrap().peak_table_bytes,
                workers: None,
            };
            assert!(c.verify_with_resources(limits).unwrap());
            assert!(c
                .verify_with_resources(Resources {
                    table_bytes: limits.table_bytes - 1,
                    ..limits
                })
                .is_err());
            assert!(discover(&q, r.work - 1).certificate.is_none());
            match &mut c.answer {
                Answer::Value { value } if verb == "maximum" => assert_eq!(value, v),
                Answer::Extremum { value, example, .. } if verb != "maximum" => {
                    assert_eq!(value, v);
                    assert_eq!(example.len(), 16);
                    example.insert("x0".into(), "9".into());
                    assert!(!c.verify());
                }
                _ => panic!("wrong answer kind"),
            }
        }
    }
    // The full product visits (1,0) before (0,1). A forward traversal
    // that simply kept the first optimal prefix would reverse this tie.
    let q = format!("Space {ids} in 0..1; where x0+x1=1; maximizer x0+x1");
    let c = discover(&q, DEFAULT_BUDGET).certificate.unwrap();
    assert!(c.verify());
    let Answer::Extremum { example, .. } = c.answer else {
        panic!()
    };
    assert_eq!(example["x0"], "1");
    assert_eq!(example["x1"], "0");
}

#[test]
fn fixed_response_mass_counts_once_after_every_observation() {
    let mut s = Sweep::new(vec![
        vec![vec![9, 8]; 3],
        vec![vec![0, 0], vec![0, 0], vec![1, 1]],
        vec![vec![0, 0], vec![0, 1]],
    ])
    .unwrap();
    s.observe(0, &[9, 0, 0]).unwrap();
    s.observe(0, &[9, 0, 0]).unwrap();
    for objective in [Objective::Worst, Objective::Mean] {
        let best = s.next_probe(objective).unwrap();
        assert_eq!(best, s.split(1).unwrap());
        assert_eq!(best.worst, Nat::from(6u8));
        assert_eq!(best.sum_squares, Nat::from(72u8));
    }
    s.observe(1, &[8, 0, 1]).unwrap();
    assert_eq!(s.remaining(), Nat::from(6u8));
    assert_eq!(s.split(0).unwrap().sum_squares, Nat::from(36u8));
    assert!(s.next_probe(Objective::Worst).is_none());
}

#[test]
fn interleaved_blocks_keep_earliest_ports_and_project_cross_block_queries() {
    let q = |x: i32| Rational::from_integer(x.into());
    let mut rows = vec![vec![q(0); 20]; 18];
    for i in 0..8 {
        rows[i][7 - i] = q(2);
        rows[i][15 - i] = q(3);
        rows[8 + i][7 - i] = q(4);
        rows[8 + i][15 - i] = q(6);
    }
    let query = (0..20)
        .map(|j| {
            if j < 8 {
                q(1)
            } else if j < 16 {
                q(3) / q(2)
            } else {
                q(0)
            }
        })
        .collect::<Vec<_>>();
    let mut miss = query.clone();
    miss[16] = q(1);
    let f = linear::factor(&rows, &[query, miss]).unwrap();
    assert_eq!(f.ports, (0..8).collect::<Vec<_>>());
    assert_eq!(f.queries, [Some(vec![q(1) / q(2); 8]), None]);
    for (i, w) in f.weights.iter().enumerate() {
        for (j, a) in w.iter().enumerate() {
            assert_eq!(
                *a,
                q(if i < 16 && i % 8 == j {
                    1 + (i / 8) as i32
                } else {
                    0
                })
            );
        }
    }
    rows[17].pop();
    assert!(linear::factor(&rows, &[]).is_err());
}
