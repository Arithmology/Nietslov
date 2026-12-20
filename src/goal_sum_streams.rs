//! A single equality can connect otherwise independent observations.
//! Join two sorted streams without storing either Cartesian product.
use super::{
    accumulate, registers, Answer, Domain, Graph, Program, ResourceUsage, Result, EXHAUSTED,
    OVERFLOW,
};
use std::{cmp::Reverse, collections::BinaryHeap};

type Point = (i128, u64); // observed contribution and multiplicity
type Head = Reverse<(i128, usize, usize)>;

pub(super) fn independent(g: &Graph, plan: &Program) -> bool {
    // The only value allowed to cross a cut is the sum itself. In
    // particular, a product depending on two axes cannot pass this test.
    matches!(&g.rows[..], [(_, "=", _)])
        && (3..=4).contains(&plan.stages.len())
        && plan
            .stages
            .iter()
            .all(|s| s.keep.iter().all(|&id| id == g.nodes.len()))
}

struct Sums<'a> {
    rows: &'a [Point],
    cols: &'a [Point],
    heads: BinaryHeap<Head>,
}
impl<'a> Sums<'a> {
    fn new(rows: &'a [Point], cols: &'a [Point]) -> Result<Self> {
        let mut heads = BinaryHeap::new();
        for (i, &(x, _)) in rows.iter().enumerate() {
            heads.push(Reverse((x.checked_add(cols[0].0).ok_or(OVERFLOW)?, i, 0)));
        }
        Ok(Self { rows, cols, heads })
    }

    fn next(&mut self, left: &mut usize) -> Result<Option<Point>> {
        let Some(&Reverse((value, _, _))) = self.heads.peek() else {
            return Ok(None);
        };
        let mut ways = 0;
        while let Some(&Reverse((v, i, j))) = self.heads.peek() {
            if v != value {
                break;
            }
            *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
            ways += self.rows[i].1 * self.cols[j].1;
            if let Some(&(y, _)) = self.cols.get(j + 1) {
                let x = self.rows[i].0.checked_add(y).ok_or(OVERFLOW)?;
                *self.heads.peek_mut().unwrap() = Reverse((x, i, j + 1));
            } else {
                self.heads.pop();
            }
        }
        Ok(Some((value, ways)))
    }
}

pub(super) fn count(
    g: &Graph,
    plan: &Program,
    left: &mut usize,
    usage: &mut ResourceUsage,
) -> Result<Answer> {
    let mut regs = registers(g);
    let mut x = vec![0; plan.stages.len()];
    let mut axes = vec![];
    let mut tables = usage.tables();
    for (&axis, stage) in plan.order.iter().zip(&plan.stages) {
        let Domain::Finite(values) = &g.domains[axis] else {
            unreachable!()
        };
        tables.reserve(values.len() * size_of::<Point>())?;
        let mut data = Vec::with_capacity(values.len());
        for &v in values {
            *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
            x[axis] = v.into();
            for &id in &stage.compute {
                regs[id] = g.nodes[id].value(&x, &regs)?;
            }
            let delta = match stage.tests.first() {
                Some(test) => accumulate(&test.terms, &regs, 0)?,
                None => 0,
            };
            data.push((delta, 1));
        }
        data.sort_unstable();
        data.dedup_by(|a, b| {
            if a.0 != b.0 {
                return false;
            }
            b.1 += a.1;
            true
        });
        axes.push(data);
    }
    if axes.len() == 3 {
        tables.reserve(size_of::<Point>())?;
        axes.push(vec![(0, 1)]);
    }
    // Pair the longest with the shortest, then move that pair to the
    // other side of the equation. Every input position is counted once.
    axes.sort_by_key(Vec::len);
    for &i in &[0, 3] {
        axes[i].reverse();
        for (v, _) in &mut axes[i] {
            *v = v.checked_neg().ok_or(OVERFLOW)?;
        }
    }
    tables.reserve((axes[0].len() + axes[1].len()) * size_of::<Head>())?;
    let mut a = Sums::new(&axes[0], &axes[3])?;
    let mut b = Sums::new(&axes[1], &axes[2])?;
    let (mut p, mut q) = (a.next(left)?, b.next(left)?);
    let mut count = 0u64; // At most 4096^4 positions, including repeated entries.
    while let (Some((x, m)), Some((y, n))) = (p, q) {
        if x == y {
            count += m * n;
        }
        if x <= y {
            p = a.next(left)?;
        }
        if x >= y {
            q = b.next(left)?;
        }
    }
    Ok(Answer::Count {
        count: count.to_string(),
    })
}
