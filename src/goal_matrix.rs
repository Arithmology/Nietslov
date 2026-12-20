//! Matrix questions reuse the row factorization and its dual kernel.
//! Scalar observations are polynomials, even when entries are unknown.
use super::{
    binary, formula, scalar::closed, Check, Definition, Expr, Problem, Reader, LIMIT, SYNTAX,
};
use crate::{
    goal::{Answer, Goal, Trial},
    linear, Rational as Q, Result,
};
use num_traits::{One, Zero};

const SHAPE: &str = "expected a rectangular matrix";
const SQUARE: &str = "expected a square matrix";

enum Operation {
    TracePower(Box<traces::Power>),
    Rank,
    Inverse,
    Nullspace,
    Characteristic,
    Eigenvalues,
}

#[path = "goal_trace.rs"]
mod traces;
pub(super) use traces::read as trace_model;

pub(in crate::goal) struct Matrix {
    op: Operation,
    entries: Vec<Vec<Expr>>,
}

pub(super) fn request(s: &str) -> Option<String> {
    let (op, body) = if let Some(data) = s.strip_prefix("a basis for the null space of ") {
        ("nullspace", data)
    } else {
        let (label, data) = s.split_once(" of ")?;
        let op = match label {
            "characteristic polynomial" => "charpoly",
            "eigenvalues" => "eigenvalues",
            "rank" => "rank",
            "inverse" => "inverse",
            "nullspace" | "null space" => "nullspace",
            "trace" => "trace",
            "determinant" => "det",
            _ => return None,
        };
        (op, data)
    };
    let data = formula(body.strip_prefix("the matrix ").unwrap_or(body)).ok()?;
    Some(format!("{op}({data})"))
}

pub(super) fn notation(s: &str) -> Result<String> {
    let (prefix, rest) = s.split_once(r"\begin{").ok_or(SYNTAX)?;
    let (style, rest) = rest.split_once('}').ok_or(SYNTAX)?;
    if !matches!(style, "matrix" | "pmatrix" | "bmatrix") {
        return Err(SYNTAX.into());
    }
    let (data, tail) = rest
        .split_once(&format!("\\end{{{style}}}"))
        .ok_or(SYNTAX)?;
    let data = data.replace(r"\\", "],[").replace('&', ",");
    if let Some(before) = prefix.trim_end().strip_suffix(r"\det") {
        Ok(format!("{before}det([[{data}]]){tail}"))
    } else {
        Ok(format!("{prefix}[[{data}]]{tail}"))
    }
}

impl Reader<'_> {
    fn matrix(&mut self) -> Result<Vec<Vec<Expr>>> {
        if !self.eat('[') {
            return Err(SHAPE.into());
        }
        let mut rows: Vec<Vec<Expr>> = vec![];
        // Shared matrix entries stay separate in the graph. Every row
        // has the same atom allowance at the current nesting depth.
        let row_budget = self.left;
        loop {
            if self.mode == super::ReadMode::Shared {
                self.left = row_budget;
            }
            if !self.eat('[') {
                return Err(SHAPE.into());
            }
            let row = self.entries(']')?;
            let limit = if self.mode == super::ReadMode::Shared {
                12
            } else {
                6
            };
            if row.len() > limit || rows.len() >= limit {
                return Err(LIMIT.into());
            }
            if rows.first().is_some_and(|r| r.len() != row.len()) {
                return Err(SHAPE.into());
            }
            rows.push(row);
            if !self.eat(',') {
                break;
            }
        }
        if !self.eat(']') {
            return Err(SHAPE.into());
        }
        Ok(rows)
    }

    fn exponent(&mut self) -> Result<usize> {
        Ok(if self.eat('^') {
            self.text = self.text.trim_start();
            let len = self.text.bytes().take_while(u8::is_ascii_digit).count();
            let k = self.text[..len].parse::<usize>().map_err(|_| SYNTAX)?;
            self.text = &self.text[len..];
            if !(1..=32).contains(&k) {
                return Err(LIMIT.into());
            }
            k
        } else {
            1
        })
    }

    pub(super) fn matrix_scalar(&mut self, name: &str) -> Result<Expr> {
        let rows = self.matrix()?;
        let n = rows.len();
        if n != rows[0].len() {
            return Err(SQUARE.into());
        }
        if self.mode == super::ReadMode::Shared {
            if name != "det" || !self.eat(')') {
                return Err(SYNTAX.into());
            }
            return Ok(Expr::Scalar(
                name.into(),
                rows.into_iter().flatten().collect(),
            ));
        }
        let exponent = self.exponent()?;
        let sum = if self.eat('+') {
            Some(('+', self.matrix()?))
        } else if self.eat('-') {
            Some(('-', self.matrix()?))
        } else {
            None
        };
        if !self.eat(')') {
            return Err(SHAPE.into());
        }
        if let Some((_, b)) = &sum {
            if b.len() != n || b[0].len() != n {
                return Err(SHAPE.into());
            }
        }
        if name == "trace" && exponent > 1 && sum.is_none() {
            // Only diagonal entries of the final power are needed. All
            // copies of symbolic entries share a single expansion budget.
            let mut left = 512;
            let trace = (0..n)
                .map(|i| power_entry(&rows, i, i, exponent, &mut left))
                .reduce(|a, b| Ok(binary('+', a?, b?)))
                .unwrap()?;
            trace.lower()?;
            return Ok(trace);
        }
        let mut rows = if exponent > 1 {
            let mut left = 512;
            (0..n)
                .map(|i| {
                    (0..n)
                        .map(|j| power_entry(&rows, i, j, exponent, &mut left))
                        .collect::<Result<Vec<_>>>()
                })
                .collect::<Result<Vec<_>>>()?
        } else {
            rows
        };
        if let Some((op, b)) = sum {
            for (row, other) in rows.iter_mut().zip(b) {
                for (e, v) in row.iter_mut().zip(other) {
                    *e = binary(op, e.clone(), v);
                }
            }
        }
        if name == "trace" {
            // A discarded off-diagonal entry still has to be defined.
            for (i, row) in rows.iter().enumerate() {
                for (j, e) in row.iter().enumerate() {
                    if i != j {
                        e.lower()?;
                    }
                }
            }
            return Ok(rows
                .into_iter()
                .enumerate()
                .map(|(i, mut r)| r.swap_remove(i))
                .reduce(|a, b| binary('+', a, b))
                .unwrap());
        }
        if n > 4 {
            return Err(LIMIT.into());
        }
        let e = determinant(&rows, (1 << n) - 1);
        e.lower()?;
        Ok(e)
    }
}

fn power_entry(rows: &[Vec<Expr>], i: usize, j: usize, k: usize, left: &mut usize) -> Result<Expr> {
    if k == 1 {
        return rows[i][j].substitute(&[], left);
    }
    (0..rows.len())
        .map(|r| {
            Ok(binary(
                '*',
                rows[i][r].substitute(&[], left)?,
                power_entry(rows, r, j, k - 1, left)?,
            ))
        })
        .reduce(|a, b| Ok(binary('+', a?, b?)))
        .unwrap()
}

// Expanding by the first row leaves only a column mask to carry.
fn determinant(a: &[Vec<Expr>], mut mask: u32) -> Expr {
    let mut total = None;
    let mut sign = '-';
    let original = mask;
    while mask != 0 {
        let j = mask.trailing_zeros() as usize;
        mask &= mask - 1;
        let x = a[0][j].clone();
        if a.len() == 1 {
            return x;
        }
        let term = binary('*', x, determinant(&a[1..], original ^ (1 << j)));
        total = Some(match total {
            None => term,
            Some(s) => {
                let t = binary(sign, s, term);
                sign = if sign == '-' { '+' } else { '-' };
                t
            }
        });
    }
    total.unwrap()
}

pub(super) fn read(
    body: &str,
    defs: &[Definition],
    checks: &mut Vec<Check>,
) -> Result<Option<Matrix>> {
    let Ok(s) = formula(body) else {
        return Ok(None);
    };
    let Some((head, text)) = s.split_once('(') else {
        return Ok(None);
    };
    let op = match head.trim() {
        "charpoly" => Operation::Characteristic,
        "eigenvalues" => Operation::Eigenvalues,
        "rank" => Operation::Rank,
        "inverse" => Operation::Inverse,
        "nullspace" => Operation::Nullspace,
        _ => return Ok(None),
    };
    let mut names = vec![];
    let mut p = Reader {
        text,
        names: &mut names,
        definitions: defs,
        checks,
        mode: super::ReadMode::Eager,
        symbols: None,
        left: 48,
    };
    let entries = p.matrix()?;
    if !p.eat(')') || p.peek().is_some() || !names.is_empty() {
        return Err("expected one closed matrix".into());
    }
    if matches!(
        op,
        Operation::Inverse | Operation::Characteristic | Operation::Eigenvalues
    ) && entries.len() != entries[0].len()
    {
        return Err(SQUARE.into());
    }
    Ok(Some(Matrix { op, entries }))
}

fn strings(a: &[Vec<Q>]) -> Vec<Vec<String>> {
    a.iter()
        .map(|r| r.iter().map(ToString::to_string).collect())
        .collect()
}

impl Matrix {
    pub(super) fn problem(self, checks: Vec<Check>) -> Result<Problem> {
        let mut p = Problem {
            guards: vec![],
            interpretation: None,
            clauses: vec![],
            unit: None,
            space: None,
            real_coordinates: false,
            periodic: None,
            task: Goal::Matrix,
            checks,
            matrix: None,
            sum: None,
            calculus: None,
            finite: None,
            positive_rows: None,
            quotient: None,
            target: None,
            vars: vec![],
            original: vec![],
            rows: vec![],
        };
        if matches!(self.op, Operation::Characteristic | Operation::Eigenvalues) {
            let n = self.entries.len();
            if n > 4 {
                return Err(LIMIT.into());
            }
            // No free symbol can be captured. The input entries were closed.
            let mut rows = self.entries;
            for (i, row) in rows.iter_mut().enumerate() {
                for (j, e) in row.iter_mut().enumerate() {
                    let t = if i == j {
                        Expr::Variable(0)
                    } else {
                        Expr::Number(Q::zero())
                    };
                    *e = binary('-', t, e.clone());
                }
            }
            let poly = determinant(&rows, (1 << n) - 1);
            p.task = if matches!(self.op, Operation::Eigenvalues) {
                Goal::Eigenvalues
            } else {
                Goal::Polynomial
            };
            p.vars.push("t".into());
            p.rows.push(poly.compile(1)?);
            p.original.push(poly);
        } else {
            p.matrix = Some(self);
        }
        Ok(p)
    }

    pub(in crate::goal) fn discover(
        &self,
        left: &mut usize,
        trials: &mut Vec<Trial>,
    ) -> Result<Answer> {
        if let Operation::TracePower(power) = &self.op {
            return power.answer(left, trials);
        }
        let m = self.entries.len();
        let n = self.entries[0].len();
        let inverse = matches!(self.op, Operation::Inverse);
        let work = m * n + if inverse { n * n } else { 0 };
        *left = left.checked_sub(work).ok_or("budget exhausted")?;
        trials.push(Trial {
            depth: 0,
            equations: m,
            coordinates: n,
            index: None,
            parameters: None,
        });
        let a = self
            .entries
            .iter()
            .map(|r| r.iter().map(closed).collect::<Result<Vec<_>>>())
            .collect::<Result<Vec<_>>>()?;
        if matches!(self.op, Operation::Nullspace) {
            let k = linear::nullspace(&a)?;
            return Ok(Answer::Nullspace {
                basis: strings(&k.basis),
                free_columns: k.free,
            });
        }
        let mut queries = vec![];
        if inverse {
            for j in 0..n {
                let mut row = vec![Q::zero(); n];
                row[j] = Q::one();
                queries.push(row);
            }
        }
        let model = linear::factor(&a, &queries)?;
        if !inverse {
            return Ok(Answer::Rank {
                rank: model.ports.len(),
                independent_rows: model.ports,
                weights: strings(&model.weights),
            });
        }
        if let Some(i) = (0..m).find(|j| !model.ports.contains(j)) {
            // The first dependent row gives a nonzero left annihilator.
            let mut relation = vec![Q::zero(); m];
            relation[i] = Q::one();
            for (&j, c) in model.ports.iter().zip(&model.weights[i]) {
                relation[j] = -c;
            }
            return Ok(Answer::Singular {
                left_kernel: relation.iter().map(ToString::to_string).collect(),
            });
        }
        let inv = model
            .queries
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or("incomplete inverse")?;
        Ok(Answer::Inverse {
            entries: strings(&inv),
        })
    }
}

// Prove the requested row and column identities without repeating pivot
// selection. Every symbol in the statement is bound or a checked rational.
type Rows = Vec<Vec<String>>;

fn numbers(xs: &[String]) -> Vec<String> {
    xs.iter().map(|x| format!("({x} : K)")).collect()
}

fn variables(n: usize) -> Vec<String> {
    (0..n).map(|i| format!("z{i}")).collect()
}

fn all(n: usize, f: impl Fn(usize) -> String) -> String {
    if n == 0 {
        return "True".into();
    }
    (0..n)
        .map(|i| format!("({})", f(i)))
        .collect::<Vec<_>>()
        .join(" ∧ ")
}

fn dot(x: &[String], y: impl Fn(usize) -> String) -> String {
    let mut sum = "(0 : K)".to_string();
    for (i, c) in x.iter().enumerate() {
        sum += &format!(" + {c} * {}", y(i));
    }
    format!("({sum})")
}

fn column(x: &[String], a: &Rows, j: usize) -> String {
    dot(x, |i| a[i][j].clone())
}

fn identity(a: &Rows, b: &Rows) -> String {
    all(a.len(), |i| {
        all(a.len(), |j| {
            format!("{} = {}", column(&a[i], b, j), usize::from(i == j))
        })
    })
}

impl Matrix {
    pub(in crate::goal) fn proof(&self, p: &Problem, answer: &Answer) -> Result<String> {
        if let Operation::TracePower(power) = &self.op {
            return power.proof(p, answer);
        }
        let a: Rows = self
            .entries
            .iter()
            .map(|r| r.iter().map(Expr::lean).collect())
            .collect();
        let m = a.len();
        let n = a[0].len();
        let mut binders = " {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0]".to_string();
        let claim = match answer {
            Answer::Rank {
                rank,
                independent_rows,
                weights,
            } => {
                let b: Rows = independent_rows.iter().map(|&i| a[i].clone()).collect();
                let span = all(m, |i| {
                    let w = numbers(&weights[i]);
                    all(n, |j| format!("{} = {}", a[i][j], column(&w, &b, j)))
                });
                if *rank == 0 {
                    span
                } else {
                    let z = variables(*rank);
                    binders += &format!(" ({} : K)", z.join(" "));
                    let zero = all(n, |j| format!("{} = 0", column(&z, &b, j)));
                    let independent = all(*rank, |i| format!("{} = 0", z[i]));
                    format!("({span}) ∧ (({zero}) → ({independent}))")
                }
            }
            Answer::Inverse { entries } => {
                let b = entries.iter().map(|r| numbers(r)).collect();
                format!("({}) ∧ ({})", identity(&a, &b), identity(&b, &a))
            }
            Answer::Singular { left_kernel } => {
                let w = numbers(left_kernel);
                let j = left_kernel.iter().position(|v| v != "0").ok_or(SYNTAX)?;
                let zero = all(n, |j| format!("{} = 0", column(&w, &a, j)));
                format!("{} ≠ 0 ∧ ({zero})", w[j])
            }
            Answer::Nullspace {
                basis,
                free_columns,
            } => {
                let z = variables(n);
                binders += &format!(" ({} : K)", z.join(" "));
                let b: Rows = basis.iter().map(|r| numbers(r)).collect();
                let free: Vec<_> = free_columns.iter().map(|&j| z[j].clone()).collect();
                let independent = all(b.len(), |i| {
                    all(b.len(), |j| {
                        format!("{} = {}", b[i][free_columns[j]], usize::from(i == j))
                    })
                });
                let zero = all(m, |i| format!("{} = 0", dot(&a[i], |j| z[j].clone())));
                let span = all(n, |j| format!("{} = {}", z[j], column(&free, &b, j)));
                format!("({independent}) ∧ (({zero}) ↔ ({span}))")
            }
            _ => return Err(SYNTAX.into()),
        };
        let theorem = p.theorem(&binders, &claim, "by grind");
        Ok(format!(
            "import Std\nset_option maxHeartbeats 4000000\n{theorem}\n#print axioms certified\n"
        ))
    }
}
