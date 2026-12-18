//! Coefficients extracted from problem statements only. The numbers below
//! are for reporting. Nothing identifying a problem goes into discovery.
use super::{q, sample};
use crate::{
    lean, linear,
    questions::{self, Discovery, Poly},
    wire, Int, Rational, Result,
};
use serde_json::{json, Value};

pub(super) const ITEMS: &[(usize, &[i32])] = &[
    (98, &[-3, -5, 2]),
    (99, &[-2, 6, 1]),
    (100, &[-4, 2, 3]),
    (101, &[13, -4, 1]),
    (103, &[-6, -1, 1]),
    (104, &[-1, 1]),
    (106, &[6, -5, -2, 1]),
    (107, &[-4, 0, -3, 0, 1]),
    (108, &[-3, 1]),
    (246, &[-3, 1]),
    (256, &[1, 0, 1]),
    (269, &[1, 0, 1]),
    (272, &[-2, 1, 1]),
    (408, &[1, 0, 0, 0, 1]),
];

fn search(input: &[Poly]) -> Result<Discovery> {
    questions::discover(input, questions::DEFAULT_BUDGET)?
        .ok_or("unfinished question search".into())
}

pub fn study() -> Result<Value> {
    let input: Vec<Poly> = ITEMS
        .iter()
        .map(|(_, p)| p.iter().copied().map(Int::from).collect())
        .collect();
    let batch = search(&input)?;
    let c = &batch.certificate;
    if !c.verify() || !lean::verify_questions(c)? {
        return Err("unverified question certificate".into());
    }
    // Check sufficiency via the public application path, then independently
    // count all separating subsets by size, without the discovery search.
    let masked: Vec<_> = batch
        .profiles
        .iter()
        .map(|row| {
            row.iter()
                .enumerate()
                .map(|(i, &v)| c.basis.contains(&i).then_some(v))
                .collect()
        })
        .collect();
    let recovered = c.apply(&masked)?;
    if recovered.iter().zip(&batch.profiles).any(|(r, expected)| {
        r.as_ref()
            .is_none_or(|a| a.iter().copied().ne(expected.iter().copied().map(Some)))
    }) {
        return Err("basis failed to recover a profile".into());
    }
    let mut counts = vec![0usize; input.len() + 1];
    for mask in 0usize..(1 << input.len()) {
        if batch.profiles.iter().enumerate().all(|(i, a)| {
            batch.profiles[..i]
                .iter()
                .all(|b| a == b || (0..input.len()).any(|j| mask & (1 << j) != 0 && a[j] != b[j]))
        }) {
            counts[mask.count_ones() as usize] += 1;
        }
    }
    if counts.iter().position(|&n| n > 0) != Some(c.basis.len()) {
        return Err("basis is not minimum".into());
    }
    let ids: Vec<_> = ITEMS.iter().map(|&(id, _)| id).collect();
    let pick = |numbers: &[usize]| -> Vec<Poly> {
        numbers
            .iter()
            .map(|id| input[ids.iter().position(|v| v == id).unwrap()].clone())
            .collect()
    };
    // Two other equations suffice to expose all three linear factors.
    // Their yes/no answers alone need not determine the cubic's answer.
    let alone = search(&pick(&[106]))?;
    let split = search(&pick(&[98, 106, 107]))?;
    if alone.parts[0].len() != 1
        || split.parts[1].len() != 3
        || !split.parts[1]
            .iter()
            .all(|&j| split.certificate.factors[j].len() == 2)
        || !split.certificate.verify()
        || !split.certificate.rules.is_empty()
    {
        return Err("unexpected shared factor or Boolean prediction".into());
    }

    // Test a different pair. These four evaluations exhaust both bits
    // of the two sources. Even an affine readout cannot recover the third.
    let trio = pick(&[103, 272, 106]);
    let values: Vec<Vec<bool>> = [0, 1, 3, -2]
        .into_iter()
        .map(|x| {
            trio.iter()
                .map(|p| p.iter().rev().fold(Int::from(0), |v, c| v * x + c) == Int::from(0))
                .collect()
        })
        .collect();
    let values_at = |j: usize| {
        values
            .iter()
            .map(|r| q(i32::from(r[j])))
            .collect::<Vec<Rational>>()
    };
    let rows = [vec![q(1); 4], values_at(0), values_at(1)];
    let target = [values_at(2)];
    let affine = || linear::factor(&rows, &target);
    let joint = search(&trio)?;
    let partial: Vec<_> = values
        .iter()
        .map(|r| vec![Some(r[0]), Some(r[1]), None])
        .collect();
    let answers = joint.certificate.apply(&partial)?;
    if affine()?.queries[0].is_some()
        || joint.certificate.rules.len() != 1
        || joint.certificate.rules[0].target != 2
        || answers
            .iter()
            .zip(&values)
            .any(|(a, r)| a.as_ref().and_then(|v| v[2]) != Some(r[2]))
    {
        return Err("failed independent prediction control".into());
    }
    let mut changed = trio.clone();
    changed[2][0] += 1;
    let broken = search(&changed)?;
    if !broken.certificate.rules.is_empty()
        || broken.certificate.apply(&partial)?[0]
            .as_ref()
            .is_none_or(|a| a[2].is_some())
    {
        return Err("transferred a rule across a changed question".into());
    }
    let timing = json!({
        "affine":sample(100,affine)?,
        "trio":sample(100,||search(&trio))?,
        "batch":sample(10,||search(&input))?,
        "apply_four":sample(100,||joint.certificate.apply(&partial))?,
    });
    Ok(json!({
        "numbers":ids,"certificate":wire::question_certificate(c),
        "profiles":batch.profiles,"parts":batch.parts,"separating_by_size":counts,
        "alone":alone.parts[0].len(),"split":wire::question_certificate(&split.certificate),
        "trio":wire::question_certificate(&joint.certificate),"predictions":answers,
        "changed":broken.profiles,"timing":timing
    }))
}
