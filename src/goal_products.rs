//! Work with entries of xxᵀ. A known positive diagonal gives the exact
//! identity Mij = Mik Mjk / Mkk, even before any sign has been chosen.
use super::{linear, projection, quadratic_rows, slot, Answer, Goal, Problem, Result, MISS, Q};
use num_traits::{One, Signed, Zero};

pub(in crate::goal) fn reduce(
    p: &Problem,
    left: &mut usize,
    emit: bool,
) -> Result<(Answer, String)> {
    let n = p.vars.len();
    if !(2..=8).contains(&n)
        || p.task != Goal::Determine
        || !p.real_coordinates
        || !p.guards.is_empty()
        || p.quotient.is_some()
        || p.finite.is_some()
    {
        return Err(MISS.into());
    }
    let (expr, ts, den) = p.target.as_ref().ok_or(MISS)?;
    if ts.iter().any(|(m, _)| m.iter().any(|e| e % 2 != 0)) {
        return Err(MISS.into());
    }
    let (mut rows, mut rhs) = quadratic_rows(p)?;
    let width = rows[0].len();
    let mut pairs = vec![(0, 0); width];
    for i in 0..n {
        for j in 0..=i {
            pairs[slot(i, j)] = (i, j);
        }
    }
    let axes = (0..width)
        .map(|i| {
            let mut row = vec![Q::zero(); width];
            row[i] = Q::one();
            row
        })
        .collect::<Vec<_>>();
    let mut known = vec![None; width];
    let mut steps = String::new();
    loop {
        *left = left
            .checked_sub((rows.len() + width) * width)
            .ok_or("budget exhausted")?;
        let f = linear::factor(&rows, &axes)?;
        for (s, w) in f.queries.iter().enumerate() {
            if known[s].is_some() {
                continue;
            }
            if let Some(w) = w {
                let q: Q = f.ports.iter().zip(w).map(|(&i, x)| &rhs[i] * x).sum();
                if emit {
                    let (i, j) = pairs[s];
                    steps += &format!("    have m{s} : v{i}*v{j}=({q}:K) := by grind\n");
                }
                known[s] = Some(q);
            }
        }
        let count = rows.len();
        for (s, &(i, j)) in pairs.iter().enumerate() {
            if known[s].is_some() {
                continue;
            }
            for k in 0..n {
                let (Some(a), Some(b), Some(d)) =
                    (&known[slot(i, k)], &known[slot(j, k)], &known[slot(k, k)])
                else {
                    continue;
                };
                if !d.is_positive() {
                    continue;
                }
                let q = a * b / d;
                if emit {
                    steps += &format!(
                        "    have m{s} : v{i}*v{j}=({q}:K) := by
      have idn : (v{i}*v{k})*(v{j}*v{k})=(v{k}*v{k})*(v{i}*v{j}) := by grind
      grind\n"
                    );
                }
                known[s] = Some(q.clone());
                rows.push(axes[s].clone());
                rhs.push(q);
                break;
            }
        }
        if rows.len() == count {
            break;
        }
    }

    // One radical per connected block. Check all givens on this actual
    // point, including rows not used by the projection.
    let mut roots = vec![];
    let mut point = vec![None; n];
    for i in 0..n {
        if point[i].is_some() {
            continue;
        }
        let d = known[slot(i, i)]
            .as_ref()
            .filter(|x| x.is_positive())
            .ok_or(MISS)?;
        for (j, x) in point.iter_mut().enumerate() {
            if let Some(a) = &known[slot(i, j)] {
                if !a.is_zero() {
                    *x = Some((roots.len(), a / d));
                }
            }
        }
        roots.push(d);
    }
    let point = point.into_iter().collect::<Option<Vec<_>>>().ok_or(MISS)?;
    for (row, b) in rows.iter().zip(rhs) {
        let mut value = Q::zero();
        for (&(i, j), q) in pairs.iter().zip(row) {
            if q.is_zero() {
                continue;
            }
            let ((k, a), (l, c)) = (&point[i], &point[j]);
            if k != l {
                return Err(MISS.into());
            }
            value += q * a * c * roots[*k];
        }
        if value != b {
            return Err(MISS.into());
        }
    }
    let mut value = Q::zero();
    for (m, c) in ts {
        let mut v = Q::new(c.clone(), den.clone());
        for (i, &e) in m.iter().enumerate() {
            v *= known[slot(i, i)].as_ref().ok_or(MISS)?.pow((e / 2) as i32);
        }
        value += v;
    }
    let example = p
        .vars
        .iter()
        .cloned()
        .zip(
            point
                .iter()
                .map(|(i, x)| format!("{x}*sqrt({})", roots[*i])),
        )
        .collect();
    let answer = Answer::Determined {
        value: value.to_string(),
        example,
    };
    if !emit {
        return Ok((answer, String::new()));
    }
    let mut setup = String::new();
    for (i, q) in roots.iter().enumerate() {
        setup += &format!("obtain ⟨z{i},hz{i}⟩ := squares ({q}:K) (by grind)\n    ");
    }
    let xs = point
        .iter()
        .map(|(i, x)| format!("({x}:K)*z{i}"))
        .collect::<Vec<_>>()
        .join(",");
    let vars = (0..n)
        .map(|i| format!("v{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let facts = p
        .original
        .iter()
        .map(|e| format!("{}=0", e.lean()))
        .collect::<Vec<_>>()
        .join(" ∧ ");
    let target = expr.lean();
    let claim=format!("(∃ {vars} : K, {facts} ∧ {target}=({value}:K)) ∧ (∀ {vars} : K, ({facts}) → {target}=({value}:K))");
    let proof = format!(
        "by
  constructor
  · {setup}refine ⟨{xs},?_⟩
    grind (ringSteps := 500000)
  · intro {vars} h
{steps}    grind (ringSteps := 500000)"
    );
    let theorem = p.theorem(projection::FIELD, &claim, &proof);
    Ok((
        answer,
        format!("{}{theorem}\n#print axioms certified\n", projection::HEADER),
    ))
}
