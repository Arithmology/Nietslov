import Std
set_option maxHeartbeats 8000000
set_option maxRecDepth 8192

-- Square root proposes a split. The inequalities justify every exclusion,
-- so even a failed proposal can only cause more enumeration.
def roots (n : Nat) (a b c : Int) : List Nat :=
  let d := b^2-4*a*c
  let r : Int := d.toNat.sqrt
  if d < 0 ∨ (r^2 < d ∧ d < (r+1)^2) then []
  else if r^2 = d then [((r-b)/(2*a)).toNat, ((-r-b)/(2*a)).toNat].eraseDups
  else List.range n

private theorem covers (n x : Nat) (a b c : Int) (ha : a ≠ 0)
    (hx : x<n) (eq : a*x^2+b*x+c=0) : x ∈ roots n a b c := by
  let y := 2*a*x+b
  let d := b^2-4*a*c
  let r : Int := d.toNat.sqrt
  have sq : y^2 = d := by unfold y d; grind
  have nn : 0 ≤ d := by rw [← sq]; exact Lean.Grind.OrderedRing.sq_nonneg
  have no : ¬ (d < 0 ∨ (r^2 < d ∧ d < (r+1)^2)) := by
    have hr : 0 ≤ r := by unfold r; omega
    by_cases h : y ≤ r ∧ -r ≤ y
    · have := Int.mul_nonneg (show 0 ≤ r-y by omega) (show 0 ≤ r+y by omega)
      grind
    by_cases h' : y > r
    · have := Int.mul_nonneg (show 0 ≤ y-(r+1) by omega) (show 0 ≤ y+(r+1) by omega)
      grind
    have := Int.mul_nonneg (show 0 ≤ -y-(r+1) by omega) (show 0 ≤ -y+(r+1) by omega)
    grind
  unfold roots
  dsimp only
  rw [ite_eq_right no]
  split
  · rename_i h
    change r^2 = d at h
    have zero : (y-r)*(y+r)=0 := by grind
    have signs : y = r ∨ y = -r := by have := Int.mul_eq_zero.mp zero; omega
    have recover (s : Int) (e : y = s) : ((s-b)/(2*a)).toNat=x := by
      rw [← e, show y-b=2*a*x by unfold y; grind, Int.mul_ediv_cancel_left _ (by grind)]
      simp
    rw [List.mem_eraseDups]
    simp only [List.mem_cons, List.not_mem_nil]
    cases signs with
    | inl h => exact Or.inl (recover r h).symm
    | inr h => exact Or.inr (Or.inl (recover (-r) h).symm)
  · exact List.mem_range.mpr hx
