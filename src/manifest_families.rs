//! Incidence constraints on generated finite sets.
use super::*;

fn prime(n: usize) -> bool {
    n >= 2 && (2..).take_while(|i| i * i <= n).all(|i| n % i != 0)
}

fn triples(s: &str) -> Option<Declaration> {
    let (size, s) = s.split_once(' ')?;
    let (dim, s) = s.split_once("-tuples over the field of ")?;
    let order = s.strip_suffix(
        " elements containing no three distinct tuples with coordinatewise sum zero",
    )?;
    let (n, d, p) = (number(size)?, number(dim)?, number(order)?);
    if n > compile::AXES
        || n.saturating_mul(n) > 6 * compile::VALUES
        || d == 0
        || p > n
        || !prime(p)
        || p.checked_pow(d.try_into().ok()?)? != n
    {
        return None;
    }
    let mut dec = bits(n)?;
    // The base-p digits are coordinates. Each pair determines one
    // possible third tuple. Strict order excludes repetitions and ties.
    for a in 0..n {
        for b in a + 1..n {
            let mut c = 0;
            let mut place = 1;
            for _ in 0..d {
                c += place * ((2 * p - a / place % p - b / place % p) % p);
                place *= p;
            }
            if c > b {
                dec.constraints.push(Constraint::Formula(format!(
                    "x({})+x({})+x({})<=2",
                    a + 1,
                    b + 1,
                    c + 1
                )));
            }
        }
    }
    dec.goal = Goal::Maximum(format!("sum(i in 1..{n}: x(i))"));
    Some(dec)
}

fn connection(s: &str) -> Option<Declaration> {
    let (lo, s) = s.split_once(" through ")?;
    let (hi, s) = s.split_once(" join i<j when j-i is in {")?;
    let (diffs, s) = s.split_once('}')?;
    let Domain::Values(diffs) = sampling::set(diffs)? else {
        return None;
    };
    let (condition, s) = s.split_once(". Independently keep each edge with probability ")?;
    let target = if condition.is_empty() {
        None
    } else {
        Some(condition.strip_prefix(" or i+j=")?.parse::<i64>().ok()?)
    };
    let (weight, s) = s.split_once(". Find the probability that ")?;
    let (a, b) = s.strip_suffix(" remain connected")?.split_once(" and ")?;
    let (lo, hi, a, b) = (
        lo.parse::<i32>().ok()?,
        hi.parse::<i32>().ok()?,
        a.parse::<i32>().ok()?,
        b.parse::<i32>().ok()?,
    );
    if !matches!(weight, "one half" | "1/2")
        || !(lo..=hi).contains(&a)
        || !(lo..=hi).contains(&b)
        || a == b
    {
        return None;
    }
    let n = usize::try_from(hi.checked_sub(lo)?).ok()? + 1;
    let count = 1usize.checked_shl((n - 2).try_into().ok()?)?;
    if count > compile::VALUES {
        return None;
    }
    // Fix the two terminals on opposite sides. A path exists exactly
    // when at least one retained edge crosses each separating cut.
    let labels: Vec<_> = [a, b]
        .into_iter()
        .chain((lo..=hi).filter(|&v| v != a && v != b))
        .map(i64::from)
        .collect();
    let mut edges = vec![];
    for (i, &u) in labels.iter().enumerate() {
        for (j, &v) in labels[..i].iter().enumerate() {
            if diffs.binary_search(&(u - v).abs()).is_ok() || target == Some(u + v) {
                edges.push((i, j));
            }
        }
    }
    if count * edges.len() * 2 > MAX_BYTES {
        return None;
    }
    let mut dec = bits(edges.len())?;
    let mut tests = Vec::new();
    for x in 0..count {
        let mask = (x << 2) | 1;
        let cut = edge_sum(&edges, &|i, j| crosses(mask, i, j));
        if cut.is_empty() {
            return None;
        }
        tests.push(cut + ">0");
    }
    dec.goal = Goal::Probability(tests.join(" & "));
    Some(dec)
}

fn crosses(mask: usize, i: usize, j: usize) -> bool {
    ((mask >> i) ^ (mask >> j)) & 1 != 0
}
fn edge_sum(edges: &[(usize, usize)], include: &dyn Fn(usize, usize) -> bool) -> String {
    sum(edges
        .iter()
        .enumerate()
        .filter(|(_, &(i, j))| include(i, j))
        .map(|(e, _)| format!("x({})", e + 1)))
}

fn trees(s: &str) -> Option<Declaration> {
    let (lo, s) = s.split_once(" through ")?;
    let (hi, s) = s.split_once(". An edge is ")?;
    let (mark, s) = s.split_once(" when its endpoints differ by ")?;
    let (kind, s) = s.split_once(". Count its spanning trees with exactly ")?;
    let (k, s) = s.split_once(' ')?;
    let (color, s) = s.split_once(" edges and degree ")?;
    let (degree, vertex) = s.split_once(" at vertex ")?;
    let (lo, hi, vertex) = (
        lo.parse::<i32>().ok()?,
        hi.parse::<i32>().ok()?,
        vertex.parse::<i32>().ok()?,
    );
    if color != mark
        || mark.is_empty()
        || !mark.bytes().all(|c| c.is_ascii_alphabetic())
        || !(lo..=hi).contains(&vertex)
    {
        return None;
    }
    let selected: fn(usize) -> bool = match kind {
        "a prime number" => prime,
        "an odd number" => |v| v % 2 == 1,
        "an even number" => |v| v % 2 == 0,
        _ => return None,
    };
    let (k, degree) = (number(k)?, number(degree)?);
    let n = usize::try_from(hi.checked_sub(lo)?).ok()? + 1;
    let v = (vertex - lo) as usize;
    let cuts = 1usize.checked_shl((n - 1).try_into().ok()?)?;
    // Each edge occurs in half of the masks. Even the shortest
    // coordinate name x(1) needs four bytes per occurrence.
    if n < 3 || cuts > compile::VALUES || (cuts / 2) * n * (n - 1) / 2 * 4 > MAX_BYTES {
        return None;
    }
    let edges: Vec<_> = (0..n)
        .flat_map(|i| (i + 1..n).map(move |j| (i, j)))
        .collect();
    let mut dec = bits(edges.len())?;
    let mut require = |include: &dyn Fn(usize, usize) -> bool, op: String| {
        let terms = edge_sum(&edges, include);
        dec.constraints.push(Constraint::Formula(terms + &op));
    };
    // A connected graph on n vertices with n-1 edges is a tree.
    // Fix the final vertex outside each cut to identify complements.
    require(&|_, _| true, format!("={}", n - 1));
    for mask in 1..cuts {
        require(&|i, j| crosses(mask, i, j), ">0".into());
    }
    require(&|i, j| selected(j - i), format!("={k}"));
    require(&|i, j| i == v || j == v, format!("={degree}"));
    Some(dec)
}

type Cells = Vec<(i32, i32)>;

fn translate(mut cells: Cells) -> Cells {
    let left = cells.iter().map(|p| p.0).min().unwrap();
    let top = cells.iter().map(|p| p.1).min().unwrap();
    for p in &mut cells {
        p.0 -= left;
        p.1 -= top;
    }
    cells.sort_unstable();
    cells
}

// Grow all connected sets modulo translation. A nontrivial connected
// set can lose a leaf of a spanning tree and remain connected.
fn pieces(order: usize) -> std::collections::BTreeMap<Cells, Vec<Cells>> {
    use std::collections::{BTreeMap, BTreeSet};
    let mut shapes = BTreeSet::from([vec![(0, 0)]]);
    for _ in 1..order {
        let mut next = BTreeSet::new();
        for cells in shapes {
            for &(i, j) in &cells {
                for p in [(i + 1, j), (i - 1, j), (i, j - 1), (i, j + 1)] {
                    if !cells.contains(&p) {
                        let mut shape = cells.clone();
                        shape.push(p);
                        next.insert(translate(shape));
                    }
                }
            }
        }
        shapes = next;
    }
    // Each fixed orientation occurs once. The least transformed image
    // names its free piece, including mirror images.
    let mut groups = BTreeMap::<Cells, Vec<Cells>>::new();
    for cells in shapes {
        let mut key = cells.clone();
        let mut rot = cells.clone();
        for _ in 0..4 {
            key = key.min(translate(rot.iter().map(|&(i, j)| (-i, j)).collect()));
            rot = translate(rot.iter().map(|&(i, j)| (-j, i)).collect());
            key = key.min(rot.clone());
        }
        groups.entry(key).or_default().push(cells);
    }
    groups
}

fn board(s: &str) -> Option<Declaration> {
    let (qty, s) = s.split_once(" free ")?;
    let (name, s) = s.split_once(" to cover a fixed ")?;
    let (r,c)=shape(s.strip_suffix(" rectangle. Rotations and flips of pieces are allowed. How many tilings are there when the board is labeled")?)?;
    let order = match name {
        "monominoes" => 1,
        "dominoes" => 2,
        "trominoes" | "triominoes" => 3,
        "tetrominoes" => 4,
        "pentominoes" => 5,
        "hexominoes" => 6,
        _ => return None,
    };
    let qty = number(qty)?;
    if qty.checked_mul(order)? != r * c {
        return None;
    }
    let groups = pieces(order);
    if groups.len() != qty {
        return None;
    }
    let mut a = Choices::new(qty + r * c)?;
    for (piece, images) in groups.into_values().enumerate() {
        for cells in images {
            let h = cells.iter().map(|p| p.0 as usize).max()?;
            let w = cells.iter().map(|p| p.1 as usize).max()?;
            for i in 0..r.saturating_sub(h) {
                for j in 0..c.saturating_sub(w) {
                    let mut rows = vec![piece];
                    rows.extend(
                        cells
                            .iter()
                            .map(|&(u, v)| qty + (i + u as usize) * c + j + v as usize),
                    );
                    a.add(&rows)?;
                }
            }
        }
    }
    a.require(|_| "=1".into())
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    if let Some(s) = prefix(s, &["what is the largest subset of the "]) {
        return triples(s);
    }
    if let Some(s) = prefix(s, &["use one copy of each of the "]) {
        return board(s);
    }
    if let Some(s) = prefix(s, &["on vertices "]) {
        return connection(s);
    }
    trees(prefix(s, &["label the vertices of a complete graph "])?)
}
