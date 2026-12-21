//! Character inner products by the Murnaghan-Nakayama rule. A rim
//! hook is a bead that can slide down by its length to an empty slot.
//! The sign is the parity of the number of beads it passes.
use super::{fact, size, HashMap, Int, Meter, One, Result, Tensor, Zero};

#[derive(Default)]
struct Cache {
    entries: HashMap<(u64, u64), i128>,
}

impl Cache {
    fn trace(&mut self, shape: u64, cycles: u64, m: &mut Meter) -> Result<i128> {
        if cycles == 0 {
            return Ok(1);
        }
        let key = (shape, cycles);
        if let Some(&v) = self.entries.get(&key) {
            return Ok(v);
        }
        // Positions of ones give the partial sums of the parts, minus one.
        let length = cycles.trailing_zeros() + 1;
        let mut ends = shape.checked_shr(length).unwrap_or_default() & !shape;
        m.spend(ends.count_ones() as usize + 1)?;
        if ends == 0 {
            return Ok(0);
        }
        let mut sum = 0i128;
        while ends != 0 {
            let end = ends & ends.wrapping_neg();
            ends ^= end;
            let start = end << length;
            let v = self.trace(shape ^ start ^ end, cycles >> length, m)?;
            sum = if (shape & (start - end)).count_ones() % 2 == 0 {
                sum.checked_add(v)
            } else {
                sum.checked_sub(v)
            }
            .ok_or("character width exceeded")?;
        }
        m.reserve(size_of::<((u64, u64), i128)>())?;
        self.entries.insert(key, sum);
        Ok(sum)
    }
}

struct Conjugacy {
    shapes: Vec<u64>,
    cache: Cache,
    group: Int,
    total: Int,
}
impl Conjugacy {
    fn classes(
        &mut self,
        remaining: usize,
        prev: usize,
        repeats: usize,
        code: u64,
        centralizer: &Int,
        m: &mut Meter,
    ) -> Result<()> {
        m.spend(1)?;
        if remaining == 0 {
            let mut product = Int::one();
            for &shape in &self.shapes {
                m.spend(1)?;
                let v = self.cache.trace(shape, code, m)?;
                if v == 0 {
                    return Ok(());
                }
                product *= v;
            }
            self.total += (&self.group / centralizer) * product;
        } else {
            for length in 1..=prev.min(remaining) {
                let freq = if length == prev { repeats + 1 } else { 1 };
                let used = 64 - code.leading_zeros() as usize;
                let next = code | (1u64 << (used + length - 1));
                self.classes(
                    remaining - length,
                    length,
                    freq,
                    next,
                    &(centralizer * (freq * length)),
                    m,
                )?;
            }
        }
        Ok(())
    }
}
pub(super) fn tensor(t: &Tensor, m: &mut Meter) -> Result<Int> {
    let n = size(&t.of.specht);
    if n > u64::BITS as usize {
        return Err("partition does not fit the bead diagram".into());
    }
    let mut group = Conjugacy {
        shapes: t
            .in_tensor
            .iter()
            .chain([&t.of])
            .map(|s| {
                s.specht
                    .iter()
                    .rev()
                    .enumerate()
                    .fold(0, |mask, (i, &v)| mask | 1u64 << (i + v as usize))
            })
            .collect(),
        cache: Cache::default(),
        group: fact(n),
        total: Int::zero(),
    };
    group.classes(n, n, 0, 0, &Int::one(), m)?;
    Ok(group.total / group.group)
}
