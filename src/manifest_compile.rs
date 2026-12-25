//! Compile formal declarations to the native mathematical grammars.
use super::*;
#[path = "manifest_bindings.rs"]
mod bindings;
#[path = "manifest_design.rs"]
mod design;
#[path = "manifest_functionals.rs"]
mod functionals;
#[path = "manifest_identity.rs"]
mod identity;
#[path = "manifest_matrix.rs"]
mod matrix;
#[path = "manifest_permutations.rs"]
pub(super) mod permutations;
#[path = "manifest_power_series.rs"]
mod power_series;
#[path = "manifest_series.rs"]
mod series;
#[path = "manifest_vectors.rs"]
mod vectors;
use indexmap::IndexSet;
use std::collections::BTreeMap;

const LIMIT: &str = "manifest expansion limit";
const INDEX: &str = "expected an exact bounded integer index";
const DOMAIN: &str = "expected a nonempty integer domain";
pub(super) const VALUES: usize = 65536;
pub(super) const AXES: usize = 4096;
const TYPES: &[&str] = &[
    "real",
    "integer",
    "natural",
    "positive",
    "nonnegative",
    "positive_integer",
];
const FUNCTIONS: &[&str] = &[
    "sum", "product", "min", "max", "mean", "abs", "sqrt", "mod", "sumsq", "det", "gcd", "lcm",
    "total", "avg",
];

#[derive(Default)]
struct Compiler {
    definitions: Vec<String>,
    frequencies: BTreeMap<(String, i64), String>,
    share_entries: bool,
    positive: IndexSet<String>,
    interactions: bool,
    fold: bool,
    // The work that folded terms may still use.
    folding: usize,
    bits: IndexSet<String>,
    finite: bool,
    matrix_image: bool,
    matrix_equations: bool,
    symmetric: IndexSet<String>,
    matrices: Names<matrix::Grid>,
    auxiliary: Vec<(String, String)>,
    vectors: Names<(usize, usize)>,
    polynomials: Names<u8>,
    coefficients: Names<Vec<String>>,
    expansions: Names<(crate::polynomial::Terms, crate::Int)>,
    maps: Names<String>,
    numbers: Names<String>,
    domains: Names<String>,
    names: IndexSet<String>,
    indices: Names<i64>,
    sets: Names<Vec<i64>>,
    set_functions: IndexSet<String>,
    expressions: Names<BTreeMap<Vec<i64>, String>>,
    cells: Names<BTreeMap<Vec<i64>, String>>,
    used: IndexSet<String>,
    complete_sequence: Option<String>,
    visits: usize,
    predicates: usize,
    bytes: usize,
}

#[path = "manifest_bounds.rs"]
mod bounds;

fn comparison(s: &str) -> Option<(&str, &'static str, &str)> {
    // A quantified aggregate can contain comparisons in its own filter.
    let mut depth = 0usize;
    for (i, ch) in s.char_indices() {
        match ch {
            '(' => depth += 1,
            ')' => depth = depth.checked_sub(1)?,
            '<' | '>' | '!' | '=' if depth == 0 => {
                let (lhs, rest) = s.split_at(i);
                let op = ["<=", ">=", "!=", "=", "<", ">"]
                    .into_iter()
                    .find(|op| rest.starts_with(op))?;
                return Some((lhs, op, &rest[op.len()..]));
            }
            _ => {}
        }
    }
    None
}

fn name(s: &str) -> Result<()> {
    if s.len() > 24
        || !s.starts_with(|c: char| c.is_ascii_alphabetic())
        || !s.bytes().all(|c| c.is_ascii_alphanumeric() || c == b'_')
        || TYPES.contains(&s)
        || FUNCTIONS.contains(&s)
        || matches!(
            s,
            "find"
                | "rel"
                | "poly"
                | "let"
                | "seq"
                | "point"
                | "all"
                | "where"
                | "given"
                | "in"
                | "over"
                | "if"
                | "when"
                | "and"
                | "not"
                | "all_equal"
                | "all_different"
        )
    {
        return Err(format!("invalid or reserved name {s}"));
    }
    Ok(())
}

fn values(xs: &[i64]) -> Result<String> {
    if xs.is_empty() || xs.len() > VALUES {
        return Err(DOMAIN.into());
    }
    Ok(format!("{xs:?}"))
}

fn number(n: i64) -> String {
    if n < 0 {
        format!("({n})")
    } else {
        n.to_string()
    }
}

impl Compiler {
    fn charge(&mut self, n: usize) -> Result<()> {
        self.visits += 1;
        self.bytes += n;
        if self.visits > 524288 || self.bytes > 8 * MAX_BYTES {
            return Err(LIMIT.into());
        }
        Ok(())
    }

    fn integer(&self, s: &str, depth: usize) -> Result<i64> {
        let s = s.trim();
        if s.is_empty() || depth > 24 || s.len() > 512 {
            return Err(INDEX.into());
        }
        if let Some(n) = self.indices.get(s) {
            return Ok(*n);
        }
        if let Some(n) = self.numbers.get(s) {
            return n.parse().map_err(|_| INDEX.into());
        }
        if let Ok(n) = s.parse() {
            return Ok(n);
        }
        let next = |s| self.integer(s, depth + 1);
        for ops in ["+-", "*/%"] {
            let mut level = 0usize;
            for (i, c) in s.char_indices().rev() {
                match c {
                    ')' => level += 1,
                    '(' => level = level.checked_sub(1).ok_or(INDEX)?,
                    _ if level == 0
                        && ops.contains(c)
                        && i > 0
                        && !s[..i].trim_end().ends_with(['+', '-', '*', '/', '%']) =>
                    {
                        let (a, b) = (next(&s[..i])?, next(&s[i + 1..])?);
                        return match c {
                            '+' => a.checked_add(b),
                            '-' => a.checked_sub(b),
                            '*' => a.checked_mul(b),
                            '/' if a.checked_rem(b) == Some(0) => a.checked_div(b),
                            '%' if b > 0 => a.checked_rem_euclid(b),
                            _ => None,
                        }
                        .ok_or_else(|| INDEX.into());
                    }
                    _ => {}
                }
            }
            if level != 0 {
                return Err(INDEX.into());
            }
        }
        if let Some(x) = s.strip_prefix('(').and_then(|v| v.strip_suffix(')')) {
            return next(x);
        }
        if let Some(x) = s.strip_prefix('-') {
            return next(x)?.checked_neg().ok_or_else(|| INDEX.into());
        }
        if let Some((id, k)) = s.split_once('^') {
            if let Some(x) = self.indices.get(id.trim()) {
                let k = k.trim().parse::<u32>().map_err(|_| INDEX)?;
                return x.checked_pow(k).ok_or_else(|| INDEX.into());
            }
        }
        Err(format!("invalid integer index {s}"))
    }

    fn test(&self, s: &str) -> Result<bool> {
        for op in ["<=", ">=", "!=", "=", "<", ">"] {
            if let Some((a, b)) = s.split_once(op) {
                let (a, b) = (self.integer(a, 0)?, self.integer(b, 0)?);
                return Ok(match op {
                    "<=" => a <= b,
                    ">=" => a >= b,
                    "!=" => a != b,
                    "=" => a == b,
                    "<" => a < b,
                    _ => a > b,
                });
            }
        }
        Err("expected index comparison in where".into())
    }

    fn domain(&self, s: &str) -> Result<String> {
        if let Some(v) = self.domains.get(s) {
            return Ok(v.clone());
        }
        let (a, b) = s.split_once("..").ok_or(DOMAIN)?;
        let (a, b) = (self.integer(a, 0)?, self.integer(b, 0)?);
        if a > b {
            return Err(DOMAIN.into());
        }
        Ok(format!("{a}..{b}"))
    }

    fn axis(&self, s: &str) -> Result<Vec<i64>> {
        let domain = self.domain(s)?;
        if let Some((a, b)) = domain.split_once("..") {
            let (a, b) = (
                a.parse::<i64>().map_err(|_| DOMAIN)?,
                b.parse::<i64>().map_err(|_| DOMAIN)?,
            );
            if b.abs_diff(a) >= AXES as u64 {
                return Err(LIMIT.into());
            }
            return Ok((a..=b).collect());
        }
        let xs: Vec<i64> = serde_json::from_str(&domain).map_err(|_| DOMAIN)?;
        if xs.len() > AXES || xs.iter().collect::<IndexSet<_>>().len() != xs.len() {
            return Err("indices must be distinct and within the axis limit".into());
        }
        Ok(xs)
    }

    fn givens(&mut self, d: &Declaration) -> Result<()> {
        for id in d
            .given
            .keys()
            .chain(d.unknowns.keys())
            .chain(d.definitions.keys())
        {
            name(id)?;
            if !self.names.insert(id.clone()) {
                return Err(format!("duplicate name {id}"));
            }
        }
        for (id, g) in &d.given {
            let n = match g {
                Given::Integer(n) => n.to_string(),
                Given::Exact(s) if !s.contains("..") => {
                    if let Some((p, q)) = s.split_once('/') {
                        let p = p.parse::<i64>().map_err(|_| INDEX)?;
                        let q = q.parse::<i64>().map_err(|_| INDEX)?;
                        if q <= 0 {
                            return Err("expected positive denominator".into());
                        }
                        format!("{p}/{q}")
                    } else {
                        s.parse::<i64>().map_err(|_| INDEX)?.to_string()
                    }
                }
                _ => continue,
            };
            self.numbers.insert(id.clone(), n);
        }
        for (id, g) in &d.given {
            if !self.numbers.contains_key(id) {
                let v = match g {
                    Given::Map { .. } | Given::Matrix { .. } => continue,
                    Given::Values(xs) => values(xs)?,
                    Given::Exact(s) => self.domain(s)?,
                    _ => unreachable!(),
                };
                self.domains.insert(id.clone(), v);
            }
        }
        for (id, g) in &d.given {
            if let Given::Map { parameter, formula } = g {
                name(parameter)?;
                if parameter.len() != 1
                    || id.len() != 1
                    || parameter == id
                    || d.given.contains_key(parameter)
                {
                    return Err("unary functions require distinct single-letter names".into());
                }
                self.cells.insert(
                    parameter.clone(),
                    BTreeMap::from([(vec![], parameter.clone())]),
                );
                let body = self.expr(formula, 0)?;
                self.cells.shift_remove(parameter);
                self.used.clear();
                self.maps
                    .insert(id.clone(), format!("{id}({parameter})={body}"));
            }
        }
        Ok(())
    }

    fn bind(&self, id: &str) -> Result<()> {
        name(id)?;
        if self.names.contains(id) || self.indices.contains_key(id) || self.sets.contains_key(id) {
            return Err(format!("index would shadow {id}"));
        }
        Ok(())
    }

    fn declare(&mut self, d: &Declaration) -> Result<(Vec<String>, bool)> {
        let mut rows = vec![];
        let mut finite = None;
        let mut size = 0;
        let mut fresh = 0;
        let expand = d
            .unknowns
            .values()
            .any(|u| matches!(u, Unknown::Object(Object::Polynomial { .. })))
            && functionals::needed(d);
        // An unrestricted image proves coverage in characteristic zero
        // and gives a rational witness for each resulting value.
        let rational_image = matches!(d.goal, Goal::Image(_))
            && d.unknowns
                .values()
                .all(|u| matches!(u,Unknown::Scalar(Domain::Named(t)) if t=="rational"));
        // The image and integer equation readers use single-letter coordinates.
        self.matrix_image = matches!(d.goal, Goal::Image(_))
            && d.unknowns.values().all(|u|matches!(u, Unknown::Object(Object::Matrix{domain:Domain::Named(t),..})|Unknown::Scalar(Domain::Named(t)) if t=="real"))
            && d.unknowns
                .values()
                .any(|u| matches!(u, Unknown::Object(Object::Matrix { .. })));
        let mut letters = ('a'..='z').filter(|&x| x != 'i');
        for (id, x) in &d.unknowns {
            let real;
            let mut tuples = None;
            let (axes, dom, sampling) = match x {
                Unknown::Object(Object::Matrix {
                    rows,
                    columns,
                    domain,
                    symmetric,
                }) => {
                    if *rows == 0
                        || *columns == 0
                        || rows.saturating_mul(*columns) > AXES
                        || *symmetric && rows != columns
                    {
                        return Err("invalid matrix dimensions".into());
                    }
                    if *symmetric {
                        self.symmetric.insert(id.clone());
                    }
                    (
                        vec![
                            (1..=*rows as i64).collect(),
                            (1..=*columns as i64).collect(),
                        ],
                        domain,
                        None,
                    )
                }
                Unknown::Object(Object::Vectors { count, dimension }) => {
                    if *count == 0 || *dimension == 0 || count.saturating_mul(*dimension) > AXES {
                        return Err("invalid vector family size".into());
                    }
                    self.vectors.insert(id.clone(), (*count, *dimension));
                    real = Domain::Named("real".into());
                    (
                        vec![
                            (1..=*count as i64).collect(),
                            (1..=*dimension as i64).collect(),
                        ],
                        &real,
                        None,
                    )
                }
                Unknown::Object(Object::Series { .. }) => {
                    return Err("cannot mix formal series and other domains".into())
                }
                Unknown::Object(Object::Sequence(_)) => return Err("expected one sequence".into()),
                Unknown::Object(Object::Polynomial {
                    degree,
                    max_degree,
                    field,
                }) => {
                    // A polynomial determination proves the value on the
                    // full locus and gives a rational witness. An extremum
                    // on the reals need not be attained over the rationals.
                    if *field == Field::Rational && !matches!(d.goal, Goal::Find(_)) {
                        return Err("rational polynomial observations require find".into());
                    }
                    if finite.replace(false) == Some(true) || id == "i" {
                        return Err("invalid polynomial domain".into());
                    }
                    let (n, sign) = match (degree, max_degree) {
                        (Some(n), None) => (*n, ""),
                        (None, Some(n)) => (*n, "<="),
                        _ => return Err("choose degree or max_degree".into()),
                    };
                    if n > 12 || (!expand && n > 7) {
                        return Err("polynomial degree limit".into());
                    }
                    self.polynomials.insert(id.clone(), n);
                    if expand {
                        size += usize::from(n) + 1;
                        if size > AXES {
                            return Err(LIMIT.into());
                        }
                        let c = (0..=n)
                            .map(|_| self.fresh_name())
                            .collect::<Result<Vec<_>>>()?;
                        let kind = if *field == Field::Rational {
                            "rational"
                        } else {
                            "real"
                        };
                        rows.push(format!("{kind} {}", c.join(",")));
                        self.coefficients.insert(id.clone(), c);
                    } else {
                        rows.push(format!("poly {id} {sign}{n}"));
                    }
                    continue;
                }
                Unknown::Scalar(Domain::Named(q)) if q == "rational" => {
                    if !rational_image {
                        return Err(
                            "rational scalars require an image over rational coordinates".into(),
                        );
                    }
                    real = Domain::Named("real".into());
                    (vec![], &real, None)
                }
                Unknown::Scalar(dom) => (vec![], dom, None),
                Unknown::Object(Object::Function { from, to, sampling }) => {
                    let axes = match from {
                        Axes::One(a) => {
                            tuples = self.combinations(a)?;
                            if tuples.is_some() {
                                self.set_functions.insert(id.clone());
                            }
                            std::slice::from_ref(a)
                        }
                        Axes::Several(a) => a.as_slice(),
                    };
                    if axes.is_empty() || axes.len() > 8 {
                        return Err("expected 1 to 8 indices".into());
                    }
                    (
                        if tuples.is_some() {
                            vec![]
                        } else {
                            axes.iter()
                                .map(|a| self.axis(a))
                                .collect::<Result<Vec<_>>>()?
                        },
                        to,
                        sampling.as_ref(),
                    )
                }
            };
            let mut coords = tuples.unwrap_or_else(|| vec![vec![]]);
            for axis in axes {
                if coords.len() * axis.len() > AXES {
                    return Err(LIMIT.into());
                }
                coords = coords
                    .into_iter()
                    .flat_map(|point| {
                        axis.iter().map(move |&i| {
                            let mut p = point.clone();
                            p.push(i);
                            p
                        })
                    })
                    .collect();
            }
            size += coords.len();
            if size > AXES {
                return Err(LIMIT.into());
            }
            let mut names = vec![];
            let mut cells: BTreeMap<Vec<i64>, String> = BTreeMap::new();
            for point in coords {
                if matches!(
                    x,
                    Unknown::Object(Object::Matrix {
                        symmetric: true,
                        ..
                    })
                ) && point[0] > point[1]
                {
                    let shared = cells[&vec![point[1], point[0]]].clone();
                    cells.insert(point, shared);
                    continue;
                }
                let key = if self.matrix_image && !point.is_empty() {
                    letters
                        .find(|x| !self.names.contains(&x.to_string()))
                        .ok_or(LIMIT)?
                        .to_string()
                } else if matches!(d.goal, Goal::Count(_))
                    && matches!(dom,Domain::Named(s) if TYPES.contains(&s.as_str()))
                {
                    letters.next().ok_or(LIMIT)?.to_string()
                } else if point.is_empty() && id != "i" {
                    id.clone()
                } else {
                    loop {
                        let n = format!("v{fresh}");
                        fresh += 1;
                        if !self.names.contains(&n) {
                            break n;
                        }
                    }
                };
                names.push(key.clone());
                cells.insert(point, key);
            }
            if let Unknown::Object(Object::Matrix { rows, columns, .. }) = x {
                self.matrices.insert(
                    id.clone(),
                    (1..=*rows as i64)
                        .map(|i| {
                            (1..=*columns as i64)
                                .map(|j| cells[&vec![i, j]].clone())
                                .collect()
                        })
                        .collect(),
                );
            }
            self.cells.insert(id.clone(), cells);
            let vars = names.join(",");
            let domain = match dom {
                Domain::Values(xs) => values(xs)?,
                Domain::Named(s) if TYPES.contains(&s.as_str()) => s.clone(),
                Domain::Named(s) => self.domain(s)?,
            };
            if domain == "positive" {
                self.positive.extend(names.iter().cloned());
            }
            // In a single real family, sums of interactions between
            // coordinates can grow quadratically. Keep linear totals,
            // moments and scalar substitutions on their original path.
            if d.unknowns.len() == 1
                && matches!(d.goal, Goal::Minimum(_) | Goal::Maximum(_))
                && matches!(x, Unknown::Object(Object::Function { .. }))
                && matches!(domain.as_str(), "real" | "positive" | "nonnegative")
            {
                self.interactions = true;
            }
            let bounded = !TYPES.contains(&domain.as_str());
            if finite.replace(bounded).is_some_and(|b| b != bounded) {
                return Err("mixed finite and unbounded domains are unsupported".into());
            }
            self.charge(domain.len() + vars.len())?;
            if bounded {
                // Keep multiplicities in the domain. Only membership in {0,1}
                // is required to use cardinality bounds on a predicate.
                if domain == "0..1"
                    || domain.starts_with('[')
                        && serde_json::from_str::<Vec<i64>>(&domain)
                            .is_ok_and(|xs| xs.iter().all(|&x| x == 0 || x == 1))
                {
                    self.bits.extend(names.iter().cloned());
                }
                rows.push(match sampling {
                    None => format!("{vars} in {domain}"),
                    Some(Sampling::Draw) => format!("draw {vars} from {domain}"),
                    Some(Sampling::Pick) => format!("pick {vars} from {domain}"),
                });
            } else if sampling.is_some() {
                return Err("sampling needs a finite domain".into());
            } else if domain == "positive_integer" {
                rows.push(format!("natural {vars}"));
                rows.extend(names.iter().map(|n| format!("{n}>0")));
            } else {
                rows.push(format!("{domain} {vars}"))
            }
        }
        self.matrix_definitions(d)?;
        Ok((rows, finite.unwrap_or(false)))
    }
}

// Return the call body and the unconsumed suffix.
pub(super) fn call(s: &str) -> Result<(&str, &str)> {
    let rest = s.strip_prefix('(').ok_or("expected (")?;
    let mut level = 0;
    for (i, c) in rest.char_indices() {
        match c {
            '(' => level += 1,
            ')' if level == 0 => return Ok((&rest[..i], &rest[i + 1..])),
            ')' => level -= 1,
            _ => {}
        }
    }
    Err("unclosed parenthesis".into())
}

impl Compiler {
    // Put the supplied unary functions before a request.
    fn mapped(&self, request: String) -> String {
        if self.maps.is_empty() {
            return request;
        }
        let maps = self.maps.values().cloned().collect::<Vec<_>>();
        format!("Let {}. {request}", maps.join("; "))
    }

    pub(super) fn fresh_name(&mut self) -> Result<String> {
        for i in self.names.len()..=AXES * 3 {
            let name = format!("aux{i}");
            if self.names.insert(name.clone()) {
                return Ok(name);
            }
        }
        Err(LIMIT.into())
    }

    // Keep individual expressions within the model parser's depth bound.
    // These are exact definitions, never additional degrees of freedom.
    fn block_sum(&mut self, terms: &[String]) -> Result<String> {
        if terms.len() <= 6 || !(self.share_entries || self.finite) {
            return Ok(format!("({})", terms.join("+")));
        }
        let mut blocks = Vec::<String>::new();
        for group in terms.chunks(6) {
            let name = self.fresh_name()?;
            // Carry the prefix in finite spaces. Independent blocks
            // would require keeping all partial counts in the frontier.
            let prefix = if self.finite {
                blocks.pop().map(|x| x + "+").unwrap_or_default()
            } else {
                String::new()
            };
            self.definitions
                .push(format!("let {name}={prefix}{}", group.join("+")));
            blocks.push(name);
        }
        Ok(format!("({})", blocks.join("+")))
    }

    // Only lift ratios if every summand of each denominator and every
    // numerator is a declared strictly positive coordinate.
    fn positive_ratio<'a>(&self, term: &'a str) -> Option<(&'a str, &'a str)> {
        let (x, d) = term.split_once('/')?;
        let (inner, "") = call(d).ok()? else {
            return None;
        };
        (self.positive.contains(x) && inner.split('+').all(|v| self.positive.contains(v)))
            .then_some((x, d))
    }

    // Only at the outside of a continuous extremum can a bound replace
    // the inner min/max. Keep all restrictions on the original coordinates.
    fn target(
        &mut self,
        s: &str,
        rows: &mut Vec<String>,
        facts: &mut Vec<String>,
        maximum: bool,
        finite: bool,
    ) -> Result<String> {
        if !self.positive.is_empty() && s.contains('/') {
            if let Some((body, "")) = s
                .trim()
                .strip_prefix("sum")
                .and_then(|tail| call(tail).ok())
            {
                if let Some(terms) = self.aggregate(body, 1)? {
                    let Some(pairs) = terms
                        .iter()
                        .map(|t| self.positive_ratio(t))
                        .collect::<Option<Vec<_>>>()
                    else {
                        return self.indexed_sum(terms);
                    };
                    let mut names = vec![];
                    for (x, d) in pairs {
                        let u = self.fresh_name()?;
                        facts.push(format!("{u}*{d}={x}"));
                        names.push(u);
                    }
                    rows.push(format!("positive {}", names.join(",")));
                    return Ok(names.join("+"));
                }
            }
        }
        let name = if maximum { "min" } else { "max" };
        if let Some(tail) = s
            .trim()
            .strip_prefix(name)
            .filter(|s| !finite && s.starts_with('('))
        {
            let (body, rest) = call(tail)?;
            if rest.is_empty() {
                if let Some(terms) = self.aggregate(body, 1)? {
                    let u = self.fresh_name()?;
                    let op = if maximum { "<=" } else { ">=" };
                    // min(f_i) > 0 iff every f_i is positive.
                    let positive: IndexSet<_> = terms.iter().map(|t| format!("{t}>0")).collect();
                    let all = maximum
                        && positive.is_subset(&facts.iter().cloned().collect::<IndexSet<_>>());
                    if all {
                        facts.retain(|f| !positive.contains(f));
                    }
                    if all {
                        facts.push(format!("{u}>0"));
                    }
                    rows.push(format!("real {u}"));
                    for term in &terms {
                        // For an upper bound both signs must fit. A lower
                        // bound on an absolute value has different semantics.
                        if !maximum {
                            if let Some(tail) =
                                term.strip_prefix("abs").filter(|s| s.starts_with('('))
                            {
                                let (body, rest) = call(tail)?;
                                if rest.is_empty() {
                                    facts.push(format!("({body})<={u}"));
                                    facts.push(format!("-({body})<={u}"));
                                    continue;
                                }
                            }
                        }
                        facts.push(format!("{u}{op}{term}"))
                    }
                    return Ok(u);
                }
            }
        }
        let expression = self.expr(s, 0)?;
        // Leave the outer sum accessible to the streaming model reader.
        if !self.matrices.is_empty() && s.trim_start().starts_with("frobenius2(") {
            let terms = goal::parts(&expression, '+')?;
            let mut plain = Vec::new();
            for term in terms {
                match call(term) {
                    Ok((body, "")) => plain.push(body),
                    _ => plain.push(term),
                }
            }
            return Ok(plain.join("+"));
        }
        if !self.vectors.is_empty()
            && s.trim_start().starts_with("sum(")
            && expression.starts_with('(')
        {
            let (body, rest) = call(&expression)?;
            if rest.is_empty() {
                return Ok(body.to_string());
            }
        }
        Ok(expression)
    }
    fn indexed_sum(&mut self, terms: Vec<String>) -> Result<String> {
        // Count coordinates after resolving bindings. Naming an interaction
        // must not change the grouping of a large sum.
        let block = self.interactions
            && terms.len() > 6
            && terms.iter().any(|t| {
                bindings::identifiers(t)
                    .filter(|id| self.used.contains(*id))
                    .nth(1)
                    .is_some()
            });
        let terms = terms
            .into_iter()
            .map(|t| format!("({t})"))
            .collect::<Vec<_>>();
        if block {
            self.block_sum(&terms)
        } else {
            Ok(format!("({})", terms.join("+")))
        }
    }

    fn function(&mut self, id: &str, body: &str, depth: usize) -> Result<String> {
        if self.set_functions.contains(id) {
            let key = self
                .sets
                .get(body.trim())
                .ok_or("expected a bound subset")?
                .clone();
            return self.cell(id, &key);
        }
        // A finite integer equals the requested mark iff its squared
        // distance is zero. Keep each block a definition, not an axis.
        if self.finite && id == "frequency" && !self.names.contains(id) {
            let (family, mark) = body
                .split_once(',')
                .ok_or("expected frequency(family,mark)")?;
            let mark = self.integer(mark, 0)?;
            let key = (family.trim().to_owned(), mark);
            if let Some(total) = self.frequencies.get(&key) {
                return Ok(total.clone());
            }
            let table = self.cells.get(&key.0).ok_or("unknown collection")?;
            if table.is_empty() || table.keys().any(|k| k.len() != 1) {
                return Err("expected one indexed family".into());
            }
            let terms = table
                .values()
                .map(|v| format!("max(0,1-({v}-({mark}))^2)"))
                .collect::<Vec<_>>();
            self.used.extend(table.values().cloned());
            self.charge(terms.iter().map(String::len).sum())?;
            let total = self.block_sum(&terms)?;
            self.frequencies.insert(key, total.clone());
            return Ok(total);
        }
        if self.complete_sequence.as_deref() == Some(body.trim())
            && matches!(
                id,
                "total"
                    | "sum"
                    | "product"
                    | "mean"
                    | "avg"
                    | "sumsq"
                    | "pvar"
                    | "svar"
                    | "min"
                    | "max"
                    | "range"
                    | "median"
            )
        {
            let series = body.trim();
            self.used.insert(series.to_string());
            self.used.extend(self.cells[series].values().cloned());
            return Ok(format!("{id}({series})"));
        }
        if matches!(id, "sum" | "product") {
            if let Some(terms) = self.aggregate(body, depth)? {
                if let Some(total) = self.folded(id, &terms) {
                    return Ok(total);
                }
                if id == "sum" {
                    return self.indexed_sum(terms);
                }
                return Ok(format!(
                    "({})",
                    terms
                        .into_iter()
                        .map(|t| format!("({t})"))
                        .collect::<Vec<_>>()
                        .join("*")
                ));
            }
        }
        if !self.matrices.is_empty()
            && matches!(id, "trace" | "det" | "frobenius2" | "permanent")
            && !self.names.contains(id)
        {
            return self.matrix_expression(id, body);
        }
        let args = goal::parts(body, ',')?;
        if matches!(id, "integral" | "coefficient") && !self.names.contains(id) {
            return self.functional(id, &args, depth);
        }
        if !self.names.contains(id)
            && (!self.vectors.is_empty() || args.iter().any(|a| a.trim_start().starts_with('(')))
        {
            if let Some(expr) = self.vector_expression(id, &args, depth)? {
                return Ok(expr);
            }
        }
        let base = id.trim_end_matches(char::from(39));
        if id != base || self.coefficients.contains_key(base) {
            let degree = *self
                .polynomials
                .get(base)
                .ok_or("only polynomials have derivatives")? as usize;
            let order = id.len() - base.len();
            if args.len() != 1 || order > degree {
                return Err("invalid derivative".into());
            }
            let x = self.expr(args[0], depth)?;
            self.charge(x.len() * degree)?;
            let mut terms = vec![];
            for k in order..=degree {
                let weight = (k - order + 1..=k).product::<usize>();
                let factor = if weight == 1 {
                    String::new()
                } else {
                    format!("{weight}*")
                };
                let power = if k == order || (x == "1" && self.coefficients.contains_key(base)) {
                    String::new()
                } else if x == "0" {
                    continue;
                } else {
                    format!("*({x})^{}", k - order)
                };
                let coef = self
                    .coefficients
                    .get(base)
                    .map_or_else(|| format!("{base}[{k}]"), |c| c[k].clone());
                terms.push(format!("{factor}{coef}{power}"));
            }
            return Ok(format!("({})", terms.join("+")));
        }
        if self.polynomials.contains_key(id) || self.maps.contains_key(id) {
            if args.len() != 1 {
                return Err("expected one argument".into());
            }
            return Ok(format!("{id}({})", self.expr(args[0], depth)?));
        }
        if FUNCTIONS.contains(&id)
            || id.is_empty()
            || (!self.names.contains(id) && matches!(id, "svar" | "pvar" | "choose"))
        {
            if id.is_empty() && args.len() != 1 {
                return Err("unexpected comma".into());
            }
            let args = args
                .into_iter()
                .map(|s| self.expr(s, depth))
                .collect::<Result<Vec<_>>>()?;
            return Ok(format!("{id}({})", args.join(",")));
        }
        let key = args
            .into_iter()
            .map(|s| self.integer(s, 0))
            .collect::<Result<Vec<_>>>()?;
        // A supplied matrix shares one-based indexing with an unknown
        // matrix. Its elements are already exact scalar expressions.
        if !self.cells.contains_key(id) {
            if let (Some(rows), [i, j]) = (self.matrices.get(id), key.as_slice()) {
                let index = |v: &i64| usize::try_from(*v).ok()?.checked_sub(1);
                return index(i)
                    .and_then(|i| rows.get(i))
                    .and_then(|row| row.get(index(j)?))
                    .cloned()
                    .ok_or_else(|| format!("undeclared coordinate {id}{key:?}"));
            }
        }
        self.cell(id, &key)
    }

    fn cell(&mut self, id: &str, key: &[i64]) -> Result<String> {
        if let Some(table) = self.expressions.get(id) {
            let v = table
                .get(key)
                .ok_or_else(|| format!("undefined expression {id}{key:?}"))?;
            return Ok(v.clone());
        }
        let v = self
            .cells
            .get(id)
            .and_then(|f| f.get(key))
            .ok_or_else(|| format!("undeclared coordinate {id}{key:?}"))?;
        self.used.insert(v.clone());
        Ok(v.clone())
    }

    fn expr(&mut self, mut s: &str, depth: usize) -> Result<String> {
        self.charge(s.len())?;
        if depth > 24 || s.len() > MAX_BYTES {
            return Err(LIMIT.into());
        }
        let mut out = String::new();
        let mut operand = true;
        while !s.trim_start().is_empty() {
            s = s.trim_start();
            let c = s.as_bytes()[0] as char;
            if "+-*/^".contains(c) {
                if operand && !matches!(c, '-' | '+') {
                    return Err("expected operand".into());
                }
                out.push(c);
                s = &s[1..];
                operand = true;
                continue;
            }
            if !operand {
                return Err("expected explicit arithmetic operator".into());
            }
            operand = false;
            if c.is_ascii_digit() {
                let n = s.bytes().take_while(u8::is_ascii_digit).count();
                out.push_str(&s[..n]);
                s = &s[n..];
                continue;
            }
            let n = s
                .bytes()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_')
                .count();
            let n = n + s[n..].bytes().take_while(|b| *b == 39).count();
            let id = &s[..n];
            s = s[n..].trim_start();
            if s.starts_with('(') {
                let (body, next) = call(s)?;
                let v = self.function(id, body, depth + 1)?;
                self.charge(v.len())?;
                out.push_str(&v);
                s = next;
            } else if id.is_empty() {
                return Err(format!("invalid expression near {c}"));
            } else if let Some(i) = self.indices.get(id) {
                out.push_str(&number(*i))
            } else if let Some(x) = self.numbers.get(id) {
                if x.contains(['-', '/']) {
                    out.push_str(&format!("({x})"))
                } else {
                    out.push_str(x)
                }
            } else {
                out.push_str(&self.cell(id, &[])?)
            }
        }
        if operand {
            return Err("missing operand".into());
        }
        self.charge(out.len())?;
        if depth == 0 && !self.coefficients.is_empty() && out.starts_with('(') {
            if let Ok((body, "")) = call(&out) {
                return Ok(body.to_string());
            }
        }
        Ok(out)
    }

    // Each required label must be a root of the product over positions.
    // The test observes the sample and never changes its multiplicities.
    fn contains_all(&mut self, body: &str) -> Result<Vec<String>> {
        let parts = goal::parts(body, ',')?;
        let [id, labels @ ..] = parts.as_slice() else {
            return Err("expected a function and labels".into());
        };
        let cells = self
            .cells
            .get(id.trim())
            .filter(|f| !f.contains_key(&vec![]) && !labels.is_empty())
            .ok_or("expected a function and labels")?;
        let names = cells.values().cloned().collect::<Vec<_>>();
        self.used.extend(names.iter().cloned());
        let mut tests = Vec::new();
        for label in labels {
            let v = self.expr(label, 0)?;
            let mut terms = Vec::new();
            for name in &names {
                self.charge(name.len() + v.len() + 8)?;
                terms.push(format!("({name}-({v}))"));
            }
            tests.push(format!("{}=0", terms.join("*")));
        }
        Ok(tests)
    }

    fn predicate(&mut self, s: &str) -> Result<Vec<String>> {
        self.clause(s, 0)
    }

    // Over integers a conjunction of equalities fails exactly when the
    // sum of the squared differences is nonzero.
    fn not_equalities(&mut self, body: &str) -> Result<String> {
        let (inner, tail) = call(body)?;
        if !tail.trim().is_empty() {
            return Err("unexpected negation suffix".into());
        }
        let mut squares = Vec::new();
        let inner = inner.split_whitespace().collect::<Vec<_>>().join(" ");
        for item in inner.split(" and ") {
            let Some((a, "=", b)) = comparison(item) else {
                return Err("expected equalities under not".into());
            };
            let term = format!("(({})-({}))^2", self.expr(a, 0)?, self.expr(b, 0)?);
            self.charge(term.len() + 1)?;
            squares.push(term);
        }
        Ok(format!("{}!=0", squares.join("+")))
    }

    fn clause(&mut self, s: &str, depth: usize) -> Result<Vec<String>> {
        if depth > 16 {
            return Err(LIMIT.into());
        }
        let s = s.trim();
        if s.contains(['|', '&']) {
            for op in ["|", "&"] {
                let parts = goal::parts(s, op.as_bytes()[0] as char)?;
                if parts.len() > 1 {
                    let terms = parts
                        .into_iter()
                        .map(|t| self.clause(t, depth + 1).map(|p| p.join("&")))
                        .collect::<Result<Vec<_>>>()?;
                    let expression = format!("({})", terms.join(op));
                    self.charge(expression.len())?;
                    return Ok(vec![expression]);
                }
            }
        }
        if s.starts_with('(') {
            let (inner, tail) = call(s)?;
            if tail.trim().is_empty() {
                return self.clause(inner, depth + 1);
            }
        }
        if let Some(tail) = s
            .strip_prefix("contains_all")
            .filter(|s| s.trim_start().starts_with('('))
        {
            let (body, rest) = call(tail.trim_start())?;
            if rest.trim().is_empty() {
                return self.contains_all(body);
            }
        }
        for (kind, order) in [
            ("not all_equal", None),
            ("all_different", None),
            ("strictly_increasing", Some("<")),
            ("strictly_decreasing", Some(">")),
            ("nondecreasing", Some("<=")),
            ("nonincreasing", Some(">=")),
        ] {
            if let Some(tail) = s
                .strip_prefix(kind)
                .filter(|s| s.trim_start().starts_with('('))
            {
                let (body, rest) = call(tail.trim_start())?;
                if !rest.trim().is_empty() {
                    if order.is_some() {
                        // An indexed unknown may have the same name.
                        break;
                    }
                    return Err("unexpected predicate suffix".into());
                }
                let mut args = if let Some(values) = self.aggregate(body, depth + 1)? {
                    values
                } else if let Some(cells) = self
                    .cells
                    .get(body.trim())
                    .filter(|f| !f.contains_key(&vec![]))
                {
                    self.used.extend(cells.values().cloned());
                    cells.values().cloned().collect::<Vec<_>>()
                } else {
                    goal::parts(body, ',')?
                        .into_iter()
                        .map(|s| self.expr(s, 0))
                        .collect::<Result<_>>()?
                };
                if args.len() < 2 {
                    return Err("expected at least two arguments".into());
                }
                let mut tests = vec![];
                if let Some(op) = order {
                    // Adjacent comparisons imply the whole chain. Do not
                    // sort or drop ties in an ordered list of observations.
                    for pair in args.windows(2) {
                        self.charge(pair[0].len() + pair[1].len() + op.len())?;
                        tests.push(format!("{}{op}{}", pair[0], pair[1]));
                    }
                    return Ok(tests);
                }
                args.sort();
                if kind == "all_different" {
                    for (i, x) in args.iter().enumerate() {
                        for y in &args[..i] {
                            self.charge(x.len() + y.len() + 2)?;
                            tests.push(format!("{y}!={x}"));
                        }
                    }
                } else {
                    args.dedup();
                    let a = &args[0];
                    if args.len() <= 2 {
                        tests.push(format!("{a}!={}", args.last().unwrap()))
                    } else if args.iter().all(|t| self.bits.contains(t)) {
                        // Only the two constant assignments have sum 0 or n.
                        let sum = args.join("+");
                        self.charge(2 * sum.len() + 16)?;
                        tests.push(format!("{sum}>=1"));
                        tests.push(format!("{sum}<={}", args.len() - 1));
                    } else {
                        let mut terms = vec![];
                        for x in &args[1..] {
                            self.charge(x.len() + a.len() + 12)?;
                            terms.push(format!("(({a})-({x}))^2"));
                        }
                        tests.push(format!("{}>0", terms.join("+")));
                    }
                }
                return Ok(tests);
            }
        }
        if !self.matrices.is_empty() {
            if let Some((id, _)) = s.split_once('(') {
                let id = id.trim();
                if matches!(id, "minors_zero" | "matrix_equal") && !self.names.contains(id) {
                    let (body, rest) = call(s[id.len()..].trim_start())?;
                    if !rest.is_empty() {
                        return Err("unexpected matrix condition suffix".into());
                    }
                    return self.matrix_condition(id, body);
                }
            }
        }
        let (a, op, b) = comparison(s).ok_or("expected a comparison")?;
        Ok(vec![format!(
            "{}{op}{}",
            self.expr(a, 0)?,
            self.expr(b, 0)?
        )])
    }

    fn each(
        &mut self,
        vars: &[(&str, &str)],
        filter: Option<&str>,
        require: &str,
        tests: &mut IndexSet<String>,
    ) -> Result<()> {
        self.for_indices(vars, filter, &mut |c| {
            c.predicates += 1;
            for test in c.predicate(require)? {
                c.charge(test.len())?;
                tests.insert(test);
                if tests.len() > 65536 {
                    return Err(LIMIT.into());
                }
            }
            Ok(())
        })
    }

    fn aggregate(&mut self, body: &str, depth: usize) -> Result<Option<Vec<String>>> {
        let Some((head, term)) = body
            .split_once(':')
            .filter(|(h, _)| h.split_once(" in ").is_some_and(|(v, _)| !v.contains('(')))
        else {
            return Ok(None);
        };
        let (bindings, filter) = head
            .split_once(" where ")
            .map_or((head, None), |(x, y)| (x, Some(y)));
        let vars = goal::parts(bindings, ',')?
            .into_iter()
            .map(|s| {
                s.split_once(" in ")
                    .map(|(x, y)| (x.trim(), y.trim()))
                    .ok_or("expected an index domain")
            })
            .collect::<std::result::Result<Vec<_>, _>>()?;
        if vars.len() > 8 {
            return Err(LIMIT.into());
        }
        let mut terms = vec![];
        self.for_indices(&vars, filter, &mut |c| {
            terms.push(c.expr(term, depth)?);
            Ok(())
        })?;
        if terms.is_empty() {
            return Err("empty indexed expression".into());
        }
        Ok(Some(terms))
    }

    fn for_indices(
        &mut self,
        vars: &[(&str, &str)],
        filter: Option<&str>,
        apply: &mut impl FnMut(&mut Self) -> Result<()>,
    ) -> Result<()> {
        self.charge(0)?;
        if let Some(((id, domain), rest)) = vars.split_first() {
            self.bind(id)?;
            if let Some(sets) = self.combinations(domain)? {
                for labels in sets {
                    self.sets.insert(id.to_string(), labels);
                    self.for_indices(rest, filter, apply)?;
                    self.sets.shift_remove(*id);
                }
                return Ok(());
            }
            for i in self.axis(domain)? {
                self.indices.insert(id.to_string(), i);
                self.for_indices(rest, filter, apply)?;
                self.indices.shift_remove(*id);
            }
        } else {
            if let Some(filter) = filter {
                self.charge(filter.len())?;
                let mut keep = true;
                for item in filter.split('&') {
                    keep &= self.test(item)?;
                }
                if !keep {
                    return Ok(());
                }
            }
            apply(self)?;
        }
        Ok(())
    }
}

pub(super) fn declaration(
    d: &Declaration,
    coordinates: Option<&mut Vec<Coordinate>>,
) -> Result<String> {
    if let Goal::Impossible(value) = d.goal {
        if !value
            || d.constraints.is_empty()
            || d.unknowns.is_empty()
            || d.unknowns
                .values()
                .any(|u| !matches!(u, Unknown::Scalar(_)))
        {
            return Err("impossible requires true, scalar unknowns and constraints".into());
        }
    }
    if matches!(
        d.goal,
        Goal::Measure(_) | Goal::Integral(_) | Goal::Observable(_)
    ) {
        if !(d.unknowns.is_empty()
            && d.constraints.is_empty()
            && d.definitions.is_empty()
            && d.given.is_empty())
        {
            return Err("a closed measure cannot discard outer declarations".into());
        }
        return match &d.goal {
            Goal::Measure(m) => m.compile(),
            Goal::Integral(i) => i.compile(),
            Goal::Observable(c) => c.compile(),
            _ => unreachable!(),
        };
    }
    let mut c = Compiler::default();
    c.givens(d)?;
    if let Some(s) = c.sphere(d) {
        return s.compile();
    }
    if !d.definitions.is_empty()
        && d.unknowns.values().any(|u| {
            matches!(
                u,
                Unknown::Object(
                    Object::Series { .. }
                        | Object::Sequence(_)
                        | Object::Polynomial {
                            field: Field::Rational,
                            degree: None,
                            max_degree: None
                        }
                )
            )
        })
    {
        return Err("named expressions require a scalar or indexed model".into());
    }
    if let Some((_, Unknown::Object(Object::Series { variable }))) = d.unknowns.first() {
        return power_series::compile(d, variable);
    }
    if let Some((
        id,
        Unknown::Object(Object::Polynomial {
            field: Field::Rational,
            degree: None,
            max_degree: None,
        }),
    )) = d.unknowns.first()
    {
        return identity::compile(d, id);
    }
    if let Some((id, Unknown::Object(Object::Sequence(seq)))) = d.unknowns.first() {
        return c.sequence(d, id, seq);
    }
    let (mut rows, mut finite) = c.declare(d)?;
    let integral = d.unknowns.values().all(|u| {
        matches!(u, Unknown::Scalar(Domain::Named(s))
            if matches!(s.as_str(),"integer"|"natural"|"positive_integer"))
    });
    if matches!(d.goal, Goal::Impossible(_)) && !finite && !integral {
        return Err("impossible requires integer domains".into());
    }
    if let [Constraint::Formula(f)] = d.constraints.as_slice() {
        if let Some(word) = f
            .strip_prefix("compose(")
            .and_then(|s| s.strip_suffix(")=identity"))
        {
            return permutations::compile(&c, d, word);
        }
    }
    c.finite = finite;
    c.define(&d.definitions)?;
    if let Some(report) = coordinates {
        for (id, entries) in &c.cells {
            for (at, symbol) in entries {
                report.push(Coordinate {
                    object: id.clone(),
                    indices: at.clone(),
                    symbol: symbol.clone(),
                });
            }
        }
        for (id, entries) in &c.coefficients {
            for (n, symbol) in entries.iter().enumerate() {
                report.push(Coordinate {
                    object: id.clone(),
                    indices: vec![n as i64],
                    symbol: symbol.clone(),
                });
            }
        }
    }
    c.share_entries = !finite
        && !rows.is_empty()
        && matches!(d.goal, Goal::Find(_) | Goal::Maximum(_) | Goal::Minimum(_));
    let mut tests = IndexSet::new();
    for (id, cs) in &c.coefficients {
        if let Unknown::Object(Object::Polynomial {
            degree: Some(k), ..
        }) = &d.unknowns[id]
        {
            tests.insert(format!("{}!=0", cs[*k as usize]));
        }
    }
    for (number, constraint) in d.constraints.iter().enumerate() {
        if let Constraint::Formula(s) = constraint {
            if matches!(d.goal, Goal::Impossible(_)) {
                if let Some(body) = s
                    .trim()
                    .strip_prefix("not")
                    .map(str::trim_start)
                    .filter(|s| s.starts_with('('))
                {
                    tests.insert(
                        c.not_equalities(body)
                            .map_err(|e| format!("constraints[{number}]: {e}"))?,
                    );
                    continue;
                }
            }
            if s.trim().starts_with("is_square(") {
                let (expr, rest) = call(&s.trim()["is_square".len()..])?;
                if !rest.trim().is_empty()
                    || finite
                    || !matches!(d.goal, Goal::Minimum(_) | Goal::Maximum(_))
                {
                    return Err("square conditions require an unbounded model extremum".into());
                }
                let lhs = c.expr(expr, 0)?;
                let root = c.fresh_name()?;
                rows.push(format!("natural {root}"));
                // Clear a single positive integer divisor only when it
                // divides the entire left side of the equation.
                let equation = if let Some((a, b)) = lhs.rsplit_once('/').filter(|(a, b)| {
                    b.parse::<u32>().is_ok_and(|v| v > 0)
                        && ['+', '-', '/']
                            .iter()
                            .all(|&op| goal::parts(a, op).is_ok_and(|v| v.len() == 1))
                }) {
                    format!("{a}={b}*{root}^2")
                } else {
                    format!("{lhs}={root}^2")
                };
                tests.insert(equation);
                continue;
            }
        }
        match constraint {
            Constraint::Formula(s) => c
                .each(&[], None, s, &mut tests)
                .map_err(|e| format!("constraints[{number}]: {e}"))?,
            Constraint::Each {
                forall,
                filter,
                require,
            } => {
                if forall.is_empty() || forall.len() > 8 {
                    return Err("expected 1 to 8 indices".into());
                }
                let vars = forall
                    .iter()
                    .map(|(x, y)| (x.as_str(), y.as_str()))
                    .collect::<Vec<_>>();
                let before = c.predicates;
                c.each(&vars, filter.as_deref(), require, &mut tests)
                    .map_err(|e| format!("constraints[{number}]: {e}"))?;
                if before == c.predicates {
                    return Err("empty quantified restriction".into());
                }
            }
        }
    }
    let mut facts = tests.into_iter().collect::<Vec<_>>();
    if matches!(d.goal, Goal::Volume(_)) {
        if finite || !c.definitions.is_empty() || !d.definitions.is_empty() {
            return Err("volume requires explicit nonnegative coordinates".into());
        }
        return goal::measure::volume::compile(&rows, &facts);
    }
    if let Some(model) = c.ordered(d, &facts) {
        return Ok(model);
    }
    if !finite {
        if let Some(box_rows) = bounds::project(&mut c, d, &facts) {
            rows = box_rows;
            finite = true;
        }
    }
    let all = |kind: &str| {
        d.unknowns
            .values()
            .all(|x| matches!(x,Unknown::Scalar(Domain::Named(s)) | Unknown::Object(Object::Function{to:Domain::Named(s),..}) if s==kind))
    };
    let named = |x: &str| x == "all" || (d.unknowns.len() == 1 && d.unknowns.contains_key(x));
    let equations = |c: &Compiler| -> Result<String> {
        // This backend infers the variables from the emitted equations.
        // A coordinate mentioned only in a table or cancelled by a
        // functional is still a free dimension of the declared problem.
        let identifiers = facts
            .iter()
            .flat_map(|f| bindings::identifiers(f))
            .collect::<IndexSet<_>>();
        let comparison = |s: &String| s.contains(['<', '>', '!']);
        if facts.iter().any(comparison) {
            if !matches!(d.goal, Goal::Image(_)) || !all("rational") || d.unknowns.len() != 1 {
                return Err("image comparisons require a single rational coordinate".into());
            }
            if facts.iter().all(comparison) {
                return Err("guarded image requires an equation".into());
            }
        }
        if facts.is_empty()
            || c.cells
                .values()
                .flat_map(|f| f.values())
                .any(|x| x.len() != 1 || !identifiers.contains(x.as_str()))
        {
            return Err("this goal needs equations covering all single-letter unknowns".into());
        }
        Ok(facts.join("; "))
    };
    // A system of polynomial equations over the same nonnegative box
    // can count or list its points without an intermediate truth table.
    let box_goal = (|| {
        let operation = match &d.goal {
            Goal::Count(id) if named(id) && d.given.is_empty() => "Count",
            Goal::Solve(id) if named(id) => "Solve",
            _ => return None,
        };
        if !finite
            || facts.iter().any(|f| {
                f.matches('=').count() != 1 || f.contains([',', '|', '&', '/'])
                    // Adjacent letters name functions, e.g. abs or sqrt,
                    // outside the single-letter polynomial grammar.
                    || f.as_bytes().windows(2).any(|p| p.iter().all(u8::is_ascii_alphabetic))
            })
        {
            return None;
        }
        let Unknown::Scalar(Domain::Named(domain)) = d.unknowns.values().next()? else {
            return None;
        };
        let resolved;
        let range = if matches!(d.goal, Goal::Solve(_)) {
            resolved = c.domain(domain).ok()?;
            &resolved
        } else {
            domain
        };
        let upper = range.strip_prefix("0..")?.parse::<u32>().ok()?;
        if !d
            .unknowns
            .values()
            .all(|u| matches!(u,Unknown::Scalar(Domain::Named(t)) if t==domain))
        {
            return None;
        }
        Some(format!(
            "{operation} {} over 0..{upper}",
            equations(&c).ok()?
        ))
    })();
    if let Some(request) = box_goal {
        if request.len() > MAX_BYTES {
            return Err(LIMIT.into());
        }
        return Ok(request);
    }
    let maps = c.mapped(String::new());
    let request = match &d.goal {
        Goal::Evaluate(s) if rows.is_empty() && facts.is_empty() => match c.definite(s)? {
            Some(request) => request,
            None => c.evaluation(s)?,
        },
        Goal::Count(x)
            if !finite
                && named(x)
                && (all("positive_integer") || all("natural"))
                && (!integral || equations(&c).is_ok()) =>
        {
            let domain = if all("positive_integer") {
                "positive"
            } else {
                "nonnegative"
            };
            format!("Count {} over {domain} integers", equations(&c)?)
        }
        Goal::Image(s) if all("real") || all("rational") || c.matrix_image => {
            format!("Image {} given {}", c.expr(s, 0)?, equations(&c)?)
        }
        Goal::Solve(x) if named(x) && all("natural") => {
            format!("Solve {} over nonnegative integers", equations(&c)?)
        }
        Goal::Solve(x)
            if named(x)
                && all("integer")
                && facts.len() == 1
                && d.unknowns.len() == 1
                && matches!(d.unknowns.values().next(), Some(Unknown::Scalar(_))) =>
        {
            format!("Solve {} over the integers", equations(&c)?)
        }
        Goal::Solve(x) if named(x) && all("real") => {
            format!("Solve {} over the reals", equations(&c)?)
        }
        goal if !rows.is_empty() => {
            let target = match goal {
                Goal::Find(s) => format!("find {}", c.expr(s, 0)?),
                Goal::Minimizer(s) if finite => format!("minimizer {}", c.expr(s, 0)?),
                Goal::Maximizer(s) if finite => format!("maximizer {}", c.expr(s, 0)?),
                Goal::Minimum(s) => format!(
                    "minimum {}",
                    c.target(s, &mut rows, &mut facts, false, finite)?
                ),
                Goal::Maximum(s) => format!(
                    "maximum {}",
                    c.target(s, &mut rows, &mut facts, true, finite)?
                ),
                Goal::Sum(s) if finite => format!("sum {}", c.expr(s, 0)?),
                Goal::Expectation(s) if finite => format!("expectation {}", c.expr(s, 0)?),
                Goal::Probability(s) if finite => {
                    format!("probability {}", c.predicate(s)?.join(" & "))
                }
                Goal::Impossible(true) if finite => "count".into(),
                Goal::Impossible(true) => "impossible".into(),
                Goal::Count(x) if (finite || integral) && named(x) => "count".into(),
                _ => return Err("unsupported goal for these domains".into()),
            };
            let kind = if finite {
                rows.extend(c.definitions);
                if !facts.is_empty() {
                    rows.push(format!("where {}", facts.join(" & ")))
                }
                "Space"
            } else {
                if !c.auxiliary.is_empty() {
                    let implied: IndexSet<_> =
                        c.auxiliary.iter().map(|(_, x)| format!("{x}>0")).collect();
                    facts.retain(|f| !implied.contains(f));
                    let labels = c
                        .auxiliary
                        .iter()
                        .map(|(u, _)| u.as_str())
                        .collect::<Vec<_>>()
                        .join(",");
                    rows.push(format!("positive {labels}"));
                    facts.extend(c.auxiliary.into_iter().map(|(u, x)| format!("{x}*{u}^2=1")));
                }
                rows.extend(c.definitions);
                rows.extend(facts);
                "Model"
            };
            rows.push(target);
            format!("{kind} {}", rows.join("; "))
        }
        _ => return Err("expected unknowns or a closed evaluation".into()),
    };
    if !maps.is_empty() && !matches!(d.goal, Goal::Solve(_) | Goal::Evaluate(_)) {
        return Err("defined maps require solve or evaluate".into());
    }
    let request = maps + &request;
    if request.len() > MAX_BYTES {
        return Err(LIMIT.into());
    }
    Ok(request)
}
