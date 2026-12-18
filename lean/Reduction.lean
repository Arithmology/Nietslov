import Std

namespace Nietslov

abbrev System := List (Nat × Nat)

def branch (s : System) (x : Nat) := s[x % s.length]?.getD (0,0)

def step (s : System) (x : Nat) :=
  (branch s x).1 * (x / s.length) + (branch s x).2

def walk (s : System) (x : Nat) : Nat → Nat
  | 0 => x
  | k+1 => walk s (step s x) k

-- An input progression with stride divisible by length^k follows one
-- common sequence of k branches. Its image is again a progression.
def image (s : System) (d c : Nat) : Nat → Nat × Nat
  | 0 => (d,c)
  | k+1 => image s ((branch s c).1 * (d / s.length)) (step s c) k

theorem affine (s : System) (hs : 0 < s.length) (q c : Nat) :
    step s (s.length*q+c) = (branch s c).1 * q + step s c := by
  have hb : branch s (s.length*q+c) = branch s c := by
    unfold branch
    rw [Nat.mul_add_mod]
  unfold step
  rw [hb, Nat.mul_add_div hs, Nat.mul_add, Nat.add_assoc]

theorem image_eq (s : System) (hs : 0 < s.length) (d c k t : Nat)
    (hd : s.length^k ∣ d) :
    walk s (d*t+c) k = (image s d c k).1*t + (image s d c k).2 := by
  induction k generalizing d c with
  | zero => rfl
  | succ k ih =>
    obtain ⟨q,hq⟩ := hd
    rw [Nat.pow_succ,Nat.mul_comm (s.length^k) s.length,Nat.mul_assoc] at hq
    rw [walk,image,hq,Nat.mul_div_cancel_left _ hs,Nat.mul_assoc s.length,
        affine s hs, ← Nat.mul_assoc (branch s c).1]
    apply ih
    rw [Nat.mul_left_comm]
    exact Nat.dvd_mul_right _ _

structure Rule where
  a : Nat
  b : Nat
  d : Nat
  c : Nat
  e : Nat
  f : Nat

def Reduces (s : System) (r : Rule) : Prop :=
  0 < r.e ∧ ∀ t : Nat, 0 < r.e*t+r.f ∧ r.e*t+r.f < r.d*t+r.c ∧
    walk s (r.d*t+r.c) r.a = walk s (r.e*t+r.f) r.b

def valid (s : System) (r : Rule) : Bool :=
  decide (0 < r.e) && decide (0 < r.f) && decide (r.f < r.c) && decide (r.e ≤ r.d) &&
  (r.d % (s.length^r.a) == 0) && (r.e % (s.length^r.b) == 0) &&
  (image s r.d r.c r.a == image s r.e r.f r.b)

theorem sound (s : System) (hs : 0 < s.length) (rs : List Rule) (ok : rs.all (valid s) = true) :
    ∀ r ∈ rs, Reduces s r := by
  intro r hr
  have h := List.all_eq_true.mp ok r hr
  simp only [valid,Bool.and_eq_true,beq_iff_eq,decide_eq_true_eq] at h
  obtain ⟨⟨⟨⟨⟨⟨he,hp⟩,hl⟩,hd⟩,ha⟩,hb⟩,hw⟩ := h
  refine ⟨he,?_⟩
  intro t
  have := Nat.mul_le_mul_right t hd
  refine ⟨by omega,by omega,?_⟩
  rw [image_eq s hs _ _ r.a _ ((Nat.dvd_iff_mod_eq_zero ..).mpr ha),
      image_eq s hs _ _ r.b _ ((Nat.dvd_iff_mod_eq_zero ..).mpr hb), hw]

end Nietslov
