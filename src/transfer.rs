//! Infer shared measurements and translations between finite action tables.
//! State identifiers and action columns are local to each table.
use crate::Result;
use indexmap::IndexMap;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

#[path = "blindspots.rs"]
mod blindspots;
pub use blindspots::{audit, Audit, Inspection, Probe, Verdict, Witness};

#[path = "spectrum.rs"]
pub mod spectrum;

#[path = "necessity.rs"]
mod necessity;
pub use necessity::{necessity, Difference, Necessity};

/// Rows are states, columns are actions, entries are destination states.
pub type System = Vec<Vec<usize>>;

/// Run both words from the same state and compare their endpoints.
pub type Test = [Vec<usize>; 2];

/// In the missing direction, no destination word realizes this action.
/// The rows are simultaneous images of all classes, in common coordinates.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Obstruction {
    pub action: usize,
    pub closed: Vec<Vec<usize>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
pub struct Link {
    pub left: usize,
    pub right: usize,
    /// The two measurements use the same class names.
    pub left_classes: Vec<usize>,
    pub right_classes: Vec<usize>,
    /// Equal answers must imply equal measured values on each side.
    pub left_tests: Vec<Test>,
    pub right_tests: Vec<Test>,
    /// One word of destination actions for each source action.
    pub forward: Option<Vec<Vec<usize>>>,
    pub backward: Option<Vec<Vec<usize>>>,
    pub obstruction: Option<Obstruction>,
}

#[derive(Debug, Serialize)]
pub struct Report {
    pub finished: bool,
    pub links: Vec<Link>,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Conflict {
    /// The proposed invariant fails to rule out the requested effect.
    InvalidObstruction { from: usize, action: usize },
    /// The proposed tests cannot tell these differently labelled states apart.
    Unreadable { system: usize, states: [usize; 2] },
    /// Equal readings give different next readings in the same system.
    Unstable {
        system: usize,
        states: [usize; 2],
        action: usize,
    },
    /// A word fails from one of the destination's raw states.
    Mismatch {
        from: usize,
        action: usize,
        start: usize,
        expected: usize,
        actual: usize,
    },
}

fn validate(tables: &[System]) -> Result<()> {
    if tables.len() < 2 {
        return Err("expected at least two systems".into());
    }
    validate_tables(tables)
}

fn validate_tables(tables: &[System]) -> Result<()> {
    if tables.is_empty() {
        return Err("expected at least one system".into());
    }
    for table in tables {
        let width = table.first().map_or(0, Vec::len);
        if width == 0
            || table
                .iter()
                .any(|r| r.len() != width || r.iter().any(|&v| v >= table.len()))
        {
            return Err(
                "expected a nonempty rectangular action table with local state indices".into(),
            );
        }
    }
    Ok(())
}

impl Link {
    /// Replay the experiments, translations and any obstruction on the
    /// original tables without repeating the search.
    pub fn check(&self, systems: &[System]) -> Result<std::result::Result<(), Conflict>> {
        validate(systems)?;
        if self.left == self.right
            || self.left >= systems.len()
            || self.right >= systems.len()
            || (self.forward.is_none() && self.backward.is_none())
        {
            return Err("expected two distinct systems and at least one translation".into());
        }
        if self.obstruction.is_some() != (self.forward.is_none() || self.backward.is_none()) {
            return Err("expected an obstruction exactly for a one-way link".into());
        }
        let k = self
            .left_classes
            .iter()
            .copied()
            .max()
            .and_then(|i| i.checked_add(1))
            .ok_or("invalid class indices")?;
        let sides = [
            (self.left, &self.left_classes, &self.forward),
            (self.right, &self.right_classes, &self.backward),
        ];
        let mut reps = [vec![], vec![]];
        for (i, &(s, labels, _)) in sides.iter().enumerate() {
            let t = &systems[s];
            if k < 2 || k > t.len() || labels.len() != t.len() || labels.iter().any(|&c| c >= k) {
                return Err("expected a nonconstant measurement for every state".into());
            }
            reps[i] = vec![usize::MAX; k];
            for (p, &c) in labels.iter().enumerate() {
                let q = reps[i][c];
                if q == usize::MAX {
                    reps[i][c] = p;
                } else if let Some(action) = t[q]
                    .iter()
                    .zip(&t[p])
                    .position(|(&x, &y)| labels[x] != labels[y])
                {
                    return Ok(Err(Conflict::Unstable {
                        system: s,
                        states: [q, p],
                        action,
                    }));
                }
            }
            if reps[i].contains(&usize::MAX) {
                return Err("both measurements must cover the same consecutive classes".into());
            }
            let tests = if i == 0 {
                &self.left_tests
            } else {
                &self.right_tests
            };
            if tests.iter().flatten().flatten().any(|&a| a >= t[0].len()) {
                return Err("test contains an unknown local action".into());
            }
            let mut seen = HashMap::new();
            for x in 0..t.len() {
                let signature: Vec<_> = tests.iter().map(|test| answer(t, x, test)).collect();
                let y = *seen.entry(signature).or_insert(x);
                if labels[x] != labels[y] {
                    return Ok(Err(Conflict::Unreadable {
                        system: s,
                        states: [y, x],
                    }));
                }
            }
        }
        for (i, &(from, source, words)) in sides.iter().enumerate() {
            let (to, target, _) = sides[1 - i];
            let Some(words) = words else {
                let Obstruction { action, closed } = self.obstruction.as_ref().unwrap();
                if *action >= systems[from][0].len()
                    || closed
                        .iter()
                        .any(|row| row.len() != k || row.iter().any(|&c| c >= k))
                {
                    return Err("invalid obstruction action or class indices".into());
                }
                let rows: HashSet<_> = closed.iter().collect();
                let wanted: Vec<_> = reps[i]
                    .iter()
                    .map(|&x| source[systems[from][x][*action]])
                    .collect();
                // Every word starts at the identity and stays inside these rows.
                if !rows.contains(&(0..k).collect::<Vec<_>>())
                    || rows.contains(&wanted)
                    || closed.iter().any(|row| {
                        (0..systems[to][0].len()).any(|a| {
                            let next: Vec<_> = row
                                .iter()
                                .map(|&c| target[systems[to][reps[1 - i][c]][a]])
                                .collect();
                            !rows.contains(&next)
                        })
                    })
                {
                    return Ok(Err(Conflict::InvalidObstruction {
                        from,
                        action: *action,
                    }));
                }
                continue;
            };
            if words.len() != systems[from][0].len()
                || words.iter().flatten().any(|&a| a >= systems[to][0].len())
            {
                return Err("expected one destination word per source action".into());
            }
            for (action, word) in words.iter().enumerate() {
                for (start, &c) in target.iter().enumerate() {
                    let end = word.iter().fold(start, |q, &a| systems[to][q][a]);
                    let expected = source[systems[from][reps[i][c]][action]];
                    let actual = target[end];
                    if expected != actual {
                        return Ok(Err(Conflict::Mismatch {
                            from,
                            action,
                            start,
                            expected,
                            actual,
                        }));
                    }
                }
            }
        }
        Ok(Ok(()))
    }
}

fn answer(table: &System, start: usize, test: &Test) -> bool {
    let end = |word: &[usize]| word.iter().fold(start, |x, &a| table[x][a]);
    end(&test[0]) == end(&test[1])
}

// Run common words from two possible starts. Until the first discrepancy
// their paired endpoints form a partial bijection, so at most n pairs
// are expanded. A collision on just one side supplies the experiment.
fn separate(table: &System, x: usize, y: usize, budget: &mut usize) -> Option<Option<Test>> {
    let n = table.len();
    charge(budget, n)?;
    let mut left = vec![None; n];
    let mut right = vec![None; n];
    left[x] = Some(0);
    right[y] = Some(0);
    let mut pairs = vec![(x, y)];
    let mut parents = vec![None];
    let mut i = 0;
    while i < pairs.len() {
        let (p, q) = pairs[i];
        charge(budget, table[p].len())?;
        for (a, (&u, &v)) in table[p].iter().zip(&table[q]).enumerate() {
            if left[u] != right[v] {
                let word = |mut at: usize| {
                    let mut w = vec![];
                    while let Some((prev, token)) = parents[at] {
                        w.push(token);
                        at = prev;
                    }
                    w.reverse();
                    w
                };
                let mut next = word(i);
                next.push(a);
                return Some(Some([word(left[u].or(right[v])?), next]));
            }
            if left[u].is_none() {
                left[u] = Some(pairs.len());
                right[v] = Some(pairs.len());
                parents.push(Some((i, a)));
                pairs.push((u, v));
            }
        }
        i += 1;
    }
    Some(None)
}

// Every successful test splits at least one class. If no pair of words
// separates two starts, prefixing the same action to both words shows
// their successors are inseparable too. The final classes are stable.
fn measure(table: &System, budget: &mut usize) -> Option<(Vec<usize>, Vec<Test>)> {
    let n = table.len();
    charge(budget, n)?;
    let mut labels = vec![0; n];
    let mut tests = vec![];
    for x in 1..n {
        while let Some(y) = labels[..x].iter().position(|&c| c == labels[x]) {
            let Some(test) = separate(table, x, y, budget)? else {
                break;
            };
            charge(budget, n.checked_mul(test[0].len() + test[1].len())?)?;
            let mut names = HashMap::new();
            for (p, c) in labels.iter_mut().enumerate() {
                let id = names.len();
                *c = *names.entry((*c, answer(table, p, &test))).or_insert(id);
            }
            tests.push(test);
        }
    }
    Some((labels, tests))
}

// Merge two classes, propagating each identification through every
// generator. The resulting partition is the least stable coarsening
// making that pair equal. Canonicalize on the original state order.
fn merge(actions: &[Vec<usize>], labels: &[usize], x: usize, y: usize) -> Vec<usize> {
    fn root(parent: &mut [usize], mut i: usize) -> usize {
        while parent[i] != i {
            parent[i] = parent[parent[i]];
            i = parent[i];
        }
        i
    }
    let k = actions[0].len();
    let mut parent: Vec<_> = (0..k).collect();
    let mut todo = vec![(x, y)];
    while let Some((a, b)) = todo.pop() {
        let (p, q) = (root(&mut parent, a), root(&mut parent, b));
        if p != q {
            parent[p] = q;
            todo.extend(actions.iter().map(|f| (f[p], f[q])));
        }
    }
    let mut names = vec![usize::MAX; k];
    let mut id = 0;
    labels
        .iter()
        .map(|&s| {
            let p = root(&mut parent, s);
            if names[p] == usize::MAX {
                names[p] = id;
                id += 1;
            }
            names[p]
        })
        .collect()
}

type Effects = IndexMap<Vec<usize>, Option<(usize, usize)>>;

struct View {
    system: usize,
    labels: Vec<usize>,
    actions: Vec<Vec<usize>>,
    effects: Effects,
}

fn charge(budget: &mut usize, cost: usize) -> Option<()> {
    *budget = budget.checked_sub(cost)?;
    Some(())
}

// Starting with intrinsic readings reaches every measurable stable partition. For
// any desired partition, merge only pairs equal in it. The forced
// identifications stay inside that partition, and each step reduces k.
fn views(
    table: &System,
    system: usize,
    labels: Vec<usize>,
    groups: &mut BTreeMap<usize, Vec<View>>,
    budget: &mut usize,
) -> Option<()> {
    let n = table.len();
    let mut queue = indexmap::IndexSet::from([labels]);
    let mut i = 0;
    while i < queue.len() {
        let labels = queue[i].clone();
        i += 1;
        let k = *labels.iter().max()? + 1;
        if k == 1 {
            continue;
        }
        let cost = k.checked_mul(table[0].len())?.checked_add(n)?;
        charge(budget, n.checked_mul(table[0].len())?)?;
        let mut actions = vec![vec![0; k]; table[0].len()];
        for (p, &c) in labels.iter().enumerate() {
            for (a, &q) in table[p].iter().enumerate() {
                actions[a][c] = labels[q];
            }
        }
        if k > 2 {
            for p in 0..k {
                for q in 0..p {
                    charge(budget, cost)?;
                    queue.insert(merge(&actions, &labels, p, q));
                }
            }
        }
        groups.entry(k).or_default().push(View {
            system,
            labels,
            actions,
            effects: Effects::new(),
        });
    }
    Some(())
}

impl View {
    // Breadth-first closure on effects, keeping one shortest word via
    // parent pointers. The identity corresponds to the empty word.
    fn prepare(&mut self, k: usize, budget: &mut usize) -> Option<()> {
        self.effects.insert((0..k).collect(), None);
        let mut i = 0;
        while i < self.effects.len() {
            for (a, f) in self.actions.iter().enumerate() {
                charge(budget, k)?;
                let next = self.effects.get_index(i)?.0.iter().map(|&x| f[x]).collect();
                self.effects.entry(next).or_insert(Some((i, a)));
            }
            i += 1;
        }
        Some(())
    }

    fn words(
        &self,
        indices: Option<Vec<usize>>,
        budget: &mut usize,
    ) -> Option<Option<Vec<Vec<usize>>>> {
        let Some(indices) = indices else {
            return Some(None);
        };
        let mut words = Vec::with_capacity(indices.len());
        for mut i in indices {
            let mut word = vec![];
            while let Some((p, a)) = self.effects[i] {
                charge(budget, 1)?;
                word.push(a);
                i = p;
            }
            word.reverse();
            words.push(word);
        }
        Some(Some(words))
    }
}

// Does every generator still have one possible translation on *all*
// currently assigned pairs? Failure prunes every extension of the map.
fn possible(src: &View, dst: &View, map: &[usize], budget: &mut usize) -> Option<bool> {
    let k = map.len();
    if src.effects.len() > dst.effects.len() {
        return Some(false);
    }
    for f in &src.actions {
        let mut found = false;
        for g in dst.effects.keys() {
            charge(budget, k)?;
            if map
                .iter()
                .enumerate()
                .all(|(i, &x)| x == k || map[f[i]] == k || g[x] == map[f[i]])
            {
                found = true;
                break;
            }
        }
        if !found {
            return Some(false);
        }
    }
    Some(true)
}

fn relabel(f: &[usize], map: &[usize], inverse: &[usize]) -> Vec<usize> {
    inverse.iter().map(|&x| map[f[x]]).collect()
}

// A complete alignment needs just one indexed lookup per action. Return
// the first missing action or the indices of all its translations.
fn translations(
    src: &View,
    dst: &View,
    map: &[usize],
    inverse: &[usize],
) -> std::result::Result<Vec<usize>, usize> {
    src.actions
        .iter()
        .enumerate()
        .map(|(i, f)| dst.effects.get_index_of(&relabel(f, map, inverse)).ok_or(i))
        .collect()
}

fn complete(
    a: &View,
    b: &View,
    map: &[usize],
    inv: &[usize],
    panels: &[Vec<Test>],
    budget: &mut usize,
    links: &mut Vec<Link>,
) -> Option<()> {
    let k = map.len();
    charge(budget, k.checked_mul(a.actions.len() + b.actions.len())?)?;
    let forward = translations(a, b, map, inv);
    let backward = translations(b, a, inv, map);
    if forward.is_err() && backward.is_err() {
        return Some(());
    }
    charge(budget, a.labels.len() + b.labels.len())?;
    for test in panels[a.system].iter().chain(&panels[b.system]) {
        charge(budget, test[0].len() + test[1].len())?;
    }
    let obstruction = if let Err(action) = backward {
        charge(budget, a.effects.len().checked_mul(k)?)?;
        Some(Obstruction {
            action,
            closed: a.effects.keys().cloned().collect(),
        })
    } else if let Err(action) = forward {
        charge(budget, b.effects.len().checked_mul(k)?)?;
        Some(Obstruction {
            action,
            closed: b
                .effects
                .keys()
                .map(|effect| relabel(effect, inv, map))
                .collect(),
        })
    } else {
        None
    };
    links.push(Link {
        left: a.system,
        right: b.system,
        left_classes: a.labels.clone(),
        left_tests: panels[a.system].clone(),
        right_tests: panels[b.system].clone(),
        right_classes: b.labels.iter().map(|&c| inv[c]).collect(),
        forward: b.words(forward.ok(), budget)?,
        backward: a.words(backward.ok(), budget)?,
        obstruction,
    });
    Some(())
}

fn compare(
    a: &View,
    b: &View,
    k: usize,
    panels: &[Vec<Test>],
    budget: &mut usize,
    links: &mut Vec<Link>,
) -> Option<()> {
    let mut map = vec![k; k];
    let mut inv = vec![k; k];
    let mut choices = vec![0; k];
    let mut directions = vec![(true, true)];
    loop {
        let i = directions.len() - 1;
        let (f, r) = directions[i];
        if i == k {
            complete(a, b, &map, &inv, panels, budget, links)?;
        } else if choices[i] < k {
            let j = choices[i];
            choices[i] += 1;
            if inv[j] != k {
                continue;
            }
            map[i] = j;
            inv[j] = i;
            let f = f && (i + 1 == k || possible(a, b, &map, budget)?);
            let r = r && (i + 1 == k || possible(b, a, &inv, budget)?);
            if f || r {
                directions.push((f, r));
            } else {
                map[i] = k;
                inv[j] = k;
            }
            continue;
        } else {
            choices[i] = 0;
        }
        if i == 0 {
            return Some(());
        }
        directions.pop();
        inv[map[i - 1]] = k;
        map[i - 1] = k;
    }
}

fn search(tables: &[System], mut budget: usize, links: &mut Vec<Link>) -> Option<()> {
    let mut groups = BTreeMap::new();
    let mut panels = vec![];
    for (i, t) in tables.iter().enumerate() {
        let (labels, tests) = measure(t, &mut budget)?;
        panels.push(tests);
        views(t, i, labels, &mut groups, &mut budget)?;
    }
    for (k, mut group) in groups.into_iter().rev() {
        if group[0].system == group.last()?.system {
            continue;
        }
        for view in &mut group {
            view.prepare(k, &mut budget)?;
        }
        for a in &group {
            let next = group.partition_point(|v| v.system <= a.system);
            for b in &group[next..] {
                compare(a, b, k, &panels, &mut budget, links)?;
            }
        }
    }
    Some(())
}

/// All nonconstant stable measurements readable by endpoint tests, up
/// to common renaming. Exhaustion retains only completed positive links.
pub fn discover(systems: &[System], budget: usize) -> Result<Report> {
    validate(systems)?;
    let mut links = vec![];
    let finished = search(systems, budget, &mut links).is_some();
    Ok(Report { finished, links })
}
