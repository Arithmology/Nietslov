//! Compile equations between sums of products into implications.
//! An exactly-one selector makes a sum a Boolean lookup. Each term
//! on one side implies the selected entry on the other, in both directions.
use super::{Answer, Domain, Graph, Node, ResourceUsage, Result, EXHAUSTED};
use crate::goal::bits;

type Set = u128;
type Rule = (Set, Set);
const LIMIT: usize = 262_144;
pub(super) struct Choices {
    groups: Vec<Set>,
    index: Vec<Vec<Rule>>,
    work: usize,
}

fn lookup(groups: &[Set], terms: &[(usize, usize)]) -> Option<Vec<(Set, Set)>> {
    let &(a, b) = terms.first()?;
    'test: for group in [groups[a], groups[b]] {
        let mut row = [0; 128];
        for &(x, y) in terms {
            let (selector, value) = match (group >> x & 1, group >> y & 1) {
                (1, 1) if x != y => continue, // mutually exclusive
                (1, _) => (x, y),
                (_, 1) => (y, x),
                _ => continue 'test,
            };
            if row[selector] != 0 {
                continue 'test;
            }
            row[selector] = 1 << value;
        }
        return Some(bits(group).map(|i| (1 << i, row[i])).collect());
    }
    None
}

impl Choices {
    pub(super) fn compile(g: &Graph) -> Option<Self> {
        let n = g.domains.len();
        if n > 128
            || !g
                .domains
                .iter()
                .all(|d| matches!(d,Domain::Finite(v)if matches!(&v[..],[0,1]|[1,0])))
        {
            return None;
        }
        let mut groups = vec![0; n];
        let mut equations = vec![];
        let mut room = LIMIT;
        for &(a, op, b) in &g.rows {
            if op != "=" {
                return None;
            }
            let sum = match (&g.nodes[a], &g.nodes[b]) {
                (Node::Num(1), _) => b,
                (_, Node::Num(1)) => a,
                _ => {
                    equations.push((a, b));
                    continue;
                }
            };
            let mut s = 0;
            for id in g.split(sum, '+', &mut room).ok()? {
                let Node::Var(i) = g.nodes[id] else {
                    return None;
                };
                if s & (1 << i) != 0 {
                    return None;
                }
                s |= 1 << i;
            }
            for i in bits(s) {
                if groups[i] != 0 && groups[i] != s {
                    return None;
                }
                groups[i] = s;
            }
        }
        if groups.contains(&0) || equations.is_empty() {
            return None;
        }
        let mut index = vec![vec![]; n];
        for (u, v) in equations {
            let mut read = |id| {
                g.split(id, '+', &mut room)
                    .ok()?
                    .into_iter()
                    .map(|t| {
                        let Node::Binary('*', a, b) = g.nodes[t] else {
                            return None;
                        };
                        let (Node::Var(i), Node::Var(j)) = (&g.nodes[a], &g.nodes[b]) else {
                            return None;
                        };
                        Some((*i, *j))
                    })
                    .collect::<Option<Vec<_>>>()
            };
            let (x, y) = (read(u)?, read(v)?);
            for (terms, other) in [(&x, &y), (&y, &x)] {
                let row = lookup(&groups, other)?;
                room = room.checked_sub(terms.len() * row.len())?;
                for &(a, b) in terms {
                    for &(selector, then) in &row {
                        let pre = (1 << a) | (1 << b) | selector;
                        if pre & then != 0 || bits(pre).any(|i| (groups[i] & pre).count_ones() > 1)
                        {
                            continue;
                        }
                        for i in bits(pre) {
                            room = room.checked_sub(1)?;
                            index[i].push((pre, then));
                        }
                    }
                }
            }
        }
        Some(Self {
            groups,
            index,
            work: LIMIT - room,
        })
    }

    pub(super) fn count(&self, left: &mut usize, usage: &mut ResourceUsage) -> Result<Answer> {
        let len: usize = self.index.iter().map(Vec::len).sum();
        usage.table(self.groups.len() * size_of::<Set>() + len * size_of::<Rule>())?;
        *left = left.checked_sub(self.work).ok_or(EXHAUSTED)?;
        let all = self.groups.iter().fold(0, |s, g| s | g);
        let count = self.search(0, all, left)?;
        Ok(Answer::Count {
            count: count.to_string(),
        })
    }

    fn search(&self, selected: Set, free: Set, left: &mut usize) -> Result<u128> {
        if free == 0 {
            return Ok(1);
        }
        let group = self.groups[free.trailing_zeros() as usize];
        let mut count = 0;
        'choice: for i in bits(group) {
            let mut queue = 1 << i;
            let mut found = selected | queue;
            let mut rest = free ^ group;
            while queue != 0 {
                let j = queue.trailing_zeros() as usize;
                queue &= queue - 1;
                let rules = &self.index[j];
                *left = left.checked_sub(1 + rules.len()).ok_or(EXHAUSTED)?;
                for &(pre, then) in rules {
                    if pre & found != pre || then & found != 0 {
                        continue;
                    }
                    // Zero denotes a selector with no matching term.
                    if then & rest == 0 {
                        continue 'choice;
                    }
                    found |= then;
                    queue |= then;
                    rest ^= self.groups[then.trailing_zeros() as usize];
                }
            }
            // Disjoint partitions of <=128 variables have fewer than
            // 2^128 choices, including the assignments discarded above.
            count += self.search(found, rest, left)?;
        }
        Ok(count)
    }
}
