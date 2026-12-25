/-!
Facts about signs in any ordered field of characteristic zero, for the
turning points that Nietslov exports. A certificate solves its equations,
reads each condition as the sign of a polynomial in the remaining
coordinate and decides every sign on pieces of the line between rational
cut points. An irrational turning point is a root of a polynomial between
two rationals, where the signs of other polynomials are read the same way.
Generated proofs refer to these lemmas by name.
-/
set_option linter.unusedSectionVars false

namespace Nietslov.Signs
variable {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0] [LE K] [LT K]
  [Std.LawfulOrderLT K] [Std.IsLinearOrder K] [Lean.Grind.OrderedRing K]
open Lean.Grind

theorem pow_pos {a : K} (h : 0 < a) : ∀ n : Nat, 0 < a ^ n
  | 0 => by grind
  | n + 1 => by
    have := OrderedRing.mul_pos (pow_pos h n) h
    grind

theorem pow_nonneg {a : K} (h : 0 ≤ a) : ∀ n : Nat, 0 ≤ a ^ n
  | 0 => by grind
  | n + 1 => by
    have := OrderedRing.mul_nonneg (pow_nonneg h n) h
    grind

theorem mul_pos {a b : K} (ha : 0 < a) (hb : 0 < b) : 0 < a * b := OrderedRing.mul_pos ha hb

theorem mul_nonneg {a b : K} (ha : 0 ≤ a) (hb : 0 ≤ b) : 0 ≤ a * b :=
  OrderedRing.mul_nonneg ha hb

theorem sq_pos {a : K} (h : a ≠ 0) : 0 < a ^ 2 := OrderedRing.sq_pos h

theorem ne_pos {q : K} (h : 0 < q) : q ≠ 0 := (Std.ne_of_lt h).symm

theorem ne_neg {q : K} (h : q < 0) : q ≠ 0 := Std.ne_of_lt h

theorem nonneg_pos {q : K} (h : 0 < q) : 0 ≤ q := Std.le_of_lt h

theorem mul_ne {a b : K} (ha : a ≠ 0) (hb : b ≠ 0) : a * b ≠ 0 := by
  intro z
  have : a * b * b⁻¹ * a⁻¹ = 1 := by grind
  grind

theorem pow_ne {a : K} (h : a ≠ 0) : ∀ n : Nat, a ^ n ≠ 0
  | 0 => by grind
  | n + 1 => by
    have := mul_ne (pow_ne h n) h
    grind

theorem split (t c : K) : t ≤ c ∨ c ≤ t := Std.le_total

theorem cases (t c : K) : t < c ∨ t = c ∨ c < t := Std.lt_trichotomy t c

/-- A coordinate solved from an equation that is linear in it. -/
theorem solve {a b x : K} (h : a * x + b = 0) (ha : a ≠ 0) : x = -b / a := by grind

/-- Multiplying by a nonzero square keeps a sign. -/
theorem rule_pos {e n d : K} (h : 0 < e) (k : e * d = n) (hd : d ≠ 0) : 0 < n * d := by
  subst k
  have := OrderedRing.mul_pos h (OrderedRing.sq_pos hd)
  grind

theorem rule_nonneg {e n d : K} (h : 0 ≤ e) (k : e * d = n) : 0 ≤ n * d := by
  subst k
  have := OrderedRing.mul_nonneg h (OrderedRing.sq_nonneg (a := d))
  grind

theorem rule_ne {e n d : K} (h : e ≠ 0) (k : e * d = n) (hd : d ≠ 0) : n * d ≠ 0 := by
  subst k
  have := mul_ne (mul_ne h hd) hd
  grind

theorem rule_zero {e n d : K} (h : e = 0) (k : e * d = n) : n = 0 := by grind

theorem ne_of_scaled {e d n : K} (k : e * d = n) (hn : n ≠ 0) : e ≠ 0 := by
  intro z
  subst z
  grind

theorem nonneg_of_scaled {e d p : K} (k : e * d = p) (hp : 0 ≤ p) (hd : 0 < d) : 0 ≤ e := by
  apply Classical.byContradiction
  intro hn
  have hl : e < 0 := by grind
  have := OrderedRing.mul_neg_of_neg_of_pos hl hd
  grind

theorem pos_of_scaled {e d p : K} (k : e * d = p) (hp : 0 < p) (hd : 0 < d) : 0 < e := by
  apply Classical.byContradiction
  intro hn
  have hl : 0 ≤ -e := by grind
  have := OrderedRing.mul_nonneg hl (Std.le_of_lt hd)
  grind

theorem sq_nonneg (a : K) : 0 ≤ a ^ 2 := by
  have := OrderedRing.sq_nonneg (a := a)
  grind

theorem eq_mul_pos {q c p : K} (k : q = c * p) (hc : 0 < c) (hp : 0 < p) : 0 < q := by
  subst k
  exact OrderedRing.mul_pos hc hp

theorem eq_mul_neg {q c p : K} (k : q = c * p) (hc : c < 0) (hp : 0 < p) : q < 0 := by
  subst k
  exact OrderedRing.mul_neg_of_neg_of_pos hc hp

end Nietslov.Signs
