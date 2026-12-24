//! Lean sources for rational turning points. The proof solves the
//! equations in the order of the elimination, reads every condition as the
//! sign of a polynomial in the remaining coordinate and decides each sign on
//! the pieces of the line between rational cut points. A factor without a
//! rational root keeps one sign on a piece, which the Bernstein coefficients
//! of a subdivision show. Kernel and grind check every step.
use super::super::scalar;
use super::{
    charge,
    sparse::{self, Sparse},
    Answer, Expr, Goal, Kind, Parameter, Problem, Step, Test, Q,
};
use crate::{
    goal::projection::{self, HEADER, ORDERED},
    questions, Int, Result,
};
use num_traits::{One, Signed, Zero};

const LIBRARY: &str = include_str!("../lean/Signs.lean");
const REFUSED: &str = "turning point has no Lean export";
const INVALID: &str = "invalid turning point";
const LIMIT: &str = "Lean table limit";
const DEGREE: usize = 12;
const CUTS: usize = 32;
const LEAVES: usize = 64;
const DEPTH: usize = 12;

// Dense in the parameter, lowest degree first, without trailing zeros.
type Poly = Vec<Q>;

fn trim(mut p: Poly) -> Poly {
    while p.last().is_some_and(Zero::is_zero) {
        p.pop();
    }
    p
}

fn add(a: &[Q], b: &[Q]) -> Poly {
    let mut r = vec![Q::zero(); a.len().max(b.len())];
    for (i, x) in a.iter().enumerate() {
        r[i] += x;
    }
    for (i, x) in b.iter().enumerate() {
        r[i] += x;
    }
    trim(r)
}

fn scale(a: &[Q], c: &Q) -> Poly {
    trim(a.iter().map(|x| x * c).collect())
}

fn mul(a: &[Q], b: &[Q]) -> Poly {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut r = vec![Q::zero(); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            r[i + j] += x * y;
        }
    }
    trim(r)
}

fn at(p: &[Q], x: &Q) -> Q {
    p.iter().rev().fold(Q::zero(), |acc, c| acc * x + c)
}

// The coefficients of p(lo + w*s) in s.
fn shifted(p: &[Q], lo: &Q, w: &Q) -> Poly {
    let mut out: Poly = vec![];
    for c in p.iter().rev() {
        out = add(&mul(&out, &[lo.clone(), w.clone()]), &[c.clone()]);
    }
    out
}

fn number(q: &Q) -> String {
    format!("({q} : K)")
}

fn dense(p: &[Q], t: &str) -> String {
    let terms = (p.iter().enumerate())
        .filter(|(_, c)| !c.is_zero())
        .map(|(k, c)| match k {
            0 => number(c),
            1 => format!("{} * {t}", number(c)),
            _ => format!("{} * {t} ^ {k}", number(c)),
        })
        .collect::<Vec<_>>();
    if terms.is_empty() {
        return "(0 : K)".into();
    }
    format!("({})", terms.join(" + "))
}

fn render_sparse(p: &Sparse, names: &[String]) -> String {
    let terms = p
        .iter()
        .map(|(m, c)| {
            let mut factors = vec![number(c)];
            for (i, d) in m.iter().enumerate().filter(|(_, d)| **d > 0) {
                factors.push(match d {
                    1 => names[i].clone(),
                    _ => format!("{} ^ {d}", names[i]),
                });
            }
            factors.join(" * ")
        })
        .collect::<Vec<_>>();
    if terms.is_empty() {
        return "(0 : K)".into();
    }
    format!("({})", terms.join(" + "))
}

// The same text as Expr::lean, with any name for each coordinate.
fn render(e: &Expr, names: &[String]) -> Result<String> {
    Ok(match e {
        Expr::Number(q) => number(q),
        Expr::Variable(i) => names[*i].clone(),
        Expr::Apply(op, x, y) => format!("({} {op} {})", render(x, names)?, render(y, names)?),
        Expr::Power(x, n) => format!("({} ^ {n})", render(x, names)?),
        _ => return Err(REFUSED.into()),
    })
}

fn symbolic(e: &Expr) -> bool {
    match e {
        Expr::Variable(_) => true,
        Expr::Apply(_, x, y) => symbolic(x) || symbolic(y),
        Expr::Power(x, _) => symbolic(x),
        _ => false,
    }
}

// Projection k of a right-nested conjunction of n parts.
fn part(name: &str, k: usize, n: usize) -> String {
    let mut s = name.to_string();
    for _ in 0..k {
        s += ".2";
    }
    if k + 1 < n {
        s += ".1";
    }
    s
}

fn indent(lines: Vec<String>, by: usize) -> Vec<String> {
    let pad = " ".repeat(by);
    lines.into_iter().map(|l| format!("{pad}{l}")).collect()
}

// A quotient whose divisor is a product of the divisors of the solved
// coordinates, each known to be nonzero.
#[derive(Clone)]
struct Frac {
    num: Poly,
    den: Vec<usize>,
}

// Any quotient of polynomials.
struct Ratio {
    num: Poly,
    den: Poly,
}

#[derive(Clone, Copy, PartialEq)]
enum Relation {
    Positive,
    Nonnegative,
    Nonzero,
    Zero,
}

impl Relation {
    fn holds(self, x: &Q) -> bool {
        match self {
            Self::Positive => x.is_positive(),
            Self::Nonnegative => !x.is_negative(),
            Self::Nonzero => !x.is_zero(),
            Self::Zero => x.is_zero(),
        }
    }

    fn claim(self, e: &str) -> String {
        match self {
            Self::Positive => format!("0 < {e}"),
            Self::Nonnegative => format!("0 ≤ {e}"),
            Self::Nonzero => format!("{e} ≠ 0"),
            Self::Zero => format!("{e} = 0"),
        }
    }
}

// A condition on the parameter: the polynomial, its text in t and how
// it compares with zero.
struct Fact {
    poly: Poly,
    text: String,
    relation: Relation,
}

struct Factors {
    lead: Q,
    roots: Vec<(Q, usize)>,
    rest: Poly,
}

fn factor(p: &[Q], left: &mut usize) -> Result<Factors> {
    if p.len() <= 1 {
        let lead = p.first().cloned().unwrap_or_else(Q::zero);
        return Ok(Factors {
            lead,
            roots: vec![],
            rest: vec![Q::one()],
        });
    }
    if p.len() > DEGREE + 1 {
        return Err(LIMIT.into());
    }
    let mut rest = projection::primitive(p);
    let mut roots = vec![];
    for r in projection::candidates(p, left)? {
        let divisor = [-r.numer(), r.denom().clone()];
        let mut m = 0;
        while rest.len() > 1 {
            charge(left, rest.len())?;
            let Some(q) = questions::divide(&rest, &divisor) else {
                break;
            };
            rest = q;
            m += 1;
        }
        if m > 0 {
            roots.push((r, m));
        }
    }
    let rest = rest.into_iter().map(Q::from_integer).collect::<Poly>();
    let lead = p.last().unwrap() / rest.last().unwrap();
    Ok(Factors { lead, roots, rest })
}

// A proof that a polynomial without rational roots is positive on a
// closed piece, by subdividing until its Bernstein coefficients are.
enum Tree {
    Bounded(Q, Q),
    Above(Q),
    Below(Q),
    Split(Q, Box<Tree>, Box<Tree>),
}

fn bernstein(p: &[Q], lo: &Q, hi: &Q) -> Poly {
    let a = shifted(p, lo, &(hi - lo));
    let n = p.len() - 1;
    let int = |k: usize| Q::from_integer(Int::from(k));
    let choose = |n: usize, k: usize| (0..k).fold(Q::one(), |c, i| c * int(n - i) / int(i + 1));
    (0..=n)
        .map(|i| {
            (0..=i.min(a.len().saturating_sub(1)))
                .map(|k| choose(i, k) / choose(n, k) * &a[k])
                .fold(Q::zero(), |s, x| s + x)
        })
        .collect()
}

// Every root of p(lo + s) in s has modulus at most one more than the
// largest ratio of a coefficient to the leading one.
fn reach(a: &[Q]) -> Q {
    let lead = a.last().unwrap();
    let most = (a[..a.len() - 1].iter())
        .map(|c| (c / lead).abs())
        .fold(Q::zero(), |m, x| if x > m { x } else { m });
    (most + Q::one()).ceil()
}

struct Certifier<'a> {
    left: &'a mut usize,
    leaves: usize,
}

impl Certifier<'_> {
    fn certify(
        &mut self,
        p: &[Q],
        lo: Option<&Q>,
        hi: Option<&Q>,
        depth: usize,
    ) -> Result<Option<Tree>> {
        charge(self.left, p.len() * p.len())?;
        if self.leaves >= LEAVES || depth > DEPTH {
            return Ok(None);
        }
        let positive = |a: &[Q]| a.iter().all(|c| !c.is_negative()) && a[0].is_positive();
        match (lo, hi) {
            (Some(lo), Some(hi)) => {
                if bernstein(p, lo, hi).iter().all(Q::is_positive) {
                    self.leaves += 1;
                    return Ok(Some(Tree::Bounded(lo.clone(), hi.clone())));
                }
                let mid = (lo + hi) / Q::from_integer(Int::from(2));
                self.both(p, Some(lo), &mid, Some(hi), depth)
            }
            (Some(lo), None) => {
                let a = shifted(p, lo, &Q::one());
                if positive(&a) {
                    self.leaves += 1;
                    return Ok(Some(Tree::Above(lo.clone())));
                }
                let far = lo + reach(&a);
                self.both(p, Some(lo), &far, None, depth)
            }
            (None, Some(hi)) => {
                let a = shifted(p, hi, &-Q::one());
                if positive(&a) {
                    self.leaves += 1;
                    return Ok(Some(Tree::Below(hi.clone())));
                }
                let far = hi - reach(&a);
                self.both(p, None, &far, Some(hi), depth)
            }
            (None, None) => self.both(p, None, &Q::zero(), None, depth),
        }
    }

    fn both(
        &mut self,
        p: &[Q],
        lo: Option<&Q>,
        mid: &Q,
        hi: Option<&Q>,
        depth: usize,
    ) -> Result<Option<Tree>> {
        let Some(low) = self.certify(p, lo, Some(mid), depth + 1)? else {
            return Ok(None);
        };
        let Some(high) = self.certify(p, Some(mid), hi, depth + 1)? else {
            return Ok(None);
        };
        Ok(Some(Tree::Split(
            mid.clone(),
            Box::new(low),
            Box::new(high),
        )))
    }
}

fn tree_lines(tree: &Tree, n: usize) -> Vec<String> {
    match tree {
        Tree::Bounded(lo, hi) => {
            let mut v = vec![
                format!("have u : 0 ≤ t - {} := by grind", number(lo)),
                format!("have w : 0 ≤ {} - t := by grind", number(hi)),
            ];
            for k in 0..=n {
                v.push(format!(
                    "have e{k} := mul_nonneg (pow_nonneg u {k}) (pow_nonneg w {})",
                    n - k
                ));
            }
            v.push("grind".into());
            v
        }
        Tree::Above(lo) => {
            let mut v = vec![format!("have u : 0 ≤ t - {} := by grind", number(lo))];
            v.extend((1..=n).map(|k| format!("have e{k} := pow_nonneg u {k}")));
            v.push("grind".into());
            v
        }
        Tree::Below(hi) => {
            let mut v = vec![format!("have w : 0 ≤ {} - t := by grind", number(hi))];
            v.extend((1..=n).map(|k| format!("have e{k} := pow_nonneg w {k}")));
            v.push("grind".into());
            v
        }
        Tree::Split(m, low, high) => {
            let mut v = vec![format!("rcases split t {} with s | s", number(m))];
            for side in [low, high] {
                let mut inner = tree_lines(side, n).into_iter();
                v.push(format!("· {}", inner.next().unwrap()));
                v.extend(indent(inner.collect(), 2));
            }
            v
        }
    }
}

// The conditions and conclusions about the parameter, decided on the
// pieces between the rational roots of all of them.
struct Line {
    facts: Vec<Fact>,
    nonzero: Vec<Poly>,
    sign: Poly,
}

impl Line {
    // A product of factors that are positive on an open piece, and the
    // constant that makes it the polynomial.
    fn product(
        &self,
        p: &[Q],
        f: &Factors,
        piece: (Option<&Q>, Option<&Q>),
        name: &str,
        left: &mut usize,
    ) -> Result<Option<(Vec<String>, Q)>> {
        let mut lines = vec![];
        let mut lead = f.lead.clone();
        let mut factors: Vec<(String, String)> = vec![];
        for (i, (r, m)) in f.roots.iter().enumerate() {
            let above = piece.1.is_some_and(|hi| r >= hi);
            let text = if above {
                if m % 2 == 1 {
                    lead = -lead;
                }
                format!("({} - t)", number(r))
            } else {
                format!("(t - {})", number(r))
            };
            lines.push(format!("have {name}f{i} : 0 < {text} := by grind"));
            factors.push((format!("{text} ^ {m}"), format!("(pow_pos {name}f{i} {m})")));
        }
        if f.rest.len() > 1 {
            let sample = sample(piece);
            let mut rest = f.rest.clone();
            if at(&rest, &sample).is_negative() {
                rest = scale(&rest, &-Q::one());
                lead = -lead;
            }
            let mut certifier = Certifier { left, leaves: 0 };
            let Some(tree) = certifier.certify(&rest, piece.0, piece.1, 0)? else {
                return Ok(None);
            };
            let text = dense(&rest, "t");
            let mut inner = tree_lines(&tree, rest.len() - 1);
            let first = inner.remove(0);
            lines.push(format!("have {name}q : 0 < {text} := by"));
            lines.push(format!("  {first}"));
            lines.extend(indent(inner, 2));
            factors.push((text, format!("{name}q")));
        }
        let (text, proof) = match factors.len() {
            0 => ("(1 : K)".to_string(), "(by grind)".to_string()),
            _ => {
                let mut it = factors.into_iter();
                let (mut text, mut proof) = it.next().unwrap();
                for (t, q) in it {
                    text = format!("({text} * {t})");
                    proof = format!("(mul_pos {proof} {q})");
                }
                (text, proof)
            }
        };
        lines.push(format!("have {name}p : 0 < {text} := {proof}"));
        lines.push(format!(
            "have {name}k : {} = {} * {text} := by grind",
            dense(p, "t"),
            number(&lead)
        ));
        Ok(Some((lines, lead)))
    }

    fn theorem(&self, left: &mut usize) -> Result<String> {
        let mut all: Vec<&Poly> = self.facts.iter().map(|f| &f.poly).collect();
        all.extend(&self.nonzero);
        all.push(&self.sign);
        let mut factored = vec![];
        let mut cuts: Vec<Q> = vec![];
        for p in all {
            let f = factor(p, left)?;
            cuts.extend(f.roots.iter().map(|(r, _)| r.clone()));
            factored.push(f);
        }
        cuts.sort();
        cuts.dedup();
        if cuts.len() > CUTS {
            return Err(LIMIT.into());
        }
        let mut lines = vec![];
        for (j, c) in cuts.iter().enumerate() {
            let lo = j.checked_sub(1).map(|i| &cuts[i]);
            lines.push(format!(
                "rcases cases t {} with p{j} | p{j} | p{j}",
                number(c)
            ));
            for piece in [self.open((lo, Some(c)), &factored, left)?, self.point(c, j)] {
                let mut piece = piece.into_iter();
                lines.push(format!("· {}", piece.next().unwrap()));
                lines.extend(indent(piece.collect(), 2));
            }
        }
        lines.extend(self.open((cuts.last(), None), &factored, left)?);
        let mut binders = String::new();
        for (i, f) in self.facts.iter().enumerate() {
            binders += &format!(" (_r{i} : {})", f.relation.claim(&f.text));
        }
        let goal = self.goal();
        let body = indent(lines, 2).join("\n");
        Ok(format!(
            "theorem pieces{ORDERED} (t : K){binders} : {goal} := by\n{body}"
        ))
    }

    fn goal(&self) -> String {
        let mut parts = self
            .nonzero
            .iter()
            .map(|p| format!("{} ≠ 0", dense(p, "t")))
            .collect::<Vec<_>>();
        parts.push(format!("0 ≤ {}", dense(&self.sign, "t")));
        parts.join(" ∧ ")
    }

    fn conclusions(&self) -> usize {
        self.nonzero.len() + 1
    }

    fn point(&self, c: &Q, j: usize) -> Vec<String> {
        let inside = self.facts.iter().all(|f| f.relation.holds(&at(&f.poly, c)));
        if !inside {
            return vec!["exfalso".into(), format!("subst p{j}"), "grind".into()];
        }
        let each = vec!["by grind"; self.conclusions()].join(", ");
        vec![format!("subst p{j}"), format!("exact ⟨{each}⟩")]
    }

    fn open(
        &self,
        piece: (Option<&Q>, Option<&Q>),
        factored: &[Factors],
        left: &mut usize,
    ) -> Result<Vec<String>> {
        let x = sample(piece);
        let n = self.facts.len();
        let mut failing = (0..n)
            .filter(|&i| !self.facts[i].relation.holds(&at(&self.facts[i].poly, &x)))
            .collect::<Vec<_>>();
        if !failing.is_empty() {
            failing.sort_by_key(|&i| self.facts[i].poly.len());
            for i in failing {
                let f = &self.facts[i];
                if let Some((mut lines, _)) =
                    self.product(&f.poly, &factored[i], piece, "x", left)?
                {
                    lines.insert(0, "exfalso".into());
                    // The statement of the condition is the polynomial itself.
                    lines.push(format!(
                        "have xe : {} = {} := by grind",
                        f.text,
                        dense(&f.poly, "t")
                    ));
                    lines.push("grind".into());
                    return Ok(lines);
                }
            }
            return Err(REFUSED.into());
        }
        let mut lines = vec![];
        let mut proofs = vec![];
        for (k, p) in self.nonzero.iter().enumerate() {
            let name = format!("d{k}");
            let Some((more, lead)) = self.product(p, &factored[n + k], piece, &name, left)? else {
                return Err(REFUSED.into());
            };
            lines.extend(more);
            proofs.push(if lead.is_positive() {
                format!("ne_pos (eq_mul_pos {name}k (by grind) {name}p)")
            } else {
                format!("ne_neg (eq_mul_neg {name}k (by grind) {name}p)")
            });
        }
        if self.sign.is_empty() {
            proofs.push("(by grind)".into());
        } else {
            let last = &factored[n + self.nonzero.len()];
            let Some((more, lead)) = self.product(&self.sign, last, piece, "g", left)? else {
                return Err(REFUSED.into());
            };
            if !lead.is_positive() {
                return Err(INVALID.into());
            }
            lines.extend(more);
            proofs.push("nonneg_pos (eq_mul_pos gk (by grind) gp)".into());
        }
        lines.push(format!("exact ⟨{}⟩", proofs.join(", ")));
        Ok(lines)
    }
}

fn sample(piece: (Option<&Q>, Option<&Q>)) -> Q {
    match piece {
        (Some(lo), Some(hi)) => (lo + hi) / Q::from_integer(Int::from(2)),
        (Some(lo), None) => lo + Q::one(),
        (None, Some(hi)) => hi - Q::one(),
        (None, None) => Q::zero(),
    }
}

// Solved coordinates as quotients in the parameter. Divisors are the
// coefficients of the steps that solve for a coordinate with a variable
// coefficient. Each is a polynomial in the parameter alone.
struct Solved<'a> {
    axis: usize,
    closed: Vec<Option<Frac>>,
    divisors: Vec<Poly>,
    texts: Vec<String>,
    step: &'a [Step],
}

impl Solved<'_> {
    fn constant(&self, q: Q) -> Frac {
        Frac {
            num: trim(vec![q]),
            den: vec![0; self.divisors.len()],
        }
    }

    fn sum(&self, x: &Frac, y: &Frac) -> Frac {
        let den = (x.den.iter().zip(&y.den))
            .map(|(a, b)| *a.max(b))
            .collect::<Vec<_>>();
        let lift = |f: &Frac| {
            let mut num = f.num.clone();
            for (s, (have, want)) in f.den.iter().zip(&den).enumerate() {
                for _ in *have..*want {
                    num = mul(&num, &self.divisors[s]);
                }
            }
            num
        };
        Frac {
            num: add(&lift(x), &lift(y)),
            den,
        }
    }

    fn product(&self, x: &Frac, y: &Frac) -> Frac {
        Frac {
            num: mul(&x.num, &y.num),
            den: (x.den.iter().zip(&y.den)).map(|(a, b)| a + b).collect(),
        }
    }

    fn power(&self, x: &Frac, n: usize) -> Result<Frac> {
        if n > 64 {
            return Err(LIMIT.into());
        }
        let mut r = self.constant(Q::one());
        for _ in 0..n {
            r = self.product(&r, x);
            if r.num.len() > 4 * DEGREE {
                return Err(LIMIT.into());
            }
        }
        Ok(r)
    }

    fn coordinate(&self, k: usize) -> Result<Frac> {
        if k == self.axis {
            return Ok(Frac {
                num: vec![Q::zero(), Q::one()],
                den: vec![0; self.divisors.len()],
            });
        }
        self.closed[k].clone().ok_or_else(|| REFUSED.into())
    }

    fn sparse(&self, p: &Sparse) -> Result<Frac> {
        let mut r = self.constant(Q::zero());
        for (m, c) in p {
            let mut term = self.constant(c.clone());
            for (k, d) in m.iter().enumerate().filter(|(_, d)| **d > 0) {
                term = self.product(&term, &self.power(&self.coordinate(k)?, *d)?);
            }
            r = self.sum(&r, &term);
        }
        Ok(r)
    }

    fn frac(&self, e: &Expr) -> Result<Frac> {
        Ok(match e {
            Expr::Number(q) => self.constant(q.clone()),
            Expr::Variable(k) => self.coordinate(*k)?,
            Expr::Apply(op, x, y) => {
                let (a, b) = (self.frac(x)?, self.frac(y)?);
                match op {
                    '+' => self.sum(&a, &b),
                    '-' => self.sum(&a, &self.product(&self.constant(-Q::one()), &b)),
                    '*' => self.product(&a, &b),
                    '/' if b.num.len() == 1 && b.den.iter().all(|d| *d == 0) => {
                        self.product(&a, &self.constant(b.num[0].recip()))
                    }
                    _ => return Err(REFUSED.into()),
                }
            }
            Expr::Power(x, n) => self.power(&self.frac(x)?, *n)?,
            _ => return Err(REFUSED.into()),
        })
    }

    fn expand(&self, f: &Frac) -> Ratio {
        let mut den = vec![Q::one()];
        for (s, d) in f.den.iter().enumerate() {
            for _ in 0..*d {
                den = mul(&den, &self.divisors[s]);
            }
        }
        Ratio {
            num: f.num.clone(),
            den,
        }
    }

    // Each divisor of the expression joins the list after its own.
    fn ratio<'e>(&self, e: &'e Expr, divisors: &mut Vec<(&'e Expr, Ratio)>) -> Result<Ratio> {
        let check = |r: Ratio| {
            if r.num.len().max(r.den.len()) > 4 * DEGREE {
                Err(LIMIT.into())
            } else {
                Ok(r)
            }
        };
        let r = match e {
            Expr::Number(_) | Expr::Variable(_) => self.expand(&self.frac(e)?),
            Expr::Apply(op, x, y) => {
                let a = self.ratio(x, divisors)?;
                let b = self.ratio(y, divisors)?;
                match op {
                    '+' => Ratio {
                        num: add(&mul(&a.num, &b.den), &mul(&b.num, &a.den)),
                        den: mul(&a.den, &b.den),
                    },
                    '-' => Ratio {
                        num: add(
                            &mul(&a.num, &b.den),
                            &scale(&mul(&b.num, &a.den), &-Q::one()),
                        ),
                        den: mul(&a.den, &b.den),
                    },
                    '*' => Ratio {
                        num: mul(&a.num, &b.num),
                        den: mul(&a.den, &b.den),
                    },
                    '/' => {
                        if b.num.is_empty() {
                            return Err(INVALID.into());
                        }
                        if symbolic(y) {
                            divisors.push((
                                y,
                                Ratio {
                                    num: b.num.clone(),
                                    den: b.den.clone(),
                                },
                            ));
                        }
                        Ratio {
                            num: mul(&a.num, &b.den),
                            den: mul(&a.den, &b.num),
                        }
                    }
                    _ => return Err(REFUSED.into()),
                }
            }
            Expr::Power(x, n) => {
                if *n > 64 {
                    return Err(LIMIT.into());
                }
                let a = self.ratio(x, divisors)?;
                let mut r = Ratio {
                    num: vec![Q::one()],
                    den: vec![Q::one()],
                };
                for _ in 0..*n {
                    r = check(Ratio {
                        num: mul(&r.num, &a.num),
                        den: mul(&r.den, &a.den),
                    })?;
                }
                r
            }
            _ => return Err(REFUSED.into()),
        };
        check(r)
    }

    // The divisor of a quotient as the product of nonzero divisors, and a
    // proof that it is nonzero.
    fn divisor(&self, f: &Frac, t: &str) -> (String, String) {
        let mut text = None::<String>;
        let mut proof = None::<String>;
        for (s, d) in f.den.iter().enumerate().filter(|(_, d)| **d > 0) {
            let factor = format!("{} ^ {d}", self.texts[s].replace("\u{1}", t));
            let fact = format!("(pow_ne n{} {d})", self.variable(s));
            text = Some(match text {
                None => factor,
                Some(x) => format!("({x} * {factor})"),
            });
            proof = Some(match proof {
                None => fact,
                Some(x) => format!("(mul_ne {x} {fact})"),
            });
        }
        (
            text.unwrap_or_else(|| "(1 : K)".into()),
            proof.unwrap_or_else(|| "(by grind)".into()),
        )
    }

    // The step that introduced divisor s.
    fn variable(&self, s: usize) -> usize {
        let mut seen = 0;
        for (j, step) in self.step.iter().enumerate() {
            if sparse::occurs(step.a.keys()) != 0 {
                if seen == s {
                    return j;
                }
                seen += 1;
            }
        }
        unreachable!()
    }
}

impl Parameter {
    pub(in crate::goal) fn lean(
        &self,
        p: &Problem,
        answer: &Answer,
        left: &mut usize,
    ) -> Result<String> {
        let Answer::Extremum { value, example, .. } = answer else {
            return Err(INVALID.into());
        };
        if self.objective.kind != Kind::Real || p.original.len() != p.rows.len() {
            return Err(REFUSED.into());
        }
        let read = |s: &String| s.parse::<Q>().map_err(|_| INVALID);
        let value = read(value)?;
        let point = (p.vars.iter())
            .map(|v| read(example.get(v).ok_or(INVALID)?))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let objective = match (&p.objective, &p.target) {
            (Some(o), _) => &o.expr,
            (None, Some((e, _, _))) => e,
            _ => return Err(INVALID.into()),
        };
        let n = p.vars.len();
        let axis = self.axis;
        let plain = (0..n).map(|i| format!("v{i}")).collect::<Vec<_>>();
        // A variable coefficient may only involve the parameter, and each
        // solution only the parameter and coordinates solved later.
        let mut later = 0u64;
        for step in self.steps.iter().rev() {
            let a = sparse::occurs(step.a.keys());
            let b = sparse::occurs(step.b.keys());
            if a != 0 && a != 1 << axis || b & !(later | 1 << axis) != 0 {
                return Err(REFUSED.into());
            }
            later |= 1 << step.axis;
        }
        let variable_steps = (self.steps.iter())
            .map(|st| sparse::occurs(st.a.keys()) != 0)
            .collect::<Vec<_>>();
        let first_divisor = |j: usize| variable_steps[..j].iter().filter(|v| **v).count();
        let mut names = plain.clone();
        names[axis] = "\u{1}".into();
        let mut solved = Solved {
            axis,
            closed: vec![None; n],
            divisors: vec![],
            texts: vec![],
            step: &self.steps,
        };
        for step in self
            .steps
            .iter()
            .filter(|st| sparse::occurs(st.a.keys()) != 0)
        {
            solved.texts.push(render_sparse(&step.a, &names));
            let mut a = vec![];
            for (m, c) in &step.a {
                let k = m[axis];
                if a.len() <= k {
                    a.resize(k + 1, Q::zero());
                }
                a[k] += c;
            }
            solved.divisors.push(trim(a));
        }
        // Closed forms and the text Lean holds after each substitution.
        let mut nested = plain.clone();
        for (j, step) in self.steps.iter().enumerate().rev() {
            let b = solved.sparse(&step.b)?;
            let minus = solved.product(&solved.constant(-Q::one()), &b);
            let mut f = minus;
            if variable_steps[j] {
                f.den[first_divisor(j)] += 1;
            }
            let b_text = render_sparse(&step.b, &nested);
            nested[step.axis] = if variable_steps[j] {
                format!("(-{b_text} / {})", render_sparse(&step.a, &nested))
            } else {
                format!("(-{b_text})")
            };
            solved.closed[step.axis] = Some(f);
        }
        // The proof of the statement over every ordered field.
        let mut proof = vec![];
        let guards = (p.guards.iter())
            .filter(|g| !matches!(g.test, Test::Integer))
            .collect::<Vec<_>>();
        let g = if guards.is_empty() { "_g" } else { "g" };
        let used = self.steps.iter().map(|s| s.origin).collect::<Vec<_>>();
        let mut intro = format!("intro {g}");
        let mut leftover = vec![];
        for (i, e) in p.original.iter().enumerate() {
            let rows = &p.rows[i].0;
            if used.contains(&i) {
                intro += &format!(" h{i}");
            } else if rows.is_empty() {
                intro += &format!(" _h{i}");
            } else {
                intro += &format!(" h{i}");
                leftover.push((i, e));
            }
        }
        proof.push(intro);
        for (j, step) in self.steps.iter().enumerate() {
            let x = &plain[step.axis];
            let b = render_sparse(&step.b, &plain);
            if variable_steps[j] {
                let a = render_sparse(&step.a, &plain);
                proof.push(format!("have e{j} : {a} * {x} + {b} = 0 := by grind"));
                proof.push(format!("have n{j} : {a} ≠ 0 := by"));
                proof.push("  intro hz".into());
                proof.push("  grind".into());
                proof.push(format!("have s{j} := solve e{j} n{j}"));
            } else {
                proof.push(format!("have s{j} : {x} = -{b} := by grind"));
            }
            proof.push(format!("subst s{j}"));
        }
        // Conditions on the parameter.
        let mut t_names = plain.clone();
        t_names[axis] = "t".into();
        let mut facts = vec![];
        let mut args = vec![];
        let v_axis = plain[axis].clone();
        for (i, guard) in guards.iter().enumerate() {
            let f = solved.frac(&guard.expr)?;
            let (d_t, _) = solved.divisor(&f, "t");
            let (d_v, d_proof) = solved.divisor(&f, &v_axis);
            let relation = match guard.test {
                Test::Positive => Relation::Positive,
                Test::Nonnegative => Relation::Nonnegative,
                Test::Nonzero => Relation::Nonzero,
                Test::Integer => unreachable!(),
            };
            let expanded = solved.expand(&f);
            let poly = mul(&f.num, &expanded.den);
            let text = format!("{} * {d_t}", dense(&f.num, "t"));
            let h = part(g, i, guards.len());
            let n_v = dense(&f.num, &v_axis);
            proof.push(match relation {
                Relation::Positive => format!(
                    "have r{i} := rule_pos {h} (d := {d_v}) (n := {n_v}) (by grind) {d_proof}"
                ),
                Relation::Nonnegative => {
                    format!("have r{i} := rule_nonneg {h} (d := {d_v}) (n := {n_v}) (by grind)")
                }
                Relation::Nonzero => format!(
                    "have r{i} := rule_ne {h} (d := {d_v}) (n := {n_v}) (by grind) {d_proof}"
                ),
                Relation::Zero => unreachable!(),
            });
            args.push(format!("r{i}"));
            facts.push(Fact {
                poly,
                text,
                relation,
            });
        }
        for (j, step) in self.steps.iter().enumerate() {
            if variable_steps[j] {
                let s = first_divisor(j);
                facts.push(Fact {
                    poly: solved.divisors[s].clone(),
                    text: render_sparse(&step.a, &t_names),
                    relation: Relation::Nonzero,
                });
                args.push(format!("n{j}"));
            }
        }
        for (i, e) in &leftover {
            let f = solved.frac(e)?;
            if f.num.is_empty() {
                continue;
            }
            let (d_v, _) = solved.divisor(&f, &v_axis);
            let n_v = dense(&f.num, &v_axis);
            proof.push(format!(
                "have z{i} := rule_zero h{i} (d := {d_v}) (n := {n_v}) (by grind)"
            ));
            facts.push(Fact {
                poly: f.num.clone(),
                text: dense(&f.num, "t"),
                relation: Relation::Zero,
            });
            args.push(format!("z{i}"));
        }
        // The objective and the divisors that may not vanish.
        let mut divisors = vec![];
        let ratio = solved.ratio(objective, &mut divisors)?;
        let sigma = if p.task == Goal::Minimum {
            Q::one()
        } else {
            -Q::one()
        };
        let (vn, vd) = (
            Q::from_integer(value.numer().clone()),
            Q::from_integer(value.denom().clone()),
        );
        let gap = add(&scale(&ratio.num, &vd), &scale(&ratio.den, &-vn));
        let sign = scale(&mul(&gap, &ratio.den), &sigma);
        let line = Line {
            facts,
            nonzero: (divisors.iter().map(|(_, r)| r.num.clone()))
                .chain([ratio.den.clone()])
                .collect(),
            sign,
        };
        let pieces = line.theorem(left)?;
        let total = line.conclusions();
        proof.push(format!("have L := pieces {v_axis} {}", args.join(" ")));
        let mut finals = vec![];
        for (k, (e, r)) in divisors.iter().enumerate() {
            let text = render(e, &nested)?;
            proof.push(format!(
                "have dd{k} := ne_of_scaled (show {text} * {} = {} by grind) {}",
                dense(&r.den, &v_axis),
                dense(&r.num, &v_axis),
                part("L", k, total)
            ));
            finals.push(format!("dd{k}"));
        }
        let obj = render(objective, &nested)?;
        let v = number(&value);
        let diff = if p.task == Goal::Minimum {
            format!("{obj} - {v}")
        } else {
            format!("{v} - {obj}")
        };
        let den = dense(&ratio.den, &v_axis);
        proof.push(format!(
            "have key : ({diff}) * ({} * {den} ^ 2) = {} := by grind",
            number(&vd),
            dense(&line.sign, &v_axis)
        ));
        finals.push(format!(
            "nonneg_of_scaled key {} (mul_pos (by grind) (sq_pos {}))",
            part("L", total - 1, total),
            part("L", total - 2, total)
        ));
        proof.push(match finals.len() {
            1 => format!("exact {}", finals[0]),
            _ => format!("exact ⟨{}⟩", finals.join(", ")),
        });
        // The statement: one checked instance, then the bound.
        let mut facts = guards.iter().map(|g| g.claim()).collect::<Vec<_>>();
        facts.extend(
            p.original
                .iter()
                .map(|e| format!("{} = 0", e.lean_over("Rat"))),
        );
        for (e, _) in &divisors {
            facts.push(format!("{} ≠ 0", e.lean_over("Rat")));
        }
        facts.push(format!("{} = ({value} : Rat)", objective.lean_over("Rat")));
        let (facts, exact) = scalar::conjunction(&facts);
        let bind = (0..n)
            .map(|i| format!("let v{i} : Rat := {}; ", point[i]))
            .collect::<String>();
        let mut claim = p.order_claim();
        for e in &p.original {
            claim += &format!(" → {} = 0", render(e, &plain)?);
        }
        let mut conclusion = divisors
            .iter()
            .map(|(e, _)| Ok(format!("{} ≠ 0", render(e, &plain)?)))
            .collect::<Result<Vec<_>>>()?;
        let plain_obj = render(objective, &plain)?;
        conclusion.push(if p.task == Goal::Minimum {
            format!("0 ≤ {plain_obj} - {v}")
        } else {
            format!("0 ≤ {v} - {plain_obj}")
        });
        claim += &format!(" → {}", conclusion.join(" ∧ "));
        let vars = plain.join(" ");
        let params = format!("{ORDERED} ({vars} : K)");
        let body = indent(proof, 2).join("\n");
        let theorem = p.theorem(
            &params,
            &format!("({bind}{facts}) ∧ ({claim})"),
            &format!("And.intro {exact} (by\n{body})"),
        );
        Ok(format!(
            "{HEADER}{LIBRARY}\nopen Nietslov.Signs\n\n{pieces}\n\n{theorem}\n#print axioms certified\n"
        ))
    }
}
