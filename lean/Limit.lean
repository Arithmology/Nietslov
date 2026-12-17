import Std

/- A finite word starts at any seed and applies any update at each step. -/
namespace Nietslov

abbrev Affine := Rat × Rat
def act (f : Affine) (x : Rat) := f.1 * x + f.2

structure Problem where
  seeds : List Rat
  updates : List Affine
  target : Rat

structure Witness where
  lo : Rat
  hi : Rat
  points : List Rat
  cycle : List Nat
  tail : List Nat

inductive Reach (p : Problem) : Rat → Prop
  | seed {x} : x ∈ p.seeds → Reach p x
  | step {x f} : Reach p x → f ∈ p.updates → Reach p (act f x)

def Limit (p : Problem) : Prop :=
  (¬ Reach p p.target) ∧
  ∀ ε : Rat, 0 < ε → ∃ x, Reach p x ∧ x - p.target < ε ∧ p.target - x < ε

-- Compose in execution order. Validity of every index is checked separately.
def word (fs : List Affine) : List Nat → Affine
  | [] => (1, 0)
  | i :: is =>
    let f := fs[i]?.getD (0, 0)
    let g := word fs is
    (g.1 * f.1, g.1 * f.2 + g.2)

abbrev Safe (w : Witness) (x : Rat) := w.lo ≤ x ∧ x ≤ w.hi ∧ x ∉ w.points

abbrev Preserves (w : Witness) (f : Affine) :=
  0 < f.1 ∧ w.lo ≤ act f w.lo ∧ act f w.hi ≤ w.hi ∧
  ∀ y ∈ w.points, y < act f w.lo ∨ act f w.hi < y ∨ ∃ z ∈ w.points, act f z = y

-- Both sides of the error identity have the same linear coefficient.
-- Checking the constant term suffices even with a nonempty tail.
abbrev Contracts (f g : Affine) (t : Rat) :=
  0 ≤ f.1 ∧ f.1 < 1 ∧ act g (act f 0) - t = f.1 * (act g 0 - t)

abbrev Accept (p : Problem) (w : Witness) :=
  p.seeds ≠ [] ∧ w.points.head? = some p.target ∧ w.points.Nodup ∧
  (∀ y ∈ w.points, w.lo ≤ y ∧ y ≤ w.hi) ∧
  (∀ x ∈ p.seeds, Safe w x) ∧ (∀ f ∈ p.updates, Preserves w f) ∧
  (∀ i ∈ w.cycle, i < p.updates.length) ∧ (∀ i ∈ w.tail, i < p.updates.length) ∧
  Contracts (word p.updates w.cycle) (word p.updates w.tail) p.target

theorem word_reach {p : Problem} {w : List Nat} (hw : ∀ i ∈ w, i < p.updates.length)
    {x : Rat} (hx : Reach p x) : Reach p (act (word p.updates w) x) := by
  induction w generalizing x with
  | nil => simpa [word, act, Rat.add_zero] using hx
  | cons i is ih =>
    simp only [List.forall_mem_cons] at hw
    have h := ih hw.2 (Reach.step hx (List.getElem_mem hw.1))
    rw [word, List.getElem?_eq_getElem hw.1]
    refine Eq.mpr (congrArg (Reach p) ?_) h
    simp [act]
    grind

theorem safe_step {w : Witness} {f : Affine} {x : Rat}
    (hf : Preserves w f) (hx : Safe w x) : Safe w (act f x) := by
  obtain ⟨pos, lo, hi, back⟩ := hf
  have l : act f w.lo ≤ act f x := by
    have := Rat.mul_le_mul_of_nonneg_left hx.1 (Rat.le_of_lt pos)
    unfold act
    grind
  have r : act f x ≤ act f w.hi := by
    have := Rat.mul_le_mul_of_nonneg_left hx.2.1 (Rat.le_of_lt pos)
    unfold act
    grind
  refine ⟨by grind, by grind, fun mem => ?_⟩
  rcases back _ mem with h | h | ⟨z, hz, eq⟩
  · grind
  · grind
  · unfold act at eq
    have : z = x := by grind
    exact hx.2.2 (this ▸ hz)

-- If every error is at least ε, each repetition reduces its upper bound
-- by at least δ = (1 - slope) ε. Eventually that bound becomes negative.
theorem shrink {a ε b d : Rat} (ha : 0 ≤ a) (hlt : a < 1)
    (he : ε ≤ b) (hd : d ≤ b) : a * d ≤ b - (1 - a) * ε := by
  have := Rat.mul_le_mul_of_nonneg_left hd ha
  have := Rat.mul_le_mul_of_nonneg_left he (show 0 ≤ 1 - a by grind)
  grind

theorem close {p : Problem} {f g : Affine} (h : Contracts f g p.target)
    (start : ∃ x, Reach p x)
    (cycle : ∀ {x}, Reach p x → Reach p (act f x))
    (tail : ∀ {x}, Reach p x → Reach p (act g x))
    (ε : Rat) (pos : 0 < ε) :
    ∃ x, Reach p x ∧ x - p.target < ε ∧ p.target - x < ε := by
  obtain ⟨ha, hlt, eq⟩ := h
  obtain ⟨s, hs⟩ := start
  let t := p.target
  let r := max (act g s - t) (t - act g s)
  let δ := (1 - f.1) * ε
  have hd : 0 < δ := Rat.mul_pos (by grind) pos
  have scale (x : Rat) : act g (act f x) - t = f.1 * (act g x - t) := by
    unfold act at *
    unfold t
    grind
  apply Classical.byContradiction
  intro far
  have bound (n : Nat) : ∃ x, Reach p x ∧ act g x - t ≤ r - n * δ ∧
      t - act g x ≤ r - n * δ := by
    induction n with
    | zero =>
      refine ⟨s, hs, ?_⟩
      unfold r
      grind
    | succ n ih =>
      obtain ⟨x, hx, l, u⟩ := ih
      have he : ε ≤ r - n * δ := by
        apply Classical.byContradiction
        intro h
        exact far ⟨_, tail hx, by change act g x - t < ε; grind, by change t - act g x < ε; grind⟩
      have left := shrink ha hlt he l
      have right := shrink ha hlt he u
      have := scale x
      refine ⟨_, cycle hx, ?_⟩
      rw [Rat.natCast_add]
      unfold δ at *
      grind
  let n := ((r / δ).floor + 1).toNat
  have big : r / δ < (n : Rat) := by
    rw [← Rat.intCast_natCast, Rat.floor_lt_iff.symm]
    unfold n
    omega
  have := (Rat.div_lt_iff hd).mp big
  obtain ⟨x, _, l, u⟩ := bound n
  grind

theorem sound (p : Problem) (w : Witness) (h : Accept p w) : Limit p := by
  obtain ⟨ne, first, _, _, seeds, updates, cycle, tail, contracts⟩ := h
  have target : p.target ∈ w.points := List.mem_of_mem_head? first
  have safe {x} (hx : Reach p x) : Safe w x := by
    induction hx with
    | seed mem => exact seeds _ mem
    | step _ mem ih => exact safe_step (updates _ mem) ih
  refine ⟨fun hit => (safe hit).2.2 target, close contracts ?_ (word_reach cycle) (word_reach tail)⟩
  exact ⟨_, Reach.seed (List.head_mem ne)⟩

end Nietslov
