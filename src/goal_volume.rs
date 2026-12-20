//! Prove determinant extrema by enumerating row inner products. A large
//! Gram determinant alone does not imply a realizable sign matrix.
use super::{
    determinant, Answer, Domain, Goal, Graph, Node, Problem, ResourceUsage, Result, EXHAUSTED,
};
use crate::goal::{BoundIdentity, DEFAULT_BUDGET};

// The factored reader admits at most 128 independent entries. Allow one
// extra row and column for the border. Hadamard bounds every minor by
// 12^12, so even products of two minors fit i128.
const MAX: usize = 12;
type Row = [i128; MAX];
type Matrix = [Row; MAX];

struct Grid {
    slots: Vec<usize>,
    side: usize,
    binary: bool,
}

impl Graph {
    fn grid(&self, task: Goal) -> Option<Grid> {
        let Node::Det(ids) = &self.nodes[self.target] else {
            return None;
        };
        let side = ids.len().isqrt();
        if !matches!(task, Goal::Minimum | Goal::Maximum)
            || !self.rows.is_empty()
            || !self.distinct.is_empty()
            || side * side != ids.len()
            || ids.len() != self.domains.len()
            || side < 2
            || side + 1 > MAX
        {
            return None;
        }
        let mut slots = vec![];
        let mut used = vec![false; ids.len()];
        let mut border = None;
        for &i in ids {
            let Node::Var(j) = self.nodes[i] else {
                return None;
            };
            let Domain::Finite(values) = &self.domains[j] else {
                return None;
            };
            let binary = match values.as_slice() {
                [0, 1] | [1, 0] => true,
                [-1, 1] | [1, -1] => false,
                _ => return None,
            };
            if std::mem::replace(&mut used[j], true)
                || border.replace(binary).is_some_and(|b| b != binary)
            {
                return None;
            }
            slots.push(j);
        }
        Some(Grid {
            slots,
            side,
            binary: border?,
        })
    }

    pub(super) fn determinant_extremum(
        &self,
        p: &Problem,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<Option<Answer>> {
        // Keep the existing small Cartesian enumeration and its certificates.
        if self.domains.len() <= DEFAULT_BUDGET.ilog2() as usize {
            return Ok(None);
        }
        let Some(Grid {
            slots,
            side,
            binary,
        }) = self.grid(p.task)
        else {
            return Ok(None);
        };
        let b = usize::from(binary);
        let n = side + b;
        if *left < n * n * (1 << (n - 1)) {
            return Ok(None);
        }
        // Reserve two determinant evaluations for the final orientation.
        // On interruption the unused work can still certify a one-sided bound.
        let reserve = side * (1 << side);
        *left -= reserve;
        let result = Search::new(n, left, usage).solve();
        if result.is_err() {
            *left += reserve;
        }
        let (magnitude, columns) = result?;
        let mut x = vec![0; slots.len()];
        for (i, &j) in slots.iter().enumerate() {
            let row = i / side + b;
            let col = i % side + b;
            let v = columns[col][row];
            // The first row is positive. Switch rows to make the first
            // column positive too, then remove the border.
            x[j] = if binary {
                (1 - v * columns[0][row]) / 2
            } else {
                v
            };
        }
        let mut value = determinant(&slots, &x)?;
        let scale = if binary { 1 } else { 1i128 << (n - 1) };
        if value.abs() != magnitude * scale {
            return Err(INVALID.into());
        }
        if (value < 0) != (p.task == Goal::Minimum) {
            for j in 0..side {
                x.swap(slots[j], slots[j + side]);
            }
            value = determinant(&slots, &x)?;
        }
        Ok(Some(Answer::Extremum {
            value: value.to_string(),
            example: p
                .vars
                .iter()
                .cloned()
                .zip(x.iter().map(ToString::to_string))
                .collect(),
            weights: vec![],
            identity: Some(BoundIdentity::Determinant),
        }))
    }

    pub(in crate::goal) fn verify_determinant(
        &self,
        p: &Problem,
        a: &Answer,
        left: &mut usize,
        usage: &mut ResourceUsage,
    ) -> Result<()> {
        let Grid {
            slots,
            side,
            binary,
        } = self.grid(p.task).ok_or(INVALID)?;
        let Answer::Extremum {
            value,
            example,
            weights,
            identity: Some(BoundIdentity::Determinant),
        } = a
        else {
            return Err(INVALID.into());
        };
        if !weights.is_empty() || example.len() != slots.len() {
            return Err(INVALID.into());
        }
        let x = p
            .vars
            .iter()
            .map(|name| match example.get(name).map(String::as_str) {
                Some("1") => Ok(1),
                Some("0") if binary => Ok(0),
                Some("-1") if !binary => Ok(-1),
                _ => Err(INVALID),
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let n = side + usize::from(binary);
        let mut search = Search::new(n, left, usage);
        search.charge(side * (1 << (side - 1)))?;
        let actual = determinant(&slots, &x)?;
        if actual == 0 || actual.to_string() != *value || (actual < 0) != (p.task == Goal::Minimum)
        {
            return Err(INVALID.into());
        }
        // Replay needs a single exclusion proof above the supplied witness.
        let normalized = if binary {
            actual.abs()
        } else {
            actual.abs() >> (n - 1)
        };
        if search.realize(normalized + 1)?.is_some() {
            return Err(INVALID.into());
        }
        Ok(())
    }
}

const INVALID: &str = "invalid determinant witness";

struct Search<'a> {
    n: usize,
    entries: Vec<i128>,
    gram: Matrix,
    cutoff: i128,
    left: &'a mut usize,
    usage: &'a mut ResourceUsage,
}

fn order(x: i128) -> (i128, i128) {
    (x.abs(), x)
}

impl<'a> Search<'a> {
    fn new(n: usize, left: &'a mut usize, usage: &'a mut ResourceUsage) -> Self {
        // For odd order switch rows so each has even Hamming weight.
        // Equal and opposite rows are singular.
        let mut entries: Vec<_> = (1..n)
            .filter(|i| n % 2 == 0 || i % 2 == 0)
            .map(|i| n as i128 - 2 * i as i128)
            .collect();
        entries.sort_by_key(|&x| order(x));
        Self {
            n,
            entries,
            gram: [[0; MAX]; MAX],
            cutoff: 0,
            left,
            usage,
        }
    }
    fn charge(&mut self, cost: usize) -> Result<()> {
        *self.left = self.left.checked_sub(cost).ok_or(EXHAUSTED)?;
        Ok(())
    }
    fn solve(&mut self) -> Result<(i128, Vec<Row>)> {
        let n = self.n;
        let factor = 1i128 << (n - 1);
        // Every sign determinant is divisible by 2^(n-1) by row
        // subtraction. Hadamard supplies the starting upper bound.
        let upper = (n as i128).pow(n as u32).isqrt() / factor;
        for k in (1..=upper).rev() {
            if let Some(cols) = self.realize(k)? {
                return Ok((k, cols));
            }
        }
        Err("no full rank determinant".into())
    }

    fn realize(&mut self, minimum: i128) -> Result<Option<Vec<Row>>> {
        let mut adj = [[0; MAX]; MAX];
        adj[0][0] = 1;
        self.cutoff = (minimum << (self.n - 1)).pow(2);
        self.extend(1, self.n as i128, &adj, &[[0; MAX]], 0)
    }

    // Some simultaneous permutation maximizes the lower triangle in row
    // order. If even one transposition improves this prefix it cannot be it.
    fn ordered(&self, r: usize) -> bool {
        for i in 0..r {
            'swap: for j in i + 1..r {
                let swap = |k| {
                    if k == i {
                        j
                    } else if k == j {
                        i
                    } else {
                        k
                    }
                };
                for a in 1..r {
                    for b in 0..a {
                        let x = order(self.gram[a][b]);
                        let y = order(self.gram[swap(a)][swap(b)]);
                        if x < y {
                            return false;
                        }
                        if x > y {
                            continue 'swap;
                        }
                    }
                }
            }
        }
        true
    }

    fn extend(
        &mut self,
        r: usize,
        det: i128,
        adj: &Matrix,
        prefixes: &[Row],
        live: usize,
    ) -> Result<Option<Vec<Row>>> {
        let n = self.n;
        if r == n {
            let root = det.isqrt();
            if root * root != det || root % (1 << (n - 1)) != 0 {
                return Ok(None);
            }
            return self.factor(det, adj, live);
        }
        let mut pool = vec![];
        let remaining = (n as i128).pow((n - r - 1) as u32);
        self.charge(prefixes.len() * self.entries.len() * (1 + r * r))?;
        for prefix in prefixes {
            for &f in &self.entries {
                if r > 1 && f.abs() > self.gram[1][0].abs() {
                    continue;
                }
                if n % 2 == 0 {
                    // The sum of three Hamming distances is even. Row
                    // switching makes the first nonzero product positive.
                    if r > 1 && (3 * n as i128 - self.gram[0][r - 1] - prefix[0] - f) % 4 != 0 {
                        continue;
                    }
                    if f < 0 && prefix[..r - 1].iter().all(|&x| x == 0) {
                        continue;
                    }
                }
                let mut w = *prefix;
                w[r - 1] = f;
                let v = mul(adj, &w, r);
                let next = det * n as i128 - dot(&w, &v, r);
                // Schur complementation gives this enlarged minor. Each
                // subsequent step can multiply it by at most n.
                if next * remaining >= self.cutoff {
                    self.usage
                        .table(live + (pool.len() + 1) * size_of::<Row>())?;
                    pool.push(w);
                }
            }
        }
        // Prefixes are sorted. A later row with a larger prefix could
        // move up, so each child needs only the pool through its own row.
        while let Some(&w) = pool.last() {
            self.charge(r * r)?;
            for (i, &x) in w[..r].iter().enumerate() {
                self.gram[r][i] = x;
                self.gram[i][r] = x;
            }
            if self.ordered(r + 1) {
                let v = mul(adj, &w, r);
                let next = det * n as i128 - dot(&w, &v, r);
                let mut a = [[0; MAX]; MAX];
                for i in 0..r {
                    for j in 0..r {
                        a[i][j] = (next * adj[i][j] + v[i] * v[j]) / det;
                    }
                    a[i][r] = -v[i];
                    a[r][i] = -v[i];
                }
                a[r][r] = det;
                if let Some(x) =
                    self.extend(r + 1, next, &a, &pool, live + pool.len() * size_of::<Row>())?
                {
                    return Ok(Some(x));
                }
            }
            pool.pop();
        }
        Ok(None)
    }

    // G=XXᵀ iff Xᵀ adj(G) X = det(G) I for invertible G. Column
    // switching fixes the first entry without restricting the Gram matrix.
    fn factor(&mut self, det: i128, adj: &Matrix, live: usize) -> Result<Option<Vec<Row>>> {
        let n = self.n;
        let count = 1usize << (n - 1);
        self.charge(count * n * n)?;
        let mut choices = vec![];
        for mask in 0..count {
            let mut x = [1; MAX];
            for (i, a) in x[1..n].iter_mut().enumerate() {
                if mask >> i & 1 != 0 {
                    *a = -1;
                }
            }
            if dot(&x, &mul(adj, &x, n), n) == det {
                self.usage
                    .table(live + (choices.len() + 1) * size_of::<Row>())?;
                choices.push(x);
            }
        }
        let mut solution = vec![];
        Ok(self
            .select(
                adj,
                &choices,
                &mut solution,
                live + choices.len() * size_of::<Row>(),
            )?
            .then_some(solution))
    }

    fn select(
        &mut self,
        adj: &Matrix,
        mut choices: &[Row],
        out: &mut Vec<Row>,
        live: usize,
    ) -> Result<bool> {
        if out.len() == self.n {
            return Ok(true);
        }
        while choices.len() + out.len() >= self.n {
            let (x, rest) = choices.split_last().unwrap();
            choices = rest;
            self.charge(self.n * (self.n + rest.len()))?;
            let a = mul(adj, x, self.n);
            let mut keep = vec![];
            for y in rest {
                if dot(&a, y, self.n) == 0 {
                    self.usage
                        .table(live + (keep.len() + 1) * size_of::<Row>())?;
                    keep.push(*y);
                }
            }
            out.push(*x);
            if self.select(adj, &keep, out, live + keep.len() * size_of::<Row>())? {
                return Ok(true);
            }
            out.pop();
        }
        Ok(false)
    }
}

fn dot(x: &Row, y: &Row, n: usize) -> i128 {
    x[..n].iter().zip(y).map(|(a, b)| a * b).sum()
}
fn mul(a: &Matrix, x: &Row, n: usize) -> Row {
    let mut v = [0; MAX];
    for i in 0..n {
        v[i] = dot(&a[i], x, n);
    }
    v
}
