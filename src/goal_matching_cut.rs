//! Two ordered noncrossing matchings. Read the exposed ends from
//! outermost to innermost above, innermost to outermost below. Their
//! connections through the processed part are a balanced bracket word.
use super::super::cycles::choose;
use super::{HashMap, Int, Meter, Result};

fn join(w: u64, low: usize) -> Option<u64> {
    let mid = low - 1;
    let pair = (w >> mid) & 3;
    if pair == 2 {
        return None;
    } // a component closes
    let rest = (w & ((1 << mid) - 1)) | ((w >> (mid + 2)) << mid);
    if pair == 1 {
        return Some(rest);
    }
    // Two open (closed) brackets. Flip the inside partner so the two
    // formerly separate paths become one.
    let mut depth = 1;
    let mut pos = mid;
    loop {
        if pair == 3 {
            pos -= 1;
        }
        let bit = 1 << pos;
        if (rest & bit != 0) == (pair == 3) {
            depth += 1;
        } else {
            depth -= 1;
        }
        if depth == 0 {
            return Some(rest ^ bit);
        }
        if pair == 0 {
            pos += 1;
        }
    }
}

pub(super) fn count(n: usize, connected: bool, m: &mut Meter) -> Result<Int> {
    m.spend(n)?;
    if n % 2 == 1 {
        return Ok(Int::from(0));
    }
    if !connected {
        return Ok((choose(n, n / 2) / (n / 2 + 1)).pow(2));
    }
    // Each partial drawing has at most four extensions. n <= 62 makes
    // both the bracket word and the path multiplicity fit exactly.
    let mut d = HashMap::from([((0u64, 0usize), 1u128)]);
    let row = 96;
    m.reserve(row)?;
    for r in (0..n).rev() {
        let mut next = HashMap::new();
        m.spend(4 * d.len())?;
        for (&(w, low), &v) in &d {
            let high = 64 - w.leading_zeros() as usize - low;
            let mut add = |p: u64, k| -> Result<()> {
                use std::collections::hash_map::Entry;
                match next.entry((p, k)) {
                    Entry::Vacant(e) => {
                        m.reserve(row)?;
                        e.insert(v);
                    }
                    Entry::Occupied(mut e) => *e.get_mut() += v,
                }
                Ok(())
            };
            if low < r && high < r {
                let left = w >> low;
                let right = w & ((1 << low) - 1);
                add(((left * 4 + 2) << low) | right, low + 1)?;
            }
            if low < r && high != 0 {
                add(w, low + 1)?
            }
            if high < r && low != 0 {
                add(w, low - 1)?
            }
            if low != 0 && high != 0 {
                if let Some(p) = join(w, low) {
                    add(p, low - 1)?
                } else if r == 0 {
                    add(0, 0)?
                }
            }
        }
        m.live -= row * d.len();
        d = next;
    }
    Ok(Int::from(d.get(&(0, 0)).copied().unwrap_or_default()))
}
