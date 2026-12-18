//! A finite representation is sound only when the domain supplies a box
//! or the equations themselves imply one. Never infer a bound from samples.
use super::{input::Expr, Answer, Goal, Problem, Trial};
use crate::{grid, polynomial::Terms, Int, Nat, Result};
use num_traits::{Signed, ToPrimitive, Zero};
use serde::Serialize;
use serde_json::{json, Value};

#[derive(Clone, Copy)]
pub(super) enum Domain {
    Box(u32),
    Inferred,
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
        // In a one-sign affine row every contribution is bounded by the
        // magnitude of the constant. Mixed signs can cancel, so skip them.
        for (terms, _) in &p.rows {
            if let Some(product) = Product::from_row(terms) {
                product.constrain(&mut upper);
                continue;
            }
            let mut positive = None;
            let mut constant = Int::zero();
            let mut limits = vec![];
            for (m, c) in terms {
                if m.iter().all(|&x| x == 0) {
                    constant = c.abs();
                    continue;
                }
                if m.iter().sum::<usize>() != 1 || positive.is_some_and(|s| s != c.is_positive()) {
                    limits.clear();
                    break;
                }
                positive = Some(c.is_positive());
                limits.push((m.iter().position(|&x| x == 1).unwrap(), c.abs()));
            }
            for (j, a) in limits {
                if let Some(b) = (&constant / a).to_u32() {
                    upper[j] = Some(upper[j].map_or(b, |old: u32| old.min(b)));
                }
            }
        }
        upper
            .into_iter()
            .map(|b| b.ok_or("no certified finite bound".into()))
            .collect()
    }
}

fn integer_expr(e: &Expr) -> Result<()> {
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
    for e in &p.original {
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

pub(super) fn solve(
    p: &Problem,
    domain: Domain,
    left: &mut usize,
    trials: &mut Vec<Trial>,
) -> Result<Answer> {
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

// Independently filter the original predicates. When the domain was not
// bounded in the question, prove containment before using the enumeration.
pub(super) fn proof(p: &Problem, domain: Domain, answer: &Answer) -> Result<String> {
    let bounds = domain.bounds(p)?;
    let vars: Vec<_> = (0..bounds.len()).map(|i| format!("v{i}")).collect();
    let params = vars.join(" ");
    let pred = p
        .original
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
    for (v, &b) in vars.iter().zip(&bounds).rev() {
        list = format!(
            "(List.range {}).flatMap fun {v} => {list}",
            u64::from(b) + 1
        );
    }
    let (statement, tactic) = if matches!(domain, Domain::Inferred) {
        (
            format!("(∀ {params} : Nat, accepts {params} = true → {inside}) ∧ ({claim})"),
            prove_box(p, &params),
        )
    } else {
        (claim, "  decide +kernel".into())
    };
    let theorem = p.theorem("", &statement, &format!("by\n{tactic}"));
    Ok(format!("import Std\nset_option maxHeartbeats 4000000\nset_option maxRecDepth 8192\ndef accepts ({params} : Nat) := decide ({pred})\ndef output := {list}\n{theorem}\n#print axioms certified\n"))
}
