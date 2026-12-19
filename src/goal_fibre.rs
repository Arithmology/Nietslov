//! A polynomial chain can have irrational solutions but a rational, finite
//! image. Seek a low-degree relation on the value modulo the closing row.
use super::{charge, linear, projection, Answer, Goal, Problem, Result, Test, Q};
use crate::{
    goal::{input::Expr, rational_root, BoundIdentity},
    questions,
};
use num_traits::{One, Zero};

pub(super) struct Image {
    coordinates: Vec<Expr>,
    cubic: Vec<Q>,
    value: Q,
    other: Q,
}

fn coefficients(e: &Expr, xs: &[Expr], left: &mut usize) -> Option<Vec<Q>> {
    let (ts, d) = e.substitute(xs, left).ok()?.compile(1).ok()?;
    let mut cs = vec![Q::zero()];
    for (m, c) in ts {
        if m[0] > 16 {
            return None;
        }
        cs.resize(cs.len().max(m[0] + 1), Q::zero());
        cs[m[0]] = Q::new(c, d.clone());
    }
    Some(cs)
}

fn reduce(mut x: Vec<Q>, f: &questions::Poly) -> Vec<Q> {
    while x.len() >= f.len() {
        let a = x.last().unwrap() / f.last().unwrap();
        let k = x.len() - f.len();
        for (c, b) in x[k..].iter_mut().zip(f) {
            *c -= &a * b;
        }
        x.pop();
    }
    x.resize(f.len() - 1, Q::zero());
    x
}

pub(super) fn derive(p: &Problem, left: &mut usize) -> Result<Option<Image>> {
    let n = p.vars.len();
    if !p.real_coordinates
        || p.rows.len() != n
        || !(1..=8).contains(&n)
        || p.guards.iter().any(|g| !matches!(g.test, Test::Nonzero))
    {
        return Ok(None);
    }
    charge(left, n * n + p.guards.len())?;
    for i in 0..n {
        if let Some(v) = parameterize(p, i, left) {
            return Ok(Some(v));
        }
    }
    Ok(None)
}

fn parameterize(p: &Problem, i: usize, left: &mut usize) -> Option<Image> {
    let n = p.vars.len();
    let mut known = 1u16 << i;
    let mut xs = vec![Expr::Variable(0); n];
    let mut rows: Vec<_> = p.original.iter().collect();
    while rows.len() > 1 {
        let (k, j, rhs) = rows.iter().enumerate().find_map(|(k, e)| {
            let Expr::Apply('-', a, b) = e else {
                return None;
            };
            [(a, b), (b, a)].into_iter().find_map(|(v, rhs)| {
                let Expr::Variable(j) = **v else { return None };
                (known & (1 << j) == 0 && rhs.variables() & !known == 0).then_some((k, j, rhs))
            })
        })?;
        xs[j] = rhs.substitute(&xs, left).ok()?;
        known |= 1 << j;
        rows.swap_remove(k);
    }
    let mut f = projection::primitive(&coefficients(rows[0], &xs, left)?);
    let mut guards = vec![];
    for g in &p.guards {
        let h = projection::primitive(&coefficients(&g.expr, &xs, left)?);
        if h.len() < 2 {
            return None;
        }
        let common = questions::common(&f, &h, left)?;
        if common.len() > 1 {
            f = questions::divide(&f, &common)?;
        }
        guards.push(h);
    }
    if !(4..=13).contains(&f.len()) {
        return None;
    }
    let target = coefficients(&p.target.as_ref()?.0, &xs, left)?;
    let v = reduce(target.clone(), &f);
    let mut square = vec![Q::zero(); 2 * v.len() - 1];
    charge(left, 3 * v.len() * v.len()).ok()?;
    for (j, a) in v.iter().enumerate() {
        for (k, b) in v.iter().enumerate() {
            square[j + k] += a * b;
        }
    }
    let mut unit = vec![Q::zero(); v.len()];
    unit[0] = Q::one();
    let relation = linear::factor(&[unit, v], &[reduce(square, &f)]).ok()?;
    let [a, b] = relation.queries[0].as_deref()? else {
        return None;
    };
    // All possible observations satisfy t² = a + b t.
    let center = b / crate::Int::from(2);
    let mut d = rational_root(&(&center * &center + a))?;
    if p.task == Goal::Minimum {
        d = -d
    }
    let value = &center + &d;
    let mut level = target;
    level[0] -= &value;
    let fibre = questions::common(&f, &projection::primitive(&level), left)?;
    // Every real cubic has a root. Coprimality ensures *any* of its
    // real roots works, including when a guard removed a component.
    if fibre.len() != 4 {
        return None;
    }
    for h in guards {
        if questions::common(&fibre, &h, left)?.len() != 1 {
            return None;
        }
    }
    let cubic = fibre[..3]
        .iter()
        .map(|x| Q::new(x.clone(), fibre[3].clone()))
        .collect();
    Some(Image {
        coordinates: xs,
        cubic,
        value,
        other: center - d,
    })
}

impl Image {
    pub(super) fn answer(&self, p: &Problem) -> Answer {
        let root = format!(
            "root(t^3+({})*t^2+({})*t+({}))",
            self.cubic[2], self.cubic[1], self.cubic[0]
        );
        let example = p
            .vars
            .iter()
            .cloned()
            .zip(
                self.coordinates
                    .iter()
                    .map(|x| x.lean().replace(" : K", "").replace("v0", &root)),
            )
            .collect();
        Answer::Extremum {
            value: self.value.to_string(),
            weights: vec![],
            identity: Some(BoundIdentity::FiniteImage),
            example,
        }
    }
    pub(super) fn proof(&self, p: &Problem) -> String {
        let t = p.target.as_ref().unwrap().0.lean();
        let vars = (0..p.vars.len())
            .map(|i| format!("v{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let mut given = p.order_claim();
        for e in &p.original {
            given += &format!(" ∧ {}=0", e.lean())
        }
        let (value, other) = (&self.value, &self.other);
        let xs = self
            .coordinates
            .iter()
            .map(|x| x.lean().replace("v0", "z"))
            .collect::<Vec<_>>()
            .join(",");
        let delta = if p.task == Goal::Minimum {
            format!("{t}-({value}:K)")
        } else {
            format!("({value}:K)-{t}")
        };
        let claim = format!(
            "(∃ {vars} : K, {given} ∧ {t}=({value}:K)) ∧ (∀ {vars} : K, ({given}) → 0 ≤ {delta})"
        );
        let proof = format!(
            "by
  constructor
  · obtain ⟨z,hz⟩ := cubics ({}:K) ({}:K) ({}:K)
    refine ⟨{xs},?_⟩
    grind (ringSteps := 500000)
  · intro {vars} h
    have split : ({t}-({value}:K))*({t}-({other}:K))=0 := by grind (ringSteps := 500000)
    rcases Lean.Grind.Field.of_mul_eq_zero split with h0 | h0 <;> grind",
            self.cubic[2], self.cubic[1], self.cubic[0]
        );
        let params = format!(
            "{} (cubics : ∀ a b c : K, ∃ t : K, t^3+a*t^2+b*t+c=0)",
            projection::ORDERED
        );
        let theorem = p.theorem(&params, &claim, &proof);
        format!("{}{theorem}\n#print axioms certified\n", projection::HEADER)
    }
}
