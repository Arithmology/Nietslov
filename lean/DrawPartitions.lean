
namespace Nietslov.Draw

-- A counting step is exact if its children cover the parent predicate
-- and are disjoint on assignments. No child count is taken on trust.
theorem Exactly.congr {P Q : Row → Prop} {n : Nat} (h : Exactly P n)
    (e : ∀ a, P a ↔ Q a) : Exactly Q n := by
  obtain ⟨xs,⟨nd,spec⟩,size⟩ := h
  exact ⟨xs,⟨nd,fun a => (spec a).trans (e a)⟩,size⟩

theorem Exactly.branches {α : Type} {xs : List α} (nd : xs.Nodup)
    (P : α → Row → Prop) (cost : α → Nat)
    (disjoint : ∀ x ∈ xs, ∀ y ∈ xs, ∀ a, P x a → P y a → x = y)
    (correct : ∀ x ∈ xs, Exactly (P x) (cost x)) :
    Exactly (fun a => ∃ x ∈ xs, P x a) (xs.map cost).sum := by
  induction xs with
  | nil => exact ⟨[], by simp [Enumerates]⟩
  | cons x xs ih =>
    obtain ⟨fresh,tail⟩ := List.nodup_cons.mp nd
    obtain ⟨l,⟨nl,sl⟩,hl⟩ := correct x (by simp)
    obtain ⟨r,⟨nr,sr⟩,hr⟩ := ih tail
      (fun i hi j hj => disjoint i (by simp [hi]) j (by simp [hj]))
      (fun i hi => correct i (by simp [hi]))
    refine ⟨l++r,⟨List.nodup_append.mpr ⟨nl,nr,?_⟩,?_⟩,by simp [hl,hr]⟩
    · rintro a ha _ hb rfl
      obtain ⟨y,hy,h⟩ := (sr a).mp hb
      exact fresh ((disjoint x (by simp) y (by simp [hy]) a ((sl a).mp ha) h) ▸ hy)
    · intro a
      simp only [List.mem_append,sl,sr,List.mem_cons]
      grind

-- Position subsets have one canonical order, even with repeated weights.
def picture (n : Nat) (a b : Row) : Row :=
  (List.range n).filter fun i => decide (i ∈ pull a b)

theorem injectiveAt {a : Row} {n : Nat} (p : a.Perm (List.range n))
    {i j : Nat} (hi : i<n) (hj : j<n) (eq : atPos a i = atPos a j) : i=j :=
  (List.cons.inj (cancel (g:=[i]) (h:=[j]) p (by simpa [Inside] using hi)
    (by simpa [Inside] using hj) (by simp [pull,eq]))).1

theorem picture_perm {n : Nat} {a b : Row} (p : a.Perm (List.range n))
    (ib : Inside n b) (nb : b.Nodup) : (pull a b).Perm (picture n a b) := by
  have nd : (pull a b).Nodup := by
    apply List.pairwise_map.mpr
    exact (List.nodup_iff_pairwise_ne.mp nb).imp_of_mem
      (fun {i j} hi hj ne eq => ne (injectiveAt p (ib i hi) (ib j hj) eq))
  apply (List.perm_ext_iff_of_nodup nd (List.nodup_range.sublist List.filter_sublist)).mpr
  intro i
  simp only [List.mem_filter,decide_eq_true_eq]
  refine ⟨fun hi => ⟨?_,hi⟩,fun hi => hi.2⟩
  obtain ⟨j,hj,rfl⟩ := List.mem_map.mp hi
  have u : j < a.length := by rw [p.length_eq,List.length_range]; exact ib j hj
  rw [readAt u]
  exact p.mem_iff.mp (List.getElem_mem u)

def overlap (x y : Row) : Nat := (x.filter fun i => decide (i ∈ y)).length

theorem overlap_preserved {n : Nat} {a b c : Row} (p : a.Perm (List.range n))
    (ib : Inside n b) (nb : b.Nodup) (ic : Inside n c) (nc : c.Nodup) :
    overlap (picture n a b) (picture n a c) = overlap b c := by
  have hb := picture_perm p ib nb
  have hc := picture_perm p ic nc
  unfold overlap
  rw [← (hb.filter _).length_eq,pull,List.filter_map,List.length_map]
  apply congrArg List.length
  apply List.filter_congr
  intro i hi
  simp only [Function.comp_apply,← hc.mem_iff,pull,List.mem_map,decide_eq_decide]
  exact ⟨fun ⟨j,hj,e⟩ => injectiveAt p (ic j hj) (ib i hi) e ▸ hj,
    fun h => ⟨i,h,rfl⟩⟩

def Fits (n : Nat) (a : Row) (bs pool : Rows) : Prop :=
  ∀ b ∈ bs, picture n a b ∈ pool

def Layer (n : Nat) (cs os : Rows) : Prop :=
  cs.flatten.Perm (List.range n) ∧
  (∀ b ∈ cs ++ os, Inside n b ∧ b.Nodup) ∧
  (∀ b ∈ cs, ∀ c ∈ cs, b = c ∨ overlap b c = 0) ∧
  (∀ b ∈ cs, ∀ c ∈ os, overlap b c = 1)

instance (n : Nat) (cs os : Rows) : Decidable (Layer n cs os) := by
  unfold Layer Inside
  infer_instance

def apart (x : Row) (pool : Rows) : Rows :=
  pool.filter fun y => decide (x = y ∨ overlap x y = 0)
def once (x : Row) (pool : Rows) : Rows :=
  pool.filter fun y => decide (overlap x y = 1)
def through (v : Nat) (pool : Rows) : Rows :=
  pool.filter fun x => decide (v ∈ x)

theorem anchor {n : Nat} {cs os : Rows} (L : Layer n cs os)
    {a : Row} (p : a.Perm (List.range n)) {v : Nat} (hv : v<n) :
    ∃ b ∈ cs, v ∈ picture n a b := by
  have perm := L.1.map (atPos a)
  change (pull a cs.flatten).Perm (pull a (List.range n)) at perm
  have len := p.length_eq.trans List.length_range
  have idn := identity a
  rw [len] at idn
  rw [idn] at perm
  obtain ⟨i,hi,e⟩ := List.mem_map.mp ((perm.trans p).mem_iff.mpr (List.mem_range.mpr hv))
  obtain ⟨b,hb,h⟩ := List.mem_flatten.mp hi
  have B := L.2.1 b (by simp [hb])
  exact ⟨b,hb,(picture_perm p B.1 B.2).mem_iff.mp (List.mem_map.mpr ⟨i,h,e⟩)⟩

theorem pinned {v : Nat} {x y : Row} {pool : Rows} (hx : v ∈ x) (hy : v ∈ y)
    (h : y ∈ apart x pool) : y=x := by
  rcases of_decide_eq_true (List.mem_filter.mp h).2 with e|e
  · exact e.symm
  · have m : v ∈ x.filter (fun i => decide (i ∈ y)) := by simp [hx,hy]
    exact False.elim ((List.ne_nil_of_mem m) (List.eq_nil_of_length_eq_zero e))

-- A chosen set stays in its own pool. Other blocks in this layer
-- must avoid it, and every block in the next layers must hit it once.
def State (n : Nat) (cs os : Rows) (P : Row → Prop) (pool other : Rows) (a : Row) : Prop :=
  a.Perm (List.range n) ∧ Fits n a cs pool ∧ Fits n a os other ∧ P a

theorem retain {n : Nat} {cs os : Rows} (L : Layer n cs os)
    {P : Row → Prop} {pool other : Rows} {a b : Row}
    (h : State n cs os P pool other a) (hb : b ∈ cs) :
    State n cs os P (apart (picture n a b) pool) (once (picture n a b) other) a := by
  obtain ⟨p,hc,ho,hp⟩ := h
  have B := L.2.1 b (by simp [hb])
  refine ⟨p,?_,?_,hp⟩
  · intro c h
    have C := L.2.1 c (by simp [h])
    refine List.mem_filter.mpr ⟨hc c h,decide_eq_true ?_⟩
    rw [overlap_preserved p B.1 B.2 C.1 C.2]
    exact (L.2.2.1 b hb c h).imp (congrArg (picture n a)) id
  · intro c h
    have C := L.2.1 c (by simp [h])
    refine List.mem_filter.mpr ⟨ho c h,decide_eq_true ?_⟩
    rw [overlap_preserved p B.1 B.2 C.1 C.2]
    exact L.2.2.2 b hb c h

-- The continuation handles whatever remains, including the labeling.
-- Stopping a layer early is sound and only affects the amount of pruning.
def sweep (finish : Rows → Rows → Nat) : Nat → Row → Rows → Rows → Nat
  | 0, _, pool, other => finish pool other
  | _+1, [], pool, other => finish pool other
  | k+1, v::vs, pool, other =>
    ((through v pool).map fun x =>
      sweep finish k (vs.filter fun i => decide (i ∉ x)) (apart x pool) (once x other)).sum

theorem sweep_exact {n : Nat} {cs os : Rows} (L : Layer n cs os)
    (P : Row → Prop) (finish : Rows → Rows → Nat)
    (endCase : ∀ pool other : Rows, pool.Nodup → other.Nodup →
      Exactly (State n cs os P pool other) (finish pool other))
    (k : Nat) (free : Row) (pool other : Rows)
    (iv : Inside n free) (nd : pool.Nodup) (no : other.Nodup) :
    Exactly (State n cs os P pool other) (sweep finish k free pool other) := by
  induction k generalizing free pool other with
  | zero => exact endCase pool other nd no
  | succ k ih =>
    cases free with
    | nil => exact endCase pool other nd no
    | cons v vs =>
      have hv := iv v (by simp)
      let child (x : Row) := State n cs os P (apart x pool) (once x other)
      let cost (x : Row) :=
        sweep finish k (vs.filter fun i => decide (i ∉ x)) (apart x pool) (once x other)
      have uniq : ∀ x ∈ through v pool, ∀ y ∈ through v pool,
          ∀ a, child x a → child y a → x=y := by
        intro x hx y hy a fa fb
        obtain ⟨b,hb,m⟩ := anchor L fa.1 hv
        exact (pinned (of_decide_eq_true (List.mem_filter.mp hx).2) m (fa.2.1 b hb)).symm.trans
          (pinned (of_decide_eq_true (List.mem_filter.mp hy).2) m (fb.2.1 b hb))
      have step : ∀ x ∈ through v pool, Exactly (child x) (cost x) := by
        intro x _
        refine ih _ _ _ ?_ (nd.sublist List.filter_sublist) (no.sublist List.filter_sublist)
        intro i hi
        exact iv i (List.mem_cons_of_mem _ (List.mem_filter.mp hi).1)
      rw [sweep]
      apply (Exactly.branches (nd.sublist List.filter_sublist) child cost uniq step).congr
      intro a
      constructor
      · rintro ⟨x,_,p,hc,ho,hp⟩
        exact ⟨p,fun b hb => (List.mem_filter.mp (hc b hb)).1,
          fun b hb => (List.mem_filter.mp (ho b hb)).1,hp⟩
      · intro h
        obtain ⟨b,hb,m⟩ := anchor L h.1 hv
        exact ⟨_,List.mem_filter.mpr ⟨h.2.1 b hb,decide_eq_true m⟩,retain L h hb⟩

-- Assign labels only after both partitions have been selected. Binding
-- position i to value index j refines every remaining block domain.
abbrev Domains := List (Row × Rows)
def Holds (n : Nat) (a : Row) (ds : Domains) : Prop :=
  ∀ r ∈ ds, picture n a r.1 ∈ r.2
instance (n : Nat) (a : Row) (ds : Domains) : Decidable (Holds n a ds) := by
  unfold Holds
  infer_instance

def bindPoint (ds : Domains) (i j : Nat) : Domains :=
  ds.map fun (b,pool) => (b,pool.filter fun x => decide (i ∈ b ↔ j ∈ x))

theorem bind_iff {n : Nat} {a : Row} (p : a.Perm (List.range n))
    {i : Nat} (hi : i<n) (ds : Domains) (valid : ∀ r ∈ ds, Inside n r.1) :
    Holds n a (bindPoint ds i (atPos a i)) ↔ Holds n a ds := by
  simp only [Holds,bindPoint,List.forall_mem_map,List.mem_filter,decide_eq_true_eq]
  constructor
  · exact fun h r hr => (h r hr).1
  intro h r hr
  refine ⟨h r hr,?_⟩
  have iv : atPos a i ∈ List.range n := by
    have u : i < a.length := by rw [p.length_eq,List.length_range]; exact hi
    rw [readAt u]
    exact p.mem_iff.mp (List.getElem_mem u)
  simp only [picture,List.mem_filter,iv,true_and,decide_eq_true_eq,pull,List.mem_map]
  exact ⟨fun m => ⟨i,m,rfl⟩,
    fun ⟨j,hj,e⟩ => injectiveAt p (valid r hr j hj) hi e ▸ hj⟩

-- Intersect the live domains before branching. An absent position
-- cannot be filled by any later labeling.
def available (i : Nat) (ds : Domains) (free : Row) : Row :=
  free.filter fun j => ds.all fun (b,pool) =>
    !(decide (i ∈ b)) || pool.any fun x => decide (j ∈ x)

theorem available_mem {n : Nat} {a : Row} (ds : Domains) (h : Holds n a ds)
    (p : a.Perm (List.range n)) {i : Nat} (hi : i < n) {free : Row} (hj : atPos a i ∈ free) :
    atPos a i ∈ available i ds free := by
  apply List.mem_filter.mpr
  refine ⟨hj,List.all_eq_true.mpr ?_⟩
  intro r hr
  by_cases u : i ∈ r.1
  · have iv : atPos a i ∈ List.range n := by
      have l : i < a.length := by rw [p.length_eq,List.length_range]; exact hi
      rw [readAt l]
      exact p.mem_iff.mp (List.getElem_mem l)
    have m : atPos a i ∈ picture n a r.1 :=
      List.mem_filter.mpr ⟨iv,decide_eq_true (List.mem_map.mpr ⟨i,u,rfl⟩)⟩
    exact Bool.or_eq_true_iff.mpr (.inr (List.any_eq_true.mpr ⟨_,h r hr,decide_eq_true m⟩))
  · simp [u]

def labels (n : Nat) : Nat → Row → Row → Domains → Nat
  | 0, p, _, ds => if Holds n p ds then 1 else 0
  | k+1, p, free, ds =>
    if ds.any (fun r => r.2.isEmpty) then 0 else
      ((available p.length ds free).map fun j => labels n k (p++[j]) (free.erase j) (bindPoint ds p.length j)).sum

def Completion (n : Nat) (p free : Row) (ds : Domains) (a : Row) : Prop :=
  (∃ q, q.Perm free ∧ a=p++q) ∧ Holds n a ds

theorem labels_exact {n : Nat} (k : Nat) (p free : Row) (ds : Domains)
    (len : free.length=k) (nd : free.Nodup) (perm : (p++free).Perm (List.range n))
    (valid : ∀ r ∈ ds, Inside n r.1) :
    Exactly (Completion n p free ds) (labels n k p free ds) := by
  induction k generalizing p free ds with
  | zero =>
    have e := List.eq_nil_of_length_eq_zero len
    subst free
    rw [labels]
    split
    · rename_i h
      exact ⟨[p], by simp [Enumerates,Completion,h]⟩
    · rename_i h
      exact ⟨[], by simp [Enumerates,Completion,h]⟩
  | succ k ih =>
    rw [labels]
    split
    · rename_i h
      obtain ⟨r,hr,m⟩ := List.any_eq_true.mp h
      refine ⟨[],⟨by simp,?_⟩,rfl⟩
      intro a
      have empty := List.isEmpty_iff.mp m
      exact iff_of_false (List.not_mem_nil) (fun u => by simpa [empty] using u.2 r hr)
    let sub (j : Nat) := Completion n (p++[j]) (free.erase j) (bindPoint ds p.length j)
    let cost (j : Nat) := labels n k (p++[j]) (free.erase j) (bindPoint ds p.length j)
    have step : ∀ j ∈ free, Exactly (sub j) (cost j) := by
      intro j hj
      have e : (j::free.erase j).Perm free := List.cons_perm_iff_perm_erase.mpr ⟨hj,.refl _⟩
      refine ih _ _ _ (by rw [List.length_erase_of_mem hj,len]; rfl) (nd.erase j) ?_ ?_
      · simpa only [List.append_assoc,List.singleton_append] using (e.append_left p).trans perm
      · simp only [bindPoint,List.forall_mem_map]
        exact valid
    have unique : ∀ i ∈ free, ∀ j ∈ free, ∀ a, sub i a → sub j a → i=j := by
      rintro i _ j _ a ⟨⟨q,_,rfl⟩,_⟩ ⟨⟨r,_,e⟩,_⟩
      simp only [List.append_assoc,List.singleton_append] at e
      exact (List.cons.inj (List.append_cancel_left e)).1
    have shift (j : Nat) (q : Row) (u : (j::q).Perm free) :
        Holds n (p++j::q) (bindPoint ds p.length j) ↔ Holds n (p++j::q) ds := by
      have pa := (u.append_left p).trans perm
      have size := pa.length_eq.trans List.length_range
      simp only [List.length_append,List.length_cons] at size
      have e := bind_iff pa (i:=p.length) (by omega) ds valid
      simpa [atPos,List.getElem?_append_right] using e
    have filt : (available p.length ds free).Sublist free := List.filter_sublist
    apply (Exactly.branches (nd.sublist filt) sub cost
      (fun i hi j hj => unique i (filt.subset hi) j (filt.subset hj))
      (fun i hi => step i (filt.subset hi))).congr
    intro a
    constructor
    · rintro ⟨j,hj,⟨q,hq,rfl⟩,h⟩
      have u := List.cons_perm_iff_perm_erase.mpr ⟨filt.subset hj,hq⟩
      simp only [List.append_assoc,List.singleton_append] at h ⊢
      exact ⟨⟨_,u,rfl⟩,(shift j q u).mp h⟩
    · rintro ⟨⟨q,hq,rfl⟩,h⟩
      cases q with
      | nil => simp [← hq.nil_eq] at len
      | cons j q =>
        obtain ⟨hj,v⟩ := List.cons_perm_iff_perm_erase.mp hq
        have pa := (hq.append_left p).trans perm
        have size := pa.length_eq.trans List.length_range
        simp only [List.length_append,List.length_cons] at size
        have pos : atPos (p++j::q) p.length = j := by simp [atPos]
        have live := available_mem ds h pa (i:=p.length) (by omega) (free:=free) (pos.symm ▸ hj)
        rw [pos] at live
        exact ⟨j,live,⟨q,v,by simp⟩,(shift j q hq).mpr h⟩

def domains (bs pool : Rows) : Domains := bs.map fun b => (b,pool)
def labelCount (n : Nat) (cs ds es rows cols extra : Rows) : Nat :=
  labels n n [] (List.range n) (domains cs rows ++ domains ds cols ++ domains es extra)

theorem labelCount_exact {n : Nat} {cs ds es : Rows} (L : Layer n cs (ds++es))
    (rows cols extra : Rows) :
    Exactly (fun a => a.Perm (List.range n) ∧ Fits n a cs rows ∧ Fits n a ds cols ∧
      Fits n a es extra) (labelCount n cs ds es rows cols extra) := by
  let rules := domains cs rows ++ domains ds cols ++ domains es extra
  have v : ∀ r ∈ rules, Inside n r.1 := by
    simp only [rules,List.forall_mem_append,domains,List.forall_mem_map]
    exact ⟨⟨fun b hb => (L.2.1 b (by simp [hb])).1,
      fun b hb => (L.2.1 b (by simp [hb])).1⟩,fun b hb => (L.2.1 b (by simp [hb])).1⟩
  apply (labels_exact n [] (List.range n) rules List.length_range List.nodup_range (.refl _) v).congr
  intro a
  simp only [Completion,Holds,rules,domains,Fits,List.forall_mem_append,List.forall_mem_map,
    and_assoc,List.nil_append]
  exact and_congr_left (fun _ => by simp)

def crossed (n : Nat) (cs ds es rows other : Rows) : Nat :=
  sweep (labelCount n cs ds es rows) ds.length (List.range n) other other

def partitionCount (n : Nat) (cs ds es pool : Rows) : Nat :=
  sweep (crossed n cs ds es) cs.length (List.range n) pool pool

theorem partition_exact {n : Nat} {cs ds es pool : Rows}
    (L : Layer n cs (ds++es)) (D : ds=[] ∨ Layer n ds es) (N : pool.Nodup) :
    Exactly (fun a => a.Perm (List.range n) ∧ Fits n a (cs++(ds++es)) pool)
      (partitionCount n cs ds es pool) := by
  have iv : Inside n (List.range n) := fun _ h => List.mem_range.mp h
  have mid : ∀ rows other : Rows, rows.Nodup → other.Nodup →
      Exactly (State n cs (ds++es) (fun _ => True) rows other) (crossed n cs ds es rows other) := by
    intro rows other _ no
    rcases D with rfl|D
    · apply (labelCount_exact L rows other other).congr
      intro a
      simp [Fits,State]
    have last : ∀ cols extra : Rows, cols.Nodup → extra.Nodup →
        Exactly (State n ds es (fun a => Fits n a cs rows) cols extra)
          (labelCount n cs ds es rows cols extra) := by
      intro cols extra _ _
      apply (labelCount_exact L rows cols extra).congr
      intro a
      simp only [State]
      exact and_congr_right (fun _ => and_comm.trans (by simp only [and_assoc]))
    apply (sweep_exact D _ _ last _ _ _ _ iv no no).congr
    intro a
    simp only [State,Fits,List.forall_mem_append,and_true]
    exact and_congr_right (fun _ => by exact (and_comm.trans (by simp only [and_assoc])).symm)
  apply (sweep_exact L _ _ mid _ _ _ _ iv N N).congr
  intro a
  simp only [State,Fits,List.forall_mem_append,and_true]

-- The count is about the original equalities, with no supplied total or
-- labeling convention in the statement of Solution.
theorem count_by_partitions {w : List Int} {bs cs ds es : Rows} {k : Nat} {t : Int}
    (C : Cover w bs cs t) (L : Layer w.length cs (ds++es))
    (D : ds=[] ∨ Layer w.length ds es) (B : bs.Perm (cs++(ds++es)))
    (U : ∀ b ∈ bs, b.length=k) :
    Exactly (Solution w bs) (partitionCount w.length cs ds es (Catalog w k t)) := by
  apply (partition_exact L D (choices_nodup _ List.nodup_range _ _)).congr
  intro a
  rw [conservation C]
  apply and_congr_right
  intro p
  have same (b : Row) (hb : b ∈ bs) :
      picture w.length a b ∈ Catalog w k t ↔ value w (pull a b) = t := by
    have V := L.2.1 b (B.mem_iff.mp hb)
    have E := picture_perm p V.1 V.2
    have sum : value w (pull a b) = value w (picture w.length a b) :=
      sum_perm (E.map (weight w))
    have len : (picture w.length a b).length = k := by
      rw [← E.length_eq]
      simp [pull,U b hb]
    rw [Catalog,choices_mem,sum]
    exact ⟨fun h => h.2.2,fun h => ⟨List.filter_sublist,len,h⟩⟩
  exact ⟨fun h b hb => (same b hb).mp (h b (B.mem_iff.mp hb)),
    fun h b hb => (same b (B.mem_iff.mpr hb)).mpr (h b (B.mem_iff.mpr hb))⟩

-- Certify a single ordered pair of unordered partitions independently.
-- Its subtotal includes every labeling and every admissible extra block.
def Target (w : List Int) (t : Int) (rows : Rows) : Prop :=
  ∀ x ∈ rows, value w x = t ∧
    ∃ v ∈ x, v < w.length ∧ ∀ y ∈ rows, v ∈ y → x=y

instance (w : List Int) (t : Int) (rows : Rows) : Decidable (Target w t rows) := by
  unfold Target
  infer_instance

def transverse (rows cols pool : Rows) : Rows :=
  pool.filter fun y => (rows++cols).all fun x => decide (overlap x y = 1)

theorem forced {w : List Int} {t : Int} {cs os rows : Rows} {a c : Row}
    (L : Layer w.length cs os) (R : Target w t rows)
    (p : a.Perm (List.range w.length)) (h : Fits w.length a cs rows) (hc : c ∈ os) :
    ∀ x ∈ rows, overlap x (picture w.length a c) = 1 := by
  intro x hx
  obtain ⟨_,v,hv,iv,only⟩ := R x hx
  obtain ⟨b,hb,m⟩ := anchor L p iv
  have B := L.2.1 b (by simp [hb])
  have C := L.2.1 c (by simp [hc])
  rw [only _ (h b hb) m,overlap_preserved p B.1 B.2 C.1 C.2]
  exact L.2.2.2 b hb c hc

def Paired (w : List Int) (bs cs ds rows cols : Rows) (a : Row) : Prop :=
  Solution w bs a ∧ Fits w.length a cs rows ∧ Fits w.length a ds cols

theorem pair_count {w : List Int} {bs cs ds es rows cols : Rows} {k : Nat} {t : Int}
    (C : Cover w bs cs t) (L : Layer w.length cs (ds++es))
    (D : Layer w.length ds es) (B : bs.Perm (cs++(ds++es)))
    (U : ∀ b ∈ bs, b.length=k) (R : Target w t rows) (S : Target w t cols) :
    Exactly (Paired w bs cs ds rows cols)
      (labelCount w.length cs ds es rows cols (transverse rows cols (Catalog w k t))) := by
  apply (labelCount_exact L _ _ _).congr
  intro a
  unfold Paired
  rw [conservation C]
  constructor
  · rintro ⟨p,hc,hd,he⟩
    refine ⟨⟨p,?_⟩,hc,hd⟩
    intro b hb
    have m := B.mem_iff.mp hb
    have V := L.2.1 b m
    have E := picture_perm p V.1 V.2
    have eq : value w (pull a b) = value w (picture w.length a b) := sum_perm (E.map _)
    rw [eq]
    simp only [List.mem_append] at m
    rcases m with h|h|h
    · exact (R _ (hc _ h)).1
    · exact (S _ (hd _ h)).1
    · exact ((choices_mem ..).mp (List.mem_filter.mp (he b h)).1).2.2
  · rintro ⟨⟨p,total⟩,hc,hd⟩
    refine ⟨p,hc,hd,?_⟩
    intro b hb
    have mb := B.mem_iff.mpr (show b ∈ cs++(ds++es) by simp [hb])
    have V := D.2.1 b (by simp [hb])
    have E := picture_perm p V.1 V.2
    apply List.mem_filter.mpr
    refine ⟨(choices_mem ..).mpr ⟨List.filter_sublist,?_,?_⟩,List.all_eq_true.mpr ?_⟩
    · rw [← E.length_eq]
      simp [pull,U b mb]
    · exact (sum_perm (E.map (weight w))).symm.trans (total b mb)
    · intro x hx
      apply decide_eq_true
      rcases List.mem_append.mp hx with h|h
      · exact forced L R p hc (by simp [hb]) x h
      · exact forced D S p hd hb x h

end Nietslov.Draw
