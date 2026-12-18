import Std

/- A formal polynomial p is represented by its finitely supported sequence
   p i = f^(i)(0). A row acts on those coordinates. In particular,
   term a h r applied to p is a * f^(r)(h), and shifted by n it gives
   the nth derivative at zero of a * f^(r)(x+h). -/
namespace Operator
set_option maxHeartbeats 4000000
abbrev Row := Nat → Rat

def fact : Nat → Rat
  | 0 => 1
  | i+1 => (i+1 : Nat) * fact i

def coeff (xs : List Rat) (i : Nat) : Rat := xs[i]?.getD 0 * fact i

theorem beyond (xs : List Rat) (i : Nat) (h : xs.length ≤ i) : coeff xs i = 0 := by
  simp [coeff, List.getElem?_eq_none h]

def term (a h : Rat) (r i : Nat) : Rat :=
  if i < r then 0 else a * h^(i-r) / fact (i-r)

def shift (m : Row) (n i : Nat) : Rat := if i < n then 0 else m (i-n)

def pair (r p : Row) : Nat → Rat
  | 0 => 0
  | i+1 => pair r p i + r i * p i

def combine (a : Rat) (r s : Row) : Row := fun i => a * r i + s i

theorem linear (a : Rat) (r s p : Row) (B : Nat) :
    pair (combine a r s) p B = a * pair r p B + pair s p B := by
  induction B with
  | zero => simp [pair] <;> grind
  | succ i ih => simp only [pair, ih, combine]; grind

theorem empty (p : Row) (B : Nat) : pair (fun _ => 0) p B = 0 := by
  induction B <;> simp_all [pair] <;> grind

theorem agrees (r s p : Row) (B N : Nat) (hp : ∀ i ≥ N, p i = 0)
    (eq : ∀ i : Fin N, r i = s i) : pair r p B = pair s p B := by
  induction B with
  | zero => rfl
  | succ i ih =>
    simp only [pair, ih]
    by_cases h : i < N
    · rw [show r i = s i from eq ⟨i,h⟩]
    · simp [hp i (by omega)] <;> grind

theorem prefixZero (r p : Row) (B : Nat) (h : ∀ i < B, r i = 0) : pair r p B = 0 := by
  induction B with
  | zero => rfl
  | succ i ih =>
    rw [pair, ih (fun j hj => h j (by omega)), h i (by omega)]
    grind

theorem trim (r p : Row) (B N : Nat) (h : N ≤ B) (hp : ∀ i ≥ N, p i = 0) :
    pair r p B = pair r p N := by
  induction B with
  | zero => have : N = 0 := by omega
            rw [this]
  | succ i ih =>
    by_cases hi : N ≤ i
    · simp [pair, hp i hi, ih hi] <;> grind
    · rw [show N = i+1 by omega]

-- No degree ceiling is assumed. Descend from any finite support bound.
theorem bound (m p : Row) (B k b : Nat)
    (hp : ∀ i ≥ B, p i = 0) (lo : ∀ i : Fin k, m i = 0) (hi : m k ≠ 0)
    (law : ∀ n ≥ b, pair (shift m n) p B = 0) : ∀ i ≥ k+b, p i = 0 := by
  suffices ∀ L, (∀ i ≥ L, p i = 0) → ∀ i ≥ k+b, p i = 0 from this B hp
  intro L
  induction L with
  | zero => exact fun h i _ => h i (by omega)
  | succ j ih =>
    intro h
    by_cases small : j < k+b
    · exact fun i _ => h i (by omega)
    apply ih
    intro i ij
    by_cases large : i > j
    · exact h i large
    have e : i = j := by omega
    subst i
    by_cases outside : B ≤ j
    · exact hp j outside
    have step := law (j-k) (by omega)
    have lower : ∀ t < j, shift m (j-k) t = 0 := by
      intro t ht
      unfold shift
      split
      · rfl
      · exact lo ⟨_, by omega⟩
    rw [trim _ _ B (j+1) (by omega) h, pair, prefixZero _ _ _ lower] at step
    have pivot : shift m (j-k) j = m k := by
      simp [shift, show ¬ j < j-k by omega, show j-(j-k) = k by omega]
    rw [pivot] at step
    grind

theorem allRows (m p q : Row) (N : Nat) (hq : ∀ i ≥ N, q i = 0)
    (law : ∀ n : Fin N, pair (shift m n) p N = q n) :
    ∀ n, pair (shift m n) p N = q n := by
  intro n
  by_cases hn : n < N
  · exact law ⟨n,hn⟩
  rw [hq n (by omega)]
  exact prefixZero _ _ _ (by intro i hi; simp [shift, show i < n by omega])

end Operator
open Operator
set_option maxHeartbeats 4000000
