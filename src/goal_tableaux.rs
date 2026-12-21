//! Standard tableaux from the hook formula, and Schur multiplication
//! by horizontal strips satisfying the lattice word condition.
use super::{fact, size, HashMap, Incidence, Int, Meter, One, Rational, Restriction, Result, Zero};

pub(super) fn shapes(n: u16, all: &[Restriction], m: &mut Meter) -> Result<Rational> {
    let n = n as usize;
    let (mut width, mut height) = (n, n);
    for a in all {
        match *a {
            Restriction::LongestIncreasingAtMost(w) => width = width.min(w as usize),
            Restriction::LongestDecreasingAtMost(h) => height = height.min(h as usize),
        }
    }
    if width * height < n {
        return Ok(Rational::zero());
    }
    if width == n && height == n {
        return Ok(Rational::one());
    }
    // Transposition preserves hook lengths.
    if height > width {
        std::mem::swap(&mut width, &mut height);
    }
    let slots = width + height;
    m.spend(slots + n)?;
    m.reserve(slots * (slots * 2 + 32) + height * 24)?;
    let mut factorials = vec![Int::one()];
    for i in 1..slots {
        factorials.push(&factorials[i - 1] * i);
    }
    let population = fact(n);
    let mut count = Int::zero();
    // In RSK each admissible shape contributes an ordered pair of
    // standard tableaux. Enumerate only shapes inside both bounds.
    let mut rows = vec![0; height];
    let mut stack = vec![(0, n, n.div_ceil(height), width)];
    while let Some((i, left, lo, hi)) = stack.pop() {
        if lo > hi {
            continue;
        }
        m.spend(1)?;
        rows[i] = lo;
        if lo < hi {
            stack.push((i, left, lo + 1, hi));
        }
        if i + 1 < height {
            stack.push((
                i + 1,
                left - lo,
                (left - lo).div_ceil(height - i - 1),
                lo.min(left - lo),
            ));
        } else {
            m.spend(height * (height + 1) / 2)?;
            let mut num = population.clone();
            let mut den = Int::one();
            for (j, &x) in rows.iter().enumerate() {
                den *= &factorials[x + height - 1 - j];
                for (i, &y) in rows[..j].iter().enumerate() {
                    num *= y + j - i - x;
                }
            }
            let f = num / den;
            count += &f * &f;
        }
    }
    Ok(Rational::new(count, population))
}

type Product = HashMap<Vec<u8>, Int>;
fn multiply(r: usize, w: u8, shapes: &[Incidence], m: &mut Meter) -> Result<Product> {
    let mut result = Product::new();
    let mut start = shapes
        .first()
        .map_or_else(Vec::new, |v| v.general_flag.clone());
    start.resize(r, 0);
    result.insert(start, Int::one());
    let cost = r + std::mem::size_of::<(Vec<u8>, Int)>();
    m.reserve(cost)?;
    for item in shapes.iter().skip(1) {
        let content = &item.general_flag;
        let mut next = Product::new();
        // One frame for each live row/letter choice. Add each symbol
        // in a horizontal strip over the shape before this symbol.
        let len = content.iter().take_while(|&&v| v != 0).count();
        if len == 0 {
            continue;
        }
        let live = m.live - result.len() * cost;
        m.reserve(r * len * 20 + r)?;
        let mut stack = vec![];
        let mut added = vec![0u8; r * len];
        for (mut p, mult) in result {
            stack.push((0usize, content[0], 0u8, 0u8));
            while let Some((slot, left, credit, mut trial)) = stack.pop() {
                m.spend(1)?;
                let (letter, row) = (slot / r, slot % r);
                let before = if row == 0 {
                    w
                } else {
                    p[row - 1] - added[slot - 1]
                };
                // Before reading this row right-to-left, only the previous
                // letter's occurrences in strictly earlier rows are usable.
                let cap = left
                    .min(before - p[row])
                    .min(if letter == 0 { u8::MAX } else { credit });
                if row + 1 == r {
                    trial = left;
                }
                if trial <= cap {
                    if trial < cap {
                        stack.push((slot, left, credit, trial + 1));
                    }
                    added[slot] = trial;
                    p[row] += trial;
                    // Restore before the next sibling.
                    stack.push((slot, 0, 0, u8::MAX));
                    if row + 1 < r {
                        let next_credit = if letter == 0 {
                            0
                        } else {
                            credit - trial + added[slot - r]
                        };
                        stack.push((slot + 1, left - trial, next_credit, 0));
                    } else if letter + 1 < len {
                        stack.push((slot + 1, content[letter + 1], 0, 0));
                    } else {
                        *next.entry(p.clone()).or_insert_with(Int::zero) += &mult;
                    }
                }
                while let Some(&(s, _, _, u8::MAX)) = stack.last() {
                    p[s % r] -= added[s];
                    stack.pop();
                }
                m.usage.table(m.live + next.len() * cost)?;
            }
        }
        m.live = live + next.len() * cost;
        result = next;
    }
    Ok(result)
}
pub(super) fn intersection([r, n]: [u8; 2], f: &[Incidence], m: &mut Meter) -> Result<Int> {
    let w = n - r;
    if f.iter().map(|s| size(&s.general_flag)).sum::<usize>() > w as usize * r as usize {
        return Ok(Int::zero());
    }
    let (a, b) = f.split_at(f.len() / 2);
    let left = multiply(r as usize, w, a, m)?;
    let right = multiply(r as usize, w, b, m)?;
    let mut total = Int::zero();
    // Poincare duality inside the rectangle.
    for (mut p, v) in left {
        m.spend(1)?;
        p.reverse();
        for x in &mut p {
            *x = w - *x;
        }
        if let Some(y) = right.get(&p) {
            total += v * y;
        }
    }
    Ok(total)
}
