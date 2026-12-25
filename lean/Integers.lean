/-! Integer points of polynomial conditions. A proof bounds every coordinate
it does not solve for, and the kernel then visits each candidate in the box.
Nothing here depends on a question. -/
namespace Nietslov.Integers

/-- The integers from `lo` to `hi`. -/
def range (lo hi : Int) : List Int :=
  (List.range (hi - lo + 1).toNat).map fun i : Nat => lo + Int.ofNat i

theorem mem_range {lo hi x : Int} (h1 : lo ≤ x) (h2 : x ≤ hi) : x ∈ range lo hi := by
  unfold range
  simp only [List.mem_map, List.mem_range]
  exact ⟨(x - lo).toNat, by omega, by simp only [Int.ofNat_eq_natCast]; omega⟩

/-- Neither factor of a nonzero product is larger than the product. -/
theorem factors {x y k : Int} (he : x * y = k) (h0 : k ≠ 0) :
    x.natAbs ≤ k.natAbs ∧ y.natAbs ≤ k.natAbs := by
  have pos : 0 < k.natAbs := by omega
  have eq : x.natAbs * y.natAbs = k.natAbs := by rw [← Int.natAbs_mul, he]
  exact ⟨Nat.le_of_dvd pos ⟨_, eq.symm⟩, Nat.le_of_dvd pos ⟨_, (Nat.mul_comm ..).trans eq |>.symm⟩⟩

/-- A coordinate that occurs linearly is the quotient of the other terms. -/
theorem solved {a b y : Int} (h : a * y + b = 0) (ha : a ≠ 0) : y = -b / a :=
  Int.eq_ediv_of_mul_eq_right ha (by omega)

end Nietslov.Integers
