//! A finite representation is sound only when the domain supplies a box
//! or the equations themselves imply one. Never infer a bound from samples.
use super::{
    input::{binary, Expr},
    Answer, Goal, Problem, Trial, Q,
};
use crate::{grid, polynomial::Terms, Int, Nat, Result};
use num_traits::{One, Signed, ToPrimitive, Zero};
use serde::Serialize;
use serde_json::{json, Value};
#[path = "goal_unit_fractions.rs"]
mod fractions;
#[path = "goal_reciprocals.rs"]
mod reciprocals;
#[path = "goal_quadratic_slice.rs"]
mod slice;

pub(super) const NO_BOUND: &str = "no certified finite bound";

#[derive(Clone, Copy)]
pub(super) enum Domain {
    Box(u32),
    Inferred,
}

// Keep the original rational equality for independent replay. Each
// denominator in this grammar is a product of strictly positive atoms.
// The bijection u = v+1 also gives the index its natural coordinates.
fn positive_fraction(e: &Expr) -> Result<(Expr, Expr)> {
    let one = || Expr::Number(Q::one());
    let mul = |a, b| {
        if a == one() {
            b
        } else if b == one() {
            a
        } else {
            binary('*', a, b)
        }
    };
    match e {
        Expr::Number(q) if q.is_integer() => Ok((e.clone(), one())),
        Expr::Variable(_) => Ok((binary('+', e.clone(), one()), one())),
        Expr::Apply('/', a, b)
            if matches!(&**b, Expr::Variable(_))
                || matches!(&**b,Expr::Number(q) if q.is_integer() && q.is_positive()) =>
        {
            let (n, d) = positive_fraction(a)?;
            Ok((n, mul(d, positive_fraction(b)?.0)))
        }
        Expr::Apply(op @ ('+' | '-' | '*'), a, b) => {
            let (x, s) = positive_fraction(a)?;
            let (y, t) = positive_fraction(b)?;
            let num = if *op == '*' {
                mul(x, y)
            } else {
                binary(*op, mul(x, t.clone()), mul(y, s.clone()))
            };
            Ok((num, mul(s, t)))
        }
        Expr::Power(x, k) => {
            let (n, d) = positive_fraction(x)?;
            Ok((Expr::Power(Box::new(n), *k), Expr::Power(Box::new(d), *k)))
        }
        _ => Err("expected integer arithmetic and positive atomic divisors".into()),
    }
}

pub(super) fn positive_row(e: &Expr) -> Result<Expr> {
    Ok(positive_fraction(e)?.0)
}

#[derive(Debug, Serialize)]
pub struct IndexTrial {
    pub bounds: Vec<u32>,
    pub states: usize,
    pub count: Option<String>,
}

// axy + bx + cy + d = 0 gives (ax + c)(ay + b) = bc - ad.
// Only a nonzero product bounds both factors. Their signs can differ.
struct Product {
    a: Int,
    factors: [(usize, Int); 2],
    value: Int,
}

impl Product {
    fn from_row(row: &Terms) -> Option<Self> {
        if row.len() > 4 {
            return None;
        }
        let (m, a) = row.iter().find(|(m, _)| m.iter().sum::<usize>() == 2)?;
        let mut ids = m
            .iter()
            .enumerate()
            .filter(|(_, k)| **k == 1)
            .map(|(i, _)| i);
        let (x, y) = (ids.next()?, ids.next()?);
        let (mut b, mut c, mut d) = (Int::zero(), Int::zero(), Int::zero());
        for (powers, coefficient) in row {
            if powers == m {
                continue;
            }
            match powers.iter().sum::<usize>() {
                0 => d = coefficient.clone(),
                1 if powers[x] == 1 => b = coefficient.clone(),
                1 if powers[y] == 1 => c = coefficient.clone(),
                _ => return None,
            }
        }
        let value = &b * &c - a * d;
        if value.is_zero() {
            return None;
        }
        Some(Self {
            a: a.clone(),
            factors: [(x, c), (y, b)],
            value,
        })
    }

    fn constrain(&self, upper: &mut [Option<u32>]) {
        let limit = self.value.abs();
        for (i, c) in &self.factors {
            let remaining = if self.a.is_positive() {
                &limit - c
            } else {
                &limit + c
            };
            if let Some(cap) = (remaining.max(Int::zero()) / self.a.abs()).to_u32() {
                upper[*i] = Some(upper[*i].map_or(cap, |old| old.min(cap)));
            }
        }
    }
}

// In a one-sign row, every monomial is bounded by the magnitude
// of the constant. Only a pure power bounds a coordinate on its own.
fn power_caps(terms: &Terms) -> Vec<(usize, usize, u32)> {
    let mut positive = None;
    let mut constant = Int::zero();
    let mut limits = vec![];
    for (m, c) in terms {
        let mut support = m.iter().enumerate().filter(|(_, k)| **k != 0);
        let Some((j, &k)) = support.next() else {
            constant = c.abs();
            continue;
        };
        if positive.is_some_and(|s| s != c.is_positive()) {
            return vec![];
        }
        positive = Some(c.is_positive());
        if support.next().is_none() {
            limits.push((j, k, c.abs()))
        }
    }
    limits
        .into_iter()
        .filter_map(|(j, k, a)| {
            let b = (&constant / a).nth_root(k as u32).to_u32()?;
            Some((j, k, b))
        })
        .collect()
}

impl Domain {
    pub(super) fn bounds(self, p: &Problem) -> Result<Vec<u32>> {
        let n = p.vars.len();
        if n == 0 {
            return Err("integer variables required".into());
        }
        if let Self::Box(b) = self {
            return Ok(vec![b; n]);
        }
        let mut upper = vec![None; n];
        for (terms, _) in &p.rows {
            if let Some(product) = Product::from_row(terms) {
                product.constrain(&mut upper);
                continue;
            }
            for (j, _, b) in power_caps(terms) {
                upper[j] = Some(upper[j].map_or(b, |old: u32| old.min(b)));
            }
        }
        upper
            .into_iter()
            .map(|b| b.ok_or(NO_BOUND.into()))
            .collect()
    }
}

pub(super) fn integer_expr(e: &Expr) -> Result<()> {
    match e {
        Expr::Number(q) if !q.is_integer() => Err("integer coefficients required".into()),
        Expr::Apply('/', _, _) | Expr::Variance { .. } | Expr::Scalar(..) => {
            Err("integer products and sums required".into())
        }
        Expr::Apply(_, a, b) => {
            integer_expr(a)?;
            integer_expr(b)
        }
        Expr::Power(a, _) => integer_expr(a),
        _ => Ok(()),
    }
}

fn add_condition(score: Value, residual: Value) -> Value {
    json!(["-", score, ["*", residual, residual]])
}

fn index(
    bounds: &[u32],
    score: &Value,
    rows: usize,
    left: &mut usize,
    trials: &mut Vec<Trial>,
) -> Result<grid::Graph> {
    if *left == 0 {
        return Err("budget exhausted".into());
    }
    let caps: Vec<_> = bounds.iter().copied().map(Nat::from).collect();
    let result = grid::index(&caps, score, None, Some(*left), false)?;
    let states = result.stats["states"];
    *left = left.checked_sub(states).ok_or("budget exhausted")?;
    trials.push(Trial {
        depth: 0,
        equations: rows,
        coordinates: bounds.len(),
        parameters: None,
        index: Some(IndexTrial {
            bounds: bounds.to_vec(),
            states,
            count: result.graph.as_ref().map(|g| g.count().to_string()),
        }),
    });
    result.graph.ok_or("budget exhausted".into())
}

pub(super) fn constrained(
    p: &Problem,
    domain: Domain,
    left: &mut usize,
    trials: &mut Vec<Trial>,
) -> Result<(Vec<u32>, Value, grid::Graph)> {
    let bounds = domain.bounds(p)?;
    let mut score = json!(0);
    for e in p.positive_rows.as_deref().unwrap_or(&p.original) {
        integer_expr(e)?;
        let (expr, _, terms) = e.lower()?;
        if terms > 64 {
            return Err("integer expansion limit".into());
        }
        score = add_condition(score, expr);
    }
    let n = p.original.len();
    let graph = index(&bounds, &score, n, left, trials)?;
    Ok((bounds, score, graph))
}

pub(super) fn unexported_sum(p: &Problem) -> bool {
    matches!(p.finite, Some(Domain::Inferred))
        && p.vars.len() != 3
        && fractions::parameters(p).is_some()
}

pub(super) fn solve(
    p: &Problem,
    domain: Domain,
    left: &mut usize,
    trials: &mut Vec<Trial>,
    usage: &mut super::ResourceUsage,
) -> Result<Answer> {
    // Independent powers share many residuals in the original graph.
    // Use quadratic sections for coupled coordinates when they fit.
    if let Some(f) = slice::prepare(p, domain).filter(|f| f.coupled(*left)) {
        return f.count(p, left, trials);
    }
    if let Some((m, n)) = fractions::parameters(p) {
        if p.vars.len() == 3 {
            return fractions::count(m, n, left);
        }
        if matches!(domain, Domain::Inferred) {
            return reciprocals::count(p.vars.len(), m as u64, n as u64, left, usage);
        }
    }
    let n = p.original.len();
    let (bounds, score, graph) = constrained(p, domain, left, trials)?;
    let count = graph.count();
    match p.task {
        Goal::Count => Ok(Answer::Count {
            count: count.to_string(),
        }),
        Goal::Solutions => {
            let size = count
                .to_usize()
                .filter(|&c| c <= 256)
                .ok_or("too many points to list")?;
            if size > *left {
                return Err("budget exhausted".into());
            }
            *left -= size;
            let mut points = Vec::with_capacity(size);
            for i in 0..size {
                points.push(
                    graph
                        .point(&Nat::from(i))?
                        .iter()
                        .map(|x| x.to_u32().expect("within u32 bound"))
                        .collect::<Vec<_>>(),
                );
            }
            points.sort_unstable();
            Ok(Answer::Points {
                variables: p.vars.clone(),
                points,
            })
        }
        Goal::Determine => {
            let (expr, terms, _) = p.target.as_ref().ok_or("missing target")?;
            integer_expr(expr)?;
            let (target, _, size) = expr.lower()?;
            if size > 64 {
                return Err("integer expansion limit".into());
            }
            if count.is_zero() {
                return Err("inconsistent conditions".into());
            }
            *left = left.checked_sub(1).ok_or("budget exhausted")?;
            let witness = graph.point(&Nat::zero())?;
            let value: Int = terms
                .iter()
                .map(|(m, c)| {
                    m.iter()
                        .zip(&witness)
                        .filter(|(k, _)| **k != 0)
                        .fold(c.clone(), |v, (&k, x)| v * Int::from(x.pow(k as u32)))
                })
                .sum();
            // The second set is a subset of the first by construction.
            // Equal cardinality proves there was no other possible reading.
            let fixed = add_condition(score, json!(["-", target, value.to_string()]));
            let check = index(&bounds, &fixed, n + 1, left, trials)?;
            if check.count() != count {
                return Err("quantity varies".into());
            }
            Ok(Answer::Determined {
                value: value.to_string(),
                example: p
                    .vars
                    .iter()
                    .cloned()
                    .zip(witness.iter().map(ToString::to_string))
                    .collect(),
            })
        }
        _ => Err("expected a finite goal".into()),
    }
}

pub(super) fn lean(e: &Expr) -> String {
    match e {
        Expr::Variable(i) => format!("(v{i} : Int)"),
        Expr::Number(q) => format!("({q} : Int)"),
        Expr::Apply(op, a, b) => format!("({} {op} {})", lean(a), lean(b)),
        Expr::Power(a, n) => format!("({} ^ {n})", lean(a)),
        Expr::Variance { .. } | Expr::Scalar(..) => {
            unreachable!("integer_expr rejects noninteger reductions")
        }
    }
}

// Both the finite index and composed observations use the same containment
// proof. Re-establish each product directly from the original expressions.
pub(super) fn prove_box(p: &Problem, params: &str) -> String {
    let mut steps = String::new();
    for (j, (terms, _)) in p.rows.iter().enumerate() {
        let Some(product) = Product::from_row(terms) else {
            let caps = power_caps(terms);
            if !caps.is_empty() && terms.iter().any(|(m, _)| m.iter().sum::<usize>() > 1) {
                let mut row = String::from("(0:Int)");
                for (m, c) in terms {
                    if m.iter().all(|&d| d == 0) {
                        row += &format!("+({c}:Int)");
                        continue;
                    }
                    let monomial = m
                        .iter()
                        .enumerate()
                        .filter(|(_, k)| **k > 0)
                        .map(|(i, k)| format!("v{i}^{k}"))
                        .collect::<Vec<_>>()
                        .join("*");
                    row += &format!("+({c}:Int)*(({monomial}:Nat):Int)");
                }
                let cast = if terms
                    .iter()
                    .any(|(m, _)| m.iter().filter(|&&k| k != 0).count() > 1)
                {
                    "Int.natCast_mul, "
                } else {
                    ""
                };
                steps += &format!(
                    "    have row{j}: {row}=0 := by simp only [{cast}Int.natCast_pow] <;> grind\n"
                );
                for (i, k, b) in caps {
                    steps+=&format!("    have cap{j}_{i}_{k} : v{i} ≤ {b} := by\n      by_cases good : v{i} ≤ {b}\n      · exact good\n      · have too := Nat.pow_le_pow_left (show {b}+1 ≤ v{i} by omega) {k}\n        omega\n");
                }
            }
            continue;
        };
        let [(x, c), (y, b)] = product.factors;
        let a = product.a;
        let k = product.value;
        steps+=&format!("    have pair{j} : (({a}:Int)*v{x}+({c}))*(({a}:Int)*v{y}+({b})) = ({k}:Int) := by grind\n    have bound{j} := factors pair{j} (by decide)\n");
    }
    if steps.is_empty() {
        return "  constructor\n  · intro; repeat intro\n    simp_all [accepts] <;> omega\n  · decide +kernel\n".into();
    }
    format!("  constructor
  · intro {params} h
    simp only [accepts, decide_eq_true_eq] at h
    have factors {{x y k : Int}} (he : x*y=k) (h0 : k ≠ 0) : x.natAbs ≤ k.natAbs ∧ y.natAbs ≤ k.natAbs := by
      have pos : 0 < k.natAbs := by omega
      have eq : x.natAbs*y.natAbs=k.natAbs := by rw [← Int.natAbs_mul, he]
      exact ⟨Nat.le_of_dvd pos ⟨_, eq.symm⟩, Nat.le_of_dvd pos ⟨_, (Nat.mul_comm ..).trans eq |>.symm⟩⟩
{steps}    omega
  · decide +kernel\n")
}

// An affine row with final coefficient ±1 fixes the last variable it
// mentions. Lean proves every omitted branch empty, even when the candidate
// is negative and toNat truncates it. The original filter stays in place.
fn forced_axes(p: &Problem, bound: u32, leaf: &str) -> Option<String> {
    let n = p.vars.len();
    let width = u64::from(bound) + 1;
    if width.saturating_pow(n as u32) <= super::DEFAULT_BUDGET as u64 {
        return None;
    }
    // omega reasons about the input syntax. A product might cancel only
    // after polynomial expansion, leaving it opaque to this proof.
    fn linear(e: &Expr) -> bool {
        match e {
            Expr::Number(_) | Expr::Variable(_) => true,
            Expr::Apply('+' | '-', a, b) => linear(a) && linear(b),
            Expr::Apply('*', a, b) => {
                matches!(&**a, Expr::Number(_)) && linear(b)
                    || matches!(&**b, Expr::Number(_)) && linear(a)
            }
            _ => false,
        }
    }
    if !p.original.iter().all(linear) {
        return None;
    }
    let mut fixed = vec![None; n];
    for (row, _) in &p.rows {
        let axis = |m: &[usize]| m.iter().position(|&e| e != 0);
        let Some((j, k)) = row
            .iter()
            .filter_map(|(m, c)| Some((axis(m)?, c)))
            .max_by_key(|t| t.0)
        else {
            continue;
        };
        if !k.abs().is_one() || fixed[j].is_some() {
            continue;
        }
        let mut rhs = "(0 : Int)".to_owned();
        for (m, c) in row {
            match axis(m) {
                Some(i) if i == j => (),
                Some(i) => rhs += &format!(" + ({}) * (v{i} : Int)", -k * c),
                None => rhs += &format!(" + ({})", -k * c),
            }
        }
        fixed[j] = Some(rhs);
    }
    if fixed.iter().all(Option::is_none) {
        return None;
    }
    let mut compact = "def compact := ".to_owned();
    let mut proof =
        "private theorem same : output = compact := by\n  unfold output compact\n".to_owned();
    for (j, rhs) in fixed.iter().enumerate() {
        if let Some(expr) = rhs {
            compact += &format!("(candidates {width} ({expr}).toNat)");
            let inner = if j + 1 < n {
                "List.flatMap_eq_nil_iff, "
            } else {
                ""
            };
            proof += &format!("  apply thin\n  · intro k h\n    simp only [{inner}accepts]\n    intros\n    apply ite_eq_right\n    simp only [decide_eq_true_eq]\n    omega\n");
        } else {
            compact += &format!("(List.range {width})");
            proof += "  apply keep\n";
        }
        compact += &format!(".flatMap fun (v{j} : Nat) => ");
        proof += &format!("  intro v{j}\n");
    }
    Some(format!(
        "{}\n{compact}{leaf}\n{proof}  rfl\n",
        include_str!("../lean/ForcedAxes.lean")
    ))
}

// Independently filter the original predicates. When the domain was not
// bounded in the question, prove containment before using the enumeration.
pub(super) fn proof(p: &Problem, domain: Domain, answer: &Answer) -> Result<String> {
    if let (Some(f), Answer::Count { count }) = (slice::prepare(p, domain), answer) {
        return Ok(f.proof(p, count));
    }
    if let (Some((m, n)), Answer::Count { count }) = (fractions::parameters(p), answer) {
        if p.vars.len() == 3 {
            return Ok(fractions::proof(p, m, n, count));
        }
        if matches!(domain, Domain::Inferred) {
            return Err("no Lean export for the reciprocal partition".into());
        }
    }
    let bounds = domain.bounds(p)?;
    let vars: Vec<_> = (0..bounds.len()).map(|i| format!("v{i}")).collect();
    let params = vars.join(" ");
    let rows = p.positive_rows.as_deref().unwrap_or(&p.original);
    let pred = rows
        .iter()
        .map(|e| format!("{} = 0", lean(e)))
        .collect::<Vec<_>>()
        .join(" ∧ ");
    let inside = vars
        .iter()
        .zip(&bounds)
        .map(|(v, b)| format!("{v} ≤ {b}"))
        .collect::<Vec<_>>()
        .join(" ∧ ");
    let (body, claim) = match answer {
        Answer::Count { count } => (
            format!("[{}]", vars.join(",")),
            format!("output.length = {count}"),
        ),
        Answer::Points { points, .. } => (
            format!("[{}]", vars.join(",")),
            format!("output = {points:?}"),
        ),
        Answer::Determined { value, .. } => (
            lean(&p.target.as_ref().ok_or("no target")?.0),
            format!("output ≠ [] ∧ output.all (fun v => v == ({value} : Int)) = true"),
        ),
        _ => return Err("wrong integer result".into()),
    };
    let mut list = format!("if accepts {params} then [{body}] else []");
    let reduction = match domain {
        Domain::Box(b) if p.positive_rows.is_none() && matches!(answer, Answer::Count { .. }) => {
            forced_axes(p, b, &list)
        }
        _ => None,
    };
    for (v, &b) in vars.iter().zip(&bounds).rev() {
        list = format!(
            "(List.range {}).flatMap fun {v} => {list}",
            u64::from(b) + 1
        );
    }
    let (mut statement, mut tactic) = if matches!(domain, Domain::Inferred) {
        (
            format!("(∀ {params} : Nat, accepts {params} = true → {inside}) ∧ ({claim})"),
            prove_box(p, &params),
        )
    } else {
        let rewrite = if reduction.is_some() {
            "  rw [same]\n"
        } else {
            ""
        };
        (claim, format!("{rewrite}  decide +kernel"))
    };
    if p.positive_rows.is_some() {
        // Tie containment and counting to the input predicate, including
        // division, for every natural index, even outside the inferred box.
        let mut proofs = String::new();
        let mut facts = vec![];
        let mut names = vec![];
        let successors = vars
            .iter()
            .enumerate()
            .map(|(i, _)| binary('+', Expr::Variable(i), Expr::Number(Q::one())))
            .collect::<Vec<_>>();
        for (i, (src, row)) in p.original.iter().zip(rows.iter()).enumerate() {
            let expr = src.substitute(&successors, &mut 512)?.lean_over("Rat");
            let fact = format!("{expr} = 0");
            proofs+=&format!("    have h{i} : {} = 0 ↔ {fact} := by\n      rw [← Rat.intCast_inj]\n      simp\n      <;> grind\n",lean(row));
            facts.push(fact);
            names.push(format!("h{i}"));
        }
        statement = format!(
            "(∀ {params} : Nat, accepts {params} = true ↔ ({})) ∧ ({statement})",
            facts.join(" ∧ ")
        );
        tactic=format!("  constructor\n  · intro {params}\n{proofs}    simp only [accepts, decide_eq_true_eq, {}]\n{tactic}",names.join(", "));
    }
    let theorem =
        reduction.unwrap_or_default() + &p.theorem("", &statement, &format!("by\n{tactic}"));
    Ok(format!("import Std\nset_option maxHeartbeats 4000000\nset_option maxRecDepth 8192\ndef accepts ({params} : Nat) := decide ({pred})\ndef output := {list}\n{theorem}\n#print axioms certified\n"))
}
