//! Diagonalize translation-invariant squared separations with the three
//! orthogonal contrasts of four coordinates. The discriminant becomes a
//! cubic discriminant on a simplex, even for an expanded objective.
use super::{charge, projection, Answer, Goal, Int, Problem, Result, Q};
use crate::goal::BoundIdentity;
use num_traits::{One, Signed, Zero};
use std::collections::BTreeMap;
use std::sync::OnceLock;

type Polynomial = BTreeMap<[usize; 4], Int>;
fn discriminant() -> &'static Polynomial {
    static TERMS: OnceLock<Polynomial> = OnceLock::new();
    TERMS.get_or_init(|| {
        let mut f = Polynomial::from([([0; 4], Int::one())]);
        for i in 0..4 {
            for j in 0..i {
                for _ in 0..2 {
                    let mut g = Polynomial::new();
                    for (mut m, c) in f {
                        m[i] += 1;
                        *g.entry(m).or_default() += &c;
                        m[i] -= 1;
                        m[j] += 1;
                        *g.entry(m).or_default() -= c;
                    }
                    g.retain(|_, c| !c.is_zero());
                    f = g;
                }
            }
        }
        f
    })
}
pub(super) struct Spread {
    mean: Q,
    scatter: Q,
    offset: Q,
    scale: Q,
}

pub(super) fn derive(p: &Problem, left: &mut usize) -> Result<Option<Spread>> {
    if p.vars.len() != 4 || p.rows.len() != 2 || !p.guards.is_empty() {
        return Ok(None);
    }
    let (_, terms, den) = p.target.as_ref().unwrap();
    if !terms.iter().any(|(m, _)| m.iter().sum::<usize>() == 12) {
        return Ok(None);
    }
    let pattern = discriminant();
    charge(left, terms.len() + pattern.len())?;
    let mut offset = Q::zero();
    let mut scale = None;
    let mut seen = 0;
    for (m, c) in terms {
        if m.iter().all(|&x| x == 0) {
            offset = Q::new(c.clone(), den.clone());
            continue;
        }
        let Some(k) = pattern.get(m.as_slice()) else {
            return Ok(None);
        };
        let q = Q::new(c.clone(), den * k);
        if scale.get_or_insert(q.clone()) != &q {
            return Ok(None);
        }
        seen += 1;
    }
    let Some(scale) = scale else { return Ok(None) };
    if seen != pattern.len() || scale.is_positive() != (p.task == Goal::Maximum) {
        return Ok(None);
    }
    let mut sum = None;
    let mut norm = None;
    for (row, _) in &p.rows {
        let mut constant = Int::zero();
        let mut common = None;
        let mut count = 0;
        for (m, c) in row {
            let degree = m.iter().sum::<usize>();
            if degree == 0 {
                constant = c.clone();
                continue;
            }
            if !m.contains(&degree) || common.get_or_insert((degree, c)) != &(degree, c) {
                return Ok(None);
            }
            count += 1;
        }
        if count != 4 {
            return Ok(None);
        }
        match common {
            Some((1, k)) => sum = Some(Q::new(-constant, k.clone())),
            Some((2, k)) => norm = Some(Q::new(-constant, k.clone())),
            _ => return Ok(None),
        }
    }
    let (Some(s), Some(t)) = (sum, norm) else {
        return Ok(None);
    };
    let mean = &s / Int::from(4);
    let scatter = t - &s * &mean;
    Ok(scatter.is_positive().then_some(Spread {
        mean,
        scatter,
        offset,
        scale,
    }))
}
impl Spread {
    fn value(&self) -> Q {
        &self.offset + &self.scale * self.scatter.pow(6) / Int::from(108)
    }
    pub(super) fn answer(&self, p: &Problem) -> Answer {
        let r = self.scatter.pow(2) / Int::from(12);
        let half = &self.scatter / Int::from(2);
        let x = format!("sqrt({half}+sqrt({r}))");
        let y = format!("sqrt({half}-sqrt({r}))");
        let m = &self.mean;
        let point = [
            format!("{m}+({x}+{y})/2"),
            format!("{m}+({x}-{y})/2"),
            format!("{m}-({x}-{y})/2"),
            format!("{m}-({x}+{y})/2"),
        ];
        Answer::Extremum {
            value: self.value().to_string(),
            weights: vec![],
            identity: Some(BoundIdentity::Separation),
            example: p.vars.iter().cloned().zip(point).collect(),
        }
    }
    pub(super) fn proof(&self, p: &Problem) -> String {
        let goal = p.target.as_ref().unwrap().0.lean();
        let given = format!("{}=0 ∧ {}=0", p.original[0].lean(), p.original[1].lean());
        let v = self.value();
        let delta = if p.task == Goal::Maximum {
            format!("({v}:K)-{goal}")
        } else {
            format!("{goal}-({v}:K)")
        };
        let claim=format!("(∃ v0 v1 v2 v3 : K, {given} ∧ {goal}=({v}:K)) ∧ (∀ v0 v1 v2 v3 : K, ({given}) → 0 ≤ {delta})");
        let Self {
            mean,
            scatter,
            offset,
            scale,
        } = self;
        let proof = format!(
            "by
  have changeTarget (v0 v1 v2 v3 : K) : {goal} = ({offset}:K)+({scale}:K)*vand v0 v1 v2 v3 := by
    unfold vand
    grind (ringSteps := 500000)
  constructor
  · obtain ⟨a,b,c,d,hs,hn,hv⟩ := sharp squares ({mean}:K) ({scatter}:K) (by grind)
    refine ⟨a,b,c,d,?_⟩
    rw [changeTarget]
    grind
  · intro v0 v1 v2 v3 h
    have e : v0^2+v1^2+v2^2+v3^2-(v0+v1+v2+v3)^2/4=({scatter}:K) := by grind
    have bound := separate v0 v1 v2 v3
    rw [e] at bound
    rw [changeTarget]
    grind"
        );
        format!(
            "{}{}\n{}\n#print axioms certified\n",
            projection::HEADER,
            include_str!("../lean/Separation.lean"),
            p.theorem(projection::FIELD, &claim, &proof)
        )
    }
}
