//! Factor a bounded count into prefixes and a quadratic final coordinate.
use super::{integer_expr, lean, Answer, Domain, Goal, Int, Problem, Result, Terms, Trial};
use num_traits::{Signed, Zero};

pub(super) struct Slice {
    axis: usize,
    width: usize,
    size: usize,
    a: Int,
    b: Terms,
    c: Terms,
}

pub(super) fn prepare(p: &Problem, domain: Domain) -> Option<Slice> {
    let Domain::Box(end) = domain else {
        return None;
    };
    if p.task != Goal::Count || p.positive_rows.is_some() || p.vars.len() < 2 || p.rows.len() != 1 {
        return None;
    }
    let width = end as usize + 1;
    let size = width.checked_pow((p.vars.len() - 1) as u32)?;
    let limit = crate::goal::DEFAULT_BUDGET;
    if size > limit || size.saturating_mul(width) <= limit || p.rows[0].0.len() > 64 {
        return None;
    }
    integer_expr(&p.original[0]).ok()?;
    for axis in (0..p.vars.len()).rev() {
        let mut a = Int::zero();
        let mut b = vec![];
        let mut c = vec![];
        let mut usable = true;
        for (m, k) in &p.rows[0].0 {
            match m[axis] {
                2 if m.iter().sum::<usize>() == 2 => a = k.clone(),
                1 => {
                    let mut t = m.clone();
                    t[axis] = 0;
                    b.push((t, k.clone()));
                }
                0 => c.push((m.clone(), k.clone())),
                _ => {
                    usable = false;
                    break;
                }
            }
        }
        if usable && !a.is_zero() {
            return Some(Slice {
                axis,
                width,
                size,
                a,
                b,
                c,
            });
        }
    }
    None
}

impl Slice {
    pub(super) fn coupled(&self, budget: usize) -> bool {
        self.size <= budget
            && (!self.b.is_empty()
                || self
                    .c
                    .iter()
                    .any(|(m, _)| m.iter().filter(|&&e| e != 0).count() > 1))
    }

    pub(super) fn count(
        &self,
        p: &Problem,
        left: &mut usize,
        trials: &mut Vec<Trial>,
    ) -> Result<Answer> {
        *left = left.checked_sub(self.size).ok_or("budget exhausted")?;
        let n = p.vars.len();
        let mut coords = vec![Int::zero(); n];
        let twice = &self.a * 2u32;
        let mut total = 0usize;
        for mut k in 0..self.size {
            for (j, v) in coords.iter_mut().enumerate() {
                if j != self.axis {
                    *v = Int::from(k % self.width);
                    k /= self.width;
                }
            }
            let at = |row: &Terms| {
                row.iter()
                    .map(|(m, c)| {
                        m.iter()
                            .zip(&coords)
                            .filter(|(k, _)| **k != 0)
                            .fold(c.clone(), |t, (&e, x)| t * x.pow(e as u32))
                    })
                    .sum::<Int>()
            };
            let b = at(&self.b);
            let d = &b * &b - 4u32 * &self.a * at(&self.c);
            if d.is_negative() {
                continue;
            }
            let r = d.sqrt();
            if &r * &r != d {
                continue;
            }
            for y in [&r - &b, -&r - &b]
                .iter()
                .take(if r.is_zero() { 1 } else { 2 })
            {
                if (y % &twice).is_zero() {
                    let x = y / &twice;
                    total += usize::from(!x.is_negative() && x < Int::from(self.width));
                }
            }
        }
        trials.push(Trial {
            depth: 0,
            equations: 1,
            coordinates: n,
            parameters: None,
            index: None,
        });
        Ok(Answer::Count {
            count: total.to_string(),
        })
    }

    pub(super) fn proof(&self, p: &Problem, count: &str) -> String {
        let vars: Vec<_> = (0..p.vars.len()).map(|i| format!("v{i}")).collect();
        let x = &vars[self.axis];
        let w = self.width;
        let render = |row: &Terms| {
            let mut s = "(0:Int)".to_owned();
            for (m, c) in row {
                s += &format!("+({c}:Int)");
                for (i, k) in m.iter().enumerate() {
                    if *k != 0 {
                        s += &format!("*({}:Int)^{k}", vars[i])
                    }
                }
            }
            format!("({s})")
        };
        let (a, b, c) = (&self.a, render(&self.b), render(&self.c));
        let list = format!("[{}]", vars.join(","));
        let test = format!("{}=0", lean(&p.original[0]));
        let mut loops = String::new();
        let mut guards = String::new();
        let mut bind = String::new();
        let mut insert = String::new();
        let mut close = String::new();
        for v in vars.iter().filter(|v| *v != x) {
            loops += &format!("(List.range {w}).flatMap fun ({v}:Nat) => ");
            guards += &format!("{v}<{w} ∧ ");
            bind += &format!("h{v},");
            insert += &format!("List.mem_flatMap.mpr ⟨{v},List.mem_range.mpr h{v},");
            close += "⟩";
        }
        let roots = format!("roots {w} ({a}) {b} {c}");
        let def=format!("def output : List (List Nat) := {loops}({roots}).flatMap fun ({x}:Nat) => if {x}<{w} ∧ {test} then [{list}] else []");
        let claim=format!("(∀ {} : Nat, {list} ∈ output ↔ {guards}{x}<{w} ∧ {test}) ∧ output.Nodup ∧ output.length={count}",vars.join(" "));
        let proof=format!("by
  refine ⟨?_,by decide +kernel,by decide +kernel⟩
  intro {}
  constructor
  · simp only [output,List.mem_flatMap,List.mem_range,List.mem_ite_nil_right,List.mem_singleton,List.cons.injEq]
    grind
  · rintro ⟨{bind}hx,eq⟩
    have root : {x} ∈ {roots} := covers _ _ _ _ _ (by decide) hx (by grind)
    exact {insert}List.mem_flatMap.mpr ⟨{x},root,List.mem_ite_nil_right.mpr ⟨⟨hx,eq⟩,List.mem_singleton.mpr rfl⟩⟩{close}",vars.join(" "));
        format!(
            "{}\n{def}\n{}\n#print axioms certified\n",
            include_str!("../lean/QuadraticSlice.lean"),
            p.theorem("", &claim, &proof)
        )
    }
}
