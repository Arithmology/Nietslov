//! Discover unbounded integer families from a question alone.
//! Observations propose a law. Only the independent polynomial check can accept it.
use crate::{linear, Rational, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[path = "family.rs"]
mod family;
pub use family::{Certificate, Form};
#[path = "auxiliary.rs"]
mod auxiliary;
pub use auxiliary::{Attempt, Auxiliary, Outcome, Strategy};

pub const DEFAULT_BUDGET: usize = 8_000_000;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", deny_unknown_fields)]
pub enum Problem {
    /// Infinitely many distinct representations of one integer.
    Sum {
        power: u32,
        terms: usize,
        value: i64,
    },
    /// Infinitely many positive starts with these exact minimum counts.
    Run { power: u32, counts: Vec<usize> },
}

impl Problem {
    pub fn power(&self) -> u32 {
        match self {
            Self::Sum { power, .. } | Self::Run { power, .. } => *power,
        }
    }
    fn validate(&self) -> Result<()> {
        if !(2..=4).contains(&self.power()) {
            return Err("power must be 2, 3 or 4".into());
        }
        match self {
            Self::Sum { terms: 2..=3, .. } => Ok(()),
            Self::Run { counts, .. }
                if (1..=16).contains(&counts.len())
                    && counts.iter().all(|m| (1..=4).contains(m)) =>
            {
                Ok(())
            }
            _ => Err("expected 2–3 terms or 1–16 minimum counts between 1 and 4".into()),
        }
    }

    /// A cheaper representation can supply a neighbour by appending unit powers.
    /// Keep a position independent whenever that argument would not suffice.
    fn plan(&self) -> Vec<(usize, usize)> {
        match self {
            Self::Sum { terms, .. } => vec![(0, *terms)],
            Self::Run { power, counts } => {
                let mut roots = Vec::new();
                for m in 1..=4 {
                    for (i, &count) in counts.iter().enumerate() {
                        if count == m
                            && !roots
                                .iter()
                                .any(|&(j, k)| (i >= j || power % 2 == 1) && k + i.abs_diff(j) == m)
                        {
                            roots.push((i, m));
                        }
                    }
                }
                roots.sort_unstable();
                roots
            }
        }
    }
}

/// Shortest sums of signed powers on a finite residue ring.
fn distances(p: u32, m: usize) -> Vec<usize> {
    let mut d = vec![usize::MAX; m];
    d[0] = 0;
    let mut queue = std::collections::VecDeque::from([0]);
    while let Some(x) = queue.pop_front() {
        for a in 0..m {
            let y = (x + a.pow(p)) % m;
            if d[y] == usize::MAX {
                d[y] = d[x] + 1;
                queue.push_back(y);
            }
        }
    }
    d
}

#[derive(Default, Debug, Serialize)]
pub struct Round {
    pub radius: i64,
    pub observations: usize,
    pub starts: Vec<i64>,
    pub polynomials: usize,
    pub recurrences: usize,
    pub inferred: usize,
}

#[derive(Debug, Serialize)]
pub struct Discovery {
    pub anchors: Vec<usize>,
    pub rounds: Vec<Round>,
    pub work: usize,
    pub certificate: Option<Certificate>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auxiliary: Option<Auxiliary>,
}

// Both direct fits and lifted families must fill the same unit paths.
fn run_rows<'a>(
    counts: &[usize],
    power: u32,
    plan: &[(usize, usize)],
    bases: impl Fn(usize, usize) -> &'a [Form],
) -> Vec<Vec<Form>> {
    counts
        .iter()
        .enumerate()
        .map(|(i, &n)| {
            let (j, &(k, m)) = plan
                .iter()
                .enumerate()
                .find(|&(_, &(k, m))| (i >= k || power % 2 == 1) && m + k.abs_diff(i) == n)
                .expect("unit paths compose");
            let mut row = bases(j, m).to_vec();
            row.resize(n, [if k > i { -1 } else { 1 }, 0, 0, 0, 0, 0]);
            row
        })
        .collect()
}

// Samples retain only independent bases. A fixed array avoids allocating inside
// the pair scan. Derived rows are materialized only for surviving candidates.
const WIDTH: usize = 4;
type Point = [i64; WIDTH];

struct Search<'a> {
    problem: &'a Problem,
    plan: Vec<(usize, usize)>,
    residues: Vec<(usize, Vec<bool>)>,
    left: usize,
}

impl Search<'_> {
    fn accepts_start(&self, start: i64) -> bool {
        start > 0
            && self
                .residues
                .iter()
                .any(|(m, mask)| mask[(start % *m as i64) as usize])
    }

    fn sample(&mut self, r: i64) -> Vec<Point> {
        let p = self.problem.power();
        let powers: Vec<_> = (-r..=r).map(|a| (a, a.pow(p))).collect();
        let mut points = Vec::new();
        // Keep room for hypothesis tests even in a dense box.
        let limit = (self.left / 2).min(1 << 15);
        let mut emit = |v| {
            if points.len() < limit {
                points.push(v)
            }
        };
        match self.problem {
            Problem::Sum { terms, value, .. } => {
                let mut roots = HashMap::<i64, Vec<i64>>::new();
                for &(x, f) in &powers {
                    roots.entry(f).or_default().push(x);
                }
                let middle = if *terms == 3 {
                    &powers[..]
                } else {
                    &powers[r as usize..=r as usize]
                };
                for &(x, f) in &powers {
                    for &(y, g) in middle {
                        if self.left == 0 {
                            return points;
                        }
                        self.left -= 1;
                        if let Some(zs) = value.checked_sub(f + g).and_then(|v| roots.get(&v)) {
                            for &z in zs {
                                emit(if *terms == 3 {
                                    [x, y, z, 0]
                                } else {
                                    [x, z, 0, 0]
                                })
                            }
                        }
                    }
                }
            }
            Problem::Run { .. } => {
                let mut pool = HashMap::<i64, [i64; 2]>::new();
                for (j, &(pos, width)) in self.plan.iter().enumerate() {
                    let mut next = HashMap::new();
                    for (a, &(x, f)) in powers.iter().enumerate() {
                        let others = if width == 1 {
                            &powers[r as usize..=r as usize]
                        } else {
                            &powers[..=a]
                        };
                        for &(y, g) in others {
                            if self.left == 0 {
                                return points;
                            }
                            self.left -= 1;
                            let start = f + g - pos as i64;
                            if j == 0 {
                                if !self.accepts_start(start) {
                                    continue;
                                }
                                if self.plan.len() == 1 {
                                    emit([x, y, 0, 0]);
                                } else {
                                    next.entry(start).or_insert([x, y]);
                                }
                            } else if let Some(&[a, b]) = pool.get(&start) {
                                emit([a, b, x, y]);
                            }
                        }
                    }
                    pool = next;
                }
            }
        }
        points
    }

    fn value(&self, point: &Point) -> i64 {
        point[..self.plan[0].1]
            .iter()
            .map(|x| x.pow(self.problem.power()))
            .sum::<i64>()
            - self.plan[0].0 as i64
    }

    fn rows(&self, forms: [Form; WIDTH]) -> Vec<Vec<Form>> {
        match self.problem {
            Problem::Sum { terms, .. } => vec![forms[..*terms].to_vec()],
            Problem::Run { counts, power } => {
                run_rows(counts, *power, &self.plan, |j, m| &forms[j * 2..j * 2 + m])
            }
        }
    }

    fn test(&self, forms: [Form; WIDTH], step: [i64; 2]) -> Option<Certificate> {
        let mut cert = Certificate {
            problem: self.problem.clone(),
            rows: self.rows(forms),
            step,
            modulus: 0,
            measure: 0,
        };
        match self.problem {
            Problem::Sum { terms, .. } => {
                for i in 1..=*terms as i32 {
                    for measure in [i, -i] {
                        cert.measure = measure;
                        if cert.verify() {
                            return Some(cert);
                        }
                    }
                }
            }
            Problem::Run { .. } => {
                let start = self.value(&forms.map(|f| f[0]));
                for (m, mask) in &self.residues {
                    if !mask[start.rem_euclid(*m as i64) as usize] {
                        continue;
                    }
                    cert.modulus = *m;
                    if cert.verify() {
                        return Some(cert);
                    }
                }
            }
        }
        None
    }

    // Reject failed extrapolations before constructing a symbolic certificate.
    fn residual(&self, v: &Point) -> i128 {
        let power = |x: i64| i128::from(x).pow(self.problem.power());
        let sum = |row: &[i64]| row.iter().copied().map(power).sum::<i128>();
        let a = sum(&v[..self.plan[0].1]);
        match self.problem {
            Problem::Sum { value, .. } => a - i128::from(*value),
            Problem::Run { .. } if self.plan.len() == 1 => 0,
            Problem::Run { .. } => {
                sum(&v[2..2 + self.plan[1].1])
                    - a
                    - (self.plan[1].0 as i128 - self.plan[0].0 as i128)
            }
        }
    }

    // Let G be the residual restricted to the plane through three readings.
    // If G(1+x+p*y,x+q*y) = G(x,y), comparing constant and linear terms
    // in y gives exact linear constraints on the previously unknown p and q.
    fn infer(&self, forms: &[Form; WIDTH]) -> Option<Vec<[i64; 2]>> {
        let power = self.problem.power();
        let point = |x: i64, y: i64| forms.map(|[a, b, _, _, _, c]| a + b * x + c * y);
        let derivative = |v: &Point, axis: usize| {
            let term = |j: usize| i128::from(v[j]).pow(power - 1) * i128::from(forms[j][axis]);
            let a = (0..self.plan[0].1).map(term).sum::<i128>();
            if self.plan.len() == 2 {
                (2..2 + self.plan[1].1).map(term).sum::<i128>() - a
            } else {
                a
            }
        };
        let mut rows = Vec::new();
        for x in 0..=i64::from(power) {
            let src = point(x, 0);
            let dst = point(x + 1, x);
            if self.residual(&dst) != self.residual(&src) {
                return None;
            }
            let row = [
                derivative(&dst, 1),
                derivative(&dst, 5),
                -derivative(&src, 5),
            ];
            rows.push(row.map(|a| Rational::from_integer(a.into())).to_vec());
        }
        let kernel = linear::nullspace(&rows).ok()?;
        if !kernel.free.contains(&2) {
            return None;
        }
        if kernel.basis.len() == 1 {
            let solution = &kernel.basis[0];
            let coefficient = |i: usize| {
                let v = &solution[i];
                let n = i64::try_from(v.to_integer()).ok()?;
                (v.is_integer() && (0..=1024).contains(&n)).then_some(n)
            };
            return Some(vec![[coefficient(0)?, coefficient(1)?]]);
        }
        // A rank-deficient restriction can leave multiple possibilities.
        Some((0..=8).flat_map(|p| (0..=8).map(move |q| [p, q])).collect())
    }
}

// Interpolate consecutive samples with forward differences. Moving the
// parameter origin allows a law to become strictly increasing on a tail.
fn interpolate(samples: &[Point]) -> Option<[Form; WIDTH]> {
    let mut xs = [[0; WIDTH]; 5];
    xs[..samples.len()].copy_from_slice(samples);
    let mut out = [[0; 6]; WIDTH];
    let mut basis = [1, 0, 0, 0, 0];
    let mut factorial = 1;
    for d in 0..samples.len() {
        for (f, v) in out.iter_mut().zip(xs[0]) {
            if v % factorial != 0 {
                return None;
            }
            for (a, b) in f.iter_mut().zip(basis) {
                *a += b * (v / factorial);
            }
        }
        for j in 0..samples.len() - 1 - d {
            xs[j] = std::array::from_fn(|i| xs[j + 1][i] - xs[j][i]);
        }
        for j in (1..5).rev() {
            basis[j] = basis[j - 1] - d as i64 * basis[j];
        }
        basis[0] *= -(d as i64);
        factorial *= d as i64 + 1;
    }
    Some(out)
}

impl Search<'_> {
    fn fit(&mut self, points: &[Point], round: &mut Round) -> Option<Certificate> {
        let n = points.len();
        if n < 2 {
            return None;
        }
        let mut history = [[0; WIDTH]; 5];
        // Interleave increasing description sizes. Three observations also
        // supply a basis for a two-dimensional state, without choosing axes.
        for len in 2..=5 {
            let count = n.saturating_pow(len as u32);
            for mut address in 0..count.min(100_000) {
                if self.left == 0 {
                    return None;
                }
                self.left -= 1;
                for pt in &mut history[..len] {
                    *pt = points[address % n];
                    address /= n;
                }
                let s = &history[..len];
                if s.iter().all(|v| v == &s[0]) {
                    continue;
                }
                if matches!(self.problem, Problem::Run { .. })
                    && s.windows(2).any(|p| self.value(&p[0]) >= self.value(&p[1]))
                {
                    continue;
                }
                round.polynomials += 1;
                if let Some(forms) = interpolate(s) {
                    let t = len as i64;
                    let next = forms.map(|f| f[..5].iter().rev().fold(0, |x, a| x * t + a));
                    if self.residual(&next) == 0 {
                        if let Some(c) = self.test(forms, [0, 0]) {
                            return Some(c);
                        }
                        let shifted = forms.map(|[c, b, a, d, e, y]| {
                            [
                                c + b + a + d + e,
                                b + 2 * a + 3 * d + 4 * e,
                                a + 3 * d + 6 * e,
                                d + 4 * e,
                                e,
                                y,
                            ]
                        });
                        if let Some(c) = self.test(shifted, [0, 0]) {
                            return Some(c);
                        }
                    }
                }
                if len != 3 || (self.plan.len() == 1 && matches!(self.problem, Problem::Run { .. }))
                {
                    continue;
                }
                // V(u,v) = A + (B-A)u + (C-2B+A)v. Moving from
                // (0,0) to (1,0) to (2,1) leaves two free entries.
                let forms = std::array::from_fn(|i| {
                    [
                        s[0][i],
                        s[1][i] - s[0][i],
                        0,
                        0,
                        0,
                        s[2][i] - 2 * s[1][i] + s[0][i],
                    ]
                });
                round.recurrences += 1;
                let Some(steps) = self.infer(&forms) else {
                    continue;
                };
                if steps.len() == 1 {
                    round.inferred += 1;
                }
                for [p, q] in steps {
                    if self.left == 0 {
                        return None;
                    }
                    self.left -= 1;
                    let next = forms.map(|f| f[0] + (3 + p) * f[1] + (2 + q) * f[5]);
                    if self.residual(&next) == 0 {
                        if let Some(c) = self.test(forms, [p, q]) {
                            return Some(c);
                        }
                    }
                }
            }
        }
        None
    }
}

/// No template, sample, modulus, initial condition or recurrence is an input.
/// A missing certificate is inconclusive, including when a plan is unsupported.
pub fn discover(problem: &Problem, budget: usize) -> Result<Discovery> {
    discover_with(problem, budget, Strategy::Auto)
}

/// Restrict the search for reproducible comparisons. No strategy accepts a hint.
pub fn discover_with(problem: &Problem, budget: usize, strategy: Strategy) -> Result<Discovery> {
    problem.validate()?;
    let plan = problem.plan();
    let mut result = Discovery {
        anchors: plan.iter().map(|p| p.0).collect(),
        rounds: vec![],
        work: 0,
        certificate: None,
        auxiliary: None,
    };
    let mut residues = Vec::new();
    if let Problem::Run { power, counts } = problem {
        if plan.len() > 2 {
            return Ok(result);
        }
        if plan.iter().any(|&(_, n)| n > 2) {
            if strategy != Strategy::Direct && budget > 0 {
                auxiliary::search(*power, counts, budget, strategy, &mut result)?;
            }
            return Ok(result);
        }
        // Compile all modular lower bounds once, outside the pair scan.
        for m in 2..=16 {
            let d = distances(*power, m);
            let mask: Vec<_> = (0..m)
                .map(|r| counts.iter().enumerate().all(|(i, &k)| d[(r + i) % m] == k))
                .collect();
            if mask.contains(&true) {
                residues.push((m, mask));
            }
        }
        if residues.is_empty() {
            return Ok(result);
        }
    }
    let mut search = Search {
        problem,
        plan,
        residues,
        left: budget,
    };
    for radius in [4, 16, 64, 256, 1024, 1536, 2048] {
        if search.left == 0 {
            break;
        }
        let width = (radius as usize) * 2 + 1;
        if radius > 4 && width * width / 2 > search.left {
            break;
        }
        let mut points = search.sample(radius);
        points.sort_unstable_by_key(|v| (v.iter().map(|x| x.abs()).max(), *v));
        let mut round = Round {
            radius,
            observations: points.len(),
            ..Round::default()
        };
        if matches!(problem, Problem::Run { .. }) {
            for v in &points {
                let start = search.value(v);
                if !round.starts.contains(&start) {
                    round.starts.push(start);
                }
                if round.starts.len() == 16 {
                    break;
                }
            }
        }
        result.certificate = search.fit(&points, &mut round);
        result.rounds.push(round);
        if result.certificate.is_some() {
            break;
        }
    }
    result.work = budget - search.left;
    Ok(result)
}
