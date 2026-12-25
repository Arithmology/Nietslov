//! Lean sources for turning points. The proof solves the equations in the
//! order of the elimination, reads every condition as the sign of a
//! polynomial in the remaining coordinate and decides each sign on the
//! pieces of the line between rational cut points. A factor without a
//! rational root keeps one sign on a piece, which the Bernstein coefficients
//! of a subdivision show. At an irrational turning point t the difference
//! from the value is (s - t)^2 times a polynomial in t modulo the polynomial
//! of t, and an interval narrowed around t fixes the sign of every
//! polynomial in t. Kernel and grind check every step.
use super::super::scalar;
use super::{
    charge,
    sparse::{self, Sparse},
    Answer, Expr, Goal, Kind, Parameter, Problem, Step, Test, Q,
};
use crate::{
    goal::{
        projection::{self, HEADER, ORDERED},
        AlgebraicNumber,
    },
    questions, Int, Result,
};
use num_traits::{One, Signed, Zero};
use std::collections::BTreeMap;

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
        out = add(
            &mul(&out, &[lo.clone(), w.clone()]),
            std::slice::from_ref(c),
        );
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
    wrong: &'static str,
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

    // An equation without the factors that it shares with a condition that
    // may not vanish, and the proof of each reduced equation. Their roots
    // need not be rational.
    fn reduced(&self, left: &mut usize) -> Result<(Self, Vec<String>)> {
        let mut facts = vec![];
        let mut lines = vec![];
        for (i, f) in self.facts.iter().enumerate() {
            let mut poly = f.poly.clone();
            let mut steps = vec![];
            let equation = f.relation == Relation::Zero && poly.len() > 1;
            let nonzero = (self.facts.iter().enumerate())
                .filter(|(_, g)| equation && g.relation == Relation::Nonzero && g.poly.len() > 1);
            for (j, g) in nonzero {
                while poly.len() > 1 {
                    let common = gcd(&poly, &g.poly, left)?;
                    if common.len() < 2 {
                        break;
                    }
                    poly = divide(&poly, &common, left)?.0;
                    let k = steps.len();
                    let text = dense(&common, "t");
                    steps.push(format!(
                        "have _g{i}_{k} : {text} ≠ 0 := fun h => _r{j} (by grind)"
                    ));
                }
            }
            let mut text = f.text.clone();
            if !steps.is_empty() {
                text = dense(&poly, "t");
                lines.extend(steps);
                lines.push(format!("have _z{i} : {text} = 0 := by grind"));
            }
            let relation = f.relation;
            facts.push(Fact {
                poly,
                text,
                relation,
            });
        }
        let line = Self {
            facts,
            nonzero: self.nonzero.clone(),
            sign: self.sign.clone(),
            wrong: self.wrong,
        };
        Ok((line, lines))
    }

    fn theorem(&self, left: &mut usize) -> Result<String> {
        let (line, mut lines) = self.reduced(left)?;
        let binders = (self.facts.iter().enumerate())
            .map(|(i, f)| format!(" (_r{i} : {})", f.relation.claim(&f.text)));
        let binders = binders.collect::<String>();
        line.cases(binders, &mut lines, left)
    }

    fn cases(&self, binders: String, lines: &mut Vec<String>, left: &mut usize) -> Result<String> {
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
        let goal = self.goal();
        let body = indent(std::mem::take(lines), 2).join("\n");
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
                return Err(self.wrong.into());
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
    fn divisor(&self, f: &Frac, t: &str, prefix: &str) -> (String, String) {
        let mut text = None::<String>;
        let mut proof = None::<String>;
        for (s, d) in f.den.iter().enumerate().filter(|(_, d)| **d > 0) {
            let factor = format!("{} ^ {d}", self.texts[s].replace("\u{1}", t));
            let fact = format!("(pow_ne {prefix}{} {d})", self.variable(s));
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

// The part both proofs share: the coordinates solved in the order of the
// elimination and the objective as a quotient in the parameter.
struct Setup<'a> {
    p: &'a Problem,
    param: &'a Parameter,
    plain: Vec<String>,
    variable: Vec<bool>,
    solved: Solved<'a>,
    objective: &'a Expr,
    guards: Vec<(&'a Expr, Relation, String)>,
}

impl<'a> Setup<'a> {
    fn new(param: &'a Parameter, p: &'a Problem) -> Result<Self> {
        if param.objective.kind != Kind::Real || p.original.len() != p.rows.len() {
            return Err(REFUSED.into());
        }
        let objective = match (&p.objective, &p.target) {
            (Some(o), _) => &o.expr,
            (None, Some((e, _, _))) => e,
            _ => return Err(INVALID.into()),
        };
        let n = p.vars.len();
        let axis = param.axis;
        let plain = (0..n).map(|i| format!("v{i}")).collect::<Vec<_>>();
        // A variable coefficient may only involve the parameter, and each
        // solution only the parameter and coordinates solved later.
        let mut later = 0u64;
        for step in param.steps.iter().rev() {
            let a = sparse::occurs(step.a.keys());
            let b = sparse::occurs(step.b.keys());
            if a != 0 && a != 1 << axis || b & !(later | 1 << axis) != 0 {
                return Err(REFUSED.into());
            }
            later |= 1 << step.axis;
        }
        let variable = (param.steps.iter())
            .map(|st| sparse::occurs(st.a.keys()) != 0)
            .collect::<Vec<_>>();
        let mut names = plain.clone();
        names[axis] = "\u{1}".into();
        let mut solved = Solved {
            axis,
            closed: vec![None; n],
            divisors: vec![],
            texts: vec![],
            step: &param.steps,
        };
        for step in param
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
        for (j, step) in param.steps.iter().enumerate().rev() {
            let b = solved.sparse(&step.b)?;
            let mut f = solved.product(&solved.constant(-Q::one()), &b);
            if variable[j] {
                f.den[variable[..j].iter().filter(|v| **v).count()] += 1;
            }
            solved.closed[step.axis] = Some(f);
        }
        let guards = (p.guards.iter())
            .filter_map(|g| {
                let relation = match g.test {
                    Test::Positive => Relation::Positive,
                    Test::Nonnegative => Relation::Nonnegative,
                    Test::Nonzero => Relation::Nonzero,
                    Test::Integer => return None,
                };
                Some((&g.expr, relation, g.claim()))
            })
            .collect();
        Ok(Self {
            p,
            param,
            plain,
            variable,
            solved,
            objective,
            guards,
        })
    }

    // The text of every coordinate once the solved ones are substituted.
    fn closed(&self, base: &[String]) -> Vec<String> {
        let mut nested = base.to_vec();
        for (j, step) in self.param.steps.iter().enumerate().rev() {
            let b = render_sparse(&step.b, &nested);
            nested[step.axis] = if self.variable[j] {
                format!("(-{b} / {})", render_sparse(&step.a, &nested))
            } else {
                format!("(-{b})")
            };
        }
        nested
    }

    // The proof that solves the coordinates and reads every condition as
    // the sign of a polynomial in the parameter, the facts of the line and
    // the hypotheses that prove them.
    fn bound(&self, binders: &str, proof: &mut Vec<String>) -> Result<(Vec<Fact>, Vec<String>)> {
        let p = self.p;
        let plain = &self.plain;
        let solved = &self.solved;
        let steps = &self.param.steps;
        let axis = self.param.axis;
        let g = if self.guards.is_empty() { "_g" } else { "g" };
        let used = steps.iter().map(|s| s.origin).collect::<Vec<_>>();
        let mut intro = format!("intro {binders}{g}");
        let mut leftover = vec![];
        for (i, e) in p.original.iter().enumerate() {
            if used.contains(&i) {
                intro += &format!(" h{i}");
            } else if p.rows[i].0.is_empty() {
                intro += &format!(" _h{i}");
            } else {
                intro += &format!(" h{i}");
                leftover.push((i, e));
            }
        }
        proof.push(intro);
        for (j, step) in steps.iter().enumerate() {
            let x = &plain[step.axis];
            let b = render_sparse(&step.b, plain);
            if self.variable[j] {
                let a = render_sparse(&step.a, plain);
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
        let mut t_names = plain.clone();
        t_names[axis] = "t".into();
        let mut facts = vec![];
        let mut args = vec![];
        let v_axis = &plain[axis];
        let total = self.guards.len();
        for (i, (expr, relation, _)) in self.guards.iter().enumerate() {
            let f = solved.frac(expr)?;
            let (d_t, _) = solved.divisor(&f, "t", "n");
            let (d_v, d_proof) = solved.divisor(&f, v_axis, "n");
            let poly = mul(&f.num, &solved.expand(&f).den);
            let text = format!("{} * {d_t}", dense(&f.num, "t"));
            let h = part(g, i, total);
            let n_v = dense(&f.num, v_axis);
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
                relation: *relation,
            });
        }
        for (j, step) in steps.iter().enumerate() {
            if self.variable[j] {
                let s = self.variable[..j].iter().filter(|v| **v).count();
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
            let (d_v, _) = solved.divisor(&f, v_axis, "n");
            let n_v = dense(&f.num, v_axis);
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
        Ok((facts, args))
    }

    // The bound at a rational turning point.
    fn rational(
        &self,
        value: &str,
        example: &BTreeMap<String, String>,
        left: &mut usize,
    ) -> Result<String> {
        let p = self.p;
        let read = |s: &str| s.parse::<Q>().map_err(|_| INVALID);
        let value = read(value)?;
        let point = (p.vars.iter())
            .map(|v| read(example.get(v).ok_or(INVALID)?))
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let n = p.vars.len();
        let plain = &self.plain;
        let v_axis = &plain[self.param.axis];
        let nested = self.closed(plain);
        let mut proof = vec![];
        let (facts, args) = self.bound("", &mut proof)?;
        // The objective and the divisors that may not vanish.
        let mut divisors = vec![];
        let ratio = self.solved.ratio(self.objective, &mut divisors)?;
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
            wrong: INVALID,
        };
        let pieces = line.theorem(left)?;
        let total = line.conclusions();
        proof.push(format!("have L := pieces {v_axis} {}", args.join(" ")));
        let mut finals = vec![];
        for (k, (e, r)) in divisors.iter().enumerate() {
            let text = render(e, &nested)?;
            proof.push(format!(
                "have dd{k} := ne_of_scaled (show {text} * {} = {} by grind) {}",
                dense(&r.den, v_axis),
                dense(&r.num, v_axis),
                part("L", k, total)
            ));
            finals.push(format!("dd{k}"));
        }
        let obj = render(self.objective, &nested)?;
        let v = number(&value);
        let diff = if p.task == Goal::Minimum {
            format!("{obj} - {v}")
        } else {
            format!("{v} - {obj}")
        };
        let den = dense(&ratio.den, v_axis);
        proof.push(format!(
            "have key : ({diff}) * ({} * {den} ^ 2) = {} := by grind",
            number(&vd),
            dense(&line.sign, v_axis)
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
        let mut facts = self.guards.iter().map(|g| g.2.clone()).collect::<Vec<_>>();
        facts.extend(
            p.original
                .iter()
                .map(|e| format!("{} = 0", e.lean_over("Rat"))),
        );
        for (e, _) in &divisors {
            facts.push(format!("{} ≠ 0", e.lean_over("Rat")));
        }
        facts.push(format!(
            "{} = ({value} : Rat)",
            self.objective.lean_over("Rat")
        ));
        let (facts, exact) = scalar::conjunction(&facts);
        let bind = (0..n)
            .map(|i| format!("let v{i} : Rat := {}; ", point[i]))
            .collect::<String>();
        let mut claim = p.order_claim();
        for e in &p.original {
            claim += &format!(" → {} = 0", render(e, plain)?);
        }
        let mut conclusion = divisors
            .iter()
            .map(|(e, _)| Ok(format!("{} ≠ 0", render(e, plain)?)))
            .collect::<Result<Vec<_>>>()?;
        let plain_obj = render(self.objective, plain)?;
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

    // The bound at an irrational turning point t, the only root of its
    // polynomial between two rationals. Where the objective is n/d in the
    // parameter, n(s)d(t) - n(t)d(s) is (s - t)^2 w(t) modulo the
    // polynomial of t, because t is a critical point.
    fn algebraic(
        &self,
        value: &AlgebraicNumber,
        example: &BTreeMap<String, AlgebraicNumber>,
        left: &mut usize,
    ) -> Result<String> {
        let p = self.p;
        let axis = self.param.axis;
        let solved = &self.solved;
        let numbers = (p.vars.iter())
            .map(|v| parse(example.get(v).ok_or(INVALID)?))
            .collect::<Result<Vec<_>>>()?;
        let (q, lo, hi) = numbers[axis].clone();
        if lo >= hi || q.len() < 3 {
            return Err(REFUSED.into());
        }
        let value = parse(value)?;
        let plain = &self.plain;
        let v_axis = &plain[axis];
        let mut t_names = plain.clone();
        t_names[axis] = "t".into();
        let at_t = self.closed(&t_names);
        let at_v = self.closed(plain);
        let modulo = |x: &[Q], left: &mut usize| -> Result<Poly> { Ok(divide(x, &q, left)?.1) };
        // The objective as a reduced quotient in the parameter.
        let mut divisors = vec![];
        let ratio = solved.ratio(self.objective, &mut divisors)?;
        let common = gcd(&ratio.num, &ratio.den, left)?;
        let (num, den) = match common.len() {
            0 => return Err(INVALID.into()),
            1 => (ratio.num.clone(), ratio.den.clone()),
            _ => (
                divide(&ratio.num, &common, left)?.0,
                divide(&ratio.den, &common, left)?.0,
            ),
        };
        let sigma = if p.task == Goal::Minimum {
            Q::one()
        } else {
            -Q::one()
        };
        let zero = Q::zero();
        let crossed = (0..num.len().max(den.len()))
            .map(|k| {
                let (a, b) = (num.get(k).unwrap_or(&zero), den.get(k).unwrap_or(&zero));
                add(&scale(&den, a), &scale(&num, &-b))
            })
            .collect::<Vec<_>>();
        let w = over_difference(&crossed).ok_or(INVALID)?;
        let mut diagonal = vec![];
        for (k, c) in w.iter().enumerate() {
            charge(left, c.len() + k)?;
            diagonal = add(&diagonal, &mul(c, &monomial(k)));
        }
        if !modulo(&diagonal, left)?.is_empty() {
            return Err(REFUSED.into());
        }
        let mut rest = w;
        if let Some(first) = rest.first_mut() {
            *first = add(first, &scale(&diagonal, &-Q::one()));
        }
        let v = over_difference(&rest).ok_or(INVALID)?;
        for c in v.iter().skip(1) {
            if !modulo(c, left)?.is_empty() {
                return Err(REFUSED.into());
            }
        }
        let v0 = modulo(v.first().map_or(&[][..], Vec::as_slice), left)?;
        let u = modulo(&scale(&mul(&v0, &den), &sigma), left)?;
        // Facts about the parameter near t, each a polynomial of one sign.
        let mut located = Located { polys: vec![] };
        let denominator = located.push(den.clone(), true)?;
        let weight = located.push(u.clone(), true)?;
        let mut proof = vec![
            "intro t hq hl hh".to_string(),
            "have T := located t hq hl hh".into(),
        ];
        for (s, d) in solved.divisors.iter().enumerate() {
            let k = located.push(d.clone(), true)?;
            let j = solved.variable(s);
            proof.push(format!(
                "have a{j} : {} ≠ 0 := by",
                solved.texts[s].replace('\u{1}', "t")
            ));
            proof.extend([
                format!("  have := ⟪T{k}⟫"),
                "  intro hz".into(),
                "  grind".into(),
            ]);
        }
        let den_t = dense(&den, "t");
        proof.extend([
            format!("have dt : {den_t} ≠ 0 := by"),
            format!("  have := ⟪T{denominator}⟫"),
            "  intro hz".into(),
            "  grind".into(),
        ]);
        let mut claims = vec![];
        let mut proofs = vec![];
        for (expr, relation, _) in &self.guards {
            let f = solved.frac(expr)?;
            let e = render(expr, &at_t)?;
            let (d_text, d_proof) = solved.divisor(&f, "t", "a");
            let scaled = mul(&f.num, &solved.expand(&f).den);
            let vanishes = modulo(&f.num, left)?.is_empty();
            proofs.push(match relation {
                Relation::Nonnegative if vanishes => "by grind".to_string(),
                _ if vanishes => return Err(INVALID.into()),
                Relation::Positive | Relation::Nonnegative => {
                    let k = located.push(scaled.clone(), false)?;
                    let (lemma, fact) = match relation {
                        Relation::Positive => ("pos_of_scaled", format!("⟪T{k}⟫")),
                        _ => ("nonneg_of_scaled", format!("(nonneg_pos ⟪T{k}⟫)")),
                    };
                    format!(
                        "{lemma} (show {e} * ({d_text}) ^ 2 = {} by grind) {fact} (sq_pos {d_proof})",
                        dense(&scaled, "t")
                    )
                }
                Relation::Nonzero => {
                    let k = located.push(f.num.clone(), true)?;
                    format!(
                        "ne_of_scaled (show {e} * {d_text} = {} by grind) (by have := ⟪T{k}⟫; intro hz; grind)",
                        dense(&f.num, "t")
                    )
                }
                Relation::Zero => unreachable!(),
            });
            claims.push(relation.claim(&e));
        }
        for e in &p.original {
            if !modulo(&solved.frac(e)?.num, left)?.is_empty() {
                return Err(INVALID.into());
            }
            claims.push(format!("{} = 0", render(e, &at_t)?));
            proofs.push("by grind".into());
        }
        for (e, r) in &divisors {
            if modulo(&r.num, left)?.is_empty() {
                return Err(INVALID.into());
            }
            let k = located.push(r.num.clone(), true)?;
            let text = render(e, &at_t)?;
            claims.push(format!("{text} ≠ 0"));
            proofs.push(format!(
                "ne_of_scaled (show {text} * {} = {} by grind) (by have := ⟪T{k}⟫; intro hz; grind)",
                dense(&r.den, "t"),
                dense(&r.num, "t")
            ));
        }
        let z = render(self.objective, &at_t)?;
        let mut describe = |e: &str,
                            quotient: (&Poly, &Poly),
                            divisor: (&str, &str),
                            number: &(Poly, Q, Q),
                            left: &mut usize|
         -> Result<(String, String)> {
            let ((num, den), (d_text, d_proof), (poly, lo, hi)) = (quotient, divisor, number);
            if lo == hi {
                if !modulo(&add(num, &scale(den, &-lo.clone())), left)?.is_empty() {
                    return Err(INVALID.into());
                }
                return Ok((format!("{e} = {}", self::number(lo)), "by grind".into()));
            }
            let degree = poly.len() - 1;
            let mut cleared = vec![];
            for (k, c) in poly.iter().enumerate() {
                charge(left, num.len() * den.len() * (degree + 1))?;
                let term = mul(&power(num, k), &power(den, degree - k));
                cleared = add(&cleared, &scale(&term, c));
            }
            if !modulo(&cleared, left)?.is_empty() {
                return Err(INVALID.into());
            }
            let low = mul(&add(num, &scale(den, &-lo.clone())), den);
            let high = mul(&add(&scale(den, hi), &scale(num, &-Q::one())), den);
            let (kl, kh) = (
                located.push(low.clone(), false)?,
                located.push(high.clone(), false)?,
            );
            let (l, h) = (self::number(lo), self::number(hi));
            let bound = |text: String, poly: &Poly, k: usize| {
                format!(
                    "(by have := pos_of_scaled (show ({text}) * ({d_text}) ^ 2 = {} by grind) ⟪T{k}⟫ (sq_pos {d_proof}); grind)",
                    dense(poly, "t")
                )
            };
            Ok((
                format!("{} = 0 ∧ {l} < {e} ∧ {e} < {h}", dense(poly, e)),
                format!(
                    "⟨(by grind), {}, {}⟩",
                    bound(format!("{e} - {l}"), &low, kl),
                    bound(format!("{h} - {e}"), &high, kh)
                ),
            ))
        };
        let (claim, proof_text) = describe(&z, (&num, &den), (&den_t, "dt"), &value, left)?;
        claims.push(claim);
        proofs.push(proof_text);
        let q_t = dense(&q, "t");
        let (l, h) = (number(&lo), number(&hi));
        for (i, x) in at_t.iter().enumerate() {
            if i == axis {
                claims.push(format!("{q_t} = 0 ∧ {l} < t ∧ t < {h}"));
                proofs.push("⟨hq, hl, hh⟩".into());
                continue;
            }
            let f = solved.coordinate(i)?;
            let (d_text, d_proof) = solved.divisor(&f, "t", "a");
            let d = solved.expand(&f).den;
            let (claim, proof_text) =
                describe(x, (&f.num, &d), (&d_text, &d_proof), &numbers[i], left)?;
            claims.push(claim);
            proofs.push(proof_text);
        }
        drop(describe);
        // The located theorem: narrow the interval until every fact keeps
        // one sign on it, then read each sign off its Bernstein coefficients.
        let (a, b, signs) = narrow(&q, &lo, &hi, &located.polys, left)?;
        if signs[denominator] != signs[weight] {
            return Err(INVALID.into());
        }
        let facts = (located.polys.iter().zip(&signs))
            .map(|((poly, _), s)| scale(poly, &Q::from_integer(Int::from(*s))))
            .collect::<Vec<_>>();
        let mut body = vec![];
        // The polynomial of t keeps the sign of an end between it and the
        // narrowed interval.
        let outside = |from: &Q, to: &Q, end: &Q, left: &mut usize| -> Result<Vec<String>> {
            let at_end = at(&q, end);
            if at_end.is_zero() {
                return Err(REFUSED.into());
            }
            let side = scale(
                &q,
                &if at_end.is_positive() {
                    Q::one()
                } else {
                    -Q::one()
                },
            );
            let mut certifier = Certifier { left, leaves: 0 };
            let tree = certifier
                .certify(&side, Some(from), Some(to), 0)?
                .ok_or(REFUSED)?;
            let mut lines = vec![format!("have x : 0 < {} := by", dense(&side, "t"))];
            lines.extend(indent(tree_lines(&tree, side.len() - 1), 2));
            lines.push("grind".into());
            Ok(lines)
        };
        if a > lo {
            body.push(format!("have na : {} < t := by", number(&a)));
            body.push(format!("  rcases cases t {} with c | c | c", number(&a)));
            let mut first = vec!["exfalso".to_string()];
            first.extend(outside(&lo, &a, &lo, left)?);
            body.extend(indent(bullet(first), 2));
            body.extend(indent(
                bullet(vec!["exfalso".into(), "subst c".into(), "grind".into()]),
                2,
            ));
            body.push("  · exact c".into());
        }
        if b < hi {
            body.push(format!("have nb : t < {} := by", number(&b)));
            body.push(format!("  rcases cases t {} with c | c | c", number(&b)));
            body.push("  · exact c".into());
            body.extend(indent(
                bullet(vec!["exfalso".into(), "subst c".into(), "grind".into()]),
                2,
            ));
            let mut last = vec!["exfalso".to_string()];
            last.extend(outside(&b, &hi, &hi, left)?);
            body.extend(indent(bullet(last), 2));
        }
        for (k, fact) in facts.iter().enumerate() {
            let mut certifier = Certifier { left, leaves: 0 };
            let tree = certifier
                .certify(fact, Some(&a), Some(&b), 0)?
                .ok_or(LIMIT)?;
            body.push(format!("have f{k} : 0 < {} := by", dense(fact, "t")));
            body.extend(indent(tree_lines(&tree, fact.len() - 1), 2));
        }
        let names = (0..facts.len())
            .map(|k| format!("f{k}"))
            .collect::<Vec<_>>();
        body.push(match names.len() {
            1 => format!("exact {}", names[0]),
            _ => format!("exact ⟨{}⟩", names.join(", ")),
        });
        let statement = (facts.iter())
            .map(|f| format!("0 < {}", dense(f, "t")))
            .collect::<Vec<_>>()
            .join(" ∧ ");
        let located_theorem = format!(
            "theorem located{ORDERED} (t : K) (_hq : {q_t} = 0) (_hl : {l} < t) (_hh : t < {h}) : {statement} := by\n{}",
            indent(body, 2).join("\n")
        );
        // The bound for every point that meets the conditions.
        for (k, (claim, proof_text)) in claims.iter().zip(&proofs).enumerate() {
            proof.push(format!("have p{k} : {claim} := {proof_text}"));
        }
        let point = (0..claims.len())
            .map(|k| format!("p{k}"))
            .collect::<Vec<_>>();
        proof.push(match point.len() {
            1 => format!("refine ⟨{}, ?_⟩", point[0]),
            _ => format!("refine ⟨⟨{}⟩, ?_⟩", point.join(", ")),
        });
        let binders = plain.iter().map(|v| format!("{v} ")).collect::<String>();
        let (facts_line, args) = self.bound(&binders, &mut proof)?;
        let s_sign = Q::from_integer(Int::from(signs[denominator]));
        let line = Line {
            facts: facts_line,
            nonzero: (divisors.iter().map(|(_, r)| r.num.clone()))
                .chain([den.clone()])
                .collect(),
            sign: scale(&den, &s_sign),
            wrong: REFUSED,
        };
        let pieces = line.theorem(left)?;
        let total = line.conclusions();
        proof.push(format!("have L := pieces {v_axis} {}", args.join(" ")));
        let mut finals = vec![];
        for (k, (e, r)) in divisors.iter().enumerate() {
            let text = render(e, &at_v)?;
            proof.push(format!(
                "have dd{k} := ne_of_scaled (show {text} * {} = {} by grind) {}",
                dense(&r.den, v_axis),
                dense(&r.num, v_axis),
                part("L", k, total)
            ));
            finals.push(format!("dd{k}"));
        }
        let obj = render(self.objective, &at_v)?;
        let diff = if p.task == Goal::Minimum {
            format!("{obj} - {z}")
        } else {
            format!("{z} - {obj}")
        };
        proof.push(format!(
            "have key : ({diff}) * (({}) ^ 2 * ({den_t}) ^ 2) = ({v_axis} - t) ^ 2 * {} * {} := by grind",
            dense(&den, v_axis),
            dense(&line.sign, v_axis),
            dense(&facts[weight], "t")
        ));
        finals.push(format!(
            "nonneg_of_scaled key (mul_nonneg (mul_nonneg (sq_nonneg ({v_axis} - t)) {}) (nonneg_pos ⟪T{weight}⟫)) (mul_pos (sq_pos {}) (sq_pos dt))",
            part("L", total - 1, total),
            part("L", total - 2, total)
        ));
        proof.push(match finals.len() {
            1 => format!("exact {}", finals[0]),
            _ => format!("exact ⟨{}⟩", finals.join(", ")),
        });
        // The statement: a root of the polynomial of t lies between the
        // rationals, and at any such root the point is a minimum.
        let rat = |x: &Q| {
            format!(
                "(let t : Rat := {}; {})",
                rational(x),
                dense(&q, "t").replace(" : K)", " : Rat)")
            )
        };
        let exists = format!("{} * {} < 0", rat(&lo), rat(&hi));
        let mut claim = p.order_claim();
        for e in &p.original {
            claim += &format!(" → {} = 0", render(e, plain)?);
        }
        let mut conclusion = divisors
            .iter()
            .map(|(e, _)| Ok(format!("{} ≠ 0", render(e, plain)?)))
            .collect::<Result<Vec<_>>>()?;
        let plain_obj = render(self.objective, plain)?;
        conclusion.push(if p.task == Goal::Minimum {
            format!("0 ≤ {plain_obj} - {z}")
        } else {
            format!("0 ≤ {z} - {plain_obj}")
        });
        claim += &format!(" → {}", conclusion.join(" ∧ "));
        let vars = plain.join(" ");
        let statement = format!(
            "({exists}) ∧ (∀ t : K, {q_t} = 0 → {l} < t → t < {h} → ({}) ∧ (∀ {vars} : K, {claim}))",
            (claims.iter().map(|c| format!("({c})")))
                .collect::<Vec<_>>()
                .join(" ∧ ")
        );
        let mut body = indent(proof, 2).join("\n");
        let n_facts = facts.len();
        for k in (0..n_facts).rev() {
            body = body.replace(&format!("⟪T{k}⟫"), &part("T", k, n_facts));
        }
        let theorem = p.theorem(
            ORDERED,
            &statement,
            &format!("And.intro (by decide +kernel) (by\n{body})"),
        );
        Ok(format!(
            "{HEADER}{LIBRARY}\nopen Nietslov.Signs\n\n{located_theorem}\n\n{pieces}\n\n{theorem}\n#print axioms certified\n"
        ))
    }
}

fn bullet(lines: Vec<String>) -> Vec<String> {
    let mut it = lines.into_iter();
    let mut out = vec![format!("· {}", it.next().unwrap_or_default())];
    out.extend(indent(it.collect(), 2));
    out
}

fn rational(x: &Q) -> String {
    format!("({x} : Rat)")
}

fn monomial(k: usize) -> Poly {
    let mut p = vec![Q::zero(); k];
    p.push(Q::one());
    p
}

fn power(p: &[Q], k: usize) -> Poly {
    (0..k).fold(vec![Q::one()], |r, _| mul(&r, p))
}

fn parse(a: &AlgebraicNumber) -> Result<(Poly, Q, Q)> {
    let read = |s: &String| s.parse::<Q>().map_err(|_| INVALID);
    let poly = (a.polynomial.iter())
        .map(read)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    Ok((trim(poly), read(&a.lower)?, read(&a.upper)?))
}

// The quotient and remainder of a by q.
fn divide(a: &[Q], q: &[Q], left: &mut usize) -> Result<(Poly, Poly)> {
    let q = trim(q.to_vec());
    let Some(lead) = q.last().cloned() else {
        return Err(INVALID.into());
    };
    let mut r = trim(a.to_vec());
    let mut quotient = vec![Q::zero(); (r.len() + 1).saturating_sub(q.len())];
    while r.len() >= q.len() {
        charge(left, r.len())?;
        let c = r.last().unwrap() / &lead;
        let shift = r.len() - q.len();
        for (i, x) in q.iter().enumerate() {
            r[shift + i] -= &c * x;
        }
        quotient[shift] = c;
        r.pop();
        r = trim(r);
    }
    Ok((trim(quotient), r))
}

fn gcd(a: &[Q], b: &[Q], left: &mut usize) -> Result<Poly> {
    let (mut a, mut b) = (trim(a.to_vec()), trim(b.to_vec()));
    while !b.is_empty() {
        let r = divide(&a, &b, left)?.1;
        (a, b) = (b, r);
    }
    Ok(match a.last().cloned() {
        Some(lead) => scale(&a, &lead.recip()),
        None => a,
    })
}

// The quotient by s - t of a polynomial in s whose coefficients are
// polynomials in t, if it divides exactly.
fn over_difference(c: &[Poly]) -> Option<Vec<Poly>> {
    let Some((first, rest)) = c.split_first() else {
        return Some(vec![]);
    };
    let t = [Q::zero(), Q::one()];
    let mut quotient = vec![vec![]; rest.len()];
    let mut carry: Poly = vec![];
    for k in (0..rest.len()).rev() {
        carry = add(&rest[k], &mul(&t, &carry));
        quotient[k] = carry.clone();
    }
    add(first, &mul(&t, &carry)).is_empty().then_some(quotient)
}

// Facts about the parameter near the turning point: polynomials that keep
// one sign there, some of them positive by the claim.
struct Located {
    polys: Vec<(Poly, bool)>,
}

impl Located {
    fn push(&mut self, p: Poly, free: bool) -> Result<usize> {
        if p.is_empty() {
            return Err(INVALID.into());
        }
        self.polys.push((p, free));
        Ok(self.polys.len() - 1)
    }
}

// Halve the interval around the root of q until every polynomial has
// Bernstein coefficients of one sign there, and return those signs.
fn narrow(
    q: &[Q],
    lo: &Q,
    hi: &Q,
    polys: &[(Poly, bool)],
    left: &mut usize,
) -> Result<(Q, Q, Vec<i64>)> {
    let (mut a, mut b) = (lo.clone(), hi.clone());
    let below = at(q, &a).is_positive();
    let two = Q::from_integer(Int::from(2));
    'halve: for _ in 0..96 {
        let mut signs = vec![];
        for (p, free) in polys {
            charge(left, p.len() * p.len())?;
            let coefficients = bernstein(p, &a, &b);
            if coefficients.iter().all(Q::is_positive) {
                signs.push(1);
            } else if coefficients.iter().all(Q::is_negative) {
                if !free {
                    return Err(INVALID.into());
                }
                signs.push(-1);
            } else {
                let mid = (&a + &b) / &two;
                let s = at(q, &mid);
                if s.is_zero() {
                    return Err(REFUSED.into());
                }
                if s.is_positive() == below {
                    a = mid;
                } else {
                    b = mid;
                }
                continue 'halve;
            }
        }
        return Ok((a, b, signs));
    }
    Err(LIMIT.into())
}

impl Parameter {
    pub(in crate::goal) fn lean(
        &self,
        p: &Problem,
        answer: &Answer,
        left: &mut usize,
    ) -> Result<String> {
        let setup = Setup::new(self, p)?;
        match answer {
            Answer::Extremum { value, example, .. } => setup.rational(value, example, left),
            Answer::AlgebraicExtremum { value, example } => setup.algebraic(value, example, left),
            _ => Err(INVALID.into()),
        }
    }
}
