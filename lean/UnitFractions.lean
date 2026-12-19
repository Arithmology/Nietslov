import Std
set_option maxHeartbeats 8000000
set_option maxRecDepth 8192

def accepts (m n a b c : Nat) :=
  0<a ∧ 0<b ∧ 0<c ∧ m*a*b*c = n*(a*b+a*c+b*c)
instance (m n a b c : Nat) : Decidable (accepts m n a b c) := by
  unfold accepts
  infer_instance

def triples (m n : Nat) :=
  (List.range (3*n/m+1)).flatMap fun a =>
    (List.range (2*n*a/(m*a-n)+1)).flatMap fun b =>
      let c := n*a*b/(m*a*b-n*(a+b))
      if accepts m n a b c ∧ a≤b ∧ b≤c then
        [(a,b,c),(a,c,b),(b,a,c),(b,c,a),(c,a,b),(c,b,a)].eraseDups
      else []

theorem bounds {m n a b c : Nat} (hm : 0<m) (hn : 0<n)
    (h : accepts m n a b c) (hab : a≤b) (hbc : b≤c) :
    a≤3*n/m ∧ b≤2*n*a/(m*a-n) ∧ c=n*a*b/(m*a*b-n*(a+b)) := by
  obtain ⟨ha,hb,hc,e⟩ := h
  have pos := Nat.mul_pos (Nat.mul_pos hn ha) hb
  have smaller : n*(a+b)<m*a*b := by
    apply Nat.lt_of_mul_lt_mul_right (a:=c)
    grind
  have first : n<m*a := by
    apply Nat.lt_of_mul_lt_mul_right (a:=b)
    have := Nat.mul_le_mul_left n (Nat.le_add_left b a)
    grind
  refine ⟨(Nat.le_div_iff_mul_le hm).mpr ?_, (Nat.le_div_iff_mul_le (Nat.sub_pos_of_lt first)).mpr ?_, ?_⟩
  · apply Nat.le_of_mul_le_mul_right _ (Nat.mul_pos hb hc)
    have := Nat.mul_le_mul_left n (Nat.mul_le_mul hab hbc)
    have := Nat.mul_le_mul_left n (Nat.mul_le_mul_right c hab)
    grind
  · rw [Nat.mul_sub]
    apply Nat.le_of_mul_le_mul_right _ hc
    rw [Nat.sub_mul]
    have := Nat.mul_le_mul_left (n*a) hbc
    grind
  · have eq : n*a*b = (m*a*b-n*(a+b))*c := by rw [Nat.sub_mul]; grind
    rw [eq, Nat.mul_div_cancel_left _ (Nat.sub_pos_of_lt smaller)]

theorem complete {m n : Nat} (hm : 0<m) (hn : 0<n) (x y z : Nat) :
    (x,y,z) ∈ triples m n ↔ accepts m n x y z := by
  constructor
  · intro h
    simp only [triples,List.mem_flatMap] at h
    obtain ⟨a,_,b,_,h⟩ := h
    split at h
    · rename_i h'
      rw [List.mem_eraseDups] at h
      simp only [List.mem_cons,List.not_mem_nil,Prod.mk.injEq] at h
      unfold accepts at *
      grind
    · contradiction
  · have insert : ∀ a b c, accepts m n a b c → a≤b → b≤c →
        (x,y,z) ∈ [(a,b,c),(a,c,b),(b,a,c),(b,c,a),(c,a,b),(c,b,a)] →
        (x,y,z) ∈ triples m n := by
      intro a b c h ab bc perm
      obtain ⟨u,v,w⟩ := bounds hm hn h ab bc
      apply List.mem_flatMap.mpr
      refine ⟨a,List.mem_range.mpr (by omega),List.mem_flatMap.mpr ⟨b,List.mem_range.mpr (by omega),?_⟩⟩
      dsimp only
      rw [←w,ite_eq_left ⟨h,ab,bc⟩,List.mem_eraseDups]
      exact perm
    intro h
    unfold accepts at h insert
    rcases Nat.le_total x y with hxy|hyx
    · rcases Nat.le_total y z with hyz|hzy
      · exact insert x y z h hxy hyz (by simp)
      rcases Nat.le_total x z with hxz|hzx
      · exact insert x z y (by grind) hxz hzy (by simp)
      · exact insert z x y (by grind) hzx hxy (by simp)
    · rcases Nat.le_total x z with hxz|hzx
      · exact insert y x z (by grind) hyx hxz (by simp)
      rcases Nat.le_total y z with hyz|hzy
      · exact insert y z x (by grind) hyz hzx (by simp)
      · exact insert z y x (by grind) hzy hyx (by simp)
