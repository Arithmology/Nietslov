//! Iterative search over finite state spaces.
use crate::{Nat, Result};
use num_traits::Zero;
use std::collections::{HashMap, VecDeque};

pub struct Reach {
    pub states: Vec<usize>,
    pub distances: Vec<usize>,
}
pub fn reachable(
    graph: &[Vec<usize>],
    starts: &[usize],
    allowed: Option<&[usize]>,
) -> Result<Reach> {
    let n = graph.len();
    let mut available = vec![allowed.is_none(); n];
    for &i in allowed.unwrap_or_default() {
        *available.get_mut(i).ok_or("unknown state in restriction")? = true;
    }
    if starts.iter().any(|&i| i >= n || !available[i]) {
        return Err("unknown or excluded start".into());
    }
    let mut queue = VecDeque::new();
    for &s in starts {
        if available[s] {
            available[s] = false;
            queue.push_back((s, 0));
        }
    }
    let mut result = Reach {
        states: vec![],
        distances: vec![],
    };
    while let Some((x, d)) = queue.pop_front() {
        result.states.push(x);
        result.distances.push(d);
        for &y in &graph[x] {
            if y >= n {
                return Err("unknown successor".into());
            }
            if available[y] {
                available[y] = false;
                queue.push_back((y, d + 1));
            }
        }
    }
    Ok(result)
}
pub fn cycles(successor: &[usize]) -> Result<Vec<Vec<usize>>> {
    let n = successor.len();
    let mut seen = vec![None; n];
    let mut result = Vec::new();
    let mut path = Vec::new();
    for start in 0..n {
        let mut x = start;
        path.clear();
        while seen[x].is_none() {
            seen[x] = Some((start, path.len()));
            path.push(x);
            x = successor[x];
            if x >= n {
                return Err("unknown successor".into());
            }
        }
        if let Some((root, k)) = seen[x] {
            if root == start {
                result.push(path[k..].to_vec());
            }
        }
    }
    Ok(result)
}

#[derive(Clone, serde::Deserialize, serde::Serialize)]
pub struct Machine<T> {
    pub start: usize,
    pub next: Vec<Vec<usize>>,
    pub out: Vec<T>,
}
impl<T> Machine<T> {
    pub(crate) fn alphabet(&self) -> Result<usize> {
        let n = self.out.len();
        if self.start >= n || self.next.len() != n {
            return Err("expected a valid start and one output per state".into());
        }
        let width = self.next[0].len();
        if self
            .next
            .iter()
            .any(|row| row.len() != width || row.iter().any(|&x| x >= n))
        {
            return Err("invalid transition table".into());
        }
        Ok(width)
    }
}
/// Breadth-first traversal of only the reachable pairs. An empty word is a witness.
pub fn distinguish<T: PartialEq>(
    left: &Machine<T>,
    right: &Machine<T>,
) -> Result<Option<Vec<usize>>> {
    if left.alphabet()? != right.alphabet()? {
        return Err("different alphabets".into());
    }
    Ok(separate(left, right, (left.start, right.start)))
}

// The caller has validated both machines and their shared alphabet.
pub(crate) fn separate<T: PartialEq>(
    left: &Machine<T>,
    right: &Machine<T>,
    start: (usize, usize),
) -> Option<Vec<usize>> {
    let mut parents = HashMap::from([(start, None)]);
    let mut queue = VecDeque::from([start]);
    while let Some((x, y)) = queue.pop_front() {
        if left.out[x] != right.out[y] {
            let mut word = vec![];
            let mut node = (x, y);
            while let Some((parent, symbol)) = parents[&node] {
                word.push(symbol);
                node = parent;
            }
            word.reverse();
            return Some(word);
        }
        for (symbol, (&a, &b)) in left.next[x].iter().zip(&right.next[y]).enumerate() {
            parents.entry((a, b)).or_insert_with(|| {
                queue.push_back((a, b));
                Some(((x, y), symbol))
            });
        }
    }
    None
}

#[derive(Clone)]
struct Branch {
    rest: Vec<usize>,
    need: Vec<Nat>,
    room: Vec<Nat>,
    chosen: Vec<usize>,
}

/// Enumerate binary supports satisfying inclusive componentwise bounds.
pub fn supports(
    rows: &[Vec<Nat>],
    lower: &[Nat],
    upper: Option<&[Nat]>,
) -> Result<Vec<Vec<usize>>> {
    let n = rows
        .first()
        .ok_or("expected at least one constraint")?
        .len();
    let upper = upper.unwrap_or(lower);
    if lower.len() != rows.len() || upper.len() != rows.len() {
        return Err("expected one bound per constraint".into());
    }
    if rows.iter().any(|r| r.len() != n) {
        return Err("inconsistent row widths".into());
    }
    // Factor the row/column incidence graph before branching. An isolated
    // column is a free bit. An isolated row can only attain the sum zero.
    let mut adjacent = vec![vec![]; n];
    let mut active = vec![vec![]; rows.len()];
    for (i, row) in rows.iter().enumerate() {
        if lower[i] > upper[i] {
            return Ok(vec![]);
        }
        for (j, w) in row.iter().enumerate() {
            if !w.is_zero() {
                adjacent[j].push(i);
                active[i].push(j);
            }
        }
        if active[i].is_empty() && !lower[i].is_zero() {
            return Ok(vec![]);
        }
    }
    let mut seen = vec![false; n];
    let mut factors = Vec::new();
    let mut cols = vec![vec![]; n];
    for start in 0..n {
        if seen[start] {
            continue;
        }
        seen[start] = true;
        let mut variables = vec![start];
        let mut constraints = Vec::new();
        let mut cursor = 0;
        while cursor < variables.len() {
            let j = variables[cursor];
            cursor += 1;
            for &i in &adjacent[j] {
                if active[i].is_empty() {
                    continue;
                }
                let local = constraints.len();
                constraints.push(i);
                for k in active[i].drain(..) {
                    cols[k].push((local, &rows[i][k]));
                    if !seen[k] {
                        seen[k] = true;
                        variables.push(k);
                    }
                }
            }
        }
        let solutions = if constraints.is_empty() {
            vec![vec![], vec![start]]
        } else {
            component(
                rows,
                &constraints,
                &cols,
                Branch {
                    rest: variables,
                    need: constraints.iter().map(|&i| lower[i].clone()).collect(),
                    room: constraints.iter().map(|&i| upper[i].clone()).collect(),
                    chosen: vec![],
                },
            )
        };
        if solutions.is_empty() {
            return Ok(vec![]);
        }
        factors.push(solutions);
    }
    // Materialize the product only after every component is feasible.
    let mut results = vec![vec![]];
    for choices in factors {
        if results.len() == 1 && results[0].is_empty() {
            results = choices;
            continue;
        }
        let mut next = Vec::new();
        for row in &results {
            for part in &choices {
                let mut merged = Vec::with_capacity(row.len() + part.len());
                merged.extend_from_slice(row);
                merged.extend_from_slice(part);
                next.push(merged);
            }
        }
        results = next;
    }
    for row in &mut results {
        row.sort_unstable();
    }
    results.sort_unstable();
    Ok(results)
}

fn component(
    rows: &[Vec<Nat>],
    constraints: &[usize],
    cols: &[Vec<(usize, &Nat)>],
    start: Branch,
) -> Vec<Vec<usize>> {
    let mut results = vec![];
    let mut stack = vec![start];
    'next: while let Some(mut branch) = stack.pop() {
        branch
            .rest
            .retain(|&j| cols[j].iter().all(|&(i, w)| branch.room[i] >= *w));
        let mut fewest = usize::MAX;
        let mut best = None;
        for (i, min) in branch.need.iter().enumerate() {
            if min.is_zero() {
                continue;
            }
            if branch.room[i] < *min {
                continue 'next;
            }
            let mut sum = Nat::zero();
            let mut count = 0;
            let mut first = None;
            for &j in &branch.rest {
                if !rows[constraints[i]][j].is_zero() {
                    sum += &rows[constraints[i]][j];
                    count += 1;
                    first.get_or_insert(j);
                }
            }
            if sum < *min {
                continue 'next;
            }
            if count < fewest {
                fewest = count;
                best = first;
            }
        }
        if branch.rest.is_empty() {
            results.push(branch.chosen);
            continue;
        }
        let j = best.unwrap_or(branch.rest[0]);
        branch.rest.retain(|&x| x != j);
        stack.push(branch.clone());
        for &(i, w) in &cols[j] {
            branch.room[i] -= w;
            branch.need[i] = if branch.need[i] > *w {
                &branch.need[i] - w
            } else {
                Nat::zero()
            };
        }
        branch.chosen.push(j);
        stack.push(branch);
    }
    results
}
