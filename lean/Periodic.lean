import Std
set_option maxHeartbeats 16000000
set_option maxRecDepth 8192
theorem blocks (f : Nat → Bool) (p : Nat) (cycle : ∀ i, f (p + i) = f i) (q r : Nat) :
    (List.range (q * p + r)).countP f = q * (List.range p).countP f + (List.range r).countP f := by
  induction q with
  | zero => simp
  | succ q ih =>
    rw [Nat.succ_mul, Nat.add_comm (q * p) p, Nat.add_assoc, List.range_add,
        List.countP_append, List.countP_map]
    have same : f ∘ (fun i => p + i) = f := funext cycle
    rw [same, ih, Nat.succ_mul]
    omega

theorem addResidue {a b c d m : Nat} (h : a % m = c % m) (k : b % m = d % m) :
    (a + b) % m = (c + d) % m := by
  rw [Nat.add_mod, Nat.add_mod c d, h, k]

theorem mulResidue {a b c d m : Nat} (h : a % m = c % m) (k : b % m = d % m) :
    a * b % m = c * d % m := by
  rw [Nat.mul_mod, Nat.mul_mod c d, h, k]

theorem powResidue {a b k m : Nat} (h : a % m = b % m) : a ^ k % m = b ^ k % m := by
  rw [Nat.pow_mod, Nat.pow_mod b, h]
