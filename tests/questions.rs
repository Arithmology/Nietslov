use nietslov::{
    execute, lean,
    questions::{discover, Discovery, Poly, DEFAULT_BUDGET},
    wire, Int,
};
use serde_json::json;

fn poly(p: &[i32]) -> Poly {
    p.iter().copied().map(Int::from).collect()
}

fn run(input: &[Poly]) -> Discovery {
    let d = discover(input, DEFAULT_BUDGET).unwrap().unwrap();
    assert!(d.certificate.verify());
    d
}

fn example() -> Discovery {
    run(&[poly(&[-6, -1, 1]), poly(&[-2, 1, 1]), poly(&[6, -5, -2, 1])])
}

#[test]
fn learns_the_question_and_truth_table_without_fitting_samples() {
    let d = example();
    let c = &d.certificate;
    assert_eq!(c.factors, [poly(&[-3, 1]), poly(&[-1, 1]), poly(&[2, 1])]);
    assert_eq!(d.parts, [vec![0, 2], vec![1, 2], vec![0, 1, 2]]);
    assert_eq!(c.rules.len(), 1);
    let r = &c.rules[0];
    assert_eq!((r.target, &r.sources), (2, &vec![0, 1]));
    assert_eq!(r.positive, [[false, true], [true, false], [true, true]]);
    assert_eq!(c.basis, [0, 1]);
    assert_eq!(c.decoders, c.rules);
}

#[test]
fn partial_answers_distinguish_ambiguity_from_contradiction() {
    let cert = wire::question_certificate(&example().certificate);
    let ans = execute(&json!({"operation":"questions","certificate":cert,
        "answers":[[null,true,null],[null,null,false],[false,null,null],[false,false,true]]}))
    .unwrap();
    assert_eq!(
        ans,
        json!([
            [null, true, true],
            [false, false, false],
            [false, null, null],
            null
        ])
    );
    assert!(
        execute(&json!({"operation":"questions","certificate":cert,"answers":[[true]]})).is_err()
    );
    assert!(
        execute(&json!({"operation":"questions","certificate":cert,"answers":[],"budget":2}))
            .is_err()
    );
}

#[test]
fn individual_rules_can_be_circular_but_decoders_cannot() {
    let a = poly(&[0, 1]);
    let b = poly(&[-1, 1]);
    let union = poly(&[0, -1, 1]);
    let c = run(&[a.clone(), b.clone(), union.clone(), a, b, union]).certificate;
    assert_eq!(c.rules.len(), 6);
    assert!(c.rules.iter().all(|r| r.sources.len() == 1));
    assert_eq!(c.basis.len(), 2);
    assert!(c.decoders.iter().any(|r| r.sources.len() == 2));
    assert!(c
        .decoders
        .iter()
        .all(|r| r.sources.iter().all(|i| c.basis.contains(i))));
}

#[test]
fn multiplicities_signs_and_nonmonic_factors() {
    let d = run(&[
        poly(&[-3, -12, -12]),
        poly(&[1, 2]),
        poly(&[-1, 0, 4]),
        poly(&[0]),
        poly(&[7]),
    ]);
    assert_eq!(d.certificate.factors, [poly(&[-1, 2]), poly(&[1, 2])]);
    assert_eq!(d.parts, [vec![1, 1], vec![1], vec![0, 1], vec![], vec![]]);
    let answers = d.certificate.apply(&[vec![None; 5]]).unwrap();
    assert_eq!(
        answers,
        [Some(vec![None, None, None, Some(true), Some(false)])]
    );
    // x² + 1 must not be discarded just because no real input is a root.
    let z = run(&[poly(&[1, 0, 1])]);
    assert_eq!(z.certificate.basis, [0]);
}

#[test]
fn replay_rejects_an_omitted_domain_case_and_forged_evidence() {
    let c = example().certificate;
    let v = wire::question_certificate(&c);
    assert_eq!(wire::parse_questions(&v).unwrap(), c);
    for change in [
        |x: &mut nietslov::questions::Certificate| {
            x.rules[0].positive.pop();
        },
        |x: &mut nietslov::questions::Certificate| x.rules[0].sources[0] = usize::MAX,
        |x: &mut nietslov::questions::Certificate| x.factors[0][0] += 1,
        |x: &mut nietslov::questions::Certificate| x.factors[0].clear(),
        |x: &mut nietslov::questions::Certificate| x.factors.push(x.factors[0].clone()),
        |x: &mut nietslov::questions::Certificate| x.decoders.clear(),
        |x: &mut nietslov::questions::Certificate| x.decoders[0].sources[1] = 2,
        |x: &mut nietslov::questions::Certificate| x.basis[1] = 2,
    ] {
        let mut bad = c.clone();
        change(&mut bad);
        assert!(!bad.verify());
        assert!(bad.lean_source().is_err());
        assert!(bad.apply(&[]).is_err());
    }
}

#[test]
fn limits_and_exhaustion_are_explicit() {
    for batch in [
        vec![],
        vec![vec![]],
        vec![poly(&[1, 0])],
        vec![poly(&[1]); 65],
    ] {
        assert!(discover(&batch, 0).is_err());
    }
    let inputs = vec![poly(&[1, 1]); 64];
    assert!(discover(&inputs, 0).unwrap().is_none());
    let c = run(&inputs).certificate;
    assert_eq!(c.basis, [0]);
    assert_eq!(c.rules.len(), 64 * 63);
    assert_eq!(c.decoders.last().unwrap().target, 63);
}

#[test]
#[ignore = "requires Lean 4.37.1 on PATH"]
fn lean_checks_the_shared_questions_and_constant_cases() {
    let result = nietslov::research::run("questions", None).unwrap();
    let c = wire::parse_questions(&result["certificate"]).unwrap();
    assert_eq!((c.basis.len(), c.rules.len(), c.decoders.len()), (8, 15, 6));
    let mixed = run(&[poly(&[0]), poly(&[7]), poly(&[1, 2]), poly(&[-3, -12, -12])]);
    assert!(lean::verify_questions(&mixed.certificate).unwrap());
}
