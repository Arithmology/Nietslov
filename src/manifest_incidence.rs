//! Incidence rows. Each site belongs to ordered lines. Each choice
//! contributes once to every requirement it meets.
use super::*;

fn sum(items: impl IntoIterator<Item = String>) -> String {
    items.into_iter().collect::<Vec<_>>().join("+")
}

fn array((r, c): (usize, usize), to: Domain, sampling: Option<Sampling>) -> Declaration {
    let mut d = scalars(&[], "integer", false);
    d.unknowns.insert(
        "x".into(),
        Unknown::Object(Object::Function {
            from: Axes::Several(vec![format!("1..{r}"), format!("1..{c}")]),
            to,
            sampling,
        }),
    );
    d
}

fn lines((r, c): (usize, usize)) -> Vec<Vec<String>> {
    let cell = |i, j| format!("x({i},{j})");
    (1..=r)
        .map(|i| (1..=c).map(|j| cell(i, j)).collect())
        .chain((1..=c).map(|j| (1..=r).map(|i| cell(i, j)).collect()))
        .collect()
}

fn equal_lines(size: &str, body: &str) -> Option<Declaration> {
    let (r, c) = shape(size)?;
    let (lo, s) = body.split_once(" through ")?;
    let (hi, s) = s.split_once(" once, with all ")?;
    let (lo, hi) = (lo.parse::<i32>().ok()?, hi.parse::<i32>().ok()?);
    if i64::from(hi) - i64::from(lo) + 1 != (r * c) as i64 {
        return None;
    }
    let kind = s.strip_suffix(
        " having one common sum? Count rotations and reflections as distinct arrays",
    )?;
    let mut groups = lines((r, c));
    match kind {
        "rows and columns" => (),
        "rows, columns and both main diagonals" if r == c => {
            groups.push((1..=r).map(|i| format!("x({i},{i})")).collect());
            groups.push((1..=r).map(|i| format!("x({i},{})", r + 1 - i)).collect());
        }
        _ => return None,
    }
    let mut d = array(
        (r, c),
        Domain::Named(format!("{lo}..{hi}")),
        Some(Sampling::Draw),
    );
    // A chain keeps every line in at most two equalities.
    let sums = groups.into_iter().map(sum).collect::<Vec<_>>();
    d.constraints.extend(
        sums.windows(2)
            .map(|p| Constraint::Formula(format!("{}={}", p[0], p[1]))),
    );
    Some(d)
}

fn prefixes(size: &str, body: &str) -> Option<Declaration> {
    let (r, c) = shape(size)?;
    let (entries, s) = body.split_once(" have every row sum and column sum equal to ")?;
    let (total, s) = s.split_once(
        " and every initial partial sum in each row (from the left) and column (from the top) in {",
    )?;
    let total = total.parse::<i32>().ok()?;
    let Domain::Values(allowed) = sampling::set(s.strip_suffix("}? Count labeled arrays")?)? else {
        return None;
    };
    let (lo, hi) = (*allowed.first()?, *allowed.last()?);
    if hi - lo + 1 != allowed.len() as i64 || !(lo..=hi).contains(&i64::from(total)) {
        return None;
    }
    // A strict prefix uses two inequalities. Do not construct more
    // summands than could fit even with one byte per name and separator.
    if r * c * (r + c - 2) * 2 > MAX_BYTES {
        return None;
    }
    let mut d = array((r, c), sampling::set(entries)?, None);
    for line in lines((r, c)) {
        for i in 1..line.len() {
            let partial = line[..i].join("+");
            for bound in [format!("{partial}>={lo}"), format!("{partial}<={hi}")] {
                d.constraints.push(Constraint::Formula(bound));
            }
        }
        d.constraints
            .push(Constraint::Formula(format!("{}={total}", line.join("+"))));
    }
    Some(d)
}

fn intersections(s: &str) -> Option<Declaration> {
    let (size, condition) = s.split_once(" binary matrix if no two ")?;
    let (r, c) = shape(size)?;
    let mut d = array((r, c), Domain::Named("0..1".into()), None);
    let (n, m, term) = match condition {
        "rows have ones in the same two columns" => (r, c, "x(i,k)*x(j,k)"),
        "columns have ones in the same two rows" => (c, r, "x(k,i)*x(k,j)"),
        _ => return None,
    };
    if n > 1 {
        d.constraints.push(Constraint::Each {
            forall: [
                ("i".into(), format!("1..{n}")),
                ("j".into(), format!("1..{n}")),
            ]
            .into(),
            filter: Some("i<j".into()),
            require: format!("sum(k in 1..{m}: {term})<=1"),
        });
    }
    d.goal = Goal::Maximum(format!("sum(i in 1..{r}, j in 1..{c}: x(i,j))"));
    Some(d)
}

// Assign one variable per allowed choice. A row is the list of choices
// incident to the corresponding site, team or object.
fn bits(len: usize) -> Option<Declaration> {
    if len == 0 {
        return None;
    }
    let mut d = scalars(&[], "integer", false);
    d.unknowns.insert(
        "x".into(),
        Unknown::Object(Object::Function {
            from: Axes::One(format!("1..{}", len)),
            to: Domain::Named("0..1".into()),
            sampling: None,
        }),
    );
    Some(d)
}

struct Choices {
    len: usize,
    rows: Vec<Vec<usize>>,
}
impl Choices {
    fn new(n: usize) -> Option<Self> {
        (1..=compile::VALUES).contains(&n).then(|| Self {
            len: 0,
            rows: vec![vec![]; n],
        })
    }
    fn add(&mut self, rows: &[usize]) -> Option<()> {
        if self.len >= compile::AXES {
            return None;
        }
        self.len += 1;
        for &r in rows {
            self.rows.get_mut(r)?.push(self.len);
        }
        Some(())
    }
    fn require(self, condition: impl Fn(usize) -> String) -> Option<Declaration> {
        let mut d = bits(self.len)?;
        for (i, row) in self.rows.iter().enumerate() {
            let op = condition(i);
            if op == "<=1" && row.len() <= 1 {
                continue;
            }
            if row.is_empty() {
                return None;
            }
            let expr = sum(row.iter().map(|k| format!("x({k})")));
            d.constraints
                .push(Constraint::Formula(format!("{expr}{op}")));
        }
        Some(d)
    }
}

fn tiles(body: &str) -> Option<Declaration> {
    let size = body.strip_suffix(
        " grid of unit cells using horizontal or vertical dominoes, without overlap or gaps",
    )?;
    let (r, c) = shape(size)?;
    let mut a = Choices::new(r * c)?;
    for i in 0..r * c {
        if i % c + 1 < c {
            a.add(&[i, i + 1])?;
        }
        if i + c < r * c {
            a.add(&[i, i + c])?;
        }
    }
    a.require(|_| "=1".into())
}

fn queens(body: &str) -> Option<Declaration> {
    let (size, s) = body.split_once(" chessboard place ")?;
    let (r, c) = shape(size)?;
    let count=number(s.strip_suffix(" indistinguishable queens so that none attack. How many placements are there, counting rotations and reflections separately")?)?;
    // Nonattacking pieces occupy distinct rows and columns. Equality
    // on the shorter axis follows precisely when that axis is full.
    if r.min(c) != count {
        return None;
    }
    let mut a = Choices::new(3 * (r + c) - 2)?;
    for i in 0..r {
        for j in 0..c {
            a.add(&[i, r + j, r + c + i + j, 2 * (r + c) - 1 + i + c - 1 - j])?;
        }
    }
    a.require(|i| {
        if i < r && r == count || (r..r + c).contains(&i) && c == count {
            "=1".into()
        } else {
            "<=1".into()
        }
    })
}

fn spacing(body: &str) -> Option<Declaration> {
    let (lo, s) = body.split_once(" to ")?;
    let hi=number(s.strip_suffix(" in a row. Exactly k terms must lie strictly between the two occurrences of k. How many rows are possible when reversal counts separately")?)?;
    let lo = number(lo)?;
    let n = hi.checked_sub(lo)?.checked_add(1)?;
    let mut a = Choices::new(3usize.checked_mul(n)?)?;
    for (i, k) in (lo..=hi).enumerate() {
        let step = k.checked_add(1)?;
        for j in 0..(2 * n).checked_sub(step)? {
            a.add(&[i, n + j, n + j + step])?;
        }
    }
    a.require(|_| "=1".into())
}

fn games(n: &str, s: &str) -> Option<Declaration> {
    let n = number(n)?;
    let wins = number(s.strip_suffix(" wins").or_else(|| s.strip_suffix(" win"))?)?;
    if n < 2 || n.saturating_mul(n - 1) > compile::AXES {
        return None;
    }
    let games = n * (n - 1) / 2;
    let mut a = Choices::new(games + n)?;
    let mut k = 0;
    for i in 0..n {
        for j in i + 1..n {
            a.add(&[k, games + i])?;
            a.add(&[k, games + j])?;
            k += 1;
        }
    }
    a.require(|id| {
        if id < games {
            "=1".into()
        } else {
            format!("={wins}")
        }
    })
}

// Iterate increasing k-tuples without expanding any powerset.
fn subsets(n: usize, k: usize, mut visit: impl FnMut(&[usize]) -> Option<()>) -> Option<()> {
    if k == 0 || k > n {
        return None;
    }
    let mut set = (0..k).collect::<Vec<_>>();
    loop {
        visit(&set)?;
        let Some(i) = (0..k).rev().find(|&i| set[i] < n - k + i) else {
            return Some(());
        };
        set[i] += 1;
        for j in i + 1..k {
            set[j] = set[j - 1] + 1;
        }
    }
}

fn colorings(colors: &str, s: &str) -> Option<Declaration> {
    let (a, b) = colors.split_once(" and ")?;
    if a.eq_ignore_ascii_case(b)
        || [a, b]
            .iter()
            .any(|id| id.is_empty() || !id.bytes().all(|c| c.is_ascii_alphabetic()))
    {
        return None;
    }
    let (n, s) = s.split_once(" labeled vertices have no monochromatic complete subgraph on ")?;
    let n = number(n)?;
    let k = number(s.strip_suffix(" vertices? The colors are distinguished")?)?;
    if k < 3 || k > n || n.saturating_mul(n - 1) / 2 > compile::AXES {
        return None;
    }
    let edge_count = n * (n - 1) / 2;
    let mut d = bits(edge_count)?;
    let edges = k * (k - 1) / 2;
    subsets(n, k, |set| {
        if d.constraints.len() >= compile::VALUES
            || (d.constraints.len() + 2) * edges * 2 > MAX_BYTES
        {
            return None;
        }
        // Number the edges by larger endpoint, then smaller endpoint.
        let mut terms = Vec::new();
        for (i, &v) in set.iter().enumerate() {
            for &u in &set[..i] {
                terms.push(format!("x({})", v * (v - 1) / 2 + u + 1));
            }
        }
        let total = terms.join("+");
        d.constraints
            .push(Constraint::Formula(format!("{total}>=1")));
        d.constraints
            .push(Constraint::Formula(format!("{total}<={}", edges - 1)));
        Some(())
    })?;
    Some(d)
}

fn family(s: &str) -> Option<Declaration> {
    let (kind, s) = s.split_once(" from a ")?;
    let (n, s) = s.split_once("-element set. Every pair of chosen ")?;
    let n = number(n)?;
    let k = match kind {
        "pairs" => 2,
        "triples" => 3,
        _ => number(kind.strip_suffix("-element subsets")?)?,
    };
    let singular = kind.strip_suffix('s')?;
    let ask=format!("{kind} must intersect and no element may be in every chosen {singular}. What is the largest possible family");
    if s != ask || n <= k || k < 2 || n > compile::AXES {
        return None;
    }
    let mut a = Choices::new(n)?;
    let mut members = vec![];
    subsets(n, k, |xs| {
        if (members.len() + 1) * k > compile::VALUES {
            return None;
        }
        a.add(xs)?;
        members.push(xs.to_vec());
        Some(())
    })?;
    let mut d = bits(a.len)?;
    // Disjoint members conflict. For each point, at least one selected
    // member has to omit it, so the common intersection is empty.
    for (i, x) in members.iter().enumerate() {
        for (j, y) in members[..i].iter().enumerate() {
            if !x.iter().any(|v| y.contains(v)) {
                if d.constraints.len() >= compile::VALUES {
                    return None;
                }
                d.constraints
                    .push(Constraint::Formula(format!("x({})+x({})<=1", i + 1, j + 1)));
            }
        }
    }
    for row in a.rows {
        let outside = sum((1..=a.len)
            .filter(|k| row.binary_search(k).is_err())
            .map(|k| format!("x({k})")));
        d.constraints
            .push(Constraint::Formula(format!("{outside}>=1")));
    }
    d.goal = Goal::Maximum(format!("sum(i in 1..{}: x(i))", a.len));
    Some(d)
}

pub(super) fn infer(s: &str) -> Option<Declaration> {
    if let Some(s) = prefix(s, &["how many "]) {
        if let Some((size, rest)) = s.split_once(" arrays use each of the integers ") {
            return equal_lines(size, rest);
        }
        if let Some((size, rest)) = s.split_once(" matrices with entries ") {
            return prefixes(size, rest);
        }
        if let Some((colors, rest)) = s.split_once(" edge colorings of the complete graph on ") {
            return colorings(colors, rest);
        }
        return tiles(s.strip_prefix("domino tilings cover a fixed ")?);
    }
    if let Some(s) = prefix(s, &["what is the maximum number of ones in a "]) {
        return intersections(s);
    }
    if let Some(s) = prefix(s, &["select "]) {
        return family(s);
    }
    if let Some(s) = prefix(s, &["on a labeled "]) {
        return queens(s);
    }
    if let Some(s) = prefix(s, &["arrange two copies of each number from "]) {
        return spacing(s);
    }
    let (n,s)=s.split_once(" named teams play once per pair with no draws. How many assignments of wins give every team exactly ")?;
    games(n, s)
}
