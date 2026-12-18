//! Lean checks the original natural expressions. A minimum or maximum only
//! needs the witness and the interval strictly better than it. A long count
//! needs an identity for each residue and an induction over complete blocks.
use super::{Answer, Fold, Periodic, Result, Window, BAD};
use crate::goal::projection::HEADER;
use std::fmt::Write;

impl Periodic {
    pub(in crate::goal) fn proof(&self, answer: &Answer) -> Result<String> {
        let value = match answer {
            Answer::Value { value } | Answer::Count { count: value } => {
                value.parse::<u64>().map_err(|_| BAD)?
            }
            _ => return Err(BAD.into()),
        };
        let Some(w) = &self.window else {
            let t = &self.terms[0];
            return Ok(format!("{HEADER}theorem certified : {} % {} = {value} := by decide +kernel\n#print axioms certified\n",t.expression.lean_over("Nat"),t.modulus));
        };
        let predicate = w.predicate.render(&|j, op| {
            let (k, rhs) = w.tests[j];
            let t = &self.terms[k];
            format!(
                "({} % {} {op} {rhs})",
                t.expression.lean_over("Nat"),
                t.modulus
            )
        });
        let (header, claim) = if w.fold == Fold::Count {
            let lo = w.lo;
            let width = w.hi.ok_or(BAD)? - lo + 1;
            let theorem = format!(
                "theorem certified : (List.range' {lo} {width}).countP accepts = {value} := by"
            );
            if width <= w.period {
                (HEADER, format!("{theorem} decide +kernel"))
            } else {
                (
                    include_str!("../lean/Periodic.lean"),
                    format!("{theorem}\n{}", self.blocks(lo, w.period, width)),
                )
            }
        } else {
            (HEADER, w.extremum(value))
        };
        Ok(format!("{header}\ndef accepts (v0 : Nat) : Bool := decide {predicate}\n{claim}\n#print axioms certified\n"))
    }

    fn blocks(&self, lo: u64, p: u64, width: u64) -> String {
        let (q, r) = (width / p, width % p);
        let mut steps = String::new();
        let mut rewrites = String::new();
        for (i, t) in self.terms.iter().enumerate() {
            if !t.expression.depends_on_variables() {
                continue;
            }
            let d = t.modulus;
            let raw = t.expression.lean_over("Nat");
            let a = raw.replace("v0", &format!("({lo}+({p}+i))"));
            let b = raw.replace("v0", &format!("({lo}+i)"));
            writeln!(
                steps,
                "    have e{i} : {a} % {d} = {b} % {d} := by
      have shift : ({lo}+({p}+i)) % {d} = ({lo}+i) % {d} := by omega
      repeat first | rfl | exact shift | apply addResidue | apply mulResidue | apply powResidue"
            )
            .unwrap();
            write!(rewrites, ", e{i}").unwrap();
        }
        format!(
            "  rw [List.range'_eq_map_range, List.countP_map]
  let f := accepts ∘ (fun i => {lo}+i)
  have periodic : ∀ i, f ({p}+i) = f i := by
    intro i
{steps}    simp only [f, Function.comp_apply, accepts{rewrites}]
  change (List.range ({q}*{p}+{r})).countP f = _
  rw [blocks f {p} periodic {q} {r}]
  decide +kernel"
        )
    }
}

impl Window {
    fn extremum(&self, v: u64) -> String {
        let lo = self.lo;
        let (a, b, intro) = match self.hi {
            Some(h) => (format!("{v} ≤ {h} ∧ "), format!("n ≤ {h} → "), "hh "),
            None => (String::new(), String::new(), ""),
        };
        let (start, len, order) = if self.fold == Fold::Min {
            (lo, v - lo, format!("{v} ≤ n"))
        } else {
            (v + 1, self.hi.unwrap() - v, format!("n ≤ {v}"))
        };
        format!(
            "theorem certified : ({lo} ≤ {v} ∧ {a}accepts {v} = true) ∧
    (∀ n, {lo} ≤ n → {b}accepts n = true → {order}) := by
  constructor
  · decide +kernel
  · intro n hl {intro}h
    have empty : (List.range' {start} {len}).all (fun i => !(accepts i)) = true := by decide +kernel
    by_cases ht : {order}
    · exact ht
    have inside : n ∈ List.range' {start} {len} := by
      rw [List.mem_range']
      exact ⟨n-{start}, by omega, by omega⟩
    have bad := List.all_eq_true.mp empty n inside
    simp [h] at bad"
        )
    }
}
