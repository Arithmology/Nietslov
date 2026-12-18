//! How does forgetting one difference constrain every other difference?
//! A record is any function of the current action effect that updates
//! deterministically. This includes the constant record.
use super::{blindspots, charge, merge, validate_tables, System};
use crate::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Necessity {
    /// One shortest word per effect, starting with the empty word.
    pub words: Vec<Vec<usize>>,
    /// Appending one action to each effect.
    pub next: System,
    /// All unordered pairs of different effects, in lexicographic order.
    pub pairs: Vec<Difference>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Difference {
    pub pair: [usize; 2],
    /// Index of a shortest common continuation making the effects identical.
    pub erase: Option<usize>,
    /// Finest deterministic record that gives this pair the same value.
    pub if_equal: Vec<usize>,
    /// Every such record is constant, including at the empty word.
    pub forces_constant: bool,
}

fn pairs(n: usize) -> impl Iterator<Item = [usize; 2]> {
    (0..n).flat_map(move |i| (i + 1..n).map(move |j| [i, j]))
}

// Right multiplication by every possible suffix. A suffix's last
// step costs one lookup per row, regardless of its length.
pub(super) fn products(next: &System, budget: &mut usize) -> Option<(Vec<Vec<usize>>, System)> {
    let n = next.len();
    charge(budget, n.checked_mul(n.checked_add(next[0].len())?)?)?;
    let mut rows: System = (0..n).map(|i| vec![i]).collect();
    let mut words = vec![vec![]];
    for (p, edges) in next.iter().enumerate() {
        for (a, &q) in edges.iter().enumerate() {
            if q == words.len() {
                let mut w = words[p].clone();
                w.push(a);
                words.push(w);
                for r in &mut rows {
                    r.push(next[r[p]][a]);
                }
            }
        }
    }
    Some((words, rows))
}

fn derive(table: &System, budget: &mut usize) -> Option<Necessity> {
    let next = blindspots::effect_graph(table, budget)?;
    let n = next.len();
    let (words, product) = products(&next, budget)?;
    let identity: Vec<_> = (0..n).collect();
    let actions: System = (0..table[0].len())
        .map(|a| next.iter().map(|row| row[a]).collect())
        .collect();
    let cost = n.checked_mul(actions.len().checked_add(2)?)?;
    // A nonconstant record can ignore i vs j iff this least stable
    // identification still leaves more than one class. The classes
    // themselves then supply a record witnessing the possibility.
    let mut differences = vec![];
    for pair @ [i, j] in pairs(n) {
        charge(budget, cost)?;
        let if_equal = merge(&actions, &identity, i, j);
        differences.push(Difference {
            pair,
            erase: product[i].iter().zip(&product[j]).position(|(x, y)| x == y),
            forces_constant: if_equal.iter().all(|&x| x == 0),
            if_equal,
        });
    }
    Some(Necessity {
        words,
        next,
        pairs: differences,
    })
}

/// No outputs, probes or protected distinctions. None means insufficient work.
pub fn necessity(table: &System, mut budget: usize) -> Result<Option<Necessity>> {
    validate_tables(std::slice::from_ref(table))?;
    Ok(derive(table, &mut budget))
}

impl Necessity {
    /// Check words and closure directly on the original table. Verify
    /// necessity by connecting suffix images, independently of merge().
    pub fn check(&self, table: &System, mut budget: usize) -> Result<Option<bool>> {
        validate_tables(std::slice::from_ref(table))?;
        Ok(self.verify(table, &mut budget))
    }

    fn verify(&self, table: &System, budget: &mut usize) -> Option<bool> {
        let n = self.words.len();
        let k = table[0].len();
        if n == 0
            || !self.words[0].is_empty()
            || self.next.len() != n
            || self.pairs.len() != n.checked_mul(n - 1)? / 2
        {
            return Some(false);
        }
        charge(budget, n.checked_mul(table.len())?.checked_mul(k)?)?;
        // BFS discovery order certifies reachability and shortest words.
        let mut effects = vec![(0..table.len()).collect::<Vec<_>>()];
        for (i, row) in self.next.iter().enumerate() {
            if row.len() != k || i >= effects.len() {
                return Some(false);
            }
            for (a, &j) in row.iter().enumerate() {
                if j >= n || j > effects.len() {
                    return Some(false);
                }
                let image = effects[i].iter().map(|&x| table[x][a]);
                if j == effects.len() {
                    if self.words[j].split_last() != Some((&a, &self.words[i][..])) {
                        return Some(false);
                    }
                    effects.push(image.collect());
                } else if image.ne(effects[j].iter().copied()) {
                    return Some(false);
                }
            }
        }
        // Compose raw transformations instead of following the parent paths.
        let lookup: HashMap<_, _> = effects
            .iter()
            .enumerate()
            .map(|(i, f)| (f.as_slice(), i))
            .collect();
        if lookup.len() != n {
            return Some(false);
        }
        charge(budget, n.checked_mul(n)?.checked_mul(table.len())?)?;
        let mut product = vec![vec![0; n]; n];
        let mut fg = Vec::with_capacity(table.len());
        for (i, f) in effects.iter().enumerate() {
            for (j, g) in effects.iter().enumerate() {
                fg.clear();
                fg.extend(f.iter().map(|&x| g[x]));
                product[i][j] = lookup[fg.as_slice()];
            }
        }
        let mut edges = vec![vec![]; n];
        let mut labels = vec![usize::MAX; n];
        let mut stack = Vec::with_capacity(n);
        for (pair @ [i, j], claim) in pairs(n).zip(&self.pairs) {
            charge(budget, n.checked_mul(3)?)?;
            edges.iter_mut().for_each(Vec::clear);
            let mut erase = None;
            for (s, (&x, &y)) in product[i].iter().zip(&product[j]).enumerate() {
                if x == y {
                    erase.get_or_insert(s);
                } else {
                    edges[x].push(y);
                    edges[y].push(x);
                }
            }
            labels.fill(usize::MAX);
            let mut count = 0;
            for x in 0..n {
                if labels[x] != usize::MAX {
                    continue;
                }
                stack.push(x);
                labels[x] = count;
                while let Some(u) = stack.pop() {
                    for &v in &edges[u] {
                        if labels[v] == usize::MAX {
                            labels[v] = count;
                            stack.push(v);
                        }
                    }
                }
                count += 1;
            }
            if claim.pair != pair
                || claim.erase != erase
                || claim.if_equal != labels
                || claim.forces_constant != (count == 1)
            {
                return Some(false);
            }
        }
        Some(true)
    }
}
