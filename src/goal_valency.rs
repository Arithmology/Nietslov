//! Coefficient extraction for orbits of pairs with prescribed incidence.
//! A variable records the residual degree per vertex of one vertex cycle.
//! Equal variables are exchangeable. Store their residual multiset once.
use super::*;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Ord, PartialOrd)]
struct Cell {
    length: u8,
    need: u8,
    side: bool,
}
impl Cell {
    fn new(length: usize, degree: usize, side: bool) -> Self {
        Self {
            length: length as u8,
            need: degree as u8,
            side,
        }
    }
    fn len(self) -> usize {
        self.length.into()
    }
    fn degree(self) -> usize {
        self.need.into()
    }
}
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Kind {
    Undirected,
    Oriented,
    Product,
    Twisted,
}
#[derive(Default)]
pub(super) struct Counter {
    cache: HashMap<Vec<Cell>, Int>,
}

impl Counter {
    pub(super) fn fixed(
        &mut self,
        a: &[usize],
        k: usize,
        kind: Kind,
        m: &mut Meter,
    ) -> Result<Int> {
        self.solve(a.iter().map(|&l| Cell::new(l, k, false)).collect(), kind, m)
    }
    fn solve(&mut self, mut state: Vec<Cell>, kind: Kind, m: &mut Meter) -> Result<Int> {
        m.spend(1)?;
        let oriented = kind == Kind::Oriented;
        if !oriented {
            state.retain(|p| p.need > 0);
        }
        if state.is_empty() {
            return Ok(Int::one());
        }
        state.sort_unstable();
        if let Some(v) = self.cache.get(&state) {
            return Ok(v.clone());
        }
        // Every set of s vertices of a tournament contributes at least
        // binomial(s,2) wins. It suffices to check score run endpoints.
        if oriented && state.last().unwrap().len() == 1 {
            let mut wins = 0;
            for (i, p) in state.iter().enumerate() {
                wins += p.degree();
                if 2 * wins < i * (i + 1) {
                    return Ok(Int::zero());
                }
            }
        }
        let mut total = Int::zero();
        let (&p, rest) = state.split_last().unwrap();
        // Within a vertex cycle, pairs with the same displacement form
        // an orbit. Opposite points in an even cycle contribute degree one.
        // With side exchange the offsets instead pair as j <-> 1-j.
        let l = p.len();
        let (pairs, single) = match kind {
            Kind::Undirected => ((l - 1) / 2, l % 2 == 0),
            Kind::Twisted => (l / 2, l % 2 == 1),
            _ => (0, false),
        };
        let base = if oriented { (l - 1) / 2 } else { 0 };
        for k in 0..=pairs.min(p.degree() / 2) {
            for s in 0..=usize::from(single) {
                let Some(left) = p.degree().checked_sub(base + 2 * k + s) else {
                    continue;
                };
                let weight = choose(pairs, k) << base;
                total += weight * self.neighbors(p, rest, left, kind, m)?;
            }
        }
        m.reserve(64 + 3 * state.len() + total.bits() as usize / 8)?;
        self.cache.insert(state, total.clone());
        Ok(total)
    }

    fn binary_row(&mut self, rest: &[Cell], left: usize, kind: Kind, m: &mut Meter) -> Result<Int> {
        let n = rest.len();
        if left > n {
            return Ok(Int::zero());
        }
        let oriented = kind == Kind::Oriented;
        let mut next = rest.to_vec();
        let mut row = Vec::new();
        let mut first = 0;
        for g in rest.chunk_by(|a, b| a == b) {
            row.push((first, g.len(), g[0].need));
            first += g.len();
        }
        let mut state = vec![(0usize, 0usize, 1u64); row.len() + 1];
        state[0].0 = left;
        let mut sum = Int::zero();
        let mut i = 0;
        loop {
            if i == row.len() {
                sum += self.solve(next.clone(), kind, m)? * state[i].2;
            } else {
                m.spend(1)?;
                let (start, len, degree) = row[i];
                let (need, lo, w) = state[i];
                let mut k = lo.max(need.saturating_sub(n - start - len));
                if oriented && degree == 0 {
                    k = k.max(len);
                }
                if k <= len.min(need) {
                    let down = if oriented { len - k } else { k };
                    for (j, p) in next[start..start + len].iter_mut().enumerate() {
                        p.need = degree - u8::from(j < down);
                    }
                    let mut weight = w as u128;
                    for j in 1..=k.min(len - k) {
                        weight = weight * (len + 1 - j) as u128 / j as u128;
                    }
                    state[i].1 = k + 1;
                    i += 1;
                    state[i] = (need - k, 0, weight as u64);
                    continue;
                }
            }
            if i == 0 {
                break;
            }
            i -= 1;
        }
        Ok(sum)
    }

    // Between cycles of lengths a,b there are g=gcd(a,b) pair orbits.
    // Selecting k of them contributes k*b/g here, k*a/g there (replace
    // k by g-k at the far end of an oriented edge). Iterate nondecreasing
    // k within each run of equal cells. Restore the multinomial factor.
    fn neighbors(
        &mut self,
        p: Cell,
        rest: &[Cell],
        left: usize,
        kind: Kind,
        m: &mut Meter,
    ) -> Result<Int> {
        let n = rest.len();
        let a = p.len();
        // When all remaining orbits are singletons and the entire row
        // multiplicity fits one word, expand by runs instead of cells.
        if a == 1 && n < u64::BITS as usize && matches!(kind, Kind::Oriented | Kind::Undirected) {
            return self.binary_row(rest, left, kind, m);
        }
        let mut low = vec![0; n + 1];
        let mut high = vec![0; n + 1];
        let mut ranges = vec![(0, 0, 0, 0); n];
        for (i, &q) in rest.iter().enumerate().rev() {
            let b = q.len();
            let g = if kind == Kind::Product && q.side == p.side {
                0
            } else {
                a.gcd(&b)
            };
            if g == 0 {
                low[i] = low[i + 1];
                high[i] = high[i + 1];
                continue;
            }
            let max = g.min(q.degree() / (a / g));
            let (lo, hi) = if kind == Kind::Oriented {
                (g - max, g)
            } else {
                (0, max)
            };
            ranges[i] = (lo, hi, b / g, a / g);
            low[i] = low[i + 1] + lo * (b / g);
            high[i] = high[i + 1] + hi * (b / g);
        }
        if left < low[0] || left > high[0] {
            return Ok(Int::zero());
        }
        let mut next = rest.to_vec();
        let mut weights = vec![Int::one(); n + 1];
        let mut rem = vec![left; n + 1];
        let mut options = vec![0; n];
        let mut runs = vec![(1usize, 1usize); n];
        let mut i = 0;
        let mut sum = Int::zero();
        loop {
            if i == n {
                sum += &weights[i] * self.solve(next.clone(), kind, m)?;
            } else {
                m.spend(1)?;
                let (lo, hi, b_step, a_step) = ranges[i];
                let same = i > 0 && rest[i - 1] == rest[i];
                let mut k = options[i].max(lo);
                if same {
                    k = k.max(options[i - 1] - 1);
                }
                if b_step > 0 {
                    k = k.max(rem[i].saturating_sub(high[i + 1]).div_ceil(b_step));
                }
                if k <= hi
                    && k * b_step + low[i + 1] <= rem[i]
                    && rem[i] <= k * b_step + high[i + 1]
                {
                    options[i] = k + 1;
                    rem[i + 1] = rem[i] - k * b_step;
                    let g = a.checked_div(a_step).unwrap_or_default();
                    let r = if kind == Kind::Oriented { g - k } else { k };
                    next[i].need = (rest[i].degree() - r * a_step) as u8;
                    let (t, d) = if same {
                        let (t, d) = runs[i - 1];
                        (t + 1, if k + 1 == options[i - 1] { d + 1 } else { 1 })
                    } else {
                        (1, 1)
                    };
                    runs[i] = (t, d);
                    weights[i + 1] = &weights[i] * choose(g, k) * t / d;
                    i += 1;
                    if i < n {
                        options[i] = 0;
                    }
                    continue;
                }
            }
            if i == 0 {
                break;
            }
            i -= 1;
        }
        Ok(sum)
    }
}

pub(super) fn bipartite(
    n: usize,
    k: usize,
    exchange: bool,
    connected: bool,
    m: &mut Meter,
) -> Result<Int> {
    if k > n {
        return Ok(Int::zero());
    }
    let mut direct = Counter::default();
    let mut twisted = Counter::default();
    let mut a = vec![Int::one()];
    let mut b = vec![Int::one()];
    for size in (if connected { 1 } else { n })..=n {
        let mut sum = Int::zero();
        let mut swap = Int::zero();
        let start = m.live;
        let mut types = vec![];
        let fac = classes(size, false, m, |cycles, w, m| {
            m.reserve(64 + cycles.len() * 8 + w.bits() as usize / 8)?;
            types.push((cycles.to_vec(), w.clone()));
            Ok(())
        })?;
        let scratch = m.live - start;
        for (i, (x, w)) in types.iter().enumerate() {
            if exchange {
                swap += w * twisted.fixed(x, k, Kind::Twisted, m)?;
            }
            for (j, (y, u)) in types[..=i].iter().enumerate() {
                m.spend(1)?;
                // No orbit incident to an unmatched long cycle can fit.
                let fits = |x: &[usize], y: &[usize]| {
                    x.chunk_by(|a, b| a == b).all(|run| {
                        let l = run[0];
                        // Equal-degree vertices in this run need at least as
                        // many vertices opposite, in compatible pair orbits.
                        let mut capacity = 0;
                        for &r in y {
                            if l.max(r) <= k * l.gcd(&r) {
                                capacity += r;
                            }
                            if capacity >= l * run.len() {
                                return true;
                            }
                        }
                        false
                    })
                };
                if !fits(x, y) || !fits(y, x) {
                    continue;
                }
                let cells = x
                    .iter()
                    .map(|&l| Cell::new(l, k, false))
                    .chain(y.iter().map(|&l| Cell::new(l, k, true)))
                    .collect();
                let v = direct.solve(cells, Kind::Product, m)?;
                if !v.is_zero() {
                    sum += v * w * u * if i == j { 1 } else { 2 };
                }
            }
        }
        a.push(exact(sum, &(&fac * &fac))?);
        b.push(exact(swap, &fac)?);
        m.live -= scratch;
    }
    if connected {
        a = components(&a, false, 1)?;
        if exchange {
            b = components(&b, false, 1)?;
            // A swap-invariant multiset contains self-dual components
            // and arbitrary pairs of mutually dual components.
            for i in 1..=n / 2 {
                let pairs = exact(&a[i] - &b[i], &Int::from(2))?;
                b[i * 2] -= pairs;
            }
        }
    }
    if exchange {
        exact(a.last().unwrap() + b.last().unwrap(), &Int::from(2))
    } else {
        Ok(a.pop().unwrap())
    }
}
