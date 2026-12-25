//! Lean sources for the integer points of a polynomial system. Completed
//! squares, linear conditions and factored curves give a range to every
//! coordinate that no equation determines, and the kernel visits each
//! candidate in the box. A modulus is checked class by class and a point by
//! substitution. Nothing here depends on a question.
use super::{
    charge, completed, degree, evaluate, mask, minus, quadratic, sparse, split, Answer, Expr, Int,
    Problem, Range, System, Terms, Test, INVALID, Q,
};
use crate::{
    goal::{
        coordinate,
        finite::{integer_expr, Domain},
        CompositionPlan,
    },
    Result,
};
use num_integer::Integer;
use num_traits::{One, Signed, ToPrimitive, Zero};
use std::collections::BTreeMap;

const LIBRARY: &str = include_str!("../lean/Integers.lean");
const HEADER: &str = "import Std\nset_option maxHeartbeats 16000000\nset_option maxRecDepth 8192\n";
/// The most candidates the kernel visits and the most points it lists.
const CANDIDATES: u64 = 1 << 14;
const POINTS: usize = 1 << 10;
const LIMIT: &str = "Lean table limit";
const COUNT: &str = "no Lean export for an integer count";
const EMPTY: &str = "no Lean export for model infeasibility";
const WITNESS: &str = "no Lean export for a model witness";
const SQUARE: &str = "Lean.Grind.OrderedRing.sq_nonneg";

impl Problem {
    /// A Lean source for the number of integer points, for one point, or for
    /// the absence of points, given the plan that showed it.
    pub(in crate::goal) fn integer_lean(
        &self,
        answer: &Answer,
        plan: Option<CompositionPlan>,
        left: &mut usize,
    ) -> Result<String> {
        match answer {
            Answer::Witness { values } => witness(self, values),
            Answer::Count { count } => Model::new(self).ok_or(COUNT)?.count(count, left),
            Answer::Empty => {
                let model = Model::new(self).ok_or(EMPTY)?;
                match plan {
                    Some(CompositionPlan::Residues { modulus }) => model.residues(modulus),
                    _ => model.empty(left),
                }
            }
            _ => Err(INVALID.into()),
        }
    }
}

// A polynomial with these names for the coordinates.
fn render(p: &Terms, names: &[String]) -> String {
    let terms = p.iter().filter(|(_, c)| !c.is_zero()).map(|(m, c)| {
        let mut factors = vec![format!("({c} : Int)")];
        for (i, k) in m.iter().enumerate() {
            match k {
                0 => {}
                1 => factors.push(names[i].clone()),
                k => factors.push(format!("{} ^ {k}", names[i])),
            }
        }
        factors.join(" * ")
    });
    let terms = terms.collect::<Vec<_>>();
    if terms.is_empty() {
        "(0 : Int)".into()
    } else {
        format!("({})", terms.join(" + "))
    }
}

// A declared expression with integer coefficients, as it is written for
// any other field.
fn expr(e: &Expr, names: &[String]) -> String {
    match e {
        Expr::Number(q) => format!("({q} : Int)"),
        Expr::Variable(i) => names[*i].clone(),
        Expr::Apply(op, a, b) => format!("({} {op} {})", expr(a, names), expr(b, names)),
        Expr::Power(a, k) => format!("({} ^ {k})", expr(a, names)),
        Expr::Variance { .. } | Expr::Scalar(..) => {
            unreachable!("integer_expr rejects reductions")
        }
    }
}

// Sums, products, powers and division by a nonzero number.
fn rational(e: &Expr) -> bool {
    match e {
        Expr::Number(_) | Expr::Variable(_) => true,
        Expr::Apply('/', a, b) => rational(a) && matches!(&**b, Expr::Number(q) if !q.is_zero()),
        Expr::Apply(_, a, b) => rational(a) && rational(b),
        Expr::Power(a, _) => rational(a),
        Expr::Variance { .. } | Expr::Scalar(..) => false,
    }
}

fn coordinates(n: usize, prefix: &str) -> Vec<String> {
    (0..n).map(|i| format!("{prefix}{i}")).collect()
}

fn tuple(parts: &[String]) -> String {
    match parts {
        [x] => x.clone(),
        _ => format!("({})", parts.join(", ")),
    }
}

// The coordinates of a tuple p.
fn projections(n: usize) -> Vec<String> {
    let project = |i: usize| {
        if n == 1 {
            return "p".to_string();
        }
        let last = if i + 1 < n { ".1" } else { "" };
        format!("p{}{last}", ".2".repeat(i))
    };
    (0..n).map(project).collect()
}

// The k-th of a right-nested conjunction of this many parts.
fn part(k: usize, parts: usize) -> String {
    let last = if k + 1 < parts { ".1" } else { "" };
    format!("{}{last}", ".2".repeat(k))
}

fn source(p: &Problem, library: bool, defs: &str, claim: &str, proof: &str) -> String {
    let library = if library {
        format!("{LIBRARY}\nopen Nietslov.Integers\n\n")
    } else {
        String::new()
    };
    let theorem = p.theorem("", claim, proof);
    format!("{HEADER}{library}{defs}{theorem}\n#print axioms certified\n")
}

// A point is checked by substitution, over the integers if every
// coordinate is one and over the rationals otherwise.
fn witness(p: &Problem, values: &BTreeMap<String, String>) -> Result<String> {
    let n = p.vars.len();
    let read = |k: &String| values.get(k)?.parse::<Q>().ok();
    let point = p.vars.iter().map(read).collect::<Option<Vec<_>>>();
    let point = point.ok_or(INVALID)?;
    let names = coordinates(n, "v");
    let binders = names.join(" ");
    let model = Model::new(p).filter(|_| point.iter().all(Q::is_integer));
    let (field, pred) = if let Some(model) = &model {
        ("Int", model.conditions(&names))
    } else {
        let exprs = p.original.iter().chain(p.guards.iter().map(|g| &g.expr));
        if n == 0 || !exprs.into_iter().all(rational) {
            return Err(WITNESS.into());
        }
        let rows = p
            .original
            .iter()
            .map(|e| format!("{} = 0", e.lean_over("Rat")));
        let facts = rows.chain(p.guards.iter().map(|g| g.claim()));
        ("Rat", conjunction(facts.collect()))
    };
    let values = point.iter().map(|x| format!("({x} : {field})"));
    let proof = format!(
        "⟨{}, by decide +kernel⟩",
        values.collect::<Vec<_>>().join(", ")
    );
    let claim = format!("∃ {binders} : {field}, {pred}");
    Ok(source(p, false, "", &claim, &proof))
}

fn conjunction(facts: Vec<String>) -> String {
    if facts.is_empty() {
        "True".into()
    } else {
        facts.join(" ∧ ")
    }
}

// Integer coordinates and conditions with integer coefficients.
struct Model<'a> {
    p: &'a Problem,
    system: System,
    // Coordinates that are nonnegative because the index starts from zero.
    implied: Vec<usize>,
}

// A coordinate that an equation a*x + b = 0 determines as -b/a from
// coordinates that are walked.
struct Solved {
    axis: usize,
    a: Terms,
    b: Terms,
}

// The walked coordinates, the solved ones and every point in the box.
struct Search {
    walked: Vec<usize>,
    solved: Vec<Solved>,
    points: Vec<Vec<Int>>,
}

impl<'a> Model<'a> {
    fn new(p: &'a Problem) -> Option<Self> {
        let n = p.vars.len();
        let on = |i: usize, integer: bool| {
            p.guards.iter().any(|g| match (&g.expr, &g.test) {
                (Expr::Variable(j), Test::Integer) => integer && *j == i,
                (Expr::Variable(j), Test::Nonnegative) => !integer && *j == i,
                _ => false,
            })
        };
        // An inferred index starts every coordinate from zero.
        let natural = matches!(p.finite, Some(Domain::Inferred));
        if n == 0
            || p.original.len() != p.rows.len()
            || !(0..n).all(|i| natural || on(i, true))
            || p.rows.iter().any(|(_, den)| !den.is_one())
            || p.original.iter().any(|e| integer_expr(e).is_err())
        {
            return None;
        }
        for g in &p.guards {
            let plain = match g.test {
                Test::Integer => matches!(g.expr, Expr::Variable(_)),
                _ => integer_expr(&g.expr).is_ok() && g.den.is_one(),
            };
            if !plain {
                return None;
            }
        }
        let system = System::new(p).filter(|s| s.multiple.is_empty())?;
        let implied = (0..n).filter(|&i| natural && !on(i, false)).collect();
        Some(Self { p, system, implied })
    }

    // The declared conditions, with these names for the coordinates.
    fn conditions(&self, names: &[String]) -> String {
        let rows = (self.p.original.iter()).map(|e| format!("{} = 0", expr(e, names)));
        let implied = (self.implied.iter()).map(|&i| format!("0 ≤ {}", names[i]));
        let guards = self.p.guards.iter().filter_map(|g| {
            let e = expr(&g.expr, names);
            match g.test {
                Test::Positive => Some(format!("0 < {e}")),
                Test::Nonnegative => Some(format!("0 ≤ {e}")),
                Test::Nonzero => Some(format!("{e} ≠ 0")),
                Test::Integer => None,
            }
        });
        conjunction(rows.chain(implied).chain(guards).collect())
    }

    fn source(&self, defs: &str, claim: &str, proof: &str) -> String {
        source(self.p, true, defs, claim, proof)
    }

    // Every point in a box of proven ranges, or None if some coordinate
    // that no equation determines has no proven range.
    fn search(&self, plan: &Plan, left: &mut usize) -> Result<Option<Search>> {
        let n = self.system.n;
        let mut fixed = 0u64;
        loop {
            let solved = choose(&self.system, &plan.ranges, fixed);
            let done = solved.iter().fold(0u64, |m, s| m | 1 << s.axis);
            let walked = (0..n).filter(|i| done >> i & 1 == 0).collect::<Vec<_>>();
            let mut size = 1u64;
            for &i in &walked {
                let Some(width) = plan.ranges[i].size() else {
                    return Ok(None);
                };
                let width = width.to_u64().and_then(|w| w.checked_add(1));
                let next = width.and_then(|w| size.checked_mul(w));
                size = next.filter(|s| *s <= CANDIDATES).ok_or(LIMIT)?;
            }
            match enumerate(&self.system, &plan.ranges, &walked, &solved, left)? {
                Ok(points) => {
                    return Ok(Some(Search {
                        walked,
                        solved,
                        points,
                    }))
                }
                Err(axis) => fixed |= 1 << axis,
            }
        }
    }

    // The theorem that the kernel checks on the box, followed by the proof
    // that every point of the conditions satisfies the conclusion.
    fn contained(
        &self,
        plan: &Plan,
        search: Option<&Search>,
        conclusion: &dyn Fn(&[String]) -> String,
        defs: &mut String,
    ) -> String {
        let mut proof = plan.lines.clone();
        let (Some(search), None) = (search, &plan.absurd) else {
            let name = plan.absurd.as_deref().unwrap_or_default();
            return proof + &format!("  exact {name}.elim");
        };
        let v = coordinates(self.system.n, "v");
        let forms = |s: &Solved| (render(&s.a, &v), render(&s.b, &v));
        let mut names = v.clone();
        for s in &search.solved {
            let (a, b) = forms(s);
            names[s.axis] = format!("(-{b} / {a})");
        }
        let open = (search.solved.iter()).filter(|s| !constant(&s.a));
        let mut parts = vec![];
        let mut premises = String::new();
        for (a, b) in open.map(forms) {
            parts.push(format!("({a} = 0 → {b} ≠ 0)"));
            premises += &format!("{a} ≠ 0 → ");
        }
        let checked = self.conditions(&names);
        parts.push(format!("({premises}{checked} → {})", conclusion(&names)));
        let walk = search.walked.iter().map(|&i| {
            let Range(Some(low), Some(high)) = &plan.ranges[i] else {
                unreachable!("a walked coordinate has a finite range")
            };
            format!("∀ v{i} ∈ range ({low}) ({high}), ")
        });
        let body = parts.join(" ∧ ");
        *defs += &format!(
            "theorem box : {}{body} := by decide +kernel\n\n",
            walk.collect::<String>()
        );
        let mut app = "box".to_string();
        for &i in &search.walked {
            let [Some(low), Some(high)] = &plan.ends[i] else {
                unreachable!("a walked coordinate has a finite range")
            };
            app += &format!(" v{i} (mem_range {low} {high})");
        }
        let total = parts.len();
        let mut guard = 0;
        let mut nonzero = String::new();
        for (k, s) in search.solved.iter().enumerate() {
            let (a, b) = forms(s);
            proof += &format!("  have _h{k} : {a} * v{} + {b} = 0 := by grind\n", s.axis);
            if constant(&s.a) {
                proof += &format!("  have _n{k} : {a} ≠ 0 := by decide\n");
            } else {
                let at = part(guard, total);
                proof += &format!("  have _n{k} : {a} ≠ 0 := by\n    intro hz\n    rw [hz] at _h{k}\n    exact ({app}){at} hz (by grind)\n");
                guard += 1;
                nonzero += &format!(" _n{k}");
            }
            proof += &format!("  have _s{k} := solved _h{k} _n{k}\n");
        }
        for k in 0..search.solved.len() {
            proof += &format!("  subst _s{k}\n");
        }
        proof + &format!("  exact ({app}){}{nonzero} h", part(total - 1, total))
    }

    fn count(&self, count: &str, left: &mut usize) -> Result<String> {
        let n = self.system.n;
        let names = coordinates(n, "v");
        let plan = Plan::new(&self.system, &names, left)?;
        let search = match plan.absurd {
            None => Some(self.search(&plan, left)?.ok_or(COUNT)?),
            Some(_) => None,
        };
        let points = search.as_ref().map_or(&[][..], |s| &s.points);
        if points.len().to_string() != count {
            return Err(INVALID.into());
        }
        if points.len() > POINTS {
            return Err(LIMIT.into());
        }
        let text = |x: &Vec<Int>| tuple(&x.iter().map(ToString::to_string).collect::<Vec<_>>());
        let list = points.iter().map(text).collect::<Vec<_>>().join(", ");
        let ty = vec!["Int"; n].join(" × ");
        let mut defs = format!("def points : List ({ty}) := [{list}]\n\n");
        let listed = self.conditions(&projections(n));
        defs += &format!("theorem listed : ∀ p ∈ points, {listed} := by decide +kernel\n\n");
        let member = |names: &[String]| format!("{} ∈ points", tuple(names));
        let proof = self.contained(&plan, search.as_ref(), &member, &mut defs);
        let (binders, point, pred) = (names.join(" "), tuple(&names), self.conditions(&names));
        defs += &format!(
            "theorem contained ({binders} : Int) (h : {pred}) : {point} ∈ points := by\n{proof}\n\n"
        );
        let claim = format!(
            "∃ s : List ({ty}), s.Nodup ∧ s.length = {count} ∧ ∀ {binders} : Int, {point} ∈ s ↔ {pred}"
        );
        let proof = format!("⟨points, by decide +kernel, by decide +kernel, fun {binders} => ⟨fun hm => listed _ hm, contained {binders}⟩⟩");
        Ok(self.source(&defs, &claim, &proof))
    }

    fn empty(&self, left: &mut usize) -> Result<String> {
        let names = coordinates(self.system.n, "v");
        let mut plan = Plan::blank(&names);
        if self.system.conditions().all(|p| degree(p) <= 1) {
            // Linear integer arithmetic decides the conditions.
            plan.contradict("by omega");
        } else {
            plan = Plan::new(&self.system, &names, left)?;
        }
        let search = match plan.absurd {
            None => Some(self.search(&plan, left)?.ok_or(EMPTY)?),
            Some(_) => None,
        };
        if search.as_ref().is_some_and(|s| !s.points.is_empty()) {
            return Err(INVALID.into());
        }
        let mut defs = String::new();
        let proof = self.contained(&plan, search.as_ref(), &|_| "False".into(), &mut defs);
        let (binders, pred) = (names.join(" "), self.conditions(&names));
        defs +=
            &format!("theorem contained ({binders} : Int) (h : {pred}) : False := by\n{proof}\n\n");
        let claim = format!("¬ ∃ {binders} : Int, {pred}");
        let proof = format!("fun ⟨{}, h⟩ => contained {binders} h", names.join(", "));
        Ok(self.source(&defs, &claim, &proof))
    }

    // Each coordinate of the equations is r + m*q for a residue r, and no
    // residues satisfy all equations modulo m.
    fn residues(&self, m: u64) -> Result<String> {
        let n = self.system.n;
        let zero = &self.system.zero;
        let used = sparse::occurs(zero.iter().flat_map(|p| p.iter().map(|(k, _)| k)));
        let axes = (0..n).filter(|i| used >> i & 1 == 1).collect::<Vec<_>>();
        let classes = (axes.iter()).try_fold(1u64, |c, _| c.checked_mul(m));
        if zero.is_empty() || m < 2 {
            return Err(EMPTY.into());
        }
        classes.filter(|c| *c <= CANDIDATES).ok_or(LIMIT)?;
        let names = coordinates(n, "v");
        let r = coordinates(n, "r");
        let rows = zero.iter().map(|z| format!("{} % {m} = 0", render(z, &r)));
        let rows = rows.collect::<Vec<_>>();
        let classes = axes.iter().map(|i| format!("∀ r{i} ∈ range 0 {}, ", m - 1));
        let mut proof = format!("by\n  rintro ⟨{}, h⟩\n", names.join(", "));
        proof += &format!(
            "  have key : {}¬ ({}) := by decide +kernel\n",
            classes.collect::<String>(),
            rows.join(" ∧ ")
        );
        let mut app = String::new();
        for i in &axes {
            proof += &format!("  obtain ⟨r{i}, q{i}, a{i}, b{i}, rfl⟩ : ∃ r q : Int, 0 ≤ r ∧ r < {m} ∧ v{i} = r + {m} * q := ⟨v{i} % {m}, v{i} / {m}, by omega, by omega, by omega⟩\n");
            app += &format!(" r{i} (mem_range a{i} (by omega))");
        }
        proof += &format!("  apply key{app}\n");
        proof += &if rows.len() == 1 {
            "  grind".to_string()
        } else {
            format!("  exact ⟨{}⟩", vec!["by grind"; rows.len()].join(", "))
        };
        let claim = format!("¬ ∃ {} : Int, {}", names.join(" "), self.conditions(&names));
        Ok(self.source("", &claim, &proof))
    }
}

fn constant(p: &Terms) -> bool {
    p.iter().all(|(m, _)| m.iter().all(|k| *k == 0))
}

// The equation as a*x + b for the coordinate x, if it is linear in x.
fn linear_in(z: &Terms, i: usize) -> Option<(Terms, Terms)> {
    if z.iter().any(|(m, _)| m[i] > 1) || z.iter().all(|(m, _)| m[i] == 0) {
        return None;
    }
    let (mut a, mut b) = (vec![], vec![]);
    for (m, c) in z {
        let mut m = m.clone();
        if std::mem::take(&mut m[i]) == 1 {
            a.push((m, c.clone()));
        } else {
            b.push((m, c.clone()));
        }
    }
    Some((a, b))
}

// Determine coordinates through equations that are linear in them, the
// unbounded and the widest first. An equation may only use walked
// coordinates, and the fixed ones are always walked.
fn choose(system: &System, ranges: &[Range], fixed: u64) -> Vec<Solved> {
    let mut order = (0..system.n).collect::<Vec<_>>();
    order.sort_by_key(|&i| std::cmp::Reverse((ranges[i].size().is_none(), ranges[i].size())));
    let (mut done, mut needed) = (0u64, fixed);
    let mut used = vec![false; system.zero.len()];
    let mut out = vec![];
    for i in order {
        if needed >> i & 1 == 1 {
            continue;
        }
        for (k, z) in system.zero.iter().enumerate() {
            let Some((a, b)) = linear_in(z, i).filter(|_| !used[k]) else {
                continue;
            };
            let others = mask(&a) | mask(&b);
            if others & done != 0 {
                continue;
            }
            used[k] = true;
            done |= 1 << i;
            needed |= others;
            out.push(Solved { axis: i, a, b });
            break;
        }
    }
    out
}

// Every point in the box, or a coordinate that its equation does not
// determine at some candidate.
fn enumerate(
    system: &System,
    ranges: &[Range],
    walked: &[usize],
    solved: &[Solved],
    left: &mut usize,
) -> Result<std::result::Result<Vec<Vec<Int>>, usize>> {
    let total = (system.conditions()).count();
    let low = |i: usize| ranges[i].0.clone().unwrap_or_default();
    let mut x = vec![Int::zero(); system.n];
    for &i in walked {
        x[i] = low(i);
    }
    let mut points = vec![];
    loop {
        charge(left, 1)?;
        let mut whole = true;
        for s in solved {
            let a = evaluate(&s.a, &x, left)?;
            let b = evaluate(&s.b, &x, left)?;
            if a.is_zero() {
                if b.is_zero() {
                    return Ok(Err(s.axis));
                }
                whole = false;
            } else {
                let (q, r) = (-b).div_rem(&a);
                whole &= r.is_zero();
                x[s.axis] = q;
            }
        }
        let mut holds = whole;
        for k in 0..total {
            if !holds {
                break;
            }
            holds = system.holds(k, &x, left)?;
        }
        if holds {
            points.push(x.clone());
        }
        let mut k = 0;
        loop {
            let Some(&i) = walked.get(k) else {
                return Ok(Ok(points));
            };
            if ranges[i].1.as_ref().is_some_and(|high| &x[i] < high) {
                x[i] += 1;
                break;
            }
            x[i] = low(i);
            k += 1;
        }
    }
}

// Ranges that a Lean proof establishes, with that proof.
struct Plan<'a> {
    names: &'a [String],
    ranges: Vec<Range>,
    // The facts that prove the lower and upper end of each range.
    ends: Vec<[Option<String>; 2]>,
    lines: String,
    fresh: usize,
    // A fact that proves False.
    absurd: Option<String>,
}

impl<'a> Plan<'a> {
    fn blank(names: &'a [String]) -> Self {
        let n = names.len();
        Self {
            names,
            ranges: vec![Range::default(); n],
            ends: vec![[None, None]; n],
            lines: String::new(),
            fresh: 0,
            absurd: None,
        }
    }

    // Each equation is two facts p <= 0, and each bound one.
    fn new(system: &System, names: &'a [String], left: &mut usize) -> Result<Self> {
        let mut plan = Self::blank(names);
        let mut facts = vec![];
        for z in &system.zero {
            facts.extend([z.clone(), minus(z)]);
        }
        facts.extend(system.least.iter().map(minus));
        for z in &system.zero {
            plan.factored(z);
        }
        for f in &facts {
            plan.squares(f, left)?;
        }
        for _ in 0..4 + 2 * system.n {
            let mut changed = false;
            for f in &facts {
                changed |= plan.linear(f);
            }
            if !changed {
                break;
            }
        }
        Ok(plan)
    }

    fn name(&mut self) -> String {
        self.fresh += 1;
        format!("_b{}", self.fresh)
    }

    fn contradict(&mut self, proof: &str) {
        if self.absurd.is_none() {
            let name = self.name();
            self.lines += &format!("  have {name} : False := {proof}\n");
            self.absurd = Some(name);
        }
    }

    // Keep an end of a range if it is tighter than the one already proven.
    fn end(&mut self, i: usize, upper: bool, x: Int, proof: &str) -> bool {
        let range = &self.ranges[i];
        let old = if upper { &range.1 } else { &range.0 };
        let tighter = old.as_ref().is_none_or(|b| (&x < b) == upper && &x != b);
        if self.absurd.is_some() || !tighter {
            return false;
        }
        let name = self.name();
        let v = &self.names[i];
        let claim = if upper {
            format!("{v} ≤ ({x} : Int)")
        } else {
            format!("({x} : Int) ≤ {v}")
        };
        self.lines += &format!("  have {name} : {claim} := {proof}\n");
        self.ends[i][usize::from(upper)] = Some(name);
        if upper {
            self.ranges[i].1 = Some(x);
        } else {
            self.ranges[i].0 = Some(x);
        }
        if self.ranges[i].empty() {
            self.contradict("by omega");
        }
        true
    }

    fn square(&self, form: &Terms) -> String {
        format!(
            "    have : 0 ≤ {} ^ 2 := {SQUARE}\n",
            render(form, self.names)
        )
    }

    // Complete the squares of the other coordinates in a quadratic fact
    // p <= 0. What is left bounds one coordinate, or nothing satisfies it.
    fn squares(&mut self, fact: &Terms, left: &mut usize) -> Result<()> {
        let n = self.ranges.len();
        if degree(fact) != 2 {
            return Ok(());
        }
        let occurs = mask(fact);
        let names = self.names;
        for i in (0..n).filter(|i| occurs >> i & 1 == 1) {
            let mut forms = vec![];
            let found = completed(sparse::read(fact), i, left, |y, c, line| {
                let mut form = line.clone();
                *form.entry(coordinate(n, y)).or_default() += c * Q::from_integer(Int::from(2));
                forms.push(form);
            })?;
            let Some(shadow) = found else {
                continue;
            };
            let Some(range) = quadratic(shadow.clone()) else {
                continue;
            };
            let forms = forms.iter().map(|f| self.square(&sparse::integral(f)));
            let mut hints = forms.collect::<String>();
            let [_, b, a] = &shadow;
            let v = &names[i];
            if range.empty() {
                // What is left is positive everywhere.
                if a.is_positive() {
                    let mut form = sparse::constant(n, b.clone());
                    *form.entry(coordinate(n, i)).or_default() += a * Q::from_integer(Int::from(2));
                    hints += &self.square(&sparse::integral(&form));
                }
                self.contradict(&format!("by\n{hints}    grind"));
                return Ok(());
            }
            for (upper, end) in [(true, &range.1), (false, &range.0)] {
                let Some(x) = end else {
                    continue;
                };
                let beyond = if upper { x + 1 } else { x - 1 };
                let outside = if upper {
                    format!("({beyond} : Int) ≤ {v}")
                } else {
                    format!("{v} ≤ ({beyond} : Int)")
                };
                // Beyond the range, the square of the distance to its next
                // integer makes what is left positive.
                let taylor = if a.is_zero() {
                    String::new()
                } else {
                    format!("    have : 0 ≤ ({v} - ({beyond} : Int)) ^ 2 := {SQUARE}\n")
                };
                let proof = format!("by\n    apply Classical.byContradiction\n    intro hc\n    have : {outside} := by omega\n{hints}{taylor}    grind");
                self.end(i, upper, x.clone(), &proof);
            }
        }
        Ok(())
    }

    // Bound a coordinate of a linear fact p <= 0 by the ranges of the
    // others.
    fn linear(&mut self, fact: &Terms) -> bool {
        if degree(fact) > 1 {
            return false;
        }
        let n = self.ranges.len();
        let coefficient = |i: Option<usize>| -> Int {
            let at = |m: &Vec<usize>| match i {
                Some(i) => m[i] == 1,
                None => m.iter().all(|k| *k == 0),
            };
            fact.iter().filter(|(m, _)| at(m)).map(|(_, c)| c).sum()
        };
        let constant = coefficient(None);
        if (0..n).all(|i| coefficient(Some(i)).is_zero()) {
            if constant.is_positive() {
                self.contradict("by omega");
                return true;
            }
            return false;
        }
        let mut changed = false;
        for i in 0..n {
            let a = coefficient(Some(i));
            if a.is_zero() {
                continue;
            }
            // a*x <= -constant - the least value of the other terms.
            let mut most = Some(-&constant);
            for j in (0..n).filter(|&j| j != i) {
                let b = coefficient(Some(j));
                if b.is_zero() {
                    continue;
                }
                let end = if b.is_positive() {
                    &self.ranges[j].0
                } else {
                    &self.ranges[j].1
                };
                most = most.zip(end.as_ref()).map(|(s, x)| s - &b * x);
            }
            let Some(most) = most else {
                continue;
            };
            changed |= if a.is_positive() {
                self.end(i, true, most.div_floor(&a), "by omega")
            } else {
                self.end(i, false, most.div_ceil(&a), "by omega")
            };
        }
        changed
    }

    // A curve that splits into lines u*v = k bounds both forms by k, and
    // the two forms bound both coordinates.
    fn factored(&mut self, z: &Terms) {
        let Some(s) = split(z) else {
            return;
        };
        let names = self.names;
        let (x, y) = (&names[s.i], &names[s.j]);
        let form = |w: &[Int; 3]| {
            format!(
                "(({} : Int) * {x} + ({} : Int) * {y} + ({} : Int))",
                w[0], w[1], w[2]
            )
        };
        let (u, v) = (form(&s.u), form(&s.v));
        let Some(k) = s.n() else {
            let (scale, total) = (&s.scale, &s.total);
            self.contradict(&format!(
                "by\n    have : ({scale} : Int) * ({u} * {v}) = ({total} : Int) := by grind\n    omega"
            ));
            return;
        };
        if self.absurd.is_some() {
            return;
        }
        let name = self.name();
        self.lines += &format!(
            "  have {name} := factors (show {u} * {v} = ({k} : Int) by grind) (by decide)\n"
        );
        let det = &s.u[0] * &s.v[1] - &s.u[1] * &s.v[0];
        if det.is_zero() {
            return;
        }
        let k = k.abs();
        // det*x = v1*(u - u2) - u1*(v - v2) and det*y = u0*(v - v2) - v0*(u - u2).
        let span = |p: &Int, r: &Int, q: &Int, t: &Int| {
            let wide = (p.abs() + q.abs()) * &k;
            let shift = p * r + q * t;
            (-&wide - &shift, wide - shift)
        };
        let spans = [
            (s.i, span(&s.v[1], &s.u[2], &-&s.u[1], &s.v[2])),
            (s.j, span(&s.u[0], &s.v[2], &-&s.v[0], &s.u[2])),
        ];
        for (i, (low, high)) in spans {
            let (low, high) = if det.is_positive() {
                (low, high)
            } else {
                (-high, -low)
            };
            let d = det.abs();
            self.end(i, false, low.div_ceil(&d), "by omega");
            self.end(i, true, high.div_floor(&d), "by omega");
        }
    }
}
