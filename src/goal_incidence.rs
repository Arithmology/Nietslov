//! Recover a complete graph from sums of binary variables. Candidate
//! vertex stars only suggest a labeling. All edges and the complete
//! family of required cuts or cliques are checked in that labeling.
use super::{prefix::charge, Answer, ResourceUsage, Result, LIMIT};
use std::collections::{BTreeMap, BTreeSet};

type Bounds = BTreeMap<Vec<usize>, (i64, i64)>;
type Edge = (usize, usize);
fn pairs(n: usize) -> usize {
    n * (n - 1) / 2
}

pub(in crate::goal) struct Edges {
    plan: Plan,
    work: usize,
}
enum Plan {
    Excluded,
    Trees {
        n: usize,
        ends: Vec<Edge>,
        marks: Vec<(u128, usize)>,
    },
}
impl Edges {
    pub(super) fn read(domains: &[Vec<i32>], rows: &Bounds) -> Option<Self> {
        if !domains
            .iter()
            .all(|v| matches!(v.as_slice(), [0, 1] | [1, 0]))
        {
            return None;
        }
        let m = domains.len();
        let n = (4..=22).find(|&n| pairs(n) == m)?;
        let mut work = rows.keys().map(|r| r.len() + 1).sum();
        let plan =
            if rows.get(&(0..m).collect::<Vec<_>>()) == Some(&((n - 1) as i64, (n - 1) as i64)) {
                trees(n, rows, &mut work)?
            } else {
                exclusion(n, rows, &mut work)?
            };
        Some(Self { work, plan })
    }
    pub(super) fn count(&self, left: &mut usize, usage: &mut ResourceUsage) -> Result<Answer> {
        charge(left, self.work)?;
        let count = match &self.plan {
            Plan::Excluded => 0,
            Plan::Trees { n, ends, marks } => coefficient(*n, ends, marks, left, usage)?,
        };
        Ok(Answer::Count {
            count: count.to_string(),
        })
    }
}

// Exactly two endpoints per edge and one edge per pair. This needs
// no assumptions about names, declaration order or the source of stars.
fn endpoints(n: usize, stars: &[Vec<usize>]) -> Option<Vec<Edge>> {
    if stars.len() != n {
        return None;
    }
    let mut ends = vec![vec![]; pairs(n)];
    for (i, s) in stars.iter().enumerate() {
        if s.len() != n - 1 {
            return None;
        }
        for &e in s {
            ends[e].push(i)
        }
    }
    let mut seen = BTreeSet::new();
    ends.iter()
        .map(|v| {
            let &[i, j] = v.as_slice() else { return None };
            (i != j && seen.insert((i, j))).then_some((i, j))
        })
        .collect()
}

fn choose(n: usize, k: usize) -> usize {
    (1..=k).fold(1, |a, j| a * (n - k + j) / j)
}

// R(a,b) is at most the sum of the two neighboring upper bounds.
// If both bounds are even, equality one vertex below the sum would
// force odd degree at every vertex of an odd-order graph.
fn ramsey(a: usize, b: usize) -> usize {
    let mut row: Vec<_> = (0..=b).collect();
    for i in 3..=a {
        row[2] = i;
        for j in 3..=b {
            let (x, y) = (row[j - 1], row[j]);
            row[j] = x + y - usize::from((x | y) & 1 == 0);
        }
    }
    row[b]
}

fn exclusion(n: usize, rows: &Bounds, work: &mut usize) -> Option<Plan> {
    let m = pairs(n);
    let family = |red: bool| {
        (3..n.min(9)).find(|&k| {
            let s = pairs(k);
            rows.iter()
                .filter(|(r, (lo, hi))| r.len() == s && if red { *hi < s as i64 } else { *lo > 0 })
                .count()
                == choose(n, k)
        })
    };
    let (a, b) = (family(true)?, family(false)?);
    if n < ramsey(a, b) {
        return None;
    }
    // An incident pair belongs to more complete subgraphs of a fixed
    // order than a disjoint pair. Infer the line graph from frequencies.
    let mut freq = vec![0u16; m * m];
    for r in rows.keys().filter(|r| r.len() == pairs(a.min(b))) {
        *work += r.len() * r.len();
        for &i in r {
            for &j in r {
                if i != j {
                    freq[m * i + j] += 1
                }
            }
        }
    }
    let baseline = (1..m).map(|j| freq[j]).min()?;
    let adjacent = |i: usize, j: usize| freq[m * i + j] > baseline;
    let mut stars = BTreeSet::new();
    for i in 0..m {
        let mut found = 0;
        for j in 0..m {
            if !adjacent(i, j) {
                continue;
            }
            // Common neighbors consist of the rest of the star and
            // the isolated edge closing the triangle.
            let common: Vec<_> = (0..m)
                .filter(|&t| adjacent(i, t) && adjacent(j, t))
                .collect();
            if common.len() != n - 2 {
                return None;
            }
            *work += m + common.len().pow(2);
            let mut s = vec![i, j];
            s.extend(
                common
                    .iter()
                    .copied()
                    .filter(|&t| common.iter().any(|&u| adjacent(t, u))),
            );
            s.sort_unstable();
            if s.len() != n - 1 {
                return None;
            }
            if stars.insert(s) && stars.len() > n {
                return None;
            }
            found += 1;
            if found == 2 * n - 4 {
                break;
            }
        }
        if stars.len() == n {
            break;
        }
    }
    let ends = endpoints(n, &stars.into_iter().collect::<Vec<_>>())?;
    // Distinct supports of exactly C(k,2) edges on k vertices are
    // distinct k-cliques. The family count above proves completeness.
    for (r, &(lo, hi)) in rows {
        if r.len() == pairs(a) && hi < r.len() as i64 || r.len() == pairs(b) && lo > 0 {
            let vertices = r
                .iter()
                .fold(0u32, |bits, &e| bits | 1 << ends[e].0 | 1 << ends[e].1);
            if pairs(vertices.count_ones() as usize) != r.len() {
                return None;
            }
        }
    }
    Some(Plan::Excluded)
}

fn mask(row: &[usize]) -> u128 {
    row.iter().fold(0, |s, &j| s | 1 << j)
}
fn trees(n: usize, rows: &Bounds, work: &mut usize) -> Option<Plan> {
    if n > 13 {
        return None;
    }
    let stars = rows
        .iter()
        .filter(|(r, (lo, _))| r.len() == n - 1 && *lo > 0)
        .map(|(r, _)| r.clone())
        .collect::<Vec<_>>();
    let ends = endpoints(n, &stars)?;
    let mut cuts = BTreeSet::new();
    let mut marks = vec![];
    for (r, &(lo, hi)) in rows {
        if r.len() == pairs(n) {
            continue;
        }
        let set = mask(r);
        if lo > 0 {
            cuts.insert(set);
        }
        if lo == hi && lo >= 0 && hi < n as i64 {
            // Every tree has n-1 edges. Count outside the marked
            // set instead when that lowers the required degree.
            let k = lo as usize;
            marks.push(if k > (n - 1) / 2 {
                (((1u128 << pairs(n)) - 1) ^ set, n - 1 - k)
            } else {
                (set, k)
            });
            if marks.len() > 8 {
                return None;
            }
        } else if (lo, hi) != (1, i64::MAX) {
            return None;
        }
    }
    // A cut is the symmetric difference of its vertex stars. Omit
    // one vertex to count each complementary pair once. Every other
    // restriction must be an explicit coefficient condition.
    let mut all = BTreeSet::new();
    let star: Vec<_> = stars.iter().map(|r| mask(r)).collect();
    for bits in 1usize..1 << (n - 1) {
        *work += n;
        let cut = star
            .iter()
            .enumerate()
            .filter(|(i, _)| bits & (1 << i) != 0)
            .fold(0, |v, (_, s)| v ^ s);
        if !cuts.contains(&cut) {
            return None;
        }
        all.insert(cut);
    }
    for (r, &(lo, hi)) in rows {
        if lo != hi && !all.contains(&mask(r)) {
            return None;
        }
    }
    Some(Plan::Trees { n, ends, marks })
}

// The weighted matrix-tree theorem turns simultaneous edge totals
// into a coefficient of a Laplacian cofactor. Expand its determinant
// by subsets of columns, dropping powers above the requested degrees.
// At n <= 13 even the unsigned expansion has <= 24^12 terms.
fn coefficient(
    n: usize,
    ends: &[Edge],
    marks: &[(u128, usize)],
    left: &mut usize,
    usage: &mut ResourceUsage,
) -> Result<i128> {
    let mut width = 1usize;
    let mut digits = vec![];
    for &(set, k) in marks {
        digits.push((set, k, width));
        width = width.checked_mul(k + 1).ok_or(LIMIT)?;
    }
    let size = 1usize << (n - 1);
    let len = size.checked_mul(width).ok_or(LIMIT)?;
    usage.table(
        len.checked_add(width)
            .and_then(|s| s.checked_mul(size_of::<i128>()))
            .ok_or(LIMIT)?,
    )?;
    if len > 1 << 22 {
        return Err(LIMIT.into());
    }
    // Each edge advances a fixed set of digits. Compile the set of
    // edges that would overflow for each degree vector just once.
    charge(left, (width + ends.len()) * digits.len())?;
    let mut blocked = vec![0u128; width];
    for (d, bits) in blocked.iter_mut().enumerate() {
        for &(set, k, stride) in &digits {
            if (d / stride) % (k + 1) == k {
                *bits |= set;
            }
        }
    }
    let mut adj = vec![vec![]; n];
    for (e, &(u, v)) in ends.iter().enumerate() {
        let bit = 1u128 << e;
        let shift: usize = digits
            .iter()
            .filter(|(s, _, _)| s & bit != 0)
            .map(|d| d.2)
            .sum();
        adj[u].push((v, bit, shift));
        adj[v].push((u, bit, shift))
    }
    let mut dp = vec![0i128; len];
    dp[0] = 1;
    for cols in 0..size - 1 {
        let i = cols.count_ones() as usize;
        charge(left, width)?;
        for d in 0..width {
            let v = dp[cols * width + d];
            if v == 0 {
                continue;
            }
            charge(left, adj[i].len())?;
            for &(j, bit, shift) in &adj[i] {
                if blocked[d] & bit != 0 {
                    continue;
                }
                let next = d + shift;
                for (col, c) in [(i, v), (j, -v)] {
                    if col == n - 1 || cols & (1 << col) != 0 {
                        continue;
                    }
                    let odd = (cols >> (col + 1)).count_ones() % 2 == 1;
                    dp[(cols | 1 << col) * width + next] += if odd { -c } else { c };
                }
            }
        }
    }
    Ok(dp[len - 1])
}
