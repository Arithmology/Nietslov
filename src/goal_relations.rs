//! Complete the equations among the hidden variables first. A vanishing
//! remainder is sufficient for coverage. A nonzero remainder proves nothing.
use super::{
    accumulate, add, generators, spend, witness, Answer, Poly, Powers, Problem, Row, HEADER,
    ORDERED, UNKNOWN,
};
use crate::{goal::Goal, Rational as Q, Result};
use num_traits::{One, Zero};
use std::collections::{BinaryHeap, VecDeque};

fn format_poly(f: &Poly) -> String {
    let mut s = String::from("(0:K)");
    for (m, c) in f {
        s += &format!(" + ({c}:K)");
        for (i, &e) in m.iter().enumerate() {
            if e > 0 {
                s += &format!(" * v{i}^{e}");
            }
        }
    }
    format!("({s})")
}

fn shift(m: &Powers, d: &Powers) -> Option<Powers> {
    m.iter().zip(d).map(|(x, y)| x.checked_sub(*y)).collect()
}

// The divisor must be nonzero everywhere on the declared domain.
fn divide(f: &Poly, d: &Poly, left: &mut usize) -> Result<Option<Poly>> {
    let (a, b) = d.last_key_value().ok_or(UNKNOWN)?;
    if d.len() == 1 && !f.keys().all(|m| m.iter().zip(a).all(|(x, y)| x >= y)) {
        return Ok(None);
    }
    let mut r = f.clone();
    let mut q = Poly::new();
    while let Some((m, c)) = r.last_key_value() {
        let Some(s) = shift(m, a) else {
            return Ok(None);
        };
        let k = c / b;
        accumulate(&mut r, d, &s, &-&k, left)?;
        add(&mut q, s, k)?;
    }
    Ok(Some(q))
}

fn normal(f: &mut Poly, basis: &[Row], left: &mut usize) -> Result<()> {
    let mut rest = Poly::new();
    while let Some((m, c)) = f.last_key_value() {
        spend(left, 1)?;
        if let Some((r, s)) = basis
            .iter()
            .rev()
            .find_map(|r| shift(m, r.lead()).map(|s| (r, s)))
        {
            accumulate(f, &r.f, &s, &-c, left)?;
        } else {
            let (m, c) = f.pop_last().unwrap();
            rest.insert(m, c);
        }
    }
    *f = rest;
    Ok(())
}

fn cube_root(c: &Q) -> Option<Q> {
    let x = Q::new(c.numer().cbrt(), c.denom().cbrt());
    (x.pow(3) == *c).then_some(x)
}

// Prefer low-degree consequences. In particular a split on one quadratic
// can replace a long sequence of rational polynomial identities.
fn consequences(basis: &[Row], n: usize) -> String {
    let mut proof = String::new();
    for (i, r) in basis.iter().enumerate() {
        let m = r.lead();
        if n > 2 && (r.f.len() > 3 || r.f.keys().any(|k| k.iter().sum::<usize>() > 3)) {
            continue;
        }
        let Some(j) = m.iter().position(|&e| e != 0) else {
            continue;
        };
        let pure = r.f.keys().all(|k| k.iter().sum::<usize>() == k[j]);
        if n > 2 && !pure {
            continue;
        }
        let coeff = |degree: usize| {
            r.f.iter()
                .find(|(k, _)| k[j] == degree)
                .map(|(_, q)| q.clone())
                .unwrap_or_default()
        };
        let fact = format!(
            "    have r{i} : {} = 0 := by grind (ringSteps := 500000)\n",
            format_poly(&r.f)
        );
        if pure && m[j] == 2 && n > 2 {
            let center = -coeff(1) / crate::Int::from(2);
            if let Some(rad) = crate::goal::rational_root(&(&center * &center - coeff(0))) {
                let (lo, hi) = (&center - &rad, &center + &rad);
                return format!("{fact}    have split : v{j}=({lo}:K) ∨ v{j}=({hi}:K) := by grind\n    rcases split with h1|h1 <;> ");
            }
        }
        proof += &fact;
        if pure && m[j] == 3 && coeff(2).is_zero() && coeff(1).is_zero() {
            let c = -coeff(0);
            if let Some(x) = cube_root(&c).filter(|x| !x.is_zero()) {
                let d = format!("(v{j}^2+({x}:K)*v{j}+({}:K))", &x * &x);
                proof += &format!(
                    "    have cube{i} : v{j} = ({x}:K) := by
      clear guards h
      have u : 0 ≤ (2*v{j}+({x}:K))^2 := Lean.Grind.OrderedRing.sq_nonneg
      have nz : {d} ≠ 0 := by
        intro c
        have : (2*v{j}+({x}:K))^2 = ({}:K) := by grind
        grind
      have fac : (v{j}-({x}:K))*{d}=0 := by grind
      grind
",
                    -(&x * &x) * crate::Int::from(3)
                );
            }
        }
    }
    proof
}

struct Elimination {
    value: Q,
    order: Vec<usize>,
    scale: Powers,
    weights: Vec<Poly>,
}

impl Elimination {
    fn proof(&self, p: &Problem) -> String {
        let mut guards = String::new();
        for (i, &e) in self.scale.iter().enumerate() {
            if e > 0 {
                guards += &format!("      have g{i} : v{i} ≠ 0 := by grind\n");
            }
        }
        let factor = format_poly(&Poly::from([(self.scale.clone(), Q::one())]));
        let q = p.target.as_ref().unwrap().0.lean();
        let value = &self.value;
        let sum = self
            .weights
            .iter()
            .zip(&p.original)
            .map(|(w, e)| format!("{} * ({})", format_poly(w), e.lean()))
            .collect::<Vec<_>>()
            .join(" + ");
        let names = (0..p.rows.len())
            .map(|i| format!("h{i}"))
            .collect::<Vec<_>>()
            .join(",");
        format!(
            "    have nz : {factor} ≠ 0 := by
      clear h
{guards}      grind
    have eq : {factor} * ({q}-({value}:K))={sum} := by
      clear guards h nz
      grind (ringSteps := 12000)
    rcases h with ⟨{names}⟩
    simp only [{names}] at eq
    clear guards {clear}
",
            clear = names.replace(',', " ")
        )
    }
}

// Peel coordinates that occur in a single equation. For A*x+B=0,
// multiplying by A before substituting -B never introduces fractions.
// Every factor of A must have an explicit nonzero guard.
fn peel(
    rows: &[Poly],
    target: &Poly,
    divisors: &[Poly],
    n: usize,
    left: &mut usize,
    emit: bool,
) -> Result<Option<Elimination>> {
    let mut weights = if emit {
        vec![Poly::new(); rows.len()]
    } else {
        vec![]
    };
    let known = |j| {
        divisors
            .iter()
            .any(|d| d.len() == 1 && d.contains_key(&crate::goal::coordinate(n + 1, j)))
    };
    let mut active = rows.iter().enumerate().collect::<Vec<_>>();
    let mut scaled = target.clone();
    let mut scale = vec![0; n + 1];
    let mut order = vec![];
    while !active.is_empty() {
        let mut uses = vec![0; n];
        for (_, f) in &active {
            for (j, u) in uses.iter_mut().enumerate() {
                *u += usize::from(f.keys().any(|m| m[j] > 0));
            }
        }
        let mut keep = vec![];
        for &(index, f) in &active {
            let col = (0..n).find_map(|j| {
                if uses[j] != 1 {
                    return None;
                }
                let mut terms = f.iter().filter(|(k, _)| k[j] != 0);
                let (m, c) = terms.next()?;
                if m[j] != 1
                    || terms.next().is_some()
                    || (0..n).any(|i| i != j && m[i] != 0 && !known(i))
                {
                    return None;
                }
                Some((j, m, c))
            });
            let Some((j, m, c)) = col else {
                keep.push((index, f));
                continue;
            };
            order.push(j);
            let mut factor = m.clone();
            factor[j] = 0;
            while scaled.keys().any(|k| k[j] > 0) {
                let mut next = Poly::new();
                accumulate(&mut next, &scaled, &factor, &Q::one(), left)?;
                for w in &mut weights {
                    let before = std::mem::take(w);
                    for (m, c) in before {
                        add(w, m.iter().zip(&factor).map(|(x, y)| x + y).collect(), c)?;
                    }
                }
                for (k, v) in &scaled {
                    if k[j] == 0 {
                        continue;
                    }
                    let mut s = k.clone();
                    s[j] -= 1;
                    let weight = -(v / c);
                    accumulate(&mut next, f, &s, &weight, left)?;
                    if emit {
                        add(&mut weights[index], s, weight)?
                    }
                }
                for (a, b) in scale.iter_mut().zip(&factor) {
                    *a += b
                }
                scaled = next;
            }
        }
        if keep.len() == active.len() {
            break;
        }
        active = keep;
    }
    if order.is_empty() || scaled.keys().any(|m| m != &scale) {
        return Ok(None);
    }
    Ok(Some(Elimination {
        value: -scaled.get(&scale).cloned().unwrap_or_default(),
        order,
        scale,
        weights,
    }))
}

pub(in crate::goal) fn reduce(
    p: &Problem,
    left: &mut usize,
    emit: bool,
) -> Result<(Answer, String)> {
    if p.finite.is_some()
        || p.space.is_some()
        || p.periodic.is_some()
        || p.quotient.is_some()
        || p.target.is_none()
        || p.rows.len() < 2
        || p.vars.len() > 8
        || p.rows.len() > 16
        || p.original.len() != p.rows.len()
    {
        return Err(UNKNOWN.into());
    }
    if p.task == Goal::Image {
        return super::correlation::image(p, left, emit);
    }
    if p.task != Goal::Determine || !p.guards.iter().any(|g| g.cancellable().is_some()) {
        return Err(UNKNOWN.into());
    }
    let n = p.vars.len();
    let mut system = generators(p)?;
    let mut target = system.pop().ok_or(UNKNOWN)?;
    target.remove(&crate::goal::coordinate(n + 1, n));
    let zero = vec![0; n + 1];
    let mut divisors = vec![];
    for terms in p.guards.iter().filter_map(|g| g.cancellable()) {
        let mut d = Poly::new();
        for (m, c) in terms {
            let mut k = m.clone();
            k.push(0);
            add(&mut d, k, Q::from_integer(c.clone()))?;
        }
        if d.keys().any(|k| k != &zero) {
            divisors.push(d)
        }
    }
    if p.rows.len() < n {
        if let Some(elim) = peel(&system, &target, &divisors, n, left, emit)? {
            let mut point = (0..n)
                .map(|j| (!elim.order.contains(&j)).then(Q::one))
                .collect::<Vec<_>>();
            let basis = system
                .into_iter()
                .map(|f| Row { f, weights: vec![] })
                .collect::<Vec<_>>();
            if !witness(p, &basis, &mut point, left)? {
                return Err(UNKNOWN.into());
            }
            let proof = if emit { elim.proof(p) } else { String::new() };
            return conclude(p, point, elim.value, proof, left, emit);
        }
    }
    let mut basis: Vec<Row> = vec![];
    let mut rows = VecDeque::from(system);
    let mut pairs = BinaryHeap::<(std::cmp::Reverse<usize>, usize, usize)>::new();
    let degree = rows
        .iter()
        .flat_map(|f| f.keys())
        .map(|m| m.iter().sum::<usize>())
        .max()
        .unwrap_or_default();
    let defer = target.keys().any(|m| m.iter().sum::<usize>() > degree);
    loop {
        let mut f = if let Some(row) = rows.pop_front() {
            row
        } else if let Some((_, i, j)) = pairs.pop() {
            let (a, b) = (&basis[i], &basis[j]);
            let delta = |a: &Row, b: &Row| {
                a.lead()
                    .iter()
                    .zip(b.lead())
                    .map(|(x, y)| x.saturating_sub(*y))
                    .collect::<Vec<_>>()
            };
            let mut r = Poly::new();
            accumulate(&mut r, &a.f, &delta(b, a), &Q::one(), left)?;
            accumulate(&mut r, &b.f, &delta(a, b), &-Q::one(), left)?;
            r
        } else {
            normal(&mut target, &basis, left)?;
            if target.keys().all(|k| k == &zero) {
                break;
            }
            return Err(UNKNOWN.into());
        };
        let mut normalized = false;
        while !f.is_empty() {
            let mut reduced = false;
            for d in &divisors {
                if let Some(q) = divide(&f, d, left)? {
                    f = q;
                    reduced = true;
                    normalized = false;
                    break;
                }
            }
            if reduced {
                continue;
            }
            if normalized {
                break;
            }
            normal(&mut f, &basis, left)?;
            normalized = true;
        }
        if f.is_empty() {
            continue;
        }
        let (lead, scale) = f.last_key_value().unwrap();
        if *lead == zero || basis.len() >= 48 {
            return Err(UNKNOWN.into());
        }
        let factor = scale.recip();
        for k in f.values_mut() {
            *k *= &factor
        }
        let r = Row { f, weights: vec![] };
        let m = r.lead();
        // A newly isolated coordinate may simplify earlier rows too.
        if m.iter().sum::<usize>() == 1 {
            for a in &basis {
                if a.f.keys().any(|k| shift(k, m).is_some()) {
                    rows.push_front(a.f.clone());
                }
            }
        }
        for (i, a) in basis.iter().enumerate() {
            if a.lead().iter().zip(m).any(|(&x, &y)| x > 0 && y > 0) {
                let joint = m.iter().zip(a.lead()).map(|(x, y)| x.max(y)).sum();
                pairs.push((std::cmp::Reverse(joint), i, basis.len()));
            }
        }
        basis.push(r);
        // The coordinate order may put a cube first. Reduce its other
        // terms too, so that later equations can still isolate that cube.
        let last = basis.len() - 1;
        for i in 0..=last {
            let m = basis[i].lead();
            if !m.contains(&3) || m.iter().sum::<usize>() != 3 {
                continue;
            }
            let j = m.iter().position(|&x| x == 3).unwrap();
            if i != last {
                if !basis[i]
                    .f
                    .keys()
                    .any(|k| k != m && shift(k, basis[last].lead()).is_some())
                {
                    continue;
                }
                let mut tail = basis[i].f.clone();
                let (head, c) = tail.pop_last().unwrap();
                normal(&mut tail, &basis, left)?;
                tail.insert(head, c);
                basis[i].f = tail;
            }
            if basis[i].f.keys().any(|k| k[j] != 3 && *k != zero) {
                continue;
            }
            let c = -basis[i].f.get(&zero).cloned().unwrap_or_default();
            if let Some(x) = cube_root(&c) {
                let mut row = Poly::new();
                add(&mut row, crate::goal::coordinate(n + 1, j), Q::one())?;
                add(&mut row, zero.clone(), -x)?;
                rows.push_front(row);
            }
        }

        if !rows.is_empty() || (!pairs.is_empty() && defer) {
            continue;
        }
        normal(&mut target, &basis, left)?;
        if target.keys().all(|k| k == &zero) {
            break;
        }
    }
    let value = -target.get(&zero).cloned().unwrap_or_default();
    let mut point = vec![None; n];
    if !witness(p, &basis, &mut point, left)? {
        return Err(UNKNOWN.into());
    }
    let proof = if emit {
        consequences(&basis, n)
    } else {
        String::new()
    };
    conclude(p, point, value, proof, left, emit)
}

fn conclude(
    p: &Problem,
    point: Vec<Option<Q>>,
    value: Q,
    proof: String,
    left: &mut usize,
    emit: bool,
) -> Result<(Answer, String)> {
    let n = p.vars.len();
    let point = point
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .ok_or(UNKNOWN)?;
    let (query, t, d) = p.target.as_ref().unwrap();
    if !p.satisfies(&point)
        || !p.admissible(&point, left)?
        || Problem::evaluate_terms(t, &point) / d != value
    {
        return Err(UNKNOWN.into());
    }
    let answer = Answer::Determined {
        value: value.to_string(),
        example: p
            .vars
            .iter()
            .cloned()
            .zip(point.iter().map(ToString::to_string))
            .collect(),
    };
    if !emit {
        return Ok((answer, String::new()));
    }
    let names = (0..n)
        .map(|i| format!("v{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let facts = p
        .original
        .iter()
        .map(|e| format!("{} = 0", e.lean()))
        .collect::<Vec<_>>()
        .join(" ∧ ");

    let th = p.guarded_theorem(
        &answer,
        &format!("{ORDERED} ({names}:K)"),
        &format!(
            "({}) → ({facts}) → {} = ({value}:K)",
            p.order_claim(),
            query.lean()
        ),
        &format!("by\n    intro guards h\n{proof}    grind (ringSteps := 500000)"),
    )?;
    Ok((answer, format!("{HEADER}{th}\n#print axioms certified\n")))
}
