//! Search a finite sublevel of the requested minimum. Each equation
//! f(x) = c y^k with c > 0 determines at most one natural y. Join the
//! surviving input tuples on shared coordinates before testing wider rows.
use super::{evaluate, extremum, Answer, Graph, Id, Node, Problem, Result, EXHAUSTED, OVERFLOW};
use num_integer::Roots;
use std::collections::HashMap;

pub(super) struct Search {
    target: usize,
    lower: Vec<i128>,
    axes: Vec<usize>,
    pub(super) rules: Vec<Rule>,
    pub(super) terms: Vec<Term>,
}

pub(super) struct Rule {
    program: Vec<Node>,
    inputs: Vec<usize>,
    output: usize,
    coefficient: i128,
    power: u32,
}

impl Graph {
    pub(super) fn var(&self, id: Id) -> Option<usize> {
        if let Node::Var(j) = self.nodes[id] {
            Some(j)
        } else {
            None
        }
    }

    pub(super) fn monomial(&self, id: Id) -> Option<(usize, i128, u32)> {
        let (x, c) = match self.nodes[id] {
            Node::Binary('*', a, b) => match (&self.nodes[a], &self.nodes[b]) {
                (Node::Num(c), _) if *c > 0 => (b, *c),
                (_, Node::Num(c)) if *c > 0 => (a, *c),
                _ => return None,
            },
            _ => (id, 1),
        };
        let (base, k) = if let Node::Power(a, k) = self.nodes[x] {
            (a, k)
        } else {
            (x, 1)
        };
        Some((self.var(base)?, c, k))
    }

    // Slice the DAG iteratively. Even a long chain of aliases uses no
    // recursion and a shared subexpression is evaluated only once per row.
    fn rule(&self, lhs: Id, rhs: Id, axes: &[usize], target: usize) -> Option<Rule> {
        let (output, coefficient, power) = self.monomial(rhs)?;
        if axes.contains(&output) || output == target {
            return None;
        }
        let mut used = vec![false; lhs + 1];
        used[lhs] = true;
        for i in (0..=lhs).rev() {
            if !used[i] {
                continue;
            }
            match self.nodes[i] {
                Node::Binary(_, a, b) => {
                    used[a] = true;
                    used[b] = true;
                }
                Node::Power(a, _) => used[a] = true,
                Node::Det(_) => return None,
                _ => (),
            }
        }
        let mut program = vec![];
        let mut inputs = vec![];
        let mut index = vec![0; lhs + 1];
        for (i, take) in used.into_iter().enumerate() {
            if !take {
                continue;
            }
            index[i] = program.len();
            program.push(match self.nodes[i] {
                Node::Var(j) if axes.contains(&j) => {
                    inputs.push(j);
                    Node::Var(j)
                }
                Node::Num(n) => Node::Num(n),
                Node::Binary(op, a, b) => Node::Binary(op, index[a], index[b]),
                Node::Power(a, k) => Node::Power(index[a], k),
                _ => return None,
            });
        }
        Some(Rule {
            program,
            inputs,
            output,
            coefficient,
            power,
        })
    }
}

impl Search {
    pub(super) fn compile(g: &Graph) -> Option<Self> {
        let target = g.var(g.target)?;
        if !g.distinct.is_empty() || g.rows.len() > 512 {
            return None;
        }
        let mut lower = vec![0; g.domains.len()];
        let mut axes = vec![];
        let mut equations = vec![];
        for &(a, op, b) in &g.rows {
            let (a, op, b) = match op {
                "<" => (b, ">", a),
                "<=" => (b, ">=", a),
                _ => (a, op, b),
            };
            match (op, &g.nodes[a], &g.nodes[b]) {
                (">" | ">=", Node::Var(j), Node::Num(n)) => {
                    lower[*j] = lower[*j].max(n.checked_add(i128::from(op == ">"))?);
                }
                (">=", Node::Var(t), Node::Var(j)) if *t == target && *j != target => {
                    if !axes.contains(j) {
                        axes.push(*j)
                    }
                }
                ("=", _, _) => equations.push((a, b)),
                _ => return None,
            }
        }
        if let [(a, b)] = equations[..] {
            if let Some(terms) = g
                .sum_split(a, b, target)
                .or_else(|| g.sum_split(b, a, target))
            {
                return Some(Self {
                    target,
                    lower,
                    axes,
                    rules: vec![],
                    terms,
                });
            }
        }
        if axes.is_empty() || equations.is_empty() || equations.len() > 32 {
            return None;
        }
        let mut known = axes.clone();
        known.push(target);
        let mut pending = vec![];
        for (a, b) in equations {
            let rule = g
                .rule(a, b, &axes, target)
                .or_else(|| g.rule(b, a, &axes, target))?;
            if known.contains(&rule.output) {
                return None;
            }
            known.push(rule.output);
            pending.push(rule);
        }
        if known.len() != lower.len() {
            return None;
        }
        let mut bound = vec![];
        let mut rules = vec![];
        while !pending.is_empty() {
            let (i, _) = pending.iter().enumerate().min_by_key(|(_, r)| {
                (
                    r.inputs.iter().filter(|j| !bound.contains(*j)).count(),
                    r.program.len(),
                )
            })?;
            let rule = pending.remove(i);
            for &j in &rule.inputs {
                if !bound.contains(&j) {
                    bound.push(j)
                }
            }
            rules.push(rule);
        }
        // Unused bounded axes can stay at their lower endpoint.
        Some(Self {
            target,
            lower,
            axes,
            rules,
            terms: vec![],
        })
    }

    pub(super) fn solve(
        &self,
        p: &Problem,
        left: &mut usize,
        usage: &mut crate::goal::ResourceUsage,
    ) -> Result<Answer> {
        if !self.terms.is_empty() {
            return self.meet(p, left, usage);
        }
        let mut cap = self.lower[self.target].max(1);
        for &j in &self.axes {
            cap = cap.max(self.lower[j]);
        }
        loop {
            let mut bound = vec![];
            let mut levels = vec![];
            for rule in &self.rules {
                let (fixed, fresh): (Vec<_>, Vec<_>) =
                    rule.inputs.iter().copied().partition(|j| bound.contains(j));
                bound.extend_from_slice(&fresh);
                levels.push(Level {
                    rule,
                    fixed,
                    fresh,
                    table: HashMap::new(),
                    out: vec![0; rule.program.len()],
                });
            }
            let mut best = None;
            self.join(
                &mut levels,
                &mut self.lower.clone(),
                cap,
                left,
                &mut best,
                &mut usage.tables(),
            )?;
            if let Some((value, x)) = best {
                return Ok(extremum(p, value, &x));
            }
            usage.excluded_through = Some(cap.to_string());
            cap = cap.checked_mul(2).ok_or(OVERFLOW)?;
        }
    }

    fn join(
        &self,
        levels: &mut [Level],
        x: &mut [i128],
        cap: i128,
        left: &mut usize,
        best: &mut Option<(i128, Vec<i128>)>,
        tables: &mut crate::goal::resources::Tables<'_>,
    ) -> Result<()> {
        let Some((level, tail)) = levels.split_first_mut() else {
            // The target occurs only as a common upper bound. This is
            // therefore its least feasible value for this entire tuple.
            let value = self
                .axes
                .iter()
                .fold(self.lower[self.target], |v, &j| v.max(x[j]));
            if best.as_ref().is_none_or(|(v, _)| value < *v) {
                x[self.target] = value;
                *best = Some((value, x.to_vec()));
            }
            return Ok(());
        };
        let y = level.rule.output;
        if level.fresh.is_empty() {
            if let Some(value) = level.test(x, self.lower[y], left)? {
                x[y] = value;
                self.join(tail, x, cap, left, best, tables)?;
            }
            return Ok(());
        }
        let key: Vec<_> = level.fixed.iter().map(|&j| x[j]).collect();
        if !level.table.contains_key(&key) {
            tables.reserve(size_of::<(Vec<i128>, Vec<i128>)>() + size_of_val(key.as_slice()))?;
            let mut rows = vec![];
            for &j in &level.fresh {
                x[j] = self.lower[j]
            }
            loop {
                if let Some(value) = level.test(x, self.lower[y], left)? {
                    tables.reserve((level.fresh.len() + 1) * size_of::<i128>())?;
                    rows.extend(level.fresh.iter().map(|&j| x[j]));
                    rows.push(value);
                }
                let mut carry = true;
                for &j in &level.fresh {
                    if x[j] < cap {
                        x[j] += 1;
                        carry = false;
                        break;
                    }
                    x[j] = self.lower[j];
                }
                if carry {
                    break;
                }
            }
            level.table.insert(key.clone(), rows);
        }
        for row in level.table[&key].chunks_exact(level.fresh.len() + 1) {
            *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
            for (&j, &value) in level.fresh.iter().zip(row) {
                x[j] = value
            }
            x[y] = row[level.fresh.len()];
            self.join(tail, x, cap, left, best, tables)?;
        }
        Ok(())
    }
}

struct Level<'a> {
    rule: &'a Rule,
    fixed: Vec<usize>,
    fresh: Vec<usize>,
    table: HashMap<Vec<i128>, Vec<i128>>,
    out: Vec<i128>,
}

impl Level<'_> {
    fn test(&mut self, x: &[i128], min: i128, left: &mut usize) -> Result<Option<i128>> {
        *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
        evaluate(&self.rule.program, x, &mut self.out)?;
        let n = *self.out.last().unwrap();
        let c = self.rule.coefficient;
        if n < 0 || n % c != 0 {
            return Ok(None);
        }
        let n = n / c;
        let y = match self.rule.power {
            1 => n,
            2 => n.isqrt(),
            k => n.nth_root(k),
        };
        Ok((y >= min && y.checked_pow(self.rule.power) == Some(n)).then_some(y))
    }
}

// A positive sum of independent monomials equal to a target monomial
// implies finite boxes without any explicit coordinate bounds.
type Term = (usize, i128, u32);

impl Graph {
    fn sum_split(&self, lhs: Id, rhs: Id, t: usize) -> Option<Vec<Term>> {
        let target = self.monomial(rhs)?;
        if target.0 != t || self.domains.len() > 17 {
            return None;
        }
        let mut terms = vec![target];
        let mut stack = vec![lhs];
        while let Some(id) = stack.pop() {
            if let Node::Binary('+', a, b) = self.nodes[id] {
                if stack.len() >= self.domains.len() {
                    return None;
                }
                stack.extend([b, a]);
                continue;
            }
            let (j, c, k) = self.monomial(id)?;
            // For x>t, c*x^k exceeds the entire RHS, including at t=0.
            if c < target.1 || k < target.2 || terms.iter().any(|&(i, _, _)| i == j) {
                return None;
            }
            terms.push((j, c, k));
        }
        (terms.len() == self.domains.len() && terms.len() >= 3).then_some(terms)
    }
}

fn term(x: i128, (_, c, k): Term) -> Result<i128> {
    x.checked_pow(k)
        .and_then(|v| v.checked_mul(c))
        .ok_or_else(|| OVERFLOW.into())
}

// Stream a Cartesian product in increasing coordinate order. The callback
// can stop at the first exact match for a fixed target value.
fn sums(
    terms: &[Term],
    lo: &[i128],
    cap: i128,
    x: &mut [i128],
    sum: i128,
    left: &mut usize,
    f: &mut impl FnMut(i128, &mut [i128]) -> Result<bool>,
) -> Result<bool> {
    let Some((&item, rest)) = terms.split_first() else {
        *left = left.checked_sub(1).ok_or(EXHAUSTED)?;
        return f(sum, x);
    };
    let i = item.0;
    for v in lo[i]..=cap {
        x[i] = v;
        let s = sum.checked_add(term(v, item)?).ok_or(OVERFLOW)?;
        if sums(rest, lo, cap, x, s, left, f)? {
            return Ok(true);
        }
    }
    Ok(false)
}

#[path = "goal_power_windows.rs"]
mod windows;

impl Search {
    fn meet(
        &self,
        p: &Problem,
        left: &mut usize,
        usage: &mut crate::goal::ResourceUsage,
    ) -> Result<Answer> {
        let split = windows::Split::new(&self.terms, &self.lower);
        let mut first = *self.lower.iter().max().unwrap();
        let mut cap = first.max(1);
        loop {
            let hit = if let Some(plan) = &split {
                plan.search(first, cap, left, usage)?.map(|row| {
                    let mut x = self.lower.clone();
                    for (&(i, _, _), v) in self.terms.iter().zip(row) {
                        x[i] = v;
                    }
                    x
                })
            } else {
                self.direct_box(first, cap, left, usage)?
            };
            if let Some(x) = hit {
                return Ok(extremum(p, x[self.target], &x));
            }
            first = cap.checked_add(1).ok_or(OVERFLOW)?;
            usage.excluded_through = Some(cap.to_string());
            cap = cap.checked_mul(2).ok_or(OVERFLOW)?;
        }
    }

    fn direct_box(
        &self,
        first: i128,
        cap: i128,
        left: &mut usize,
        usage: &mut crate::goal::ResourceUsage,
    ) -> Result<Option<Vec<i128>>> {
        let (target, inputs) = self.terms.split_first().unwrap();
        let (a, b) = inputs.split_at(inputs.len().div_ceil(2));
        let mut x = self.lower.clone();
        let mut table = HashMap::new();
        let mut tables = usage.tables();
        // The product order uniquely identifies a prefix. Keep one ordinal
        // per distinct sum and reconstruct its coordinates only on a hit.
        let mut ordinal = 0usize;
        sums(a, &self.lower, cap, &mut x, 0, left, &mut |sum, _| {
            if let std::collections::hash_map::Entry::Vacant(slot) = table.entry(sum) {
                tables.reserve(size_of::<(i128, usize)>())?;
                slot.insert(ordinal);
            }
            ordinal += 1;
            Ok(false)
        })?;
        for t in first..=cap {
            let rhs = term(t, *target)?;
            x[self.target] = t;
            if sums(b, &self.lower, t, &mut x, 0, left, &mut |s, row| {
                let Some(&index) = table.get(&(rhs - s)) else {
                    return Ok(false);
                };
                let mut k = index as u128;
                for &(j, _, _) in a.iter().rev() {
                    let width = (cap - self.lower[j]) as u128 + 1;
                    row[j] = self.lower[j] + (k % width) as i128;
                    k /= width;
                }
                Ok(true)
            })? {
                return Ok(Some(x));
            }
        }
        Ok(None)
    }
}
