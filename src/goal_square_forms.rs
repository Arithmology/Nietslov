//! Recover a basis of linear forms by projecting their squares. A pair
//! of resolved forms gives one more usable quadratic, their product.
//! Factor each stage once, then carry only signs through its descendants.
use super::{coordinate, linear, projection, Answer, Goal, Problem, Result, Q};
use num_traits::{One, Signed, Zero};

const MISS: &str = "incomplete real square cover";

fn product(a: &[Q], b: &[Q]) -> Vec<Q> {
    let mut row = vec![];
    for i in 0..a.len() {
        row.push(&a[i] * &b[i]);
        for j in 0..i {
            row.push(&a[i] * &b[j] + &a[j] * &b[i])
        }
    }
    row
}

struct Stage {
    form: Vec<Q>,
    constant: Q,
    cross: Vec<(usize, usize, Q)>,
}

fn quadratic_rows(p: &Problem) -> Result<(Vec<Vec<Q>>, Vec<Q>)> {
    let n = p.vars.len();
    let width = n * (n + 1) / 2;
    let mut rows = vec![];
    let mut constants = vec![];
    for (terms, d) in &p.rows {
        let mut row = vec![Q::zero(); width];
        let mut c = Q::zero();
        for (m, v) in terms {
            let q = Q::new(v.clone(), d.clone());
            match m.iter().sum::<usize>() {
                0 => c = -q,
                2 => {
                    let i = m.iter().rposition(|k| *k != 0).unwrap();
                    let j = m.iter().position(|k| *k != 0).unwrap();
                    row[slot(i, j)] = q;
                }
                _ => return Err(MISS.into()),
            }
        }
        rows.push(row);
        constants.push(c);
    }
    if rows.is_empty() {
        return Err(MISS.into());
    }
    Ok((rows, constants))
}

fn slot(i: usize, j: usize) -> usize {
    let (a, b) = (i.max(j), i.min(j));
    a * (a + 1) / 2 + if a == b { 0 } else { b + 1 }
}

#[path = "goal_products.rs"]
pub(super) mod products;

fn basis(p: &Problem, left: &mut usize) -> Result<Vec<Stage>> {
    let n = p.vars.len();
    let width = n * (n + 1) / 2;
    let (mut rows, constants) = quadratic_rows(p)?;
    let mut forms = vec![];
    // Ternary directions modulo global sign.
    for mut id in 1..3usize.pow(n as u32) {
        let v = (0..n)
            .map(|_| {
                let digit = id % 3;
                id /= 3;
                match digit {
                    0 => Q::zero(),
                    1 => Q::one(),
                    _ => -Q::one(),
                }
            })
            .collect::<Vec<_>>();
        if v.iter()
            .find(|x| !x.is_zero())
            .is_some_and(Signed::is_positive)
        {
            forms.push(v)
        }
    }
    let mut products = vec![];
    let mut chosen: Vec<Vec<Q>> = vec![];
    let mut stages = vec![];
    while chosen.len() < n {
        let squares = forms.iter().map(|a| product(a, a)).collect::<Vec<_>>();
        *left = left
            .checked_sub((rows.len() + forms.len()) * width)
            .ok_or("budget exhausted")?;
        let linear = linear::factor(&chosen, &forms)?;
        let factor = linear::factor(&rows, &squares)?;
        let (index, weights) = factor
            .queries
            .iter()
            .enumerate()
            .find_map(|(i, w)| {
                w.as_ref()
                    .filter(|_| linear.queries[i].is_none())
                    .map(|w| (i, w))
            })
            .ok_or(MISS)?;
        let form = forms.remove(index);
        let mut constant = Q::zero();
        let mut cross = vec![];
        for (&j, w) in factor.ports.iter().zip(weights) {
            if w.is_zero() {
                continue;
            }
            if j < constants.len() {
                constant += w * &constants[j]
            } else {
                let (a, b) = products[j - constants.len()];
                cross.push((a, b, w.clone()));
            }
        }
        for (i, u) in chosen.iter().enumerate() {
            products.push((i, chosen.len()));
            rows.push(product(u, &form));
        }
        chosen.push(form.clone());
        stages.push(Stage {
            form,
            constant,
            cross,
        });
    }
    Ok(stages)
}

struct Cover<'a> {
    p: &'a Problem,
    stages: Vec<Stage>,
    inverse: Vec<Vec<Q>>,
    found: Option<Answer>,
    steps: Option<String>,
}

impl Cover<'_> {
    fn visit(&mut self, values: &mut Vec<Q>, left: &mut usize) -> Result<()> {
        let k = values.len();
        *left = left.checked_sub(1 + k).ok_or("budget exhausted")?;
        if k == self.stages.len() {
            let xs = self
                .inverse
                .iter()
                .map(|w| linear::project(w, values))
                .collect::<Vec<_>>();
            if self.p.satisfies(&xs) {
                let (_, ts, d) = self.p.target.as_ref().ok_or(MISS)?;
                let value = (Problem::evaluate_terms(ts, &xs) / d).to_string();
                match &self.found {
                    Some(Answer::Determined { value: v, .. }) if *v != value => {
                        return Err(MISS.into())
                    }
                    None => {
                        self.found = Some(Answer::Determined {
                            value,
                            example: self
                                .p
                                .vars
                                .iter()
                                .cloned()
                                .zip(xs.iter().map(ToString::to_string))
                                .collect(),
                        })
                    }
                    _ => (),
                }
            }
            if let Some(steps) = &mut self.steps {
                for (i, x) in xs.iter().enumerate() {
                    *steps += &format!("have p{i} : v{i}=({x}:K) := by grind\n    ")
                }
                *steps += "grind\n    ";
            }
            return Ok(());
        }
        let stage = &self.stages[k];
        let mut square = stage.constant.clone();
        for (a, b, w) in &stage.cross {
            square += w * &values[*a] * &values[*b]
        }
        let form = || {
            format!(
                "({})",
                stage
                    .form
                    .iter()
                    .enumerate()
                    .filter(|(_, c)| !c.is_zero())
                    .map(|(i, c)| format!("({c}:K)*v{i}"))
                    .collect::<Vec<_>>()
                    .join("+")
            )
        };
        if let Some(steps) = &mut self.steps {
            *steps += &format!("have sq{k} : {}^2=({square}:K) := by grind\n    ", form());
        }
        if square.is_negative() {
            if let Some(steps) = &mut self.steps {
                *steps += &format!(
                    "have : 0 ≤ {}^2 := Lean.Grind.OrderedRing.sq_nonneg\n    rw [sq{k}] at this\n    grind\n    ",
                    form()
                );
            }
            return Ok(());
        }
        let r = super::rational_root(&square).ok_or(MISS)?;
        if let Some(steps) = &mut self.steps {
            let x = form();
            *steps += &if r.is_zero() {
                format!("have z{k} : {x}=0 := by grind\n    ")
            } else {
                format!("have signs{k} : {x}=({r}:K) ∨ {x}= -({r}:K) := by grind\n    rcases signs{k} with z{k}|z{k}\n    ")
            }
        }
        for sign in [r.clone(), -r.clone()]
            .into_iter()
            .take(if r.is_zero() { 1 } else { 2 })
        {
            values.push(sign);
            self.visit(values, left)?;
            values.pop();
        }
        Ok(())
    }
}

pub(super) fn reduce(p: &Problem, left: &mut usize, emit: bool) -> Result<(Answer, String)> {
    let n = p.vars.len();
    if p.task != Goal::Determine
        || !(2..=4).contains(&n)
        || !p.real_coordinates
        || !p.guards.is_empty()
        || p.quotient.is_some()
        || p.finite.is_some()
        || p.target.is_none()
    {
        return Err(MISS.into());
    }
    let stages = basis(p, left)?;
    let forms = stages.iter().map(|s| s.form.clone()).collect::<Vec<_>>();
    let axes = (0..n)
        .map(|i| {
            coordinate(n, i)
                .into_iter()
                .map(|x| Q::from_integer(x.into()))
                .collect()
        })
        .collect::<Vec<_>>();
    let inverse = linear::factor(&forms, &axes)?
        .queries
        .into_iter()
        .collect::<Option<Vec<_>>>()
        .ok_or(MISS)?;
    let mut cover = Cover {
        p,
        stages,
        inverse,
        found: None,
        steps: emit.then(String::new),
    };
    cover.visit(&mut vec![], left)?;
    let answer = cover.found.ok_or(MISS)?;
    let Some(steps) = cover.steps else {
        return Ok((answer, String::new()));
    };
    let Answer::Determined { value, example } = &answer else {
        return Err(MISS.into());
    };
    let names = (0..n)
        .map(|i| format!("v{i}"))
        .collect::<Vec<_>>()
        .join(" ");
    let facts = p
        .original
        .iter()
        .map(|e| format!("{}=0", e.lean()))
        .collect::<Vec<_>>()
        .join(" ∧ ");
    let target = p.target.as_ref().unwrap().0.lean();
    let witness = p
        .vars
        .iter()
        .map(|v| format!("({}:K)", example[v]))
        .collect::<Vec<_>>()
        .join(", ");
    let claim =
        format!("(∃ {names} : K, {facts}) ∧ (∀ {names} : K, ({facts}) → {target}=({value}:K))");
    let proof = format!(
        "by\n  constructor\n  · refine ⟨{witness},?_⟩\n    grind\n  · intro {names} h\n    {}",
        steps.trim()
    );
    let theorem=p.theorem(" {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0] [LE K] [LT K] [Std.LawfulOrderLT K] [Std.IsLinearOrder K] [Lean.Grind.OrderedRing K]",&claim,&proof);
    Ok((
        answer,
        format!("{}{theorem}\n#print axioms certified\n", projection::HEADER),
    ))
}
