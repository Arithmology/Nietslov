//! Emit the quantified claim and its proof. Only checked integers become Lean syntax.
use super::{basis, constant, total, Certificate, Form, Poly, Problem};
use crate::Result;
use std::fmt::Write;

fn join(n: usize, sep: &str, f: impl Fn(usize) -> String) -> String {
    (0..n).map(f).collect::<Vec<_>>().join(sep)
}

fn term(f: &Form, s: &str) -> String {
    let mut expr = format!("(({})", f[0]);
    for (i, &c) in f.iter().enumerate().take(5).skip(1) {
        if c != 0 {
            write!(expr, "+({c})*{s}.1^{i}").unwrap();
        }
    }
    if f[5] != 0 {
        write!(expr, "+({})*{s}.2", f[5]).unwrap();
    }
    expr + ")"
}

fn polynomial(p: &Poly, divisor: i128) -> String {
    let mut expr = String::from("0");
    for (&(a, b), c) in p {
        if a + b != 0 {
            write!(expr, " + ({})*(s.1^{a}*s.2^{b})", c / divisor).unwrap();
        }
    }
    expr
}

fn residues(p: u32, m: usize) -> String {
    let mut values: Vec<_> = (0..m).map(|a| a.pow(p) % m).collect();
    values.sort_unstable();
    values.dedup();
    let choices = join(values.len(), " ∨ ", |i| {
        format!("x^{p}%{m}={}", values[i])
    });
    let cases = join(m, " ∨ ", |i| format!("x%{m}={i}"));
    let names = join(m, " | ", |_| "h".into());
    let quotient = join(p as usize, " + ", |i| {
        format!("x^{i} * (x%{m})^{}", p as usize - 1 - i)
    });
    format!(
        r#"
theorem residues (x : Int) : {choices} := by
  have eq : x^{p}%{m} = (x%{m})^{p}%{m} := by
    apply Int.emod_eq_emod_iff_emod_sub_eq_zero.mpr
    apply Int.dvd_iff_emod_eq_zero.mp
    refine ⟨(x/{m})*({quotient}),?_⟩
    have := Int.emod_add_mul_ediv x {m}
    grind
  have cases : {cases} := by omega
  rw [eq]
  rcases cases with {names} <;> rw [h] <;> decide +kernel
"#
    )
}

fn sum(n: usize, p: u32) -> String {
    join(n, "+", |i| format!("a{i}^{p}"))
}

fn claim(n: usize, p: u32, goal: &str, extra: &str) -> String {
    let args = join(n, " ", |i| format!("a{i}"));
    format!("(∃ {args} : Int, {} = {goal}{extra})", sum(n, p))
}

impl Certificate {
    /// Kernel-checkable source, independent of the fitting or replay code.
    pub fn lean_source(&self) -> Result<String> {
        let delta = self.check().ok_or("invalid family certificate")?;
        let p = self.problem.power();
        let [a, b] = self.step;
        let mut src = format!(
            r#"import Std
set_option maxHeartbeats 3200000
abbrev State := Int × Int
def step (s : State) : State := (1+s.1+{a}*s.2,s.1+{b}*s.2)
def visit : Nat → State
  | 0 => (0,0)
  | n+1 => step (visit n)
theorem nonneg (n : Nat) : 0 ≤ (visit n).1 ∧ 0 ≤ (visit n).2 := by
  induction n with
  | zero => decide +kernel
  | succ n ih => simp only [visit,step]; omega
"#
        );
        for (i, row) in self.rows.iter().enumerate() {
            writeln!(
                src,
                "def row{i} (s : State) : Int := {}",
                join(row.len(), "+", |j| format!("{}^{p}", term(&row[j], "s")))
            )
            .unwrap();
        }
        let idx = (self.measure.unsigned_abs() as usize).saturating_sub(1);
        let score = if self.measure == 0 {
            "row0 s".into()
        } else {
            format!(
                "({})*{}",
                self.measure.signum(),
                term(&self.rows[0][idx], "s")
            )
        };
        let expanded = polynomial(&delta, 1);
        let k = constant(&delta);
        let defs = if self.measure == 0 {
            "score,row0,step"
        } else {
            "score,step"
        };
        writeln!(
            src,
            r#"def score (s : State) : Int := {score}
def f (n : Nat) := score (visit n)
theorem grows (n : Nat) : f n < f (n+1) := by
  have inc (s : State) (hx : 0 ≤ s.1) (hy : 0 ≤ s.2) : score s < score (step s) := by
    have eq : score (step s)-score s = {k}+({expanded}) := by
      simp only [{defs}]
      grind"#
        )
        .unwrap();
        for &(i, j) in delta.keys() {
            if i + j > 0 {
                writeln!(src,"    have h{i}_{j} := Int.mul_nonneg (Int.pow_nonneg hx (m:={i})) (Int.pow_nonneg hy (m:={j}))").unwrap();
            }
        }
        src.push_str("    omega\n  exact inc _ (nonneg n).1 (nonneg n).2\n");
        let args = |i: usize| {
            self.rows[i]
                .iter()
                .map(|f| term(f, "(visit n)"))
                .collect::<Vec<_>>()
                .join(",")
        };
        match &self.problem {
            Problem::Sum { terms, value, .. } => {
                let clause = claim(
                    *terms,
                    p,
                    &format!("({value})"),
                    &format!(" ∧ g n = ({})*a{idx}", self.measure.signum()),
                );
                writeln!(
                    src,
                    r#"
theorem fixed (n : Nat) : row0 (visit n) = ({value}) := by
  have inv (s : State) : row0 (step s) = row0 s := by simp only [row0,step]; grind
  induction n with
  | zero => decide +kernel
  | succ n ih => rw [visit,inv,ih]
theorem certified : ∃ g : Nat → Int, (∀ n, g n < g (n+1)) ∧ ∀ n, {clause} :=
  ⟨f,grows,fun n => ⟨{},fixed n,rfl⟩⟩"#,
                    args(0)
                )
                .unwrap();
            }
            Problem::Run { counts, .. } => {
                let m = self.modulus;
                let start = total(&self.rows[0], p, &basis(None));
                let r = constant(&start) % m as i128;
                let c = constant(&start);
                let rest = polynomial(&start, m as i128);
                src.push_str(&residues(p, m));
                writeln!(
                    src,
                    r#"theorem modStart (n : Nat) : f n % {m} = {r} := by
  have fac (s : State) : score s = {c}+{m}*({rest}) := by simp only [score,row0]; grind
  unfold f
  rw [fac]
  omega
theorem pos (n : Nat) : 0 < f n := by
  induction n with
  | zero => decide +kernel
  | succ n ih => have := grows n; omega"#
                )
                .unwrap();
                let mut statements = vec![];
                for (i, &count) in counts.iter().enumerate() {
                    let lo = if count == 1 {
                        "g n + ".to_owned() + &i.to_string() + " ≠ 0"
                    } else {
                        format!("¬ {}", claim(count - 1, p, &format!("g n+{i}"), ""))
                    };
                    let upper = claim(count, p, &format!("g n+{i}"), "");
                    statements.push(format!("({upper} ∧ {lo})"));
                    if i > 0 {
                        writeln!(
                            src,
                            r#"theorem gap{i} (n : Nat) : row{i} (visit n) = f n+{i} := by
  have inv (s : State) : row{i} (step s)-row0 (step s) = row{i} s-row0 s := by
    simp only [row{i},row0,step]
    grind
  unfold f score
  induction n with
  | zero => decide +kernel
  | succ n ih => rw [visit]; have := inv (visit n); omega"#
                        )
                        .unwrap();
                    }
                }
                writeln!(src,"theorem certified : ∃ g : Nat → Int, (∀ n, g n < g (n+1)) ∧ ∀ n, 0 < g n ∧\n    {} := by",statements.join(" ∧\n    ")).unwrap();
                writeln!(
                    src,
                    "  refine ⟨f,grows,fun n => ⟨pos n,{}⟩⟩",
                    join(counts.len(), ",", |i| format!(
                        "⟨⟨{},{}⟩,?_⟩",
                        args(i),
                        if i == 0 {
                            "by rw [Int.add_zero]; rfl".into()
                        } else {
                            format!("gap{i} n")
                        }
                    ))
                )
                .unwrap();
                for (i, &count) in counts.iter().enumerate() {
                    if count == 1 {
                        src.push_str("  · have := pos n; omega\n");
                        continue;
                    }
                    writeln!(
                        src,
                        "  · rintro ⟨{},eq⟩",
                        join(count - 1, ",", |j| format!("a{j}"))
                    )
                    .unwrap();
                    for j in 0..count - 1 {
                        writeln!(src, "    have h{j} := residues a{j}").unwrap();
                    }
                    writeln!(
                        src,
                        "    have hr : (f n+{i})%{m} = {} := by have := modStart n; omega",
                        (r as usize + i) % m
                    )
                    .unwrap();
                    src.push_str("    rw [← eq");
                    for j in (1..count - 1).rev() {
                        write!(src, ", Int.add_emod ({}) (a{j}^{p}) {m}", sum(j, p)).unwrap();
                    }
                    src.push_str("] at hr\n    omega\n");
                }
            }
        }
        src.push_str("#print axioms certified\n");
        Ok(src)
    }
}
