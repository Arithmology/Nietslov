//! Only integers and checked column indices enter Lean syntax.
use super::{Certificate, Poly};
use crate::{Int, Result};
use num_traits::Zero;
use std::fmt::Write;

fn polynomial(p: &Poly) -> String {
    let mut s = format!("({} : K)", p[0]);
    for (i, c) in p.iter().enumerate().skip(1) {
        if !c.is_zero() {
            write!(s, " + ({c}) * _x^{i}").unwrap();
        }
    }
    format!("({s})")
}

fn join(parts: Vec<String>, op: &str, empty: &str) -> String {
    if parts.is_empty() {
        empty.to_string()
    } else {
        format!("({})", parts.join(op))
    }
}

impl Certificate {
    /// Prove the polynomial decompositions and every proposed answer
    /// translation, universally over characteristic-zero fields.
    pub fn lean_source(&self) -> Result<String> {
        let table = self.replay().ok_or("invalid question certificate")?;
        let mut goals = vec![];
        let p: Vec<_> = self.polynomials.iter().map(polynomial).collect();
        let f: Vec<_> = self.factors.iter().map(polynomial).collect();
        for (i, ids) in table.parts.iter().enumerate() {
            let leading: Int = ids
                .iter()
                .map(|&j| self.factors[j].last().unwrap())
                .product();
            let scale = self.polynomials[i].last().unwrap() / leading;
            let mut product = format!("({scale} : K)");
            for &j in ids {
                write!(product, " * {}", f[j]).unwrap();
            }
            goals.push(format!("({} = {product})", p[i]));
        }
        let count = goals.len();
        let rules: Vec<_> = self
            .rules
            .iter()
            .chain(self.decoders.iter().filter(|r| !self.rules.contains(r)))
            .collect();
        for rule in &rules {
            let cases = rule
                .positive
                .iter()
                .map(|a| {
                    join(
                        rule.sources
                            .iter()
                            .zip(a)
                            .map(|(&j, &b)| format!("({} {} 0)", p[j], if b { "=" } else { "≠" }))
                            .collect(),
                        " ∧ ",
                        "True",
                    )
                })
                .collect();
            goals.push(format!(
                "({} = 0 ↔ {})",
                p[rule.target],
                join(cases, " ∨ ", "False")
            ));
        }
        let mut src = String::from(
            "import Std\nopen Lean.Grind\nset_option maxHeartbeats 8000000\nset_option maxRecDepth 8192\n",
        );
        let vars = "{K : Type} [Field K] [IsCharP K 0] (_x : K)";
        for (i, g) in goals.iter().enumerate() {
            writeln!(src, "theorem fact{i} {vars} : {g} := by").unwrap();
            if i >= count {
                let r = rules[i - count];
                for &j in r.sources.iter().chain([&r.target]) {
                    writeln!(src, "  all_goals try rw [fact{j} _x]").unwrap();
                }
            }
            writeln!(src, "  all_goals grind").unwrap();
        }
        let proofs = (0..goals.len())
            .map(|i| format!("fact{i} _x"))
            .collect::<Vec<_>>();
        let term = if proofs.len() == 1 {
            proofs[0].clone()
        } else {
            format!("⟨{}⟩", proofs.join(", "))
        };
        writeln!(
            src,
            "theorem certified {vars} : {} := {term}\n#print axioms certified",
            goals.join(" ∧\n  ")
        )
        .unwrap();
        Ok(src)
    }
}
