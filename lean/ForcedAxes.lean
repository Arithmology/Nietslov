-- An axis is removable only when every other branch contributes the empty list.
-- The retained candidate is still checked against the original predicates.
def candidates (n t : Nat) := if t < n then [t] else []

private theorem keep {α : Type} {xs : List Nat} {f g : Nat → List α}
    (same : ∀ k, f k = g k) : xs.flatMap f = xs.flatMap g := by
  rw [funext same]

private theorem thin {α : Type} {n t : Nat} {f g : Nat → List α}
    (off : ∀ k, k ≠ t → f k = []) (same : ∀ k, f k = g k) :
    (List.range n).flatMap f = (candidates n t).flatMap g := by
  rw [← funext same]
  clear same g
  induction n with
  | zero => simp [candidates]
  | succ n ih =>
    rw [List.range_succ, List.flatMap_append, ih]
    by_cases h : n = t
    · subst n
      simp [candidates]
    · have h' : (t < n + 1) = (t < n) := by
        apply propext
        omega
      simp [candidates, h', off n h]
