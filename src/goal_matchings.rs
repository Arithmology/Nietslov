//! Open edges between two layers of a rectangular lattice form a bit
//! mask. Fixed masks on both sides leave just the uncovered row to tile,
//! so the row transfer is symmetric. Join two half boards by a dot product.
use super::{
    cut::{Mass, Word},
    Int, Meter, Result, WIDTH,
};
use num_traits::Zero;
pub(super) fn total([w, h]: [usize; 2], m: &mut Meter) -> Result<Int> {
    let area = w * h.div_ceil(2);
    // At most three local choices on each processed site.
    if area * 2 < 256 {
        rows::<Word<4>>(w, h, m)
    } else if area * 8 < 512 * 5 {
        rows::<Word<8>>(w, h, m)
    } else {
        rows::<Int>(w, h, m)
    }
}
fn rows<W: Mass>(w: usize, h: usize, m: &mut Meter) -> Result<Int> {
    let len = 1usize.checked_shl(w as u32).ok_or(WIDTH)?;
    let cost = std::mem::size_of::<W>() * (1 + h % 2);
    m.reserve(len.checked_mul(cost).ok_or(WIDTH)?)?;
    m.spend(len)?;
    let mut v = vec![W::unit().mul(0); len];
    v[0] = W::unit();
    let mut other = None;
    for r in 0..h.div_ceil(2) {
        if r == h / 2 {
            other = Some(v.clone());
        }
        for i in 0..w {
            m.spend(len)?;
            let bit = 1 << i;
            for pair in v.chunks_exact_mut(2 * bit) {
                let (low, high) = pair.split_at_mut(bit);
                for (a, b) in low.iter_mut().zip(high) {
                    b.add(a, 1);
                    std::mem::swap(a, b);
                }
            }
            // The high half now holds exactly the old low half, including
            // all cases with both the current and next site unoccupied.
            if i + 1 < w {
                for block in v.chunks_exact_mut(4 * bit) {
                    let (_, rest) = block.split_at_mut(bit);
                    let (src, rest) = rest.split_at_mut(bit);
                    for (to, from) in rest.iter_mut().zip(src) {
                        to.add(from, 1);
                    }
                }
            }
        }
    }
    let mut count = Int::zero();
    for (i, x) in v.into_iter().enumerate() {
        let x = x.value();
        if let Some(y) = &other {
            count += x * y[i].clone().value();
        } else {
            count += &x * &x;
        }
    }
    Ok(count)
}
