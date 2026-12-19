//! A complete autocorrelation fixes P(z) z^d P(1/z). Distinct nonzero
//! reciprocal roots give d disjoint choices. A degree-d polynomial must
//! take one root from each pair. The outer product fixes its scale up to sign.
use super::{candidates, spend, Answer, Point, Problem, HEADER, UNKNOWN};
use crate::{
    goal::{coordinate, rational_root},
    Rational as Q, Result,
};
use num_traits::{One, Signed, Zero};
use std::collections::BTreeMap;

// Recover the coordinate order from the path of first-neighbor products,
// then check the full diagonal of every lag, including the sum of squares.
fn diagonals(p: &Problem) -> Option<(Vec<usize>, Vec<Q>)> {
    let n = p.vars.len();
    // Two coordinates already have a direct projection certificate.
    if !(3..=5).contains(&n) || p.rows.len() != n {
        return None;
    }
    let mut groups = vec![None; n];
    for (terms, _) in &p.rows {
        let mut row = terms.iter().cloned().collect::<BTreeMap<_, _>>();
        let rhs = -row.remove(&vec![0; n]).unwrap_or_default();
        let k = n.checked_sub(row.len())?;
        let c = row.values().next()?;
        if row.values().any(|a| a != c) || c.is_zero() || groups[k].is_some() {
            return None;
        }
        groups[k] = Some((Q::new(rhs, c.clone()), row));
    }
    let mut edges = vec![vec![]; n];
    for m in groups[1].as_ref()?.1.keys() {
        let ends = (0..n).filter(|&j| m[j] == 1).collect::<Vec<_>>();
        let [a, b] = *ends.as_slice() else {
            return None;
        };
        edges[a].push(b);
        edges[b].push(a);
    }
    let mut path = vec![edges.iter().position(|v| v.len() == 1)?];
    while path.len() < n {
        let a = *path.last()?;
        let b = *edges[a].iter().find(|j| !path.contains(j))?;
        path.push(b);
    }
    let mut corr = vec![];
    for (k, g) in groups.into_iter().enumerate() {
        let (rhs, mut row) = g?;
        for i in 0..n - k {
            let mut m = coordinate(n, path[i]);
            m[path[i + k]] += 1;
            row.remove(&m)?;
        }
        corr.push(rhs);
    }
    Some((path, corr))
}

pub(super) fn image(p: &Problem, left: &mut usize, emit: bool) -> Result<(Answer, String)> {
    if !p.guards.is_empty() {
        return Err(UNKNOWN.into());
    }
    let (path, corr) = diagonals(p).ok_or(UNKNOWN)?;
    let n = path.len();
    let d = n - 1;
    if corr[d].is_zero() {
        return Err(UNKNOWN.into());
    }
    let poly = (0..=2 * d)
        .map(|i| corr[i.abs_diff(d)].clone())
        .collect::<Vec<_>>();
    let roots = candidates(&poly, left)?;
    if roots.len() != 2 * d || roots.windows(2).any(|w| w[0] >= w[1]) {
        return Err(UNKNOWN.into());
    }
    let mut pairs = vec![];
    for x in &roots {
        spend(left, poly.len())?;
        if x.is_zero()
            || !poly
                .iter()
                .rev()
                .fold(Q::zero(), |a, b| a * x + b)
                .is_zero()
        {
            return Err(UNKNOWN.into());
        }
        if x.abs() < Q::one() && roots.contains(&x.recip()) {
            pairs.push([x.clone(), x.recip()])
        }
    }
    if pairs.len() != d {
        return Err(UNKNOWN.into());
    }
    let (query, t, den) = p.target.as_ref().ok_or(UNKNOWN)?;
    let mut points = BTreeMap::<Q, Point>::new();
    for mask in 0..1usize << d {
        spend(left, n * n + 2 * (t.len() + n * n))?;
        let mut a = vec![Q::one()];
        for (i, pair) in pairs.iter().enumerate() {
            let root = &pair[(mask >> i) & 1];
            a.push(Q::zero());
            for k in (1..a.len()).rev() {
                a[k] = &a[k - 1] - root * &a[k]
            }
            a[0] *= -root;
        }
        let scale = rational_root(&(&corr[d] / &a[0])).ok_or(UNKNOWN)?;
        for s in [scale.clone(), -scale].iter() {
            let mut point = vec![Q::zero(); n];
            for (&j, c) in path.iter().zip(&a) {
                point[j] = c * s;
            }
            if !p.satisfies(&point) {
                return Err(UNKNOWN.into());
            }
            let value = Problem::evaluate_terms(t, &point) / den;
            points.entry(value).or_insert_with(|| {
                p.vars
                    .iter()
                    .cloned()
                    .zip(point.iter().map(ToString::to_string))
                    .collect()
            });
        }
    }
    let values = points.keys().map(ToString::to_string).collect::<Vec<_>>();
    let examples = points.into_values().collect::<Vec<_>>();
    let mut source = String::new();
    if emit {
        let vars = (0..n)
            .map(|i| format!("v{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let facts = p
            .original
            .iter()
            .map(|e| format!("{} = 0", e.lean()))
            .collect::<Vec<_>>()
            .join(" ∧ ");
        let obs = query.lean();
        let image = values
            .iter()
            .map(|v| format!("{obs}=({v}:K)"))
            .collect::<Vec<_>>()
            .join(" ∨ ");
        let mut claim = format!("({facts}) → ({image})");
        let mut proof = String::from("by\n");
        for v in values.iter().rev() {
            claim = format!("(∃ {vars}:K, {facts} ∧ {obs}=({v}:K)) ∧ ({claim})");
        }
        for w in &examples {
            let xs = p
                .vars
                .iter()
                .map(|key| format!("({}:K)", w[key]))
                .collect::<Vec<_>>()
                .join(",");
            proof += &format!("  constructor\n  · refine ⟨{xs},?_⟩\n    grind\n");
        }
        proof += "  intro h\n";
        let form = |x: &Q| {
            path.iter()
                .enumerate()
                .map(|(i, j)| {
                    format!(
                        "({}:K)*v{j}",
                        x.numer().pow(i as u32) * x.denom().pow((d - i) as u32)
                    )
                })
                .collect::<Vec<_>>()
                .join(" + ")
        };
        for (i, [x, y]) in pairs.iter().enumerate() {
            let (a, b) = (form(x), form(y));
            proof+=&format!("  have br{i} : ({a})=0 ∨ ({b})=0 := by\n    have eq : ({a}) * ({b}) = 0 := by grind\n    grind\n");
        }
        for i in 0..d {
            proof += &format!("  all_goals rcases br{i} with e{i}|e{i}\n");
        }
        proof += "  all_goals grind (ringSteps := 12000)";
        let th = p.theorem(
            &format!(" {{K : Type}} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0] ({vars}:K)"),
            &claim,
            &proof,
        );
        source = format!("{HEADER}{th}\n#print axioms certified\n");
    }
    Ok((Answer::Image { values, examples }, source))
}
