//! Count a maximum face using a different lexicographic fundamental domain.
//! The original group and the equivalence of all permuted predicates must
//! be established before changing order.
use super::{Answer, Expr, Graph, Id, Node, ResourceUsage, Result, EXHAUSTED, OVERFLOW};
use num_integer::Integer;
use num_traits::ToPrimitive;
use std::collections::{BTreeMap, BTreeSet};

type Poly = BTreeMap<Vec<usize>, i128>;
type Perm = Vec<usize>;
#[path = "goal_interval_scan.rs"]
mod scan;

fn add(p: &mut Poly, m: Vec<usize>, c: i128) -> Option<()> {
    let v = p.get(&m).copied().unwrap_or(0).checked_add(c)?;
    if v == 0 {
        p.remove(&m);
    } else {
        p.insert(m, v);
    }
    Some(())
}
fn product(p: &Poly, q: &Poly, scale: i128, out: &mut Poly) -> Option<()> {
    // Use the ordinary polynomial compiler's expansion limit here too.
    if p.len().checked_mul(q.len())? > super::super::EXPANSION_TERMS {
        return None;
    }
    for (x, a) in p {
        for (y, b) in q {
            add(
                out,
                x.iter().zip(y).map(|(i, j)| i + j).collect(),
                a.checked_mul(*b)?.checked_mul(scale)?,
            )?;
        }
    }
    Some(())
}
fn primitive(p: &mut Poly) -> Option<i128> {
    let mut gcd = 0;
    for c in p.values() {
        gcd = c.checked_abs()?.gcd(&gcd);
    }
    if gcd == 0 {
        return None;
    }
    for c in p.values_mut() {
        *c /= gcd;
    }
    Some(gcd)
}
fn image(p: &Poly, g: &[usize]) -> Poly {
    p.iter()
        .map(|(m, c)| {
            let mut a = vec![0; m.len()];
            for (i, &j) in g.iter().enumerate() {
                a[j] = m[i];
            }
            (a, *c)
        })
        .collect()
}
fn support(p: &Poly, n: usize) -> Vec<usize> {
    (0..n).filter(|&i| p.keys().any(|m| m[i] != 0)).collect()
}

type Conditions = (Vec<Perm>, [(Id, Id); 2]);
impl Graph {
    // All comparisons must order the same word against a closed action.
    // The scan needs a transitive group with a regular action of a
    // point stabilizer on the n-2 middle positions.
    fn orbit_conditions(&self, row: usize, limit: i128) -> Option<Conditions> {
        let n = self.domains.len();
        let mut group = BTreeSet::from([(0..n).collect::<Vec<_>>()]);
        let mut source = None;
        let mut inequalities = Vec::new();
        for (i, &(x, op, y)) in self.rows.iter().enumerate() {
            if i == row {
                continue;
            }
            match op {
                "<=" => {
                    if *source.get_or_insert(x) != x {
                        return None;
                    }
                    let mut p = vec![0; n];
                    for (a, b) in self
                        .digits(x, limit)?
                        .into_iter()
                        .zip(self.digits(y, limit)?)
                    {
                        p[a] = b;
                    }
                    group.insert(p);
                }
                ">" => inequalities.push((x, y)),
                "<" => inequalities.push((y, x)),
                _ => return None,
            }
        }
        if group.len() != n * (n - 2)
            || group.iter().map(|p| p[0]).collect::<BTreeSet<_>>().len() != n
        {
            return None;
        }
        for p in &group {
            for q in &group {
                if !group.contains(&p.iter().map(|&i| q[i]).collect::<Vec<_>>()) {
                    return None;
                }
            }
        }
        Some((group.into_iter().collect(), inequalities.try_into().ok()?))
    }

    fn expression(&self, id: Id, room: &mut usize) -> Option<Expr> {
        *room = room.checked_sub(1)?;
        match self.nodes[id] {
            Node::Var(i) => Some(Expr::Variable(i)),
            Node::Num(n) => Some(Expr::Number(crate::Rational::from_integer(n.into()))),
            Node::Binary(op @ ('+' | '-' | '*'), a, b) => Some(super::super::binary(
                op,
                self.expression(a, room)?,
                self.expression(b, room)?,
            )),
            Node::Power(a, k) => Some(Expr::Power(Box::new(self.expression(a, room)?), k as usize)),
            _ => None,
        }
    }
    fn positive(&self, a: Id, b: Id) -> Option<Poly> {
        let mut room = super::super::EXPR_SIZE;
        let e = super::super::binary(
            '-',
            self.expression(a, &mut room)?,
            self.expression(b, &mut room)?,
        );
        let mut p: Poly = e
            .compile(self.domains.len())
            .ok()?
            .0
            .into_iter()
            .map(|(m, c)| Some((m, c.to_i128()?)))
            .collect::<Option<_>>()?;
        primitive(&mut p)?;
        Some(p)
    }
}

pub(super) struct Plan {
    max: usize,
    square: bool,
    group: Vec<Perm>,
    guard: Poly,
    shift: Poly,
    feature: Poly,
    constant: i128,
    interaction: i128,
    divisor: i128,
    scale: i128,
    setup: usize,
}

impl Plan {
    pub(super) fn discover(g: &Graph, work: usize) -> Option<Self> {
        let n = g.domains.len();
        if n < 4
            || n % 2 != 0
            || n > u16::BITS as usize
            || !g.distinct.is_empty()
            || g.rows.len() < n + 2
        {
            return None;
        }
        let (row, (domain, limit)) = g
            .rows
            .iter()
            .enumerate()
            .find_map(|(i, _)| Some((i, g.maximum(i)?)))?;
        let max = usize::try_from(limit).ok()?;
        // Only use injective radix codes and a shared positive interval.
        if !(2..=u16::MAX as usize).contains(&max)
            || domain.len() != max
            || !domain.iter().copied().eq(1..=max as i32)
        {
            return None;
        }
        let block = max.checked_pow((n / 2 - 1) as u32)?;
        // Only a small product will actually be enumerated without a table.
        // A larger work allowance does not make the general frontier cheaper.
        if block > work
            || max
                .checked_pow(n as u32)
                .is_some_and(|s| s <= work.min(crate::goal::DEFAULT_BUDGET))
        {
            return None;
        }
        let (group, [(a, b), (c, d)]) = g.orbit_conditions(row, limit)?;
        let setup = g.nodes.len() + group.len() * group.len() * n;
        if setup.checked_add(block)? > work {
            return None;
        }
        let mut f = g.positive(a, b)?;
        let mut u = g.positive(c, d)?;
        let square = f.keys().chain(u.keys()).flatten().all(|e| e % 2 == 0);
        if square {
            for p in [&mut f, &mut u] {
                *p = std::mem::take(p)
                    .into_iter()
                    .map(|(m, c)| (m.into_iter().map(|i| i / 2).collect(), c))
                    .collect();
            }
        }
        if !group.iter().all(|p| image(&f, p) == f) {
            std::mem::swap(&mut f, &mut u);
            if !group.iter().all(|p| image(&f, p) == f) {
                return None;
            }
        }
        // Transitivity lets any variable serve as the final one.
        let z = n - 1;
        let mut coeff = [Poly::new(), Poly::new(), Poly::new()];
        for (mut m, c) in f {
            let k = std::mem::take(&mut m[z]);
            coeff.get_mut(k)?.insert(m, c);
        }
        let [constant, linear, leading] = coeff;
        if leading.len() != 1 {
            return None;
        }
        let (monomial, &value) = leading.first_key_value()?;
        let anchor = monomial.iter().position(|&e| e != 0)?;
        if value >= 0 || monomial.iter().sum::<usize>() != 1 {
            return None;
        }
        let mut disc = Poly::new();
        product(&linear, &linear, 1, &mut disc)?;
        product(&leading, &constant, -4, &mut disc)?;
        let scale = primitive(&mut disc)?;
        let h = (max as i128).pow(if square { 2 } else { 1 });
        let divisor = value.checked_mul(-2)?.checked_mul(h)?;

        // F = -K Z² + L Z + M. On F > 0, (2K Z-L)² < L²+4KM.
        // Match the discriminant to a positive multiple of two images
        // U,V of the remaining guard. This proves their signs agree.
        let orbit: BTreeSet<_> = group.iter().map(|p| image(&u, p)).collect();
        for a in &orbit {
            let axes = support(a, n);
            if axes.len() != n / 2 || !axes.contains(&anchor) || axes.contains(&z) {
                continue;
            }
            let x: Vec<_> = axes.into_iter().filter(|&i| i != anchor).collect();
            for map in group.iter().filter(|p| p[anchor] == anchor && p[z] == z) {
                let y: Vec<_> = x.iter().map(|&i| map[i]).collect();
                if y.iter().any(|i| x.contains(i)) {
                    continue;
                }
                let b = image(a, map);
                let mut pair = Poly::new();
                product(a, &b, 1, &mut pair)?;
                if pair != disc {
                    continue;
                }
                if !connected(&group, a, &b, orbit.len()) {
                    continue;
                }
                let Some(perms) = ordered(&group, anchor, &x, &y, z) else {
                    continue;
                };
                let mut guard = Poly::new();
                for (m, c) in a {
                    add(
                        &mut guard,
                        x.iter().map(|&i| m[i]).collect(),
                        c.checked_mul(h.checked_pow(m[anchor] as u32)?)?,
                    )?;
                }
                let mut center = Poly::new();
                for (m, c) in &linear {
                    add(
                        &mut center,
                        x.iter().chain(&y).map(|&i| m[i]).collect(),
                        c.checked_mul(h.checked_pow(m[anchor] as u32)?)?,
                    )?;
                }
                if let Some((constant, shift, feature, interaction)) = factor(center, x.len()) {
                    return Some(Self {
                        max,
                        square,
                        group: perms,
                        guard,
                        shift,
                        feature,
                        constant,
                        interaction,
                        divisor,
                        scale,
                        setup,
                    });
                }
            }
        }
        None
    }
}

// Every group image of F > 0 proves another pair of guard signs equal.
// Only a connected graph makes the original guard interchangeable with
// every other guard on this set.
fn connected(group: &[Perm], a: &Poly, b: &Poly, size: usize) -> bool {
    let edges: Vec<_> = group.iter().map(|p| (image(a, p), image(b, p))).collect();
    let mut reached = BTreeSet::from([a]);
    loop {
        let before = reached.len();
        for (l, r) in &edges {
            if reached.contains(l) || reached.contains(r) {
                reached.extend([l, r]);
            }
        }
        if reached.len() == before {
            return before == size;
        }
    }
}

fn ordered(group: &[Perm], anchor: usize, x: &[usize], y: &[usize], z: usize) -> Option<Vec<Perm>> {
    let order: Vec<_> = std::iter::once(anchor)
        .chain(x.iter().copied())
        .chain(y.iter().copied())
        .chain([z])
        .collect();
    let mut index = vec![0; order.len()];
    for (i, &j) in order.iter().enumerate() {
        index[j] = i;
    }
    let perms: Vec<Perm> = group
        .iter()
        .map(|p| order.iter().map(|&i| index[p[i]]).collect())
        .collect();
    // With a unique first minimum among the middle coordinates,
    // all other permutations fixing the anchor lose immediately.
    let mut seen = BTreeSet::new();
    for p in perms.iter().filter(|p| p[0] == 0) {
        if p[z] != z || !seen.insert(p[1]) {
            return None;
        }
    }
    (seen.len() == order.len() - 2).then_some(perms)
}

// Separate L(x,y) into c+s(x)+s(y)+k*f(x)*f(y). Check every
// coefficient, including zeros, before evaluating either block.
fn factor(mut p: Poly, width: usize) -> Option<(i128, Poly, Poly, i128)> {
    let constant = p.remove(&vec![0; 2 * width]).unwrap_or(0);
    let mut shift = Poly::new();
    let mut other = Poly::new();
    let mut cross = Poly::new();
    for (m, c) in p {
        let (a, b) = m.split_at(width);
        if a.iter().all(|&e| e == 0) {
            other.insert(b.to_vec(), c);
        } else if b.iter().all(|&e| e == 0) {
            shift.insert(a.to_vec(), c);
        } else {
            cross.insert(m, c);
        }
    }
    if shift != other {
        return None;
    }
    if cross.is_empty() {
        return Some((constant, shift, Poly::new(), 0));
    }
    let first = cross.first_key_value()?.0[..width].to_vec();
    let mut feature: Poly = cross
        .iter()
        .filter(|(m, _)| m[..width] == first)
        .map(|(m, c)| (m[width..].to_vec(), *c))
        .collect();
    primitive(&mut feature)?;
    let (a, f) = feature.first_key_value()?;
    let k = cross
        .get(&[a.as_slice(), a.as_slice()].concat())?
        .checked_div(f.checked_mul(*f)?)?;
    if cross.len() != feature.len() * feature.len() {
        return None;
    }
    for (m, c) in cross {
        let (a, b) = m.split_at(width);
        if k.checked_mul(*feature.get(a)?)?
            .checked_mul(*feature.get(b)?)?
            != c
        {
            return None;
        }
    }
    Some((constant, shift, feature, k))
}
