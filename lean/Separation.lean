-- The squared Vandermonde of three nonnegative quantities is controlled
-- by their sum. Subtract the smallest before completing the square.
section
variable {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0] [LE K] [LT K]
  [Std.LawfulOrderLT K] [Std.IsLinearOrder K] [Lean.Grind.OrderedRing K]
open Lean.Grind.OrderedRing

omit [Lean.Grind.IsCharP K 0] in
private theorem shifted (x y z : K) (hx : 0 ≤ x) (hy : 0 ≤ y) (hz : 0 ≤ z) :
    108*(x*y*(x-y))^2 ≤ (x+y+3*z)^6 := by
  let a := x+y
  let b := x+y+3*z
  have hp := mul_nonneg hx hy
  have h1 := mul_nonneg (a:=(a^2-6*x*y)^2) (b:=a^2+12*x*y)
    sq_nonneg (by have : 0 ≤ a^2 := sq_nonneg; grind)
  have h2 := mul_nonneg (a:=b-a) (b:=b+a) (by unfold a b; grind) (by unfold a b; grind)
  have h3 := mul_nonneg (a:=b^2-a^2) (b:=(b^2)^2+(a*b)^2+(a^2)^2)
    (by grind) (by
      have : 0 ≤ (b^2)^2 := sq_nonneg
      have : 0 ≤ (a*b)^2 := sq_nonneg
      have : 0 ≤ (a^2)^2 := sq_nonneg
      grind)
  have idn : b^6-108*(x*y*(x-y))^2 =
      (b^2-a^2)*((b^2)^2+(a*b)^2+(a^2)^2)+(a^2-6*x*y)^2*(a^2+12*x*y) := by
    unfold a
    grind
  change _ ≤ b^6
  grind

omit [Lean.Grind.IsCharP K 0] in
private theorem spread (x y z : K) (hx : 0 ≤ x) (hy : 0 ≤ y) (hz : 0 ≤ z) :
    108*((x-y)*(x-z)*(y-z))^2 ≤ (x+y+z)^6 := by
  by_cases a : x ≤ y ∧ x ≤ z
  · have := shifted (y-x) (z-x) x (by grind) (by grind) hx
    grind
  by_cases b : y ≤ z
  · have := shifted (x-y) (z-y) y (by grind) (by grind) hy
    grind
  have := shifted (x-z) (y-z) z (by grind) (by grind) hz
  grind

private def vand (a b c d : K) := ((a-b)*(a-c)*(a-d)*(b-c)*(b-d)*(c-d))^2
omit [LE K] [LT K] [Std.LawfulOrderLT K] [Std.IsLinearOrder K] [Lean.Grind.OrderedRing K] in
private theorem contrast (a b c d : K) (x y z : K)
    (hx : 2*x=a+b-c-d) (hy : 2*y=a-b+c-d) (hz : 2*z=a-b-c+d) :
    vand a b c d = ((x^2-y^2)*(x^2-z^2)*(y^2-z^2))^2 := by
  have e : x^2-y^2=(a-d)*(b-c) := by grind
  have f : x^2-z^2=(a-c)*(b-d) := by grind
  have g : y^2-z^2=(a-b)*(c-d) := by grind
  rw [e,f,g]
  unfold vand
  grind (ringSteps := 500000)

private theorem separate (a b c d : K) :
    108*vand a b c d ≤ (a^2+b^2+c^2+d^2-(a+b+c+d)^2/4)^6 := by
  let x := (a+b-c-d)/2
  let y := (a-b+c-d)/2
  let z := (a-b-c+d)/2
  have h : a^2+b^2+c^2+d^2-(a+b+c+d)^2/4=x^2+y^2+z^2 := by
    unfold x y z
    grind
  rw [h, contrast a b c d x y z (by unfold x; grind) (by unfold y; grind) (by unfold z; grind)]
  exact spread _ _ _ sq_nonneg sq_nonneg sq_nonneg

private theorem sharp (squares : ∀ a : K, 0 ≤ a → ∃ z : K, z^2=a) (m t : K) (ht : 0 < t) :
    ∃ a b c d : K, a+b+c+d=4*m ∧ a^2+b^2+c^2+d^2=t+4*m^2 ∧ 108*vand a b c d=t^6 := by
  obtain ⟨r, hr⟩ := squares (t^2/12) (by have : 0 ≤ t^2 := sq_nonneg; grind)
  have pos (u : K) (hu : u^2=t^2/12) : 0 ≤ t/2+u := by
    by_cases h : 0 ≤ t/2+u
    · exact h
    · have := mul_nonneg (a:=-u-t/2) (b:=-u+t/2) (by grind) (by grind)
      have := mul_pos ht ht
      grind
  obtain ⟨x,hx⟩ := squares _ (pos r hr)
  obtain ⟨y,hy⟩ := squares _ (pos (-r) (by grind))
  refine ⟨m+(x+y)/2,m+(x-y)/2,m+(-x+y)/2,m-(x+y)/2,by grind,by grind,?_⟩
  rw [contrast _ _ _ _ x y 0 (by grind) (by grind) (by grind),hx,hy]
  grind (ringSteps := 500000)
end
