//! Prove each conditional cover from its polynomial identity. The final
//! theorem splits on these covers, rules out incompatible combinations using
//! the original links, and constructs witnesses for all reported values.
use super::*;
use input::Order;
pub(in crate::goal) const NATURAL_DEFS:&str="def fac (n : Nat) := (List.range' 1 n).prod\ndef choose (n k : Nat) := if k ≤ n then fac n / (fac k * fac (n-k)) else 0\n";
const FIELD: &str = " {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0]";
const FOOTER: &str = "\n#print axioms certified\n";

// The operations here have rational inputs. Their domain conditions must
// also hold in each branch, even for an operand that is later cancelled.
pub(in crate::goal) fn scalar_term(name: &str, xs: &[Expr]) -> String {
    match name {
        "min" => return Order::Min.lean(xs),
        "max" => return Order::Max.lean(xs),
        "range" => return Order::Range.lean(xs),
        "median" => return Order::Median.lean(xs),
        _ => (),
    }
    let a = xs[0].lean_over("Rat");
    let b = xs.get(1).map(|x| x.lean_over("Rat")).unwrap_or_default();
    match name {
        "abs" => format!("(let a : Rat := {a}; if a < 0 then -a else a)"),
        "sqrt" => {
            format!("(let a : Rat := {a}; (Nat.sqrt a.num.toNat : Rat) / (Nat.sqrt a.den : Rat))")
        }
        "ceil" | "floor" => format!("(({a}).{name} : Rat)"),
        "factorial" => format!("(fac ({a}).num.toNat : Rat)"),
        "choose" | "binom" => format!("(choose ({a}).num.toNat ({b}).num.toNat : Rat)"),
        "gcd" | "lcm" => format!("(Nat.{name} ({a}).num.toNat ({b}).num.toNat : Rat)"),
        "mod" => format!("((({a}).num.toNat % ({b}).num.toNat : Nat) : Rat)"),
        _ => unreachable!("validated observation operator"),
    }
}

pub(in crate::goal) fn guards(e: &Expr, out: &mut Vec<String>) {
    e.children(|x| guards(x, out));
    // Lean totalizes division. Require definedness for every feasible case,
    // including denominators underneath an outer zero or another quotient.
    if let Expr::Apply('/', _, d) = e {
        if d.variables() != 0 || d.symbolic() {
            out.push(format!("{} ≠ 0", d.lean_over("Rat")));
        }
    }
    if let Expr::Scalar(name, xs) = e {
        match name.as_str() {
            "sqrt" => {
                let x = xs[0].lean_over("Rat");
                let t = e.lean_over("Rat");
                out.push(format!("0 ≤ {x} ∧ 0 ≤ {t} ∧ {t} ^ 2 = {x}"));
            }
            "gcd" | "lcm" | "mod" | "factorial" | "choose" | "binom" => {
                for x in xs {
                    let a = x.lean_over("Rat");
                    out.push(format!("({a}).den = 1 ∧ 0 ≤ {a}"));
                }
                if name == "mod" {
                    out.push(format!("0 < {}", xs[1].lean_over("Rat")))
                }
            }
            _ => (),
        }
    }
}

fn alternatives(expr: &str, values: &[String], field: &str) -> String {
    if values.is_empty() {
        return "False".into();
    }
    values
        .iter()
        .map(|x| format!("{expr} = ({x} : {field})"))
        .collect::<Vec<_>>()
        .join(" ∨ ")
}

// A balanced disjunction lets Lean check the selected equality directly.
// Searching all alternatives with grind is expensive on large images.
fn membership(expr: &str, values: &[String]) -> String {
    if values.len() <= 1 {
        return alternatives(expr, values, "K");
    }
    let (a, b) = values.split_at(values.len() / 2);
    format!("({}) ∨ ({})", membership(expr, a), membership(expr, b))
}

fn select(i: usize, n: usize) -> String {
    if n == 1 {
        return "by grind".into();
    }
    let mid = n / 2;
    if i < mid {
        format!("Or.inl ({})", select(i, mid))
    } else {
        format!("Or.inr ({})", select(i - mid, n - mid))
    }
}

struct Cover {
    field: Expr,
    prefix: Facts,
    values: Vec<Q>,
    args: String,
    rows: Vec<usize>,
}
#[derive(Default)]
pub(super) struct Proof {
    lemmas: String,
    covers: Vec<Cover>,
}

impl Proof {
    pub(super) fn cover(
        &mut self,
        block: &Block,
        index: usize,
        p: &Problem,
        prefix: &Facts,
        step: &Split,
    ) -> Result<()> {
        let id = self.covers.len();
        let n = p.vars.len();
        let args = (0..n)
            .map(|i| format!("v{i}"))
            .collect::<Vec<_>>()
            .join(" ");
        let mut eq = p.original.iter().map(Expr::lean).collect::<Vec<_>>();
        eq.push(format!(
            "(t - {})",
            p.target.as_ref().ok_or(INVALID)?.0.lean()
        ));
        let mut hyps = String::new();
        for (i, f) in eq.iter().enumerate() {
            hyps += &format!(" (_h{i} : {f} = 0)");
        }
        let identity = step.projection.identity(&eq, n, &step.values, "");
        let rhs = alternatives("t", &step.values, "K");
        self.lemmas += &format!("private theorem cover{id}{FIELD} ({args} t : K){hyps} : {rhs} := by\n  {identity}\n  simp only [*] at ident\n  grind\n");
        self.covers.push(Cover {
            field: block.fields[index].clone(),
            prefix: prefix.clone(),
            values: step
                .values
                .iter()
                .map(|v| projection::number(v))
                .collect::<Result<_>>()?,
            args: block
                .vars
                .iter()
                .map(|i| format!("v{i}"))
                .collect::<Vec<_>>()
                .join(" "),
            rows: block.rows.clone(),
        });
        Ok(())
    }

    fn cases(
        &self,
        p: &Problem,
        e: &Expr,
        field: &str,
        links: &[usize],
        values: &[String],
        out: &mut String,
    ) -> Result<()> {
        let mut branches = Branches {
            proof: self,
            p,
            links,
            e,
            field,
            values,
            out,
            nodes: 0,
        };
        branches.visit(0, &mut vec![], "  ")
    }

    pub(super) fn finish(self, p: &Problem, target: &Expr, a: &Answer) -> Result<String> {
        let (values, points) = match a {
            Answer::Determined { value, example } => {
                (std::slice::from_ref(value), std::slice::from_ref(example))
            }
            Answer::Image { values, examples } => (values.as_slice(), examples.as_slice()),
            _ => return Err(INVALID.into()),
        };
        let finite = p.finite.is_some();
        let rat = target.symbolic() || finite;
        let field = if rat { "Rat" } else { "K" };
        let mut source = projection::HEADER.to_string();
        if target.symbolic() {
            source += input::SORT;
            source += NATURAL_DEFS;
        }
        source += &self.lemmas;
        let vars = (0..p.vars.len())
            .map(|i| format!("v{i}"))
            .collect::<Vec<_>>();
        let names = vars.join(" ");
        let used = target.variables();
        let observed = vars
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if used & (1 << i) != 0 {
                    v.clone()
                } else {
                    format!("_{v}")
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        let casts = vars
            .iter()
            .map(|v| format!("({v} : Rat)"))
            .collect::<Vec<_>>()
            .join(" ");
        let expr = target.lean_over(field);
        let mut domains = vec![];
        guards(target, &mut domains);
        let claim = |vs: &[String]| {
            let mut parts = domains.clone();
            let membership = if rat {
                alternatives(&expr, vs, field)
            } else {
                membership(&expr, vs)
            };
            parts.push(format!("({membership})"));
            parts.join(" ∧ ")
        };
        let mut predicates = p
            .original
            .iter()
            .map(|x| format!("{} = 0", x.lean_over(field)))
            .collect::<Vec<_>>()
            .join(" ∧ ");
        let mut binders = format!(" ({names} : {field})");
        if !rat {
            binders = format!("{FIELD}{binders}")
        }
        let (mut statement, mut proof) = if let Some(domain) = p.finite {
            binders.clear();
            let bounds = domain.bounds(p)?;
            let mut pred = p
                .original
                .iter()
                .map(|e| format!("{} = 0", finite::lean(e)))
                .collect::<Vec<_>>()
                .join(" ∧ ");
            if !p.guards.is_empty() && !p.natural_domain() {
                let extra = p
                    .guards
                    .iter()
                    .map(|g| format!("({})", g.claim()))
                    .collect::<Vec<_>>()
                    .join(" ∧ ");
                pred += &format!(" ∧ ((fun ({names} : Rat) => {extra}) {casts})");
            }
            let inside = vars
                .iter()
                .zip(&bounds)
                .map(|(v, b)| format!("{v} ≤ {b}"))
                .collect::<Vec<_>>()
                .join(" ∧ ");
            predicates = format!("{pred} ∧ {inside}");
            let mut body = format!("if accepts {names} then decide (goalAt {casts}) else true");
            for (v, b) in vars.iter().zip(&bounds).rev() {
                body = format!("(List.range {}).all fun {v} => {body}", u64::from(*b) + 1);
            }
            source += &format!("def accepts ({names} : Nat) := decide ({pred})\nabbrev goalAt ({observed} : Rat) := {}\n",claim(values));
            let closed = format!("({body}) = true");
            if matches!(domain, finite::Domain::Inferred) {
                (
                    format!("(∀ {names} : Nat, accepts {names} = true → {inside}) ∧ ({closed})"),
                    finite::prove_box(p, &names),
                )
            } else {
                (closed, "  decide +kernel\n".into())
            }
        } else {
            let hs = (0..p.original.len())
                .map(|i| format!("h{i}"))
                .collect::<Vec<_>>();
            let mut proof = if hs.len() == 1 {
                "  intro h0\n".into()
            } else {
                format!("  rintro ⟨{}⟩\n", hs.join(", "))
            };
            let links = (0..hs.len())
                .filter(|i| !self.covers.iter().any(|c| c.rows.contains(i)))
                .collect::<Vec<_>>();
            self.cases(p, target, field, &links, values, &mut proof)?;
            (format!("({predicates}) → ({})", claim(values)), proof)
        };
        // Share the predicate and check each witness separately. Elaborating
        // a nested proof with the full statement repeated per value is costly.
        if !values.is_empty() {
            let ty = if finite { "Nat" } else { field };
            let params = if rat { "" } else { FIELD };
            // Projection covers all solutions of the equations. A witness
            // must also satisfy the restrictions. The finite predicate
            // already includes them.
            let mut at = domains;
            if !finite {
                at.extend(p.guards.iter().map(|g| format!("({})", g.claim())));
            }
            at.push(format!("({expr} = r)"));
            let mut at = at.join(" ∧ ");
            if finite {
                at = format!("(fun ({observed} : Rat) => {at}) {casts}");
            }
            source += &format!("private def attainable{params} (r : {field}) : Prop := ∃ {names} : {ty}, {predicates} ∧ ({at})\n");
            let mut goals = vec![];
            let mut proofs = vec![];
            for (i, (value, point)) in values.iter().zip(points).enumerate() {
                let witness = p
                    .vars
                    .iter()
                    .map(|v| format!("({} : {ty})", point[v]))
                    .collect::<Vec<_>>()
                    .join(", ");
                let tactic = if rat { "decide +kernel" } else { "grind" };
                let goal = format!("attainable ({value} : {field})");
                source += &format!(
                    "private theorem witness{i}{params} : {goal} := ⟨{witness}, by {tactic}⟩\n"
                );
                goals.push(goal);
                proofs.push(format!("witness{i}"));
            }
            let terms = if proofs.len() == 1 {
                proofs.pop().unwrap()
            } else {
                format!("⟨{}⟩", proofs.join(", "))
            };
            statement = format!("({}) ∧ ({statement})", goals.join(" ∧ "));
            proof = format!("  refine ⟨{terms}, ?_⟩\n{proof}");
        }
        Ok(format!(
            "{source}theorem certified{binders} : {statement} := by\n{proof}{FOOTER}"
        ))
    }
}

struct Branches<'a> {
    proof: &'a Proof,
    p: &'a Problem,
    links: &'a [usize],
    values: &'a [String],
    e: &'a Expr,
    field: &'a str,
    out: &'a mut String,
    nodes: usize,
}

impl Branches<'_> {
    fn visit(&mut self, start: usize, facts: &mut Facts, pad: &str) -> Result<()> {
        self.nodes += 1;
        if self.nodes > 16384 || self.out.len() > 4_000_000 {
            return Err(LIMIT.into());
        }
        for &i in self.links {
            let test = &self.p.original[i];
            if test.evaluate(facts).is_ok_and(|v| !v.is_zero()) {
                let rw = rewrites(test, facts);
                if !rw.is_empty() {
                    *self.out += &format!("{pad}rw [{rw}] at h{i}\n")
                }
                *self.out += &format!("{pad}exfalso\n{pad}grind\n");
                return Ok(());
            }
        }
        for (id, c) in self.proof.covers.iter().enumerate().skip(start) {
            if !c.prefix.iter().all(|f| facts.contains(f)) {
                continue;
            }
            let mut invoke = format!("cover{id} {} ({})", c.args, c.field.lean_over(self.field));
            for i in &c.rows {
                invoke += &format!(" h{i}")
            }
            for f in &c.prefix {
                let j = facts.iter().position(|v| v == f).ok_or(INVALID)?;
                invoke += &format!(" (by rw [s{j}]; grind)");
            }
            invoke += " (by grind)";
            let index = facts.len();
            match c.values.len() {
                0 => {
                    *self.out += &format!("{pad}exact False.elim ({invoke})\n");
                    return Ok(());
                }
                1 => *self.out += &format!("{pad}have s{index} := {invoke}\n"),
                n => {
                    let arms = vec![format!("s{index}"); n].join(" | ");
                    *self.out += &format!("{pad}rcases {invoke} with {arms}\n");
                }
            }
            for v in &c.values {
                facts.push((c.field.clone(), v.clone()));
                let mut next = pad.to_string();
                if c.values.len() > 1 {
                    *self.out += &format!("{pad}·\n");
                    next += "  ";
                }
                self.visit(id + 1, facts, &next)?;
                facts.pop();
            }
            return Ok(());
        }
        let rw = rewrites(self.e, facts);
        let end = if self.field == "Rat" {
            "decide +kernel".into()
        } else if self.values.len() > 1 {
            let value = self.e.evaluate(facts)?.to_string();
            let index = self
                .values
                .iter()
                .position(|v| v == &value)
                .ok_or(INVALID)?;
            format!("exact {}", select(index, self.values.len()))
        } else {
            "grind".into()
        };
        if !rw.is_empty() {
            *self.out += &format!("{pad}rw [{rw}] <;> {end}\n")
        } else {
            *self.out += &format!("{pad}{end}\n")
        }
        Ok(())
    }
}

fn rewrites(e: &Expr, facts: &Facts) -> String {
    fn gather(e: &Expr, facts: &Facts, ids: &mut Vec<usize>) {
        if let Some(i) = facts.iter().position(|(f, _)| f == e) {
            if e.variables() != 0 && !ids.contains(&i) {
                ids.push(i)
            }
        } else {
            e.children(|x| gather(x, facts, ids))
        }
    }
    let mut ids = vec![];
    gather(e, facts, &mut ids);
    ids.sort_by_key(|&i| std::cmp::Reverse(facts[i].0.lean().len()));
    ids.iter()
        .map(|i| format!("s{i}"))
        .collect::<Vec<_>>()
        .join(", ")
}
