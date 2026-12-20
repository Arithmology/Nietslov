//! Compile dimension-checked matrix observations. Retain matrix powers
//! when the native reader supports them, including its trace recurrence.
use super::*;

pub(super) type Grid = Vec<Vec<String>>;
const SHAPE: &str = "matrix dimensions do not agree";
const INVALID: &str = "expected a declared matrix expression";

fn shape(a: &Grid) -> (usize, usize) {
    (a.len(), a[0].len())
}
fn render(a: &Grid) -> String {
    let rows = a
        .iter()
        .map(|r| format!("[{}]", r.join(",")))
        .collect::<Vec<_>>();
    format!("[{}]", rows.join(","))
}

impl Compiler {
    pub(super) fn matrix_definitions(&mut self, d: &Declaration) -> Result<()> {
        for (id, g) in &d.given {
            if let Given::Matrix { entries } = g {
                let cols = entries.first().ok_or(SHAPE)?.len();
                if cols == 0
                    || entries.len().saturating_mul(cols) > AXES
                    || entries.iter().any(|r| r.len() != cols)
                {
                    return Err(SHAPE.into());
                }
                let mut a = vec![];
                for row in entries {
                    let mut r = vec![];
                    for x in row {
                        r.push(match x {
                            Entry::Integer(n) => number(*n),
                            Entry::Symbol(v) => self.cell(v, &[])?,
                        });
                    }
                    a.push(r);
                }
                self.matrices.insert(id.clone(), a);
            }
        }
        Ok(())
    }

    fn product(&mut self, a: &Grid, b: &Grid) -> Result<Grid> {
        let (m, k) = shape(a);
        let (l, n) = shape(b);
        if k != l {
            return Err(SHAPE.into());
        }
        self.charge(m * n * k * 4 + cost(a) * n + cost(b) * m)?;
        Ok((0..m)
            .map(|i| {
                (0..n)
                    .map(|j| {
                        let terms = (0..k)
                            .filter_map(|h| {
                                let (x, y) = (a[i][h].as_str(), b[h][j].as_str());
                                // Preserve sparsity in noncommutative relations.
                                if self.matrix_equations {
                                    match (x, y) {
                                        ("0", _) | (_, "0") => return None,
                                        ("1", s) | (s, "1") => return Some(s.to_owned()),
                                        _ => {}
                                    }
                                }
                                Some(format!("{x}*{y}"))
                            })
                            .collect::<Vec<_>>();
                        match terms.as_slice() {
                            [] => "0".into(),
                            [x] if !x.contains('*') => x.clone(),
                            _ => format!("({})", terms.join("+")),
                        }
                    })
                    .collect()
            })
            .collect())
    }

    fn matrix(&mut self, s: &str, depth: usize, order: usize) -> Result<Grid> {
        let s = s.trim();
        self.charge(s.len())?;
        if depth > 20 {
            return Err(LIMIT.into());
        }
        // Addition and subtraction associate to the left. Products keep
        // their written order. Only explicit multiplication is accepted.
        let mut last = None;
        let mut level = 0usize;
        for (i, c) in s.char_indices() {
            match c {
                '(' => level += 1,
                ')' => level = level.checked_sub(1).ok_or(INVALID)?,
                '+' | '-' if level == 0 => last = Some((i, c)),
                '*' if level == 0 && !matches!(last, Some((_, '+' | '-'))) => last = Some((i, c)),
                _ => {}
            }
        }
        if level != 0 {
            return Err(INVALID.into());
        }
        if let Some((pos, op)) = last {
            let (left, right) = (&s[..pos], &s[pos + 1..]);
            let b = self.matrix(right, depth + 1, order)?;
            if op == '*' {
                if let Ok(k) = left.trim().parse::<i64>() {
                    self.charge(cost(&b) + b.len() * b[0].len() * 24)?;
                    return Ok(b
                        .into_iter()
                        .map(|r| r.into_iter().map(|v| format!("({k}*{v})")).collect())
                        .collect());
                }
            }
            let a = self.matrix(left, depth + 1, order)?;
            if op == '*' {
                return self.product(&a, &b);
            }
            if shape(&a) != shape(&b) {
                return Err(SHAPE.into());
            }
            self.charge(cost(&a) + cost(&b) + a.len() * a[0].len() * 3)?;
            return Ok(a
                .into_iter()
                .zip(b)
                .map(|(r, t)| {
                    r.into_iter()
                        .zip(t)
                        .map(|(x, y)| format!("({x}{op}{y})"))
                        .collect()
                })
                .collect());
        }
        if let Some((base, e)) = s.rsplit_once('^').filter(|(_, e)| !e.contains(')')) {
            let e = e
                .trim()
                .parse::<usize>()
                .ok()
                .filter(|n| (1..=32).contains(n))
                .ok_or(INVALID)?;
            if goal::parts(base, '^')?.len() != 1 {
                return Err(INVALID.into());
            }
            let a = self.matrix(base, depth + 1, order)?;
            if a.len() != a[0].len() {
                return Err(SHAPE.into());
            }
            let mut out = a.clone();
            for _ in 1..e {
                out = self.product(&out, &a)?
            }
            return Ok(out);
        }
        if let Some(body) = s.strip_prefix('(').and_then(|s| s.strip_suffix(')')) {
            return self.matrix(body, depth + 1, order);
        }
        if s == "I" && !self.names.contains(s) && order > 0 {
            self.charge(order * order)?;
            return Ok((0..order)
                .map(|i| {
                    (0..order)
                        .map(|j| usize::from(i == j).to_string())
                        .collect()
                })
                .collect());
        }
        let a = self.matrices.get(s).ok_or(INVALID)?;
        let n = cost(a);
        if self.matrix_image {
            self.used.extend(a.iter().flatten().cloned());
        }
        self.charge(n)?;
        Ok(self.matrices[s].clone())
    }

    pub(super) fn matrix_condition(&mut self, op: &str, s: &str) -> Result<Vec<String>> {
        let args = goal::parts(s, ',')?;
        let [a, b] = args.as_slice() else {
            return Err(INVALID.into());
        };
        self.matrix_equations |= op == "matrix_equal";
        let a = self.matrix(a, 0, 0)?;
        if op == "matrix_equal" {
            let b = self.matrix(b, 0, 0)?;
            if shape(&a) != shape(&b) {
                return Err(SHAPE.into());
            }
            return Ok(a
                .into_iter()
                .flatten()
                .zip(b.into_iter().flatten())
                .filter(|(x, y)| x != y)
                .map(|(x, y)| format!("{x}={y}"))
                .collect());
        }
        let k = usize::try_from(self.integer(b, 0)?).map_err(|_| SHAPE)?;
        let (m, n) = shape(&a);
        if !(1..=4.min(m).min(n)).contains(&k) || self.finite {
            return Err("expected real minors of order 1 through 4".into());
        }
        // Choose increasing row and column subsets independently.
        let mut facts = vec![];
        subsets(m, k, |rr| {
            subsets(n, k, |cc| {
                if facts.len() >= AXES {
                    return None;
                }
                let minor = rr
                    .iter()
                    .map(|&i| cc.iter().map(|&j| a[i][j].clone()).collect())
                    .collect::<Grid>();
                self.charge(cost(&minor) + 16).ok()?;
                facts.push(if k == 1 {
                    format!("{}=0", minor[0][0])
                } else {
                    format!("det({})=0", render(&minor))
                });
                Some(())
            })
        })
        .ok_or(LIMIT)?;
        Ok(facts)
    }

    pub(super) fn matrix_expression(&mut self, id: &str, body: &str) -> Result<String> {
        let s = body.trim();
        let (name, e) = s
            .split_once('^')
            .map_or((s, None), |(a, b)| (a.trim(), Some(b.trim())));
        if id == "trace" && !self.finite && !self.matrix_image {
            if let Some(a) = self.matrices.get(name).filter(|a| a.len() == a[0].len()) {
                let n = a.len();
                if let Some(k) = e
                    .and_then(|t| t.parse::<u32>().ok())
                    .filter(|k| (1..=32).contains(k))
                {
                    if n <= 3 && !self.symmetric.contains(name) {
                        return Ok(format!("trace({}^{k})", render(a)));
                    }
                    if k == 3 {
                        self.charge(n * n * cost(a) * 4)?;
                        let a = &self.matrices[name];
                        let mut terms = vec![];
                        for i in 0..n {
                            for j in 0..n {
                                for k in 0..n {
                                    terms.push(format!("{}*{}*{}", a[i][j], a[j][k], a[k][i]));
                                }
                            }
                        }
                        return Ok(format!("({})", terms.join("+")));
                    }
                }
                if e.is_none() && n <= 3 && !self.symmetric.contains(name) {
                    return Ok(format!("trace({})", render(a)));
                }
            }
        }
        let order = if !self.names.contains("I")
            && s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_')
                .any(|x| x == "I")
        {
            let mut size = None;
            for x in s.split(|c: char| !c.is_ascii_alphanumeric() && c != '_') {
                if let Some(a) = self.matrices.get(x) {
                    if a.len() != a[0].len() || size.replace(a.len()).is_some_and(|n| n != a.len())
                    {
                        return Err(SHAPE.into());
                    }
                }
            }
            size.ok_or(SHAPE)?
        } else {
            0
        };
        let mut a = self.matrix(s, 0, order)?;
        let (n, m) = shape(&a);
        self.charge(cost(&a) + n * m * 4)?;
        if id == "frobenius2" {
            let squares = a
                .into_iter()
                .flatten()
                .map(|v| format!("{v}^2"))
                .collect::<Vec<_>>();
            return Ok(format!("({})", squares.join("+")));
        }
        if n != m {
            return Err(SHAPE.into());
        }
        if id == "permanent" {
            if n > 6 {
                return Err(LIMIT.into());
            }
            // Each entry occurs in precisely (n-1)! products.
            self.charge((1..n).product::<usize>() * cost(&a))?;
            let mut terms = vec![];
            products(&a, &mut (0..n).collect::<Vec<_>>(), 0, &mut terms);
            return self.block_sum(&terms);
        }
        if id == "det" {
            // Finite filters accept scalar arithmetic on entries.
            if (self.finite || self.matrix_image) && n == 2 {
                return Ok(format!("({}*{}-{}*{})", a[0][0], a[1][1], a[0][1], a[1][0]));
            }
            // The determinant reuses entries. Bind nontrivial expressions
            // once and leave cofactor expansion to the native model.
            if self.share_entries && !self.matrices.contains_key(s) {
                for x in a.iter_mut().flatten() {
                    if x.starts_with('(') {
                        let name = self.fresh_name()?;
                        self.definitions.push(format!("let {name}={x}"));
                        *x = name;
                    }
                }
            }
            return Ok(format!("det({})", render(&a)));
        }
        Ok(format!(
            "({})",
            (0..n)
                .map(|i| a[i][i].as_str())
                .collect::<Vec<_>>()
                .join("+")
        ))
    }
}
fn cost(a: &Grid) -> usize {
    a.iter().flatten().map(|x| x.len() + 1).sum()
}

fn products(a: &Grid, columns: &mut [usize], row: usize, out: &mut Vec<String>) {
    if row == a.len() {
        out.push(
            columns
                .iter()
                .enumerate()
                .map(|(i, &j)| a[i][j].as_str())
                .collect::<Vec<_>>()
                .join("*"),
        );
        return;
    }
    for j in row..a.len() {
        columns.swap(row, j);
        products(a, columns, row + 1, out);
        columns.swap(row, j);
    }
}
