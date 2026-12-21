//! Exact induced-suborder composition for forbidden triples.
use super::{BTreeMap, Int, Meter, One, Result, Triple, Zero, INVALID};
use crate::goal::polynomial_terms;
use num_traits::ToPrimitive;

pub(in crate::goal::measure) struct Rule([i64; 4]);
impl Rule {
    pub(super) fn parse(t: &Triple) -> Result<Self> {
        let binders = t.forall.split('<').map(str::trim).collect::<Vec<_>>();
        let names = ["X", "Y", "Z"].map(String::from);
        if binders.len() != 3
            || binders.iter().enumerate().any(|(i, x)| {
                x.is_empty()
                    || !x.as_bytes()[0].is_ascii_alphabetic()
                    || !x.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
                    || binders[..i].contains(x)
            })
        {
            return Err(INVALID.into());
        }
        // Translate only complete applications of the declared permutation.
        let mut text = String::new();
        let mut s = t.require.trim();
        while !s.is_empty() {
            if let Some(after) = s.strip_prefix('p') {
                let (name, rest) = after
                    .trim_start()
                    .strip_prefix('(')
                    .ok_or(INVALID)?
                    .split_once(')')
                    .ok_or(INVALID)?;
                let k = binders
                    .iter()
                    .position(|&x| x == name.trim())
                    .ok_or(INVALID)?;
                text.push_str(&names[k]);
                s = rest;
            } else {
                let b = s.as_bytes()[0];
                if !(b.is_ascii_digit() || b.is_ascii_whitespace() || b"+-*/^()!=.".contains(&b)) {
                    return Err(INVALID.into());
                }
                text.push(b as char);
                s = &s[1..];
            }
        }
        let (a, b) = text.split_once("!=").ok_or(INVALID)?;
        let (terms, _) = polynomial_terms(&format!("({a})-({b})"), &names)?;
        let mut c = [0; 4];
        for (powers, v) in terms {
            if powers.iter().sum::<usize>() > 1 {
                return Err(INVALID.into());
            }
            let i = powers.iter().position(|&e| e != 0).unwrap_or(3);
            c[i] = v.to_i64().ok_or(INVALID)?;
        }
        Ok(Self(c))
    }
    fn excludes(&self, xyz: [usize; 3]) -> bool {
        self.0[3] as i128
            + xyz
                .into_iter()
                .zip(&self.0)
                .map(|(x, &a)| x as i128 * a as i128)
                .sum::<i128>()
            == 0
    }
    fn stationary(&self) -> bool {
        self.0[..3].iter().map(|&x| x as i128).sum::<i128>() == 0
    }
}

#[derive(Default)]
struct Prefixes(BTreeMap<u128, u128>);
const ROW: usize = 128;

fn bits(mut set: u128) -> impl Iterator<Item = u128> {
    std::iter::from_fn(move || {
        if set == 0 {
            return None;
        }
        let bit = set & set.wrapping_neg();
        set -= bit;
        Some(bit)
    })
}

// A valid order restricts to valid orders on either interval obtained by
// dropping an endpoint. Their edge intersection therefore leaves only
// triples containing BOTH endpoints to check, at the middle insertion.
fn join(
    lo: usize,
    n: usize,
    left: &Prefixes,
    right: &Prefixes,
    rules: &[Rule],
    m: &mut Meter,
) -> Result<Prefixes> {
    let base = m.live;
    let high = 1u128 << (n - 1);
    let all = high | (high - 1);
    let mut cross = vec![];
    m.spend((n - 2) * 6 * rules.len())?;
    for j in 1..n - 1 {
        for [a, b, c] in [
            [0, j, n - 1],
            [0, n - 1, j],
            [j, 0, n - 1],
            [j, n - 1, 0],
            [n - 1, j, 0],
            [n - 1, 0, j],
        ] {
            if rules.iter().any(|r| r.excludes([lo + a, lo + b, lo + c])) {
                m.reserve(96)?;
                cross.push((1u128 << a, 1u128 << b, 1u128 << c));
            }
        }
    }
    let mut d = BTreeMap::new();
    for (&p, &steps) in &left.0 {
        for s in [p, p | high] {
            m.spend(1)?;
            let Some(&next) = right.0.get(&(s >> 1)) else {
                continue;
            };
            let mut candidates = (steps | high) & ((next << 1) | 1) & !s;
            m.spend(cross.len())?;
            for &(a, b, c) in &cross {
                if s & a != 0 && s & c == 0 {
                    candidates &= !b;
                }
            }
            if candidates != 0 || s == all {
                m.reserve(ROW)?;
                d.insert(s, candidates);
            }
        }
    }
    // Backward viability then forward reachability. Numeric order is
    // topological, since adding a previously absent bit always increases it.
    m.reserve(d.len() * 48)?;
    let keys = d.keys().copied().collect::<Vec<_>>();
    for &s in keys.iter().rev() {
        if s == all {
            continue;
        }
        let mut keep = 0;
        m.spend(d[&s].count_ones() as usize + 1)?;
        for b in bits(d[&s]) {
            if d.contains_key(&(s | b)) {
                keep |= b;
            }
        }
        if keep == 0 {
            d.remove(&s);
        } else {
            d.insert(s, keep);
        }
    }
    let mut reachable = std::collections::BTreeSet::from([0]);
    m.reserve(d.len() * 80 + 80)?;
    for s in keys {
        if !reachable.contains(&s) {
            d.remove(&s);
            continue;
        }
        if let Some(&next) = d.get(&s) {
            m.spend(next.count_ones() as usize + 1)?;
            reachable.extend(bits(next).map(|b| s | b));
        }
    }
    m.live = base + ROW * d.len();
    Ok(Prefixes(d))
}

pub(super) fn count(n: usize, rules: &[Rule], m: &mut Meter) -> Result<Int> {
    m.spend(1)?;
    if n == 0 {
        return Ok(Int::one());
    }
    let stationary = rules.iter().all(Rule::stationary);
    let mut graphs = vec![Prefixes(BTreeMap::from([(0, 1), (1, 0)]))];
    m.reserve(ROW * 2)?;
    for width in 2..=n {
        let mut next = vec![];
        for offset in 0..if stationary { 1 } else { n - width + 1 } {
            let [l, r] = if graphs.len() == 1 {
                [0, 0]
            } else {
                [offset, offset + 1]
            };
            let g = join(offset + 1, width, &graphs[l], &graphs[r], rules, m)?;
            if g.0.is_empty() {
                return Ok(Int::zero());
            }
            next.push(g);
        }
        m.live -= graphs.iter().map(|g| g.0.len() * ROW).sum::<usize>();
        graphs = next;
    }
    let g = &graphs[0].0;
    m.reserve(g.len() * (ROW + n))?;
    let mut paths = BTreeMap::from([(0, Int::one())]);
    for (&s, &steps) in g {
        let v = paths.remove(&s).ok_or("incomplete induced order")?;
        if steps == 0 {
            return Ok(v);
        }
        m.spend(steps.count_ones() as usize)?;
        for b in bits(steps) {
            *paths.entry(s | b).or_default() += &v;
        }
    }
    Err(INVALID.into())
}
