import Std
set_option maxHeartbeats 16000000
set_option maxRecDepth 8192
namespace Nietslov.Draw

abbrev Row := List Nat
abbrev Rows := List Row
def atPos (a : Row) (i : Nat) : Nat := a[i]?.getD 0
def pull (a b : Row) : Row := b.map (atPos a)
def weight (w : List Int) (i : Nat) : Int := w[i]?.getD 0
def value (w : List Int) (b : Row) := (b.map (weight w)).sum
def Total (w : List Int) (bs : Rows) (a : Row) (t : Int) : Prop :=
  ∀ b ∈ bs, value w (pull a b) = t

-- A draw permutes positions. Equal input values do not identify positions.
def Solution (w : List Int) (bs : Rows) (a : Row) : Prop :=
  a.Perm (List.range w.length) ∧ ∃ t, Total w bs a t

def Inside (n : Nat) (b : Row) : Prop := ∀ i ∈ b, i < n
def Cover (w : List Int) (bs cs : Rows) (t : Int) : Prop :=
  cs ≠ [] ∧ cs.flatten.Perm (List.range w.length) ∧
  (∀ c ∈ cs, c ∈ bs) ∧ (cs.length : Int) * t = w.sum

theorem readAt {a : Row} {i : Nat} (h : i < a.length) : atPos a i = a[i] := by
  simp [atPos,List.getElem?_eq_getElem h]

theorem identity (a : Row) : pull a (List.range a.length) = a := by
  apply List.ext_getElem
  · simp [pull]
  · intro i _ h
    simp [pull,readAt h]

theorem compose {a g b : Row} (h : Inside g.length b) :
    pull (pull a g) b = pull a (pull g b) := by
  simp only [pull,List.map_map]
  apply List.map_congr_left
  intro i hi
  have u := h i hi
  simp [atPos,List.getElem?_map,List.getElem?_eq_getElem u]

theorem sum_perm {l r : List Int} (h : l.Perm r) : l.sum = r.sum := by
  induction h with
  | nil => rfl
  | cons _ _ ih => simp only [List.sum_cons,ih]
  | swap => simp only [List.sum_cons]; omega
  | trans _ _ i j => exact i.trans j

theorem sum_range (w : List Int) : value w (List.range w.length) = w.sum := by
  have e : (List.range w.length).map (weight w) = w := by
    apply List.ext_getElem
    · simp
    · intro i _ h
      simp [weight,List.getElem?_eq_getElem h]
  exact congrArg List.sum e

theorem sum_cover {w : List Int} {a : Row} {cs : Rows} {v : Int}
    (h : Total w cs a v) : value w (pull a cs.flatten) = cs.length * v := by
  induction cs with
  | nil => simp [value,pull]
  | cons b cs ih =>
    have u := h b (by simp)
    have z := ih (fun c hc => h c (by simp [hc]))
    simp only [value,pull,List.flatten_cons,List.map_append,List.sum_append,
      List.length_cons,Int.natCast_add,Int.natCast_one,Int.add_mul,Int.one_mul] at *
    rw [u,z,Int.add_comm]

theorem conservation {w : List Int} {bs cs : Rows} {t : Int} (c : Cover w bs cs t)
    {a : Row} : Solution w bs a ↔ a.Perm (List.range w.length) ∧ Total w bs a t := by
  constructor
  · rintro ⟨p,v,h⟩
    have e := sum_cover (a:=a) (w:=w) (cs:=cs) (v:=v) (fun b hb => h b (c.2.2.1 b hb))
    have perm := c.2.1.map (atPos a)
    change (pull a cs.flatten).Perm (pull a (List.range w.length)) at perm
    rw [← p.length_eq.trans List.length_range, identity] at perm
    have eq := sum_perm ((perm.trans p).map (weight w))
    change value w (pull a cs.flatten) = value w (List.range w.length) at eq
    rw [e,sum_range,← c.2.2.2] at eq
    have pos : 0 < (cs.length:Int) := by
      have := List.length_pos_iff.mpr c.1
      omega
    have vt : v=t := Int.eq_of_mul_eq_mul_left (by omega : (cs.length:Int) ≠ 0) eq
    exact ⟨p,vt ▸ h⟩
  · rintro ⟨p,h⟩
    exact ⟨p,t,h⟩

-- A certificate may use any subgroup. Completeness of an automorphism
-- search is unnecessary. Each permutation must transport every input sum.
def Group (n : Nat) (bs gs : Rows) : Prop :=
  gs.Nodup ∧ List.range n ∈ gs ∧ (∀ b ∈ bs, Inside n b) ∧
  ∀ g ∈ gs, g.Perm (List.range n) ∧
    (∀ b ∈ bs, ∃ d ∈ bs, (pull g b).Perm d) ∧
    (∀ h ∈ gs, pull g h ∈ gs) ∧
    (∃ h ∈ gs, pull g h = List.range n)

theorem inside {n : Nat} {b : Row} (p : b.Perm (List.range n)) : Inside n b :=
  fun _ h => List.mem_range.mp (p.mem_iff.mp h)

theorem preserve {w : List Int} {bs gs : Rows} (G : Group w.length bs gs)
    {a g : Row} (ha : Solution w bs a) (hg : g ∈ gs) : Solution w bs (pull a g) := by
  obtain ⟨p,t,h⟩ := ha
  obtain ⟨pg,k,_⟩ := G.2.2.2 g hg
  have perm := pg.map (atPos a)
  change (pull a g).Perm (pull a (List.range w.length)) at perm
  rw [← p.length_eq.trans List.length_range,identity] at perm
  refine ⟨perm.trans p,t,?_⟩
  intro b hb
  obtain ⟨d,hd,z⟩ := k b hb
  have bound : Inside g.length b := by rw [pg.length_eq,List.length_range]; exact G.2.2.1 b hb
  rw [compose bound, ← h d hd]
  exact sum_perm ((z.map (atPos a)).map (weight w))

theorem cancel {n : Nat} {a g h : Row} (p : a.Perm (List.range n))
    (pg : Inside n g) (ph : Inside n h) (e : pull a g = pull a h) : g = h := by
  have nd := List.nodup_range.perm p.symm
  have inj := List.pairwise_iff_getElem.mp (List.nodup_iff_pairwise_ne.mp nd)
  have size := p.length_eq.trans List.length_range
  induction g generalizing h with
  | nil => simpa [pull] using e.symm
  | cons i g ih =>
    cases h with
    | nil => simp [pull] at e
    | cons j h =>
      have u : i < a.length := by rw [size]; exact pg i (by simp)
      have v : j < a.length := by rw [size]; exact ph j (by simp)
      simp only [pull,List.map_cons,List.cons.injEq,readAt u,readAt v] at e
      have eq : i = j := by
        rcases Nat.lt_trichotomy i j with l|l|l
        · exact False.elim (inj i j u v l e.1)
        · exact l
        · exact False.elim (inj j i v u l e.1.symm)
      rw [eq,ih (h:=h) (fun x hx => pg x (by simp [hx])) (fun x hx => ph x (by simp [hx])) e.2]

def Orbit (gs : Rows) (a : Row) : Rows := gs.map (pull a)
def First (gs : Rows) (a : Row) : Prop := ∀ b ∈ Orbit gs a, a ≤ b
def Reduced (w : List Int) (bs gs : Rows) (t : Int) (a : Row) : Prop :=
  a.Perm (List.range w.length) ∧ Total w bs a t ∧ First gs a

theorem member {n : Nat} {bs gs : Rows} (G : Group n bs gs)
    {a : Row} (p : a.Perm (List.range n)) : a ∈ Orbit gs a := by
  apply List.mem_map.mpr
  refine ⟨List.range n,G.2.1,?_⟩
  rw [← p.length_eq.trans List.length_range,identity]

theorem chain {n : Nat} {bs gs : Rows} (G : Group n bs gs)
    {a b d : Row} (hb : b ∈ Orbit gs a) (hd : d ∈ Orbit gs b) :
    d ∈ Orbit gs a := by
  obtain ⟨g,hg,rfl⟩ := List.mem_map.mp hb
  obtain ⟨h,hh,rfl⟩ := List.mem_map.mp hd
  obtain ⟨p,_,mul,_⟩ := G.2.2.2 g hg
  have bound : Inside g.length h := by
    rw [p.length_eq,List.length_range]
    exact inside (G.2.2.2 h hh).1
  exact List.mem_map.mpr ⟨pull g h,mul h hh,(compose bound).symm⟩

theorem reverse {n : Nat} {bs gs : Rows} (G : Group n bs gs)
    {a b : Row} (p : a.Perm (List.range n)) (hb : b ∈ Orbit gs a) :
    a ∈ Orbit gs b := by
  obtain ⟨g,hg,rfl⟩ := List.mem_map.mp hb
  obtain ⟨pg,_,_,h,hh,eq⟩ := G.2.2.2 g hg
  have bound : Inside g.length h := by
    rw [pg.length_eq,List.length_range]
    exact inside (G.2.2.2 h hh).1
  apply List.mem_map.mpr
  refine ⟨h,hh,?_⟩
  rw [compose bound,eq,← p.length_eq.trans List.length_range,identity]

theorem represents {w : List Int} {bs cs gs : Rows} {t : Int}
    (c : Cover w bs cs t) (G : Group w.length bs gs) (a : Row) :
    Solution w bs a ↔ ∃ b, Reduced w bs gs t b ∧ a ∈ Orbit gs b := by
  constructor
  · intro ha
    have nonempty : Orbit gs a ≠ [] := List.ne_nil_of_mem (member G ha.1)
    obtain ⟨b,hb⟩ := Option.ne_none_iff_exists'.mp
      (mt List.min?_eq_none_iff.mp nonempty)
    obtain ⟨mem,least⟩ := List.min?_eq_some_iff.mp hb
    refine ⟨b,?_,reverse G ha.1 mem⟩
    have first : First gs b := fun _ h => least _ (chain G mem h)
    obtain ⟨g,hg,rfl⟩ := List.mem_map.mp mem
    obtain ⟨p,q⟩ := (conservation c).mp (preserve G ha hg)
    exact ⟨p,q,first⟩
  · rintro ⟨b,⟨p,h,_⟩,mem⟩
    obtain ⟨g,hg,rfl⟩ := List.mem_map.mp mem
    exact preserve G ((conservation c).mpr ⟨p,h⟩) hg

def Enumerates (P : Row → Prop) (xs : Rows) : Prop :=
  xs.Nodup ∧ ∀ a, a ∈ xs ↔ P a

def Exactly (P : Row → Prop) (k : Nat) : Prop :=
  ∃ xs, Enumerates P xs ∧ xs.length = k

-- Freeness uses distinct positions, including when two weights coincide.
theorem distinct {n : Nat} {bs gs : Rows} (G : Group n bs gs)
    {a : Row} (p : a.Perm (List.range n)) : (Orbit gs a).Nodup := by
  apply List.pairwise_map.mpr
  exact (List.nodup_iff_pairwise_ne.mp G.1).imp_of_mem fun {g h} hg hh ne e =>
    ne (cancel p (inside (G.2.2.2 g hg).1) (inside (G.2.2.2 h hh).1) e)

theorem expand {w : List Int} {bs cs gs xs : Rows} {t : Int}
    (c : Cover w bs cs t) (G : Group w.length bs gs)
    (e : Enumerates (Reduced w bs gs t) xs) :
    Enumerates (Solution w bs) (xs.flatMap (Orbit gs)) := by
  constructor
  · apply List.pairwise_flatMap.mpr
    refine ⟨fun a ha => distinct G ((e.2 a).mp ha).1,?_⟩
    apply e.1.imp_of_mem
    intro a b ha hb ne x hx y hy eq
    subst y
    obtain ⟨pa,_,fa⟩ := (e.2 a).mp ha
    obtain ⟨pb,_,fb⟩ := (e.2 b).mp hb
    exact ne (List.le_antisymm (fa b (chain G hx (reverse G pb hy)))
      (fb a (chain G hy (reverse G pa hx))))
  · intro a
    simp only [List.mem_flatMap,e.2,represents c G a]

theorem size (gs xs : Rows) : (xs.flatMap (Orbit gs)).length = xs.length * gs.length := by
  rw [List.length_flatMap]
  simp only [Orbit,List.length_map]
  exact (congrArg List.sum (List.map_const (l:=xs) (b:=gs.length))).trans List.sum_replicate_nat

theorem reduction {w : List Int} {bs cs gs : Rows} {t : Int}
    (c : Cover w bs cs t) (G : Group w.length bs gs) (k : Nat) :
    Exactly (Solution w bs) (k * gs.length) ↔ Exactly (Reduced w bs gs t) k := by
  constructor
  · rintro ⟨ys,e,h⟩
    let pred := fun a => (Orbit gs a).all (fun b => decide (a ≤ b))
    let xs := ys.filter pred
    have r : Enumerates (Reduced w bs gs t) xs := by
      refine ⟨e.1.sublist (List.filter_sublist),?_⟩
      intro a
      simp only [xs,List.mem_filter,e.2,pred,List.all_eq_true,decide_eq_true_eq,
        conservation c,Reduced,First,and_assoc]
    obtain ⟨nd,spec⟩ := expand c G r
    have perm := (List.perm_ext_iff_of_nodup nd e.1).mpr
      (fun a => (spec a).trans (e.2 a).symm)
    have len := perm.length_eq
    rw [size,h] at len
    exact ⟨xs,r,Nat.eq_of_mul_eq_mul_right (List.length_pos_iff.mpr (List.ne_nil_of_mem G.2.1)) len⟩
  · rintro ⟨xs,e,rfl⟩
    exact ⟨_,expand c G e,size gs xs⟩

instance (w : List Int) (bs cs : Rows) (t : Int) : Decidable (Cover w bs cs t) := by
  unfold Cover
  infer_instance

instance (n : Nat) (bs gs : Rows) : Decidable (Group n bs gs) := by
  unfold Group Inside
  infer_instance

-- A catalog entry is a subset of positions, in increasing order.
def choices (w : List Int) : Row → Nat → Int → Rows
  | _, 0, t => if t=0 then [[]] else []
  | [], _+1, _ => []
  | i::is, k+1, t =>
    choices w is (k+1) t ++ (choices w is k (t-weight w i)).map (i :: ·)

theorem choices_mem (w : List Int) (xs : Row) (k : Nat) (t : Int) (b : Row) :
    b ∈ choices w xs k t ↔ b.Sublist xs ∧ b.length=k ∧ value w b=t := by
  induction xs generalizing k t b with
  | nil =>
    cases k <;> cases b <;> simp [choices,value] <;> first | exact eq_comm | (split <;> simp_all)
  | cons i is ih =>
    cases k with
    | zero =>
      cases b <;> simp [choices,value] <;> first | exact eq_comm | (split <;> simp_all)
    | succ k =>
      rw [choices,List.mem_append,List.mem_map,ih,List.sublist_cons_iff]
      constructor
      · rintro (h|⟨a,ha,rfl⟩)
        · exact ⟨Or.inl h.1,h.2⟩
        obtain ⟨sub,len,total⟩ := (ih _ _ a).mp ha
        refine ⟨Or.inr ⟨a,rfl,sub⟩,by simp [len],?_⟩
        simp only [value,List.map_cons,List.sum_cons] at *
        omega
      · rintro ⟨sub,len,total⟩
        rcases sub with h|⟨a,rfl,h⟩
        · exact Or.inl ⟨h,len,total⟩
        refine Or.inr ⟨a,(ih _ _ a).mpr ⟨h,by simpa using len,?_⟩,rfl⟩
        simp only [value,List.map_cons,List.sum_cons] at *
        omega

theorem choices_nodup (w : List Int) {xs : Row} (nd : xs.Nodup) (k : Nat) (t : Int) :
    (choices w xs k t).Nodup := by
  induction xs generalizing k t with
  | nil => cases k <;> simp [choices] <;> split <;> simp
  | cons i is ih =>
    obtain ⟨fresh,rest⟩ := List.nodup_cons.mp nd
    cases k with
    | zero => simp [choices]; split <;> simp
    | succ k =>
      rw [choices,List.nodup_append]
      refine ⟨ih rest _ _,?_,?_⟩
      · apply List.pairwise_map.mpr
        exact (List.nodup_iff_pairwise_ne.mp (ih rest k (t-weight w i))).imp
          (by intro a b ne eq; exact ne (List.cons.inj eq).2)
      · intro a ha b hb eq
        obtain ⟨c,_,rfl⟩ := List.mem_map.mp hb
        subst a
        exact fresh (((choices_mem ..).mp ha).1.subset (by simp))

-- A second recurrence evaluates only the size. It avoids materializing
-- any selected lists in the kernel.
def ways (w : List Int) : Row → Nat → Int → Nat
  | _, 0, t => if t=0 then 1 else 0
  | [], _+1, _ => 0
  | i::is, k+1, t => ways w is (k+1) t + ways w is k (t-weight w i)

theorem ways_eq (w : List Int) (xs : Row) (k : Nat) (t : Int) :
    (choices w xs k t).length = ways w xs k t := by
  induction xs generalizing k t with
  | nil => cases k <;> simp [choices,ways] <;> split <;> simp
  | cons i is ih => cases k <;> simp [choices,ways,ih] <;> split <;> simp

def Catalog (w : List Int) (k : Nat) (t : Int) := choices w (List.range w.length) k t

def Join (w : List Int) (bs gs : Rows) (catalog : Rows) (a : Row) : Prop :=
  a.Perm (List.range w.length) ∧ First gs a ∧
  ∀ b ∈ bs, ∃ d ∈ catalog, (pull a b).Perm d

theorem join_iff {w : List Int} {bs gs : Rows} {k : Nat} {t : Int}
    (G : Group w.length bs gs) (U : ∀ b ∈ bs, b.length=k ∧ b.Nodup) (a : Row) :
    Reduced w bs gs t a ↔ Join w bs gs (Catalog w k t) a := by
  constructor
  · rintro ⟨p,h,first⟩
    refine ⟨p,first,?_⟩
    intro b hb
    let s := pull a b
    let xs := List.range w.length
    let d := xs.filter (fun v => decide (v ∈ s))
    have valid := G.2.2.1 b hb
    have nd : s.Nodup := by
      apply List.pairwise_map.mpr
      refine (List.nodup_iff_pairwise_ne.mp (U b hb).2).imp_of_mem ?_
      intro i j hi hj ne eq
      have u : Inside w.length [i] := by simpa [Inside] using valid i hi
      have v : Inside w.length [j] := by simpa [Inside] using valid j hj
      exact ne (List.cons.inj (cancel p u v (by simp [pull,eq]))).1
    have pd : s.Perm d := by
      apply (List.perm_ext_iff_of_nodup nd (List.nodup_range.sublist List.filter_sublist)).mpr
      intro i
      simp only [List.mem_filter,decide_eq_true_eq]
      refine ⟨fun hi => ⟨?_,hi⟩,fun hi => hi.2⟩
      obtain ⟨j,hj,rfl⟩ := List.mem_map.mp hi
      have u : j < a.length := by rw [p.length_eq,List.length_range]; exact valid j hj
      rw [readAt u]
      exact p.mem_iff.mp (List.getElem_mem u)
    refine ⟨d,(choices_mem ..).mpr ⟨List.filter_sublist,?_,?_⟩,pd⟩
    · rw [← pd.length_eq]
      simp [s,pull,(U b hb).1]
    · exact (sum_perm (pd.map (weight w))).symm.trans (h b hb)
  · rintro ⟨p,first,h⟩
    refine ⟨p,?_,first⟩
    intro b hb
    obtain ⟨d,hd,pd⟩ := h b hb
    exact (sum_perm (pd.map (weight w))).trans ((choices_mem ..).mp hd).2.2

theorem reduce_to_join {w : List Int} {bs cs gs : Rows} {t : Int} {k : Nat}
    (C : Cover w bs cs t) (G : Group w.length bs gs)
    (U : ∀ b ∈ bs, b.length=k ∧ b.Nodup) (n : Nat) :
    Exactly (Solution w bs) (n * gs.length) ↔
    Exactly (Join w bs gs (Catalog w k t)) n := by
  rw [reduction C G]
  simp only [Exactly,Enumerates,join_iff (t:=t) G U]

-- A residual count can be evaluated independently. Checking a completed
-- block on a prefix may discard a whole subtree, never a valid completion.
def closing (bs : Rows) (n : Nat) : Rows :=
  bs.filter fun b => decide ((∀ i ∈ b, i < n) ∧ n-1 ∈ b)

instance (w : List Int) (bs : Rows) (t : Int) (p : Row) :
    Decidable (Total w bs p t) := by unfold Total; infer_instance
instance (gs : Rows) (p : Row) : Decidable (First gs p) := by unfold First; infer_instance

theorem prefix_possible {w : List Int} {bs : Rows} {t : Int} {p q : Row}
    (h : Total w bs (p ++ q) t) : Total w (closing bs p.length) p t := by
  intro b hb
  obtain ⟨hb,f⟩ := List.mem_filter.mp hb
  have full : Inside p.length b := (of_decide_eq_true f).1
  have eq : pull (p ++ q) b = pull p b := by
    apply List.map_congr_left
    intro i hi
    simp [atPos,List.getElem?_append_left (full i hi)]
  rw [← eq]
  exact h b hb

def extensions (w : List Int) (bs gs : Rows) (t : Int) : Nat → Row → Row → Rows
  | 0, p, _ => if Total w bs p t ∧ First gs p then [p] else []
  | n+1, p, free =>
    if Total w (closing bs p.length) p t then
      free.flatMap fun i => extensions w bs gs t n (p ++ [i]) (free.erase i)
    else []

theorem extensions_mem (w : List Int) (bs gs : Rows) (t : Int)
    (n : Nat) (p free : Row) (len : free.length=n) (a : Row) :
    a ∈ extensions w bs gs t n p free ↔
      (∃ q, q.Perm free ∧ a=p++q) ∧ Total w bs a t ∧ First gs a := by
  induction n generalizing p free with
  | zero =>
    have eq := List.eq_nil_of_length_eq_zero len
    subst free
    simp only [extensions,List.perm_nil,exists_eq_left,List.append_nil]
    split <;> simp_all <;> grind
  | succ n ih =>
    rw [extensions]
    split
    · rw [List.mem_flatMap]
      constructor
      · rintro ⟨i,hi,h⟩
        obtain ⟨⟨q,hq,rfl⟩,ok⟩ := (ih _ _ (by rw [List.length_erase_of_mem hi,len]; rfl)).mp h
        exact ⟨⟨i::q,List.cons_perm_iff_perm_erase.mpr ⟨hi,hq⟩,by simp⟩,ok⟩
      · rintro ⟨⟨q,hq,rfl⟩,ok⟩
        cases q with
        | nil => simp [← hq.nil_eq] at len
        | cons i q =>
          obtain ⟨hi,hq⟩ := List.cons_perm_iff_perm_erase.mp hq
          refine ⟨i,hi,(ih _ _ (by rw [List.length_erase_of_mem hi,len]; rfl)).mpr ?_⟩
          exact ⟨⟨q,hq,by simp⟩,ok⟩
    · rename_i h
      constructor
      · simp
      · rintro ⟨⟨q,_,rfl⟩,ok,_⟩
        exact False.elim (h (prefix_possible ok))

theorem extensions_unique (w : List Int) (bs gs : Rows) (t : Int)
    (n : Nat) (p free : Row) (len : free.length=n) (nd : free.Nodup) :
    (extensions w bs gs t n p free).Nodup := by
  induction n generalizing p free with
  | zero => rw [extensions]; split <;> simp
  | succ n ih =>
    rw [extensions]
    split
    · have length : ∀ i ∈ free, (free.erase i).length=n :=
        fun i hi => by rw [List.length_erase_of_mem hi,len]; rfl
      apply List.pairwise_flatMap.mpr
      refine ⟨fun i hi => ih _ _ (length i hi) (nd.erase i),?_⟩
      apply (List.nodup_iff_pairwise_ne.mp nd).imp_of_mem
      intro i j hi hj ne x hx y hy eq
      obtain ⟨⟨a,_,rfl⟩,_⟩ := (extensions_mem _ _ _ _ _ _ _ (length i hi) _).mp hx
      obtain ⟨⟨b,_,rfl⟩,_⟩ := (extensions_mem _ _ _ _ _ _ _ (length j hj) _).mp hy
      simp only [List.append_assoc,List.singleton_append] at eq
      exact ne (List.cons.inj (List.append_cancel_left eq)).1
    · simp

def tally (w : List Int) (bs gs : Rows) (t : Int) : Nat → Row → Row → Nat
  | 0, p, _ => if Total w bs p t ∧ First gs p then 1 else 0
  | n+1, p, free =>
    if Total w (closing bs p.length) p t then
      (free.map fun i => tally w bs gs t n (p ++ [i]) (free.erase i)).sum
    else 0

theorem tally_eq (w : List Int) (bs gs : Rows) (t : Int)
    (n : Nat) (p free : Row) : (extensions w bs gs t n p free).length = tally w bs gs t n p free := by
  induction n generalizing p free with
  | zero => rw [extensions,tally]; split <;> rfl
  | succ n ih =>
    rw [extensions,tally]
    split
    · simp only [List.length_flatMap,ih]
    · rfl

def residual (w : List Int) (bs gs : Rows) (t : Int) : Nat :=
  tally w bs gs t w.length [] (List.range w.length)

theorem cardinality {w : List Int} {bs cs gs : Rows} {t : Int}
    (C : Cover w bs cs t) (G : Group w.length bs gs) :
    Exactly (Solution w bs) (residual w bs gs t * gs.length) := by
  apply (reduction C G _).mpr
  refine ⟨_,⟨extensions_unique _ _ _ _ _ _ _ List.length_range List.nodup_range,?_⟩,tally_eq ..⟩
  intro a
  rw [extensions_mem _ _ _ _ _ _ _ List.length_range]
  simp [Reduced]

-- Split any internal node into independent equalities. A branch has one
-- specified next position. Repeated weights still give separate branches.
def branch (w : List Int) (bs gs : Rows) (t : Int)
    (n : Nat) (p free : Row) (i : Nat) : Nat :=
  if Total w (closing bs p.length) p t then
    tally w bs gs t n (p ++ [i]) (free.erase i)
  else 0

theorem split (w : List Int) (bs gs : Rows) (t : Int) (n : Nat) (p free : Row) :
    tally w bs gs t (n+1) p free =
      (free.map (branch w bs gs t n p free)).sum := by
  rw [tally]
  split <;> rename_i h
  · have eq : branch w bs gs t n p free =
        fun i => tally w bs gs t n (p ++ [i]) (free.erase i) := by
      funext i
      simp [branch,h]
    rw [eq]
  · have eq : branch w bs gs t n p free = Function.const Nat 0 := by
      funext i
      simp [branch,h]
    rw [eq,List.map_const,List.sum_replicate_nat,Nat.mul_zero]

end Nietslov.Draw
