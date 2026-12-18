use nietslov::{
    construction::{discover, discover_with, Outcome, Problem, Strategy, DEFAULT_BUDGET},
    execute, wire,
};
use serde_json::json;

fn run(counts: &[usize]) -> Problem {
    Problem::Run {
        power: 3,
        counts: counts.to_vec(),
    }
}

#[test]
#[ignore = "requires Lean 4.37.1 on PATH"]
fn lean_checks_growth_and_the_quantified_problem() {
    for question in [
        Problem::Sum {
            power: 3,
            terms: 3,
            value: 2,
        },
        run(&[2, 3, 4, 4, 3, 2]),
        run(&[4, 4]),
        run(&[3, 4, 4, 3, 2, 1]),
        Problem::Run {
            power: 4,
            counts: vec![1, 2],
        },
    ] {
        let c = discover(&question, DEFAULT_BUDGET)
            .unwrap()
            .certificate
            .unwrap();
        let result = execute(&json!({"operation":"verify", "verifier":"lean",
            "certificate":wire::family_certificate(&c)}))
        .unwrap();
        assert_eq!(
            result,
            json!({"valid":true,"problem":question,"verifier":"lean"})
        );
    }
}

#[test]
fn a_longer_question_supplies_the_requested_pair() {
    let original = run(&[4, 4]);
    let direct = discover_with(&original, DEFAULT_BUDGET, Strategy::Direct).unwrap();
    assert_eq!(direct.work, 0);
    assert!(direct.certificate.is_none());
    for strategy in [
        Strategy::Nearest,
        Strategy::Blind,
        Strategy::Extend,
        Strategy::Auto,
    ] {
        let d = discover_with(&original, DEFAULT_BUDGET, strategy).unwrap();
        let trace = d.auxiliary.unwrap();
        assert_eq!(trace.blocked, [0, 1]);
        let last = trace.attempts.last().unwrap();
        assert!(matches!(last.outcome, Outcome::Verified));
        assert_ne!(last.question, original);
        assert!(!last.rounds.is_empty());
        let c = d.certificate.unwrap();
        assert_eq!(c.problem, original);
        assert_eq!(c.rows.len(), 2);
        assert!(c.verify());
    }
}

#[test]
fn moving_an_odd_power_requires_checking_the_new_start() {
    for counts in [
        &[1, 2, 3, 4, 4, 3][..],
        &[3, 4, 4, 3, 2, 1],
        &[1, 2, 3, 4, 4],
        &[4, 4, 3, 2, 1],
    ] {
        let problem = run(counts);
        let d = discover(&problem, DEFAULT_BUDGET).unwrap();
        let trace = d.auxiliary.unwrap();
        let attempt = trace.attempts.last().unwrap();
        assert!(attempt.transfer.is_some());
        assert!(attempt.moved_index.is_some());
        let mut c = d.certificate.unwrap();
        assert_eq!(c.problem, problem);
        assert!(c.verify());
        c.problem = attempt.question.clone();
        assert!(!c.verify());
    }
}

#[test]
fn even_powers_can_only_extend_forwards() {
    for power in [2, 4] {
        let problem = Problem::Run {
            power,
            counts: vec![3, 4],
        };
        let d = discover(&problem, DEFAULT_BUDGET).unwrap();
        let trace = d.auxiliary.unwrap();
        for attempt in &trace.attempts {
            assert!(attempt.transfer.is_none() && attempt.moved_index.is_none());
            let Problem::Run { counts, .. } = &attempt.question else {
                panic!("expected a run");
            };
            assert_eq!(&counts[attempt.offset..], &[3, 4]);
        }
        let mut c = d.certificate.unwrap();
        assert_eq!(c.problem, problem);
        assert!(c.verify());
        c.rows.swap(0, 1);
        assert!(!c.verify());
    }
}

#[test]
fn the_parent_pays_for_all_search_and_replay_work() {
    let problem = run(&[4, 4]);
    let d = discover(&problem, DEFAULT_BUDGET).unwrap();
    let trace = d.auxiliary.as_ref().unwrap();
    assert_eq!(
        d.work,
        trace.proposals + trace.attempts.iter().map(|a| a.work).sum::<usize>()
    );
    for budget in [0, 1, 2, 7, 32, 1000, d.work - 1, d.work, DEFAULT_BUDGET] {
        let limited = discover(&problem, budget).unwrap();
        assert!(limited.work <= budget);
        if let Some(c) = limited.certificate {
            assert!(c.verify());
            assert_eq!(c.problem, problem);
        }
    }
    let almost = discover(&problem, d.work - 1).unwrap();
    assert!(almost.certificate.is_none());
    assert_eq!(almost.work, d.work - 1);
}

#[test]
fn direct_success_and_unsupported_plans_remain_unchanged() {
    for problem in [
        run(&[1, 2, 3, 4]),
        run(&[1, 1, 1]),
        run(&[1, 2, 3, 4, 4, 3, 2, 1]),
    ] {
        let direct = discover_with(&problem, DEFAULT_BUDGET, Strategy::Direct).unwrap();
        let d = discover(&problem, DEFAULT_BUDGET).unwrap();
        assert_eq!(
            serde_json::to_value(d).unwrap(),
            serde_json::to_value(direct).unwrap()
        );
    }
    let input = run(&[4, 4]);
    for bad in [
        json!({"problem":input,"anchors":[0,1]}),
        json!({"problem":input,"question":run(&[2,3])}),
        json!({"problem":input,"strategy":"guess"}),
    ] {
        assert!(nietslov::Session::default()
            .call("construct", &bad)
            .is_err());
    }
}

#[test]
fn discovery_needs_only_the_question() {
    let six = run(&[2, 3, 4, 4, 3, 2]);
    let search = discover(&six, DEFAULT_BUDGET).unwrap();
    assert_eq!(search.anchors, [0, 5]);
    assert!(search.rounds.iter().any(|r| r.inferred > 0));
    let c = search.certificate.unwrap();
    assert!(c.verify());
    assert_eq!(c.problem, six);
    assert_ne!(c.step, [0, 0]);
    let v = wire::family_certificate(&c);
    assert_eq!(c, wire::parse_family(&v).unwrap());
    assert_eq!(
        execute(&json!({"operation":"construct","problem":six})).unwrap()["certificate"],
        v
    );
    assert_eq!(
        execute(&json!({"operation":"verify","certificate":v})).unwrap()["valid"],
        true
    );
    let source = execute(&json!({"operation":"lean_source","certificate":v})).unwrap();
    assert!(source.as_str().unwrap().contains("theorem certified"));
}

#[test]
fn seven_positions_are_reduced_without_a_supplied_equation() {
    let problem = run(&[1, 2, 3, 4, 4, 3, 2]);
    let s = discover(&problem, 300_000).unwrap();
    assert_eq!(s.anchors, [0, 6]);
    assert!(s.work <= 300_000);
    assert!(s.rounds.iter().any(|r| r.starts.contains(&79_507)));
    assert!(s.certificate.is_none());
}

#[test]
fn no_answer_is_not_a_proof_of_impossibility() {
    let p = run(&[1, 2, 3, 4]);
    let unknown = execute(&json!({"operation":"construct","problem":p,"budget":0})).unwrap();
    assert_eq!(unknown["status"], "unknown");
    assert_eq!(unknown["work"], 0);
    assert!(unknown["certificate"].is_null());
    for power in 2..=4 {
        let q = Problem::Run {
            power,
            counts: vec![1, 2],
        };
        assert!(discover(&q, 10_000).unwrap().certificate.unwrap().verify());
    }
    for counts in [&[][..], &[0], &[5], &[1; 17]] {
        assert!(discover(&run(counts), 100).is_err());
    }
    for malformed in [
        json!({"problem":p,"seeds":[]}),
        json!({"problem":{"run":{"power":3,"counts":[1],"step":[1,2]}}}),
        json!({"problem":{"sum":{"power":33,"terms":2,"value":6}}}),
    ] {
        assert!(nietslov::Session::default()
            .call("construct", &malformed)
            .is_err());
    }
}

#[test]
fn replay_rejects_bad_dynamics_growth_and_minimality() {
    let c = discover(&run(&[2, 3, 4, 4, 3, 2]), DEFAULT_BUDGET)
        .unwrap()
        .certificate
        .unwrap();
    let mut broken = c.clone();
    broken.step[0] += 1;
    assert!(!broken.verify()); // Initial samples alone would still pass.
    broken = c.clone();
    broken.modulus = 1;
    assert!(!broken.verify());
    broken = c.clone();
    for row in &mut broken.rows {
        for f in row {
            f[1..].fill(0)
        }
    }
    assert!(!broken.verify());
    broken = c.clone();
    broken.rows[1][0][0] = i64::MIN;
    assert!(!broken.verify());
    broken = c.clone();
    broken.rows.remove(0);
    assert!(!broken.verify());
    let mut v = wire::family_certificate(&c);
    v["witness"]["untrusted"] = json!("extra");
    assert!(wire::parse_family(&v).is_err());
}

#[test]
fn polynomial_family_and_fixed_question_are_bound_together() {
    let question = Problem::Sum {
        power: 3,
        terms: 3,
        value: 2,
    };
    let mut c = discover(&question, DEFAULT_BUDGET)
        .unwrap()
        .certificate
        .unwrap();
    assert!(c.verify());
    assert_eq!(c.step, [0, 0]);
    assert!(c.rows[0].iter().any(|row| row[3] != 0));
    c.problem = Problem::Sum {
        power: 3,
        terms: 3,
        value: 6,
    };
    assert!(!c.verify());
    c.problem = question;
    c.measure = i32::MIN;
    assert!(!c.verify());
}

#[test]
fn unsupported_plans_and_small_budgets_are_safe() {
    for counts in [&[2, 1, 4, 3][..], &[3, 4, 4, 3], &[1, 1, 1], &[2, 2, 2, 2]] {
        let d = discover(&run(counts), 1024).unwrap();
        assert!(d.work <= 1024);
        assert!(d.certificate.is_none());
    }
    for value in [i64::MIN, i64::MAX] {
        let d = discover(
            &Problem::Sum {
                power: 4,
                terms: 3,
                value,
            },
            1000,
        )
        .unwrap();
        assert!(d.certificate.is_none());
    }
}
