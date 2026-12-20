//! A positive combination of touching quadratic constraints can prove
//! a sharp bound on one coordinate. Search uses geometry. Replay checks
//! the combined polynomial directly and never searches for contacts.
use super::super::{axis, Guard};
use super::{
    charge, linear, projection, Answer, BoundIdentity, Goal, Problem, Result, Test, INVALID, Q,
};
use num_traits::{One, Signed, Zero};

struct Target {
    j: usize,
    floor: Q,
}
fn target(p: &Problem) -> Option<Target> {
    let (j, scale, _, _) = p.target_axis()?;
    if !matches!(p.task, Goal::Minimum | Goal::Maximum)
        || (p.task == Goal::Minimum) != scale.is_positive()
    {
        return None;
    }
    let floor = p
        .guards
        .iter()
        .filter_map(|g| {
            if !matches!(g.test, Test::Nonnegative | Test::Positive) {
                return None;
            }
            let (i, a, b) = axis(&g.terms)?;
            (i == j && a.is_positive()).then(|| Q::new(-b.cloned().unwrap_or_default(), a.clone()))
        })
        .max()?;
    Some(Target { j, floor })
}

struct Diagonal {
    square: Vec<Q>,
    slope: Vec<Q>,
    constant: Q,
}
impl Diagonal {
    fn new(n: usize) -> Self {
        Self {
            square: vec![Q::zero(); n],
            slope: vec![Q::zero(); n],
            constant: Q::zero(),
        }
    }
    fn add(&mut self, g: &Guard, weight: &Q) -> bool {
        if !matches!(g.test, Test::Nonnegative) {
            return false;
        }
        for (m, c) in &g.terms {
            let v = weight * Q::new(c.clone(), g.den.clone());
            match m.iter().position(|&e| e != 0) {
                None => self.constant += v,
                Some(j) if m[j + 1..].iter().all(|&e| e == 0) => match m[j] {
                    1 => self.slope[j] += v,
                    2 => self.square[j] += v,
                    _ => return false,
                },
                _ => return false,
            }
        }
        true
    }
}

struct Cone {
    index: usize,
    scale: Q,
    offset: Q,
    center: Vec<Q>,
    metric: Vec<Q>,
}
impl Cone {
    // Match a positive multiple of (r-a)^2 - ||x-c||² in a diagonal metric.
    fn read(g: &Guard, index: usize, n: usize, j: usize) -> Option<Self> {
        let mut d = Diagonal::new(n);
        if !d.add(g, &Q::one()) || !d.square[j].is_positive() {
            return None;
        }
        let scale = d.square[j].clone();
        let mut center = vec![];
        for (i, (a, b)) in d.square.iter().zip(&d.slope).enumerate() {
            if i != j && !a.is_negative() {
                return None;
            }
            let x = -b / (a + a);
            d.constant -= a * &x * &x;
            center.push(x);
        }
        if !d.constant.is_zero() {
            return None;
        }
        let offset = std::mem::take(&mut center[j]);
        d.square[j] = Q::zero();
        let metric = d.square.into_iter().map(|a| -a / &scale).collect();
        Some(Self {
            index,
            scale,
            offset,
            center,
            metric,
        })
    }
    fn dot(&self, a: &[Q], b: &[Q]) -> Q {
        self.metric
            .iter()
            .zip(a)
            .zip(b)
            .map(|((w, x), y)| w * x * y)
            .sum()
    }
}

// Let t=r-a₀. Write x-c₀ in the independent differences cᵢ-c₀.
// Subtracting the contact equations gives G u = b + t h, with G
// their Gram matrix. The remaining equation is uᵀG u = t².
fn contacts(cones: &[Cone], ids: &[usize], left: &mut usize) -> Result<Vec<(Q, Vec<Q>)>> {
    let base = &cones[ids[0]];
    let k = ids.len() - 1;
    charge(
        left,
        ids.len() * ids.len() * (base.center.len() + ids.len()),
    )?;
    if k == 0 {
        return Ok(vec![(base.offset.clone(), vec![Q::one()])]);
    }
    let mut delta = vec![];
    let mut b = vec![];
    let mut h = vec![];
    for &i in &ids[1..] {
        let c = &cones[i];
        if c.metric != base.metric {
            return Ok(vec![]);
        }
        let v = c
            .center
            .iter()
            .zip(&base.center)
            .map(|(x, y)| x - y)
            .collect::<Vec<_>>();
        let a = &c.offset - &base.offset;
        b.push((base.dot(&v, &v) - &a * &a) / crate::Int::from(2));
        h.push(a);
        delta.push(v);
    }
    let gram = delta
        .iter()
        .map(|v| delta.iter().map(|w| base.dot(v, w)).collect())
        .collect::<Vec<_>>();
    let f = linear::factor(&gram, &[b.clone(), h.clone()])?;
    if f.ports.len() != k {
        return Ok(vec![]);
    }
    let (Some(u), Some(v)) = (&f.queries[0], &f.queries[1]) else {
        return Ok(vec![]);
    };
    let a = Q::one() - linear::project(&h, v);
    let cross = linear::project(&h, u);
    let c = linear::project(&b, u);
    let roots = if a.is_zero() {
        if cross.is_zero() {
            return Ok(vec![]);
        }
        vec![-c / (&cross + &cross)]
    } else {
        let Some(s) = crate::goal::rational_root(&(&cross * &cross + &a * c)) else {
            return Ok(vec![]);
        };
        vec![(&cross + &s) / &a, (&cross - &s) / &a]
    };
    let mut points = vec![];
    for t in roots {
        if t.is_negative() {
            continue;
        }
        let mut weights = vec![Q::one()];
        for (x, y) in u.iter().zip(v) {
            let w = x + &t * y;
            weights[0] -= &w;
            weights.push(w);
        }
        if weights.iter().all(Signed::is_positive) {
            points.push((&base.offset + t, weights));
        }
    }
    Ok(points)
}

pub(super) fn derive(p: &Problem, left: &mut usize) -> Result<Option<Answer>> {
    let Some(t) = target(p) else { return Ok(None) };
    let n = p.vars.len();
    let mut cones = vec![];
    for (i, g) in p.guards.iter().enumerate() {
        if g.terms.iter().any(|(m, c)| m[t.j] == 2 && c.is_positive()) {
            charge(left, n + g.terms.len())?;
            if let Some(c) = Cone::read(g, i, n, t.j) {
                cones.push(c)
            }
        }
    }
    // A convex combination in n-1 spatial dimensions needs at most n sites.
    for size in 1..=n.min(cones.len()) {
        let mut ids = (0..size).collect::<Vec<_>>();
        loop {
            for (r, lambda) in contacts(&cones, &ids, left)? {
                if r < t.floor {
                    continue;
                }
                let mut x = vec![Q::zero(); n];
                let mut weights = vec![];
                for (&i, w) in ids.iter().zip(lambda) {
                    let c = &cones[i];
                    for (v, u) in x.iter_mut().zip(&c.center) {
                        *v += u * &w
                    }
                    weights.push((c.index, (w / &c.scale).to_string()));
                }
                x[t.j] = r;
                if !p.admissible(&x, left)? {
                    continue;
                }
                let (_, ts, den) = p.target.as_ref().unwrap();
                let answer = Answer::Extremum {
                    value: (Problem::evaluate_terms(ts, &x) / den).to_string(),
                    example: p
                        .vars
                        .iter()
                        .cloned()
                        .zip(x.iter().map(ToString::to_string))
                        .collect(),
                    weights,
                    identity: Some(BoundIdentity::Contacts),
                };
                match check(p, &answer, left) {
                    Ok(_) => return Ok(Some(answer)),
                    Err(e) if e == "budget exhausted" => return Err(e),
                    Err(_) => (),
                }
            }
            if !super::next_subset(&mut ids, cones.len()) {
                break;
            }
        }
    }
    Ok(None)
}

pub(super) struct Identity {
    j: usize,
    point: Vec<Q>,
    form: Diagonal,
}
pub(super) fn check(p: &Problem, a: &Answer, left: &mut usize) -> Result<Identity> {
    let Target { j, floor } = target(p).ok_or(INVALID)?;
    let Answer::Extremum {
        value,
        example,
        weights,
        ..
    } = a
    else {
        return Err(INVALID.into());
    };
    let n = p.vars.len();
    if weights.is_empty()
        || weights.len() > n
        || weights.windows(2).any(|w| w[0].0 >= w[1].0)
        || example.len() != n
    {
        return Err(INVALID.into());
    }
    let point = p
        .vars
        .iter()
        .map(|v| projection::number(example.get(v).ok_or(INVALID)?))
        .collect::<Result<Vec<_>>>()?;
    let (_, terms, d) = p.target.as_ref().unwrap();
    charge(
        left,
        n + terms.len() + p.rows.iter().map(|(row, _)| row.len()).sum::<usize>(),
    )?;
    if !p.satisfies(&point)
        || !p.admissible(&point, left)?
        || Problem::evaluate_terms(terms, &point) / d != projection::number(value)?
    {
        return Err(INVALID.into());
    }
    let mut form = Diagonal::new(n);
    for (i, w) in weights {
        let g = p.guards.get(*i).ok_or(INVALID)?;
        let w = projection::number(w)?;
        charge(left, g.terms.len() + 1)?;
        if !w.is_positive()
            || !form.add(g, &w)
            || !Problem::evaluate_terms(&g.terms, &point).is_zero()
        {
            return Err(INVALID.into());
        }
    }
    // The sum must equal (r-R)(r+R+b) - Σ dᵢ(xᵢ-Xᵢ)².
    // The given point kills every guard in the sum, fixing the constant.
    let r = &point[j];
    if !form.square[j].is_one() || (r != &floor && !(r + &floor + &form.slope[j]).is_positive()) {
        return Err(INVALID.into());
    }
    for (i, x) in point.iter().enumerate() {
        let q = &form.square[i];
        if i != j && (q.is_positive() || !(&form.slope[i] + (q + q) * x).is_zero()) {
            return Err(INVALID.into());
        }
    }
    Ok(Identity { j, point, form })
}

impl Identity {
    pub(super) fn proof(&self, p: &Problem, weights: &[(usize, String)]) -> String {
        let j = self.j;
        let r = &self.point[j];
        if target(p).unwrap().floor == *r {
            return "  grind".into();
        }
        let mut rhs = "(0:K)".to_string();
        for (i, w) in weights {
            rhs += &format!(" + ({w}:K)*({})", p.guards[*i].expr.lean());
        }
        let mut proof = String::new();
        for (i, x) in self.point.iter().enumerate() {
            if i != j && !self.form.square[i].is_zero() {
                let sq = format!("(v{i}-({x}:K))^2");
                proof += &format!("  have sq{i} : 0 ≤ {sq} := Lean.Grind.OrderedRing.sq_nonneg\n");
                rhs += &format!(" + ({}:K)*{sq}", -&self.form.square[i]);
            }
        }
        let b = r + &self.form.slope[j];
        proof += &format!(
            "  have hpos : 0 < v{j}+({b}:K) := by grind
  have idn : (v{j}-({r}:K))*(v{j}+({b}:K)) = {rhs} := by grind (ringSteps := 500000)
  by_cases lt : v{j} < ({r}:K)
  · have neg : 0 < (({r}:K)-v{j})*(v{j}+({b}:K)) := Lean.Grind.OrderedRing.mul_pos (by grind) hpos
    grind
  · grind"
        );
        proof
    }
}
