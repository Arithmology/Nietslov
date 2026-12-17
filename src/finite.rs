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

#[derive(serde::Deserialize)]
pub struct Machine<T> {
    pub start: usize,
    pub next: Vec<Vec<usize>>,
    pub out: Vec<T>,
}
impl<T> Machine<T> {
    fn alphabet(&self) -> Result<usize> {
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
    let start = (left.start, right.start);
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
            return Ok(Some(word));
        }
        for (symbol, (&a, &b)) in left.next[x].iter().zip(&right.next[y]).enumerate() {
            parents.entry((a, b)).or_insert_with(|| {
                queue.push_back((a, b));
                Some(((x, y), symbol))
            });
        }
    }
    Ok(None)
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
    let mut cols = vec![Vec::new(); n];
    for (i, row) in rows.iter().enumerate() {
        for (j, w) in row.iter().enumerate() {
            if !w.is_zero() {
                cols[j].push((i, w));
            }
        }
    }
    let mut results = vec![];
    let mut stack = vec![Branch {
        rest: (0..n).collect(),
        need: lower.to_vec(),
        room: upper.to_vec(),
        chosen: vec![],
    }];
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
                if !rows[i][j].is_zero() {
                    sum += &rows[i][j];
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
            branch.chosen.sort_unstable();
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
    results.sort_unstable();
    Ok(results)
}
