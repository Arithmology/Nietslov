
/-! Choices that leave the same running numbers admit the same continuations,
so a table may combine them. `table` proves this for every finite question,
every order of the choices and every summary below. An exported file states
its question in full, writes the table as one small function per choice, and
lets the kernel check that these functions are the table of that question. -/
namespace Nietslov.Table

inductive Bin where | add | sub | mul | max | min | mod

def Bin.eval : Bin → Int → Int → Int
  | .add, a, b => a + b
  | .sub, a, b => a - b
  | .mul, a, b => a * b
  | .max, a, b => Max.max a b
  | .min, a, b => Min.min a b
  | .mod, a, b => a % b

/-- An integer expression. Earlier choices turn parts of it into `val`. -/
inductive Term where
  | num (z : Int)
  | val (z : Int)
  | var (j : Nat)
  | bin (op : Bin) (a b : Term)
  | pow (a : Term) (k : Nat)

abbrev Point := Nat → Int
def zero : Point := fun _ => 0
def set (x : Point) (j : Nat) (v : Int) : Point := fun i => cond (Nat.beq i j) v (x i)

def Term.eval (x : Point) : Term → Int
  | .num z => z
  | .val z => z
  | .var j => x j
  | .bin op a b => op.eval (a.eval x) (b.eval x)
  | .pow a k => a.eval x ^ k

def Term.known : Term → Option Int
  | .num z => some z
  | .val z => some z
  | _ => none

def Term.join (op : Bin) (a b : Term) : Term :=
  match a.known, b.known with
  | some u, some v => .val (op.eval u v)
  | _, _ => .bin op a b

def Term.power (a : Term) (k : Nat) : Term :=
  match a.known with
  | some u => .val (u ^ k)
  | none => .pow a k

/-- Choose `v` for variable `j` and evaluate whatever that completes. -/
def Term.choose (j : Nat) (v : Int) : Term → Term
  | .num z => .num z
  | .val z => .val z
  | .var i => cond (Nat.beq i j) (.val v) (.var i)
  | .bin op a b => .join op (a.choose j v) (b.choose j v)
  | .pow a k => .power (a.choose j v) k

def Term.has (j : Nat) : Term → Bool
  | .var i => Nat.beq i j
  | .bin _ a b => a.has j || b.has j
  | .pow a _ => a.has j
  | _ => false

theorem Term.eval_known {t : Term} {z : Int} (x : Point) (h : t.known = some z) : t.eval x = z := by
  cases t <;> simp_all [known, eval]

theorem Term.eval_join (x : Point) (op : Bin) (a b : Term) :
    (join op a b).eval x = op.eval (a.eval x) (b.eval x) := by
  unfold join
  split
  · rename_i u v hu hv; simp [eval, eval_known x hu, eval_known x hv]
  · rfl

theorem Term.eval_power (x : Point) (a : Term) (k : Nat) : (power a k).eval x = a.eval x ^ k := by
  unfold power
  split
  · rename_i u hu; simp [eval, eval_known x hu]
  · rfl

theorem Term.eval_choose (x : Point) (j : Nat) (v : Int) (t : Term) :
    (t.choose j v).eval x = t.eval (set x j v) := by
  induction t with
  | num | val => rfl
  | var i => simp only [choose, eval, set]; cases Nat.beq i j <;> rfl
  | bin op a b ha hb => simp only [choose, eval_join, eval, ha, hb]
  | pow a k ha => simp only [choose, eval_power, eval, ha]

theorem Term.eval_set {t : Term} {j : Nat} (h : t.has j = false) (x : Point) (v : Int) :
    t.eval (set x j v) = t.eval x := by
  induction t with
  | num | val => rfl
  | var i => simp only [has] at h; simp [eval, set, h]
  | bin op a b ha hb => simp only [has, Bool.or_eq_false_iff] at h; simp [eval, ha h.1, hb h.2]
  | pow a k ha => simp only [has] at h; simp [eval, ha h]

/-- Evaluate a number before it becomes part of a table entry. -/
noncomputable def force {α : Type} (z : Int) (f : Int → α) : α :=
  @Int.rec (fun _ => α)
    (fun n => @Nat.rec (fun _ => α) (f (Int.ofNat 0)) (fun k _ => f (Int.ofNat (Nat.succ k))) n)
    (fun n => @Nat.rec (fun _ => α) (f (Int.negSucc 0)) (fun k _ => f (Int.negSucc (Nat.succ k))) n) z

theorem force_eq {α : Type} (z : Int) (f : Int → α) : force z f = f z := by
  cases z with
  | ofNat n => cases n <;> rfl
  | negSucc n => cases n <;> rfl

noncomputable def Term.hold {α : Type} : Term → (Term → α) → α
  | .val z, k => force z fun z => k (.val z)
  | .bin op a b, k => a.hold fun a => b.hold fun b => k (.bin op a b)
  | .pow a n, k => a.hold fun a => k (.pow a n)
  | t, k => k t

theorem Term.hold_eq {α : Type} (t : Term) : ∀ k : Term → α, t.hold k = k t := by
  induction t with
  | num | var => intro k; rfl
  | val z => intro k; simp [hold, force_eq]
  | bin op a b ha hb => intro k; simp [hold, ha, hb]
  | pow a n ha => intro k; simp [hold, ha]

abbrev Sum := List (Int × Term)

def value (x : Point) : Sum → Int
  | [] => 0
  | (c, t) :: ts => c * t.eval x + value x ts

def touches (j : Nat) : Sum → Bool
  | [] => false
  | (_, t) :: ts => t.has j || touches j ts

theorem value_set {j : Nat} {ts : Sum} (h : touches j ts = false) (x : Point) (v : Int) :
    value (set x j v) ts = value x ts := by
  induction ts with
  | nil => rfl
  | cons t ts ih =>
    simp only [touches, Bool.or_eq_false_iff] at h
    simp [value, Term.eval_set h.1, ih h.2]

/-- Move every completed term into the running sum. Stop after the last change. -/
noncomputable def take {α : Type} (j : Nat) (v : Int) : Int → Sum → (Int → Sum → α) → α
  | p, [], k => k p []
  | p, (c, t) :: ts, k =>
    match t.has j with
    | false => take j v p ts fun p ts => k p ((c, t) :: ts)
    | true =>
      match (t.choose j v).known, touches j ts with
      | some z, false => k (p + c * z) ts
      | some z, true => take j v (p + c * z) ts k
      | none, false => (t.choose j v).hold fun t => k p ((c, t) :: ts)
      | none, true => (t.choose j v).hold fun t => take j v p ts fun p ts => k p ((c, t) :: ts)

theorem take_spec {α : Type} (j : Nat) (v : Int) (ts : Sum) : ∀ p, ∃ q us,
    (∀ k : Int → Sum → α, take j v p ts k = k q us) ∧
      ∀ x, q + value x us = p + value (set x j v) ts := by
  induction ts with
  | nil => intro p; exact ⟨p, [], fun _ => rfl, fun _ => rfl⟩
  | cons t ts ih =>
    obtain ⟨c, t⟩ := t
    intro p
    cases ht : t.has j with
    | false =>
      obtain ⟨q, us, hk, hv⟩ := ih p
      refine ⟨q, (c, t) :: us, fun k => by simp [take, ht, hk], fun x => ?_⟩
      have := hv x
      simp only [value, Term.eval_set ht]; omega
    | true =>
      cases hz : (t.choose j v).known with
      | some z =>
        have e : ∀ x, t.eval (set x j v) = z := fun x =>
          (Term.eval_choose x j v t).symm.trans (Term.eval_known x hz)
        cases hs : touches j ts with
        | false => exact ⟨p + c * z, ts, fun k => by simp [take, ht, hz, hs], fun x => by
            simp only [value, e, value_set hs]; omega⟩
        | true =>
          obtain ⟨q, us, hk, hv⟩ := ih (p + c * z)
          exact ⟨q, us, fun k => by simp [take, ht, hz, hs, hk], fun x => by
            rw [hv x, value, e]; omega⟩
      | none =>
        cases hs : touches j ts with
        | false => exact ⟨p, (c, t.choose j v) :: ts, fun k => by
            simp [take, ht, hz, hs, Term.hold_eq], fun x => by
              simp only [value, Term.eval_choose, value_set hs]⟩
        | true =>
          obtain ⟨q, us, hk, hv⟩ := ih p
          refine ⟨q, (c, t.choose j v) :: us, fun k => by
            simp [take, ht, hz, hs, hk, Term.hold_eq], fun x => ?_⟩
          have := hv x
          simp only [value, Term.eval_choose]; omega

/-- `a ≤ b`, decided by comparing natural numbers. -/
noncomputable def leb (a b : Int) : Bool :=
  @Int.rec (fun _ => Bool)
    (fun m => @Int.rec (fun _ => Bool) (fun n => Nat.ble m n) (fun _ => false) b)
    (fun m => @Int.rec (fun _ => Bool) (fun _ => true) (fun n => Nat.ble n m) b) a

theorem leb_eq (a b : Int) : leb a b = decide (a ≤ b) := by
  rw [Bool.eq_iff_iff, decide_eq_true_iff]
  cases a <;> cases b <;> simp [leb, Nat.ble_eq] <;> omega

inductive Rel where | eq | ne | le

def Rel.holds : Rel → Int → Bool
  | .eq, z => decide (z = 0)
  | .ne, z => !decide (z = 0)
  | .le, z => decide (z ≤ 0)

/-- A comparison of `sum + rest` with zero. -/
structure Row where
  rel : Rel
  sum : Int
  rest : Sum

def Row.holds (x : Point) (r : Row) : Bool := r.rel.holds (r.sum + value x r.rest)

/-- The choices that remain, each with its values. Repeated values count separately. -/
abbrev Box := List (Nat × List Int)

/-- The values of `j`, and the choices listed after it. -/
def seek (j : Nat) : Box → Option (List Int × Box)
  | [] => none
  | (i, d) :: box => cond (Nat.beq j i) (some (d, box)) (seek j box)

theorem seek_spec {j : Nat} {d : List Int} {after : Box} : ∀ {box : Box},
    seek j box = some (d, after) → (j, d) ∈ box ∧ after ⊆ box := by
  intro box
  induction box with
  | nil => intro h; cases h
  | cons c box ih =>
    obtain ⟨i, e⟩ := c
    intro h
    simp only [seek] at h
    cases hj : Nat.beq j i with
    | true =>
      simp only [hj, Bool.cond_true, Option.some.injEq, Prod.mk.injEq] at h
      obtain ⟨rfl, rfl⟩ := h
      exact ⟨by simp [Nat.eq_of_beq_eq_true hj], List.subset_cons_self _ _⟩
    | false =>
      simp only [hj, Bool.cond_false] at h
      exact ⟨.tail _ (ih h).1, fun _ m => .tail _ ((ih h).2 m)⟩

def Fits (box : Box) (x : Point) : Prop := ∀ c ∈ box, x c.1 ∈ c.2

def low : List Int → Int
  | [] => 0
  | [a] => a
  | a :: l => min a (low l)

def high : List Int → Int
  | [] => 0
  | [a] => a
  | a :: l => max a (high l)

theorem low_le {l : List Int} {a : Int} (h : a ∈ l) : low l ≤ a := by
  induction l with
  | nil => cases h
  | cons b l ih =>
    cases l with
    | nil => simp_all [low]
    | cons c l => rcases List.mem_cons.mp h with rfl | h
                  · simp only [low]; omega
                  · have := ih h; simp only [low] at this ⊢; omega

theorem le_high {l : List Int} {a : Int} (h : a ∈ l) : a ≤ high l := by
  induction l with
  | nil => cases h
  | cons b l ih =>
    cases l with
    | nil => simp_all [high]
    | cons c l => rcases List.mem_cons.mp h with rfl | h
                  · simp only [high]; omega
                  · have := ih h; simp only [high] at this ⊢; omega

/-- Bounds on what the remaining choices can still add. The search for a
variable starts where the last one ended, so that a long sum is read once. -/
def reach (box : Box) : Box → Sum → Option (Int × Int)
  | _, [] => some (0, 0)
  | near, (c, .var j) :: ts =>
    match (seek j near).or (seek j box) with
    | none => none
    | some (d, near) =>
      match reach box near ts with
      | none => none
      | some (a, b) => some (low (d.map (c * ·)) + a, high (d.map (c * ·)) + b)
  | _, _ :: _ => none

theorem reach_spec {box : Box} {x : Point} (fit : Fits box x) : ∀ {ts : Sum} {near : Box} {a b : Int},
    near ⊆ box → reach box near ts = some (a, b) → a ≤ value x ts ∧ value x ts ≤ b := by
  intro ts
  induction ts with
  | nil => intro _ a b _ h; simp only [reach, Option.some.injEq, Prod.mk.injEq] at h; simp [value]; omega
  | cons t ts ih =>
    intro near a b sub h
    obtain ⟨c, t⟩ := t
    cases t with
    | var j =>
      simp only [reach] at h
      split at h
      · cases h
      · rename_i d after found
        have ⟨mem, sub⟩ : (j, d) ∈ box ∧ after ⊆ box := by
          rcases Option.or_eq_some_iff.mp found with found | ⟨_, found⟩
          · exact ⟨sub (seek_spec found).1, fun _ m => sub ((seek_spec found).2 m)⟩
          · exact seek_spec found
        split at h
        · cases h
        · rename_i a' b' hr
          have m : c * x j ∈ d.map (c * ·) := List.mem_map_of_mem (fit _ mem)
          have := ih sub hr; have := low_le m; have := le_high m
          simp only [Option.some.injEq, Prod.mk.injEq] at h
          simp only [value, Term.eval]; omega
    | _ => cases h

noncomputable def ifZero {α : Type} (stop : α) (p : Int) (go : α) : α :=
  cond (leb p 0) (cond (leb 0 p) go stop) stop
noncomputable def ifNonzero {α : Type} (stop : α) (p : Int) (go : α) : α :=
  cond (leb p 0) (cond (leb 0 p) stop go) go
noncomputable def ifNonpos {α : Type} (stop : α) (p : Int) (go : α) : α :=
  cond (leb p 0) go stop

/-- Continue with a completed comparison only if it holds. -/
noncomputable def finish {α : Type} (stop : α) (rel : Rel) (p : Int) (go : α) : α :=
  match rel with
  | .eq => ifZero stop p go
  | .ne => ifNonzero stop p go
  | .le => ifNonpos stop p go

theorem finish_eq {α : Type} (stop : α) (rel : Rel) (p : Int) (go : α) :
    finish stop rel p go = cond (rel.holds p) go stop := by
  cases rel <;> simp only [finish, ifZero, ifNonzero, ifNonpos, leb_eq, Rel.holds]
    <;> by_cases h : p ≤ 0 <;> by_cases h' : 0 ≤ p <;> simp [h, h'] <;> (try split) <;> first | rfl | omega

/-- Keep `p` between two bounds, or stop. -/
noncomputable def within {α : Type} (stop : α) (p a b : Int) (go : Int → α) : α :=
  cond (leb a p) (cond (leb p b) (force p go) stop) stop

/-- Keep `p` at most `b`, or stop. Below `a` the comparison is certain, so use `a`. -/
noncomputable def atMost {α : Type} (stop : α) (p a b : Int) (go : Int → α) : α :=
  cond (leb p b) (force (cond (leb p a) a p) go) stop

/-- Forget what no longer matters and stop when no continuation can succeed. -/
noncomputable def carry {α : Type} (stop : α) (rel : Rel) (p : Int) (r : Option (Int × Int))
    (go : Int → α) : α :=
  match rel, r with
  | .eq, some (a, b) => within stop p (-b) (-a) go
  | .le, some (a, b) => atMost stop p (-b) (-a) go
  | _, _ => force p go

theorem carry_spec {α : Type} (stop : α) (rel : Rel) (p : Int) (r : Option (Int × Int)) :
    ((∀ go : Int → α, carry stop rel p r go = stop) ∧
      ∀ z, (∀ a b, r = some (a, b) → a ≤ z ∧ z ≤ b) → rel.holds (p + z) = false) ∨
    ∃ q, (∀ go : Int → α, carry stop rel p r go = go q) ∧
      ∀ z, (∀ a b, r = some (a, b) → a ≤ z ∧ z ≤ b) → rel.holds (p + z) = rel.holds (q + z) := by
  unfold carry
  split
  · rename_i a b
    simp only [within, leb_eq, force_eq]
    by_cases h : -b ≤ p <;> by_cases h' : p ≤ -a
    · exact .inr ⟨p, fun go => by simp [h, h'], fun _ _ => rfl⟩
    all_goals
      refine .inl ⟨fun go => by simp [h, h'], fun z hz => ?_⟩
      have := hz a b rfl
      simp only [Rel.holds, decide_eq_false_iff_not]; omega
  · rename_i a b
    simp only [atMost, leb_eq, force_eq]
    by_cases h : p ≤ -a
    · by_cases h' : p ≤ -b
      · refine .inr ⟨-b, fun go => by simp [h, h'], fun z hz => ?_⟩
        have := hz a b rfl
        simp only [Rel.holds]; congr 1; apply propext; omega
      · exact .inr ⟨p, fun go => by simp [h, h'], fun _ _ => rfl⟩
    · refine .inl ⟨fun go => by simp [h], fun z hz => ?_⟩
      have := hz a b rfl
      simp only [Rel.holds, decide_eq_false_iff_not]; omega
  · exact .inr ⟨p, fun go => force_eq p go, fun _ _ => rfl⟩

def anyTouches (j : Nat) : List Row → Bool
  | [] => false
  | r :: rs => touches j r.rest || anyTouches j rs

theorem all_set {j : Nat} {rs : List Row} (h : anyTouches j rs = false) (x : Point) (v : Int) :
    rs.all (Row.holds (set x j v)) = rs.all (Row.holds x) := by
  induction rs with
  | nil => rfl
  | cons r rs ih =>
    simp only [anyTouches, Bool.or_eq_false_iff] at h
    simp [Row.holds, value_set h.1, ih h.2]

/-- Apply one choice to every comparison that mentions it. Stop after the last one. -/
noncomputable def advance {α : Type} (stop : α) (j : Nat) (v : Int) (box : Box) :
    List Row → (List Row → α) → α
  | [], k => k []
  | r :: rs, k =>
    match touches j r.rest with
    | false => advance stop j v box rs fun rs => k (r :: rs)
    | true => take j v r.sum r.rest fun p rest =>
      match rest, anyTouches j rs with
      | [], false => finish stop r.rel p (k rs)
      | [], true => finish stop r.rel p (advance stop j v box rs k)
      | t :: ts, false => carry stop r.rel p (reach box box (t :: ts)) fun p =>
          k (⟨r.rel, p, t :: ts⟩ :: rs)
      | t :: ts, true => carry stop r.rel p (reach box box (t :: ts)) fun p =>
          advance stop j v box rs fun rs => k (⟨r.rel, p, t :: ts⟩ :: rs)

theorem advance_spec {α : Type} (stop : α) (j : Nat) (v : Int) (box : Box) (rows : List Row) :
    ((∀ k : List Row → α, advance stop j v box rows k = stop) ∧
      ∀ x, Fits box x → rows.all (Row.holds (set x j v)) = false) ∨
    ∃ rows', (∀ k : List Row → α, advance stop j v box rows k = k rows') ∧
      ∀ x, Fits box x → rows.all (Row.holds (set x j v)) = rows'.all (Row.holds x) := by
  induction rows with
  | nil => exact .inr ⟨[], fun _ => rfl, fun _ _ => rfl⟩
  | cons r rs ih =>
    cases ht : touches j r.rest with
    | false =>
      have same : ∀ x, Row.holds (set x j v) r = Row.holds x r := fun x => by
        simp [Row.holds, value_set ht]
      rcases ih with ⟨hk, hx⟩ | ⟨rs', hk, hx⟩
      · exact .inl ⟨fun k => by simp [advance, ht, hk], fun x fx => by simp [hx x fx]⟩
      · exact .inr ⟨r :: rs', fun k => by simp [advance, ht, hk], fun x fx => by
          simp only [List.all_cons, same, hx x fx]⟩
    | true =>
      -- What follows the last change stays as it is.
      have ih : ((∀ k : List Row → α, (match anyTouches j rs with
            | false => k rs | true => advance stop j v box rs k) = stop) ∧
          ∀ x, Fits box x → rs.all (Row.holds (set x j v)) = false) ∨
          ∃ rs', (∀ k : List Row → α, (match anyTouches j rs with
            | false => k rs | true => advance stop j v box rs k) = k rs') ∧
          ∀ x, Fits box x → rs.all (Row.holds (set x j v)) = rs'.all (Row.holds x) := by
        cases hs : anyTouches j rs with
        | false => exact .inr ⟨rs, fun _ => rfl, fun x _ => all_set hs x v⟩
        | true => exact ih
      obtain ⟨p, rest, hp, hv⟩ := take_spec (α := α) j v r.rest r.sum
      have same : ∀ x, Row.holds (set x j v) r = r.rel.holds (p + value x rest) := fun x => by
        simp [Row.holds, hv]
      cases rest with
      | nil =>
        have step : ∀ k : List Row → α, advance stop j v box (r :: rs) k =
            finish stop r.rel p (match anyTouches j rs with
              | false => k rs | true => advance stop j v box rs k) := fun k => by
          simp only [advance, ht, hp]; cases anyTouches j rs <;> rfl
        have same' : ∀ x, Row.holds (set x j v) r = r.rel.holds p := fun x => by
          rw [same]; simp [value]
        cases hh : r.rel.holds p with
        | false =>
          exact .inl ⟨fun k => by simp [step, finish_eq, hh], fun x _ => by simp [same', hh]⟩
        | true =>
          rcases ih with ⟨hk, hx⟩ | ⟨rs', hk, hx⟩
          · exact .inl ⟨fun k => by rw [step, hk, finish_eq]; simp, fun x fx => by simp [hx x fx]⟩
          · exact .inr ⟨rs', fun k => by rw [step, hk, finish_eq, hh]; rfl, fun x fx => by
              simp only [List.all_cons, same', hh, hx x fx, Bool.true_and]⟩
      | cons t ts =>
        have step : ∀ k : List Row → α, advance stop j v box (r :: rs) k =
            carry stop r.rel p (reach box box (t :: ts)) fun p => match anyTouches j rs with
              | false => k (⟨r.rel, p, t :: ts⟩ :: rs)
              | true => advance stop j v box rs fun rs => k (⟨r.rel, p, t :: ts⟩ :: rs) := fun k => by
          simp only [advance, ht, hp]; cases anyTouches j rs <;> rfl
        rcases carry_spec stop r.rel p (reach box box (t :: ts)) with ⟨hc, hz⟩ | ⟨q, hc, hz⟩
        · exact .inl ⟨fun k => by rw [step, hc], fun x fx => by
            simp [same, hz (value x (t :: ts)) fun a b e => reach_spec fx (fun _ m => m) e]⟩
        · rcases ih with ⟨hk, hx⟩ | ⟨rs', hk, hx⟩
          · exact .inl ⟨fun k => by rw [step, hc]; exact hk fun rs => k (⟨r.rel, q, t :: ts⟩ :: rs), fun x fx => by simp [hx x fx]⟩
          · exact .inr ⟨⟨r.rel, q, t :: ts⟩ :: rs', fun k => by rw [step, hc]; exact hk fun rs => k (⟨r.rel, q, t :: ts⟩ :: rs), fun x fx => by
              simp only [List.all_cons, same, hx x fx,
                hz (value x (t :: ts)) fun a b e => reach_spec fx (fun _ m => m) e]
              rfl⟩

/-- How to summarize the values of all continuations. `over` is `join` along a list. -/
structure Summary (α : Type) where
  none : α
  one : Int → α
  join : α → α → α
  shift : Int → α → α
  over : List Int → (Int → α) → α
  over_eq : ∀ d f, over d f = d.foldr (fun v a => join (f v) a) none
  none_join : ∀ a, join none a = a
  join_comm : ∀ a b, join a b = join b a
  join_assoc : ∀ a b c, join (join a b) c = join a (join b c)
  shift_none : ∀ z, shift z none = none
  shift_one : ∀ z a, shift z (one a) = one (z + a)
  shift_join : ∀ z a b, shift z (join a b) = join (shift z a) (shift z b)

namespace Summary
variable {α : Type} (s : Summary α)

def of (l : List Int) : α := l.foldr (fun z a => s.join (s.one z) a) s.none

theorem of_append (l m : List Int) : s.of (l ++ m) = s.join (s.of l) (s.of m) := by
  induction l with
  | nil => simp [of, s.none_join]
  | cons z l ih => simp only [of, List.cons_append, List.foldr_cons] at ih ⊢; rw [ih, s.join_assoc]

theorem of_flatMap (d : List Int) (f : Int → List Int) :
    s.of (d.flatMap f) = s.over d fun v => s.of (f v) := by
  rw [s.over_eq]
  induction d with
  | nil => rfl
  | cons v d ih => simp only [List.flatMap_cons, of_append, List.foldr_cons, ih]

theorem of_map (z : Int) (l : List Int) : s.of (l.map (z + ·)) = s.shift z (s.of l) := by
  induction l with
  | nil => simp [of, s.shift_none]
  | cons a l ih => simp only [of, List.map_cons, List.foldr_cons] at ih ⊢; rw [ih, s.shift_join, s.shift_one]

theorem of_perm {l m : List Int} (h : l.Perm m) : s.of l = s.of m := by
  induction h with
  | nil => rfl
  | cons a _ ih => simp only [of, List.foldr_cons] at ih ⊢; rw [ih]
  | swap a b l =>
    simp only [of, List.foldr_cons]
    rw [← s.join_assoc, ← s.join_assoc, s.join_comm (s.one b)]
  | trans _ _ h h' => exact h.trans h'

end Summary

/-- The values of `f` at every way to make the choices, listed one by one. -/
def points : Box → (Point → List Int) → List Int
  | [], f => f zero
  | (j, d) :: box, f => d.flatMap fun v => points box fun x => f (set x j v)

theorem points_congr {box : Box} : (box.map (·.1)).Nodup → ∀ {f g : Point → List Int},
    (∀ x, Fits box x → f x = g x) → points box f = points box g := by
  induction box with
  | nil => intro _ f g h; exact h zero fun _ m => by cases m
  | cons c box ih =>
    obtain ⟨j, d⟩ := c
    intro nd f g h
    simp only [List.map_cons, List.nodup_cons] at nd
    simp only [points, List.flatMap_def]
    congr 1
    refine List.map_congr_left fun v hv => ih nd.2 fun x hx => h _ fun c hc => ?_
    simp only [set]
    rcases List.mem_cons.mp hc with rfl | hc
    · simpa using hv
    · cases hj : Nat.beq c.1 j with
      | true => exact absurd (List.mem_map_of_mem hc) (Nat.eq_of_beq_eq_true hj ▸ nd.1)
      | false => exact hx c hc

theorem points_nil (box : Box) : points box (fun _ => []) = [] := by
  induction box with
  | nil => rfl
  | cons c box ih => obtain ⟨j, d⟩ := c; simp [points, ih]

theorem points_map (box : Box) (z : Int) : ∀ f : Point → List Int,
    points box (fun x => (f x).map (z + ·)) = (points box f).map (z + ·) := by
  induction box with
  | nil => intro f; rfl
  | cons c box ih => obtain ⟨j, d⟩ := c; intro f; simp only [points, ih, List.map_flatMap]

/-- The table. Equal arguments give equal results, so each entry is computed once. -/
noncomputable def ways {α : Type} (s : Summary α) : Box → List Row → Int → Sum → α
  | [], rows, base, gain => cond (rows.all (Row.holds zero)) (s.one (base + value zero gain)) s.none
  | (j, d) :: box, rows, base, gain => s.over d fun v =>
    advance s.none j v box rows fun rows =>
      match touches j gain with
      | false => ways s box rows base gain
      | true => take j v 0 gain fun p gain => s.shift p (ways s box rows base gain)

def body (rows : List Row) (base : Int) (gain : Sum) (x : Point) : List Int :=
  cond (rows.all (Row.holds x)) [base + value x gain] []

theorem of_points {α : Type} (s : Summary α) (box : Box) : (box.map (·.1)).Nodup →
    ∀ rows base gain, s.of (points box (body rows base gain)) = ways s box rows base gain := by
  induction box with
  | nil =>
    intro _ rows base gain
    simp only [points, body, ways]
    cases rows.all (Row.holds zero)
    · rfl
    · simp only [Bool.cond_true, Summary.of, List.foldr_cons, List.foldr_nil]; rw [s.join_comm, s.none_join]
  | cons c box ih =>
    obtain ⟨j, d⟩ := c
    intro nd rows base gain
    simp only [List.map_cons, List.nodup_cons] at nd
    rw [points, s.of_flatMap, ways]
    congr 1; funext v
    rcases advance_spec s.none j v box rows with ⟨hk, hx⟩ | ⟨rows', hk, hx⟩
    · rw [hk, points_congr nd.2 (g := fun _ => []) fun x fx => by simp only [body, hx x fx, Bool.cond_false], points_nil]; rfl
    · rw [hk]
      cases ht : touches j gain with
      | false =>
        rw [points_congr nd.2 (g := body rows' base gain) fun x fx => by
          simp only [body, hx x fx, value_set ht], ih nd.2]
      | true =>
        obtain ⟨p, gain', hp, hv⟩ := take_spec (α := α) j v gain 0
        rw [points_congr nd.2 (g := fun x => (body rows' base gain' x).map (p + ·)) fun x fx => by
          have := hv x
          simp only [body, hx x fx]
          cases rows'.all (Row.holds x)
          · rfl
          · simp only [Bool.cond_true, List.map_cons, List.map_nil, List.cons.injEq, and_true]; omega,
          points_map, s.of_map, ih nd.2]
        simp only [hp]

theorem flatMap_perm {d : List Int} {f g : Int → List Int} (h : ∀ v ∈ d, (f v).Perm (g v)) :
    (d.flatMap f).Perm (d.flatMap g) := by
  induction d with
  | nil => exact .refl _
  | cons v d ih =>
    simp only [List.flatMap_cons]
    exact (h v (by simp)).append (ih fun w hw => h w (by simp [hw]))

theorem flatMap_append_perm (d : List Int) (f g : Int → List Int) :
    (d.flatMap fun v => f v ++ g v).Perm (d.flatMap f ++ d.flatMap g) := by
  induction d with
  | nil => exact .refl _
  | cons v d ih =>
    simp only [List.flatMap_cons, List.append_assoc]
    refine .append_left _ (((ih.append_left _).trans ?_))
    rw [← List.append_assoc, ← List.append_assoc]
    exact List.perm_append_comm.append_right _

theorem flatMap_swap (d e : List Int) (f : Int → Int → List Int) :
    (d.flatMap fun v => e.flatMap fun w => f v w).Perm (e.flatMap fun w => d.flatMap fun v => f v w) := by
  induction d with
  | nil => simp
  | cons v d ih =>
    simp only [List.flatMap_cons]
    exact (ih.append_left _).trans (flatMap_append_perm e _ _).symm

theorem set_comm {i j : Nat} (h : i ≠ j) (x : Point) (v w : Int) :
    set (set x i v) j w = set (set x j w) i v := by
  funext k
  simp only [set]
  cases hi : Nat.beq k i <;> cases hj : Nat.beq k j <;> simp
  exact absurd ((Nat.eq_of_beq_eq_true hi).symm.trans (Nat.eq_of_beq_eq_true hj)) h

/-- The order of the choices does not matter. -/
theorem points_perm {a b : Box} (h : a.Perm b) (nd : (a.map (·.1)).Nodup) :
    ∀ f, (points a f).Perm (points b f) := by
  induction h with
  | nil => intro f; exact .refl _
  | cons c _ ih =>
    intro f
    simp only [List.map_cons, List.nodup_cons] at nd
    exact flatMap_perm fun v _ => ih nd.2 _
  | swap c e l =>
    intro f
    simp only [List.map_cons, List.nodup_cons, List.mem_cons, not_or] at nd
    simp only [points]
    refine (flatMap_swap _ _ _).trans ?_
    simp only [set_comm (Ne.symm nd.1.1)]
    exact .refl _
  | trans h _ ih ih' => intro f; exact (ih nd f).trans (ih' ((h.map _).nodup_iff.mp nd) f)

/-- Read `c * t` as a sum of terms, in the order they are written. -/
def linear (c : Int) : Term → Int × Sum → Int × Sum
  | .num z, (p, ts) => (p + c * z, ts)
  | .bin .add a b, s => linear c a (linear c b s)
  | .bin .sub a b, s => linear c a (linear (-c) b s)
  | .bin .mul (.num k) b, s => linear (c * k) b s
  | t, (p, ts) => (p, (c, t) :: ts)

theorem linear_eq (x : Point) (t : Term) : ∀ c s,
    (linear c t s).1 + value x (linear c t s).2 = s.1 + value x s.2 + c * t.eval x := by
  have rest : ∀ (c : Int) (t : Term) (s : Int × Sum),
      s.1 + value x ((c, t) :: s.2) = s.1 + value x s.2 + c * t.eval x := by
    intro c t s; simp only [value]; omega
  induction t with
  | num z => intro c s; obtain ⟨p, ts⟩ := s; simp only [linear, Term.eval]; omega
  | val | var | pow => intro c s; exact rest c _ s
  | bin op a b ha hb =>
    intro c s
    cases op with
    | add => simp only [linear, ha, hb, Term.eval, Bin.eval, Int.mul_add]; omega
    | sub => simp only [linear, ha, hb, Term.eval, Bin.eval, Int.mul_sub, Int.neg_mul]; omega
    | mul =>
      cases a with
      | num k => simp only [linear, hb, Term.eval, Bin.eval, Int.mul_assoc]
      | _ => exact rest c _ s
    | _ => exact rest c _ s

inductive Cmp where | eq | ne | lt | le | gt | ge

/-- One condition of the question, as written. -/
structure Test where
  left : Term
  cmp : Cmp
  right : Term

def Test.Holds (x : Point) : Test → Prop
  | ⟨a, .eq, b⟩ => a.eval x = b.eval x
  | ⟨a, .ne, b⟩ => a.eval x ≠ b.eval x
  | ⟨a, .lt, b⟩ => a.eval x < b.eval x
  | ⟨a, .le, b⟩ => a.eval x ≤ b.eval x
  | ⟨a, .gt, b⟩ => a.eval x > b.eval x
  | ⟨a, .ge, b⟩ => a.eval x ≥ b.eval x

instance (x : Point) : (t : Test) → Decidable (t.Holds x)
  | ⟨a, .eq, b⟩ => inferInstanceAs (Decidable (a.eval x = b.eval x))
  | ⟨a, .ne, b⟩ => inferInstanceAs (Decidable (a.eval x ≠ b.eval x))
  | ⟨a, .lt, b⟩ => inferInstanceAs (Decidable (a.eval x < b.eval x))
  | ⟨a, .le, b⟩ => inferInstanceAs (Decidable (a.eval x ≤ b.eval x))
  | ⟨a, .gt, b⟩ => inferInstanceAs (Decidable (a.eval x > b.eval x))
  | ⟨a, .ge, b⟩ => inferInstanceAs (Decidable (a.eval x ≥ b.eval x))

def Test.row : Test → Row
  | ⟨a, .eq, b⟩ => go .eq 0 a b
  | ⟨a, .ne, b⟩ => go .ne 0 a b
  | ⟨a, .lt, b⟩ => go .le 1 a b
  | ⟨a, .le, b⟩ => go .le 0 a b
  | ⟨a, .gt, b⟩ => go .le 1 b a
  | ⟨a, .ge, b⟩ => go .le 0 b a
where go (rel : Rel) (z : Int) (a b : Term) : Row :=
  let s := linear 1 a (linear (-1) b (z, []))
  ⟨rel, s.1, s.2⟩

theorem Test.row_holds (x : Point) (t : Test) : t.row.holds x = decide (t.Holds x) := by
  have go : ∀ rel z (a b : Term),
      (Test.row.go rel z a b).holds x = rel.holds (z + a.eval x - b.eval x) := by
    intro rel z a b
    simp only [Test.row.go, Row.holds, linear_eq, value]; congr 1; omega
  obtain ⟨a, c, b⟩ := t
  cases c <;> simp only [Test.row, go, Rel.holds, Test.Holds, ← decide_not] <;> congr 1 <;> apply propext <;> omega

/-- The list if the condition holds, else nothing. -/
def only (p : Prop) [Decidable p] (l : List Int) : List Int := if p then l else []

def kept (x : Point) (target : Term) : List Test → List Int
  | [] => [target.eval x]
  | t :: ts => only (t.Holds x) (kept x target ts)

/-- The value of `target` at every way to make the choices that passes all tests. -/
def outputs (box : Box) (tests : List Test) (target : Term) : List Int :=
  points box fun x => kept x target tests

theorem kept_eq (x : Point) (target : Term) (ts : List Test) :
    kept x target ts = cond ((ts.map Test.row).all (Row.holds x)) [target.eval x] [] := by
  induction ts with
  | nil => rfl
  | cons t ts ih =>
    simp only [kept, only, ih, List.map_cons, List.all_cons, Test.row_holds]
    by_cases h : t.Holds x <;> simp [h]

noncomputable def entry {α : Type} (s : Summary α) (order : Box) (tests : List Test) (target : Term) : α :=
  ways s order (tests.map Test.row) (linear 1 target (0, [])).1 (linear 1 target (0, [])).2

/-- The same choices in some order, each made once. -/
def reorders (box order : Box) : Bool := box.isPerm order && decide (box.map (·.1)).Nodup

/-- The table summarizes every listed output, whatever the order of its choices. -/
theorem table {α : Type} (s : Summary α) {box order : Box} (h : reorders box order = true)
    (tests : List Test) (target : Term) :
    s.of (outputs box tests target) = entry s order tests target := by
  simp only [reorders, Bool.and_eq_true, List.isPerm_iff, decide_eq_true_eq] at h
  rw [entry, outputs, s.of_perm (points_perm h.1 h.2 _), ← of_points s order ((h.1.map _).nodup_iff.mp h.2)]
  congr 2; funext x
  have := linear_eq x target 1 (0, [])
  simp only [value, Int.one_mul, Int.add_zero, Int.zero_add] at this
  rw [kept_eq, body, this]

noncomputable def total (d : List Int) (f : Int → Nat) : Nat :=
  @List.rec Int (fun _ => Nat) 0 (fun v _ n => Nat.add (f v) n) d

noncomputable def counting : Summary Nat where
  none := 0
  one _ := 1
  join := Nat.add
  shift _ n := n
  over := total
  over_eq d f := by induction d with | nil => rfl | cons v d ih => simp only [List.foldr_cons, ← ih]; rfl
  none_join := Nat.zero_add
  join_comm := Nat.add_comm
  join_assoc := Nat.add_assoc
  shift_none _ := rfl
  shift_one _ _ := rfl
  shift_join _ _ _ := rfl

theorem of_counting (l : List Int) : counting.of l = l.length := by
  induction l with
  | nil => rfl
  | cons a l ih =>
    simp only [Summary.of, List.foldr_cons] at ih ⊢
    rw [ih]; exact Nat.add_comm _ _

/-- The number of outputs and their sum. -/
noncomputable def sums (d : List Int) (f : Int → Nat × Int) : Nat × Int :=
  @List.rec Int (fun _ => Nat × Int) (0, 0) (fun v _ a => (Nat.add (f v).1 a.1, Int.add (f v).2 a.2)) d

def raise (z : Int) (a : Nat × Int) : Nat × Int := (a.1, Int.add a.2 (Int.mul z (Int.ofNat a.1)))

noncomputable def summing : Summary (Nat × Int) where
  none := (0, 0)
  one z := (1, z)
  join a b := (Nat.add a.1 b.1, Int.add a.2 b.2)
  shift := raise
  over := sums
  over_eq d f := by induction d with | nil => rfl | cons v d ih => simp only [List.foldr_cons, ← ih]; rfl
  none_join a := Prod.ext (Nat.zero_add _) (Int.zero_add _)
  join_comm a b := Prod.ext (Nat.add_comm _ _) (Int.add_comm _ _)
  join_assoc a b c := Prod.ext (Nat.add_assoc _ _ _) (Int.add_assoc _ _ _)
  shift_none z := by simp [raise]
  shift_one z a := by simp [raise, Int.add_comm]
  shift_join z a b := by
    simp only [raise, Nat.add_eq, Int.add_def, Int.mul_def, Int.ofNat_eq_natCast, Prod.mk.injEq, true_and,
      Int.natCast_add, Int.mul_add]
    omega

theorem of_summing (l : List Int) : summing.of l = (l.length, l.sum) := by
  induction l with
  | nil => rfl
  | cons a l ih =>
    simp only [Summary.of, List.foldr_cons] at ih ⊢
    rw [ih]; exact Prod.ext (Nat.add_comm _ _) (List.sum_cons).symm

/-- The better of two values: the larger one if `up`, else the smaller one. -/
noncomputable def better (up : Bool) (a b : Option Int) : Option Int :=
  @Option.rec Int (fun _ => Option Int) b (fun u => @Option.rec Int (fun _ => Option Int) (some u)
    (fun v => force (cond (leb u v) (cond up v u) (cond up u v)) some) b) a

noncomputable def best (up : Bool) (d : List Int) (f : Int → Option Int) : Option Int :=
  @List.rec Int (fun _ => Option Int) none (fun v _ a => better up (f v) a) d

noncomputable def lift (z : Int) (a : Option Int) : Option Int :=
  @Option.rec Int (fun _ => Option Int) none (fun u => some (Int.add z u)) a

theorem better_some (up : Bool) (u v : Int) :
    better up (some u) (some v) = some (cond up (max u v) (min u v)) := by
  simp only [better, force_eq, leb_eq]
  cases up <;> by_cases h : u ≤ v <;> simp [h] <;> omega

theorem better_none (up : Bool) (u : Int) : better up (some u) none = some u := rfl

theorem lift_some (z u : Int) : lift z (some u) = some (z + u) := rfl

noncomputable def extreme (up : Bool) : Summary (Option Int) where
  none := none
  one := some
  join := better up
  shift := lift
  over := best up
  over_eq d f := by induction d with | nil => rfl | cons v d ih => simp only [List.foldr_cons, ← ih]; rfl
  none_join _ := rfl
  join_comm a b := by
    cases a <;> cases b <;> try rfl
    simp only [better_some, Int.max_comm, Int.min_comm]
  join_assoc a b c := by
    cases a <;> cases b <;> cases c <;> try rfl
    · simp only [better_some, better_none]
    · simp only [better_some, Option.some.injEq]
      cases up <;> simp only [Bool.cond_true, Bool.cond_false] <;> omega
  shift_none _ := rfl
  shift_one _ _ := rfl
  shift_join z a b := by
    cases a <;> cases b <;> try rfl
    simp only [lift_some, better_some, Option.some.injEq]
    cases up <;> simp only [Bool.cond_true, Bool.cond_false] <;> omega

theorem of_extreme (up : Bool) : ∀ (l : List Int) (m : Int), (extreme up).of l = some m →
    m ∈ l ∧ ∀ a ∈ l, cond up (a ≤ m) (m ≤ a) := by
  intro l
  induction l with
  | nil => intro m h; have h : none = some m := h; cases h
  | cons a l ih =>
    intro m h
    have h : better up (some a) ((extreme up).of l) = some m := h
    cases hl : (extreme up).of l with
    | none =>
      have : l = [] := by
        cases l with
        | nil => rfl
        | cons b l =>
          have hl : better up (some b) ((extreme up).of l) = none := hl
          cases hm : (extreme up).of l with
          | none => rw [hm] at hl; cases hl
          | some c => rw [hm, better_some] at hl; cases hl
      subst this
      rw [hl] at h; cases h
      cases up <;> simp
    | some n =>
      rw [hl, better_some] at h
      have ⟨mem, bound⟩ := ih n hl
      cases up <;> simp only [Bool.cond_true, Bool.cond_false, Option.some.injEq] at h bound ⊢ <;>
        refine ⟨?_, fun b hb => ?_⟩
      · rcases Int.le_total a n with e | e
        · rw [show m = a by omega]; simp
        · rw [show m = n by omega]; simp [mem]
      · rcases List.mem_cons.mp hb with rfl | hb
        · omega
        · have := bound b hb; omega
      · rcases Int.le_total a n with e | e
        · rw [show m = n by omega]; simp [mem]
        · rw [show m = a by omega]; simp
      · rcases List.mem_cons.mp hb with rfl | hb
        · omega
        · have := bound b hb; omega

section
variable {l m : List Int} {box order : Box} {tests : List Test} {target : Term}

theorem count {n : Nat} (reads : l = outputs box tests target) (h : reorders box order = true)
    (e : entry counting order tests target = n) : l.length = n := by
  rw [reads, ← of_counting, table counting h, e]

theorem total_sum {n : Nat} {z : Int} (reads : l = outputs box tests target)
    (h : reorders box order = true) (e : entry summing order tests target = (n, z)) :
    l.length = n ∧ l.sum = z := by
  have := (of_summing _).symm.trans ((table summing h tests target).trans e)
  rw [reads]; exact ⟨congrArg Prod.fst this, congrArg Prod.snd this⟩

theorem largest {z : Int} (reads : l = outputs box tests target) (h : reorders box order = true)
    (e : entry (extreme true) order tests target = some z) : z ∈ l ∧ ∀ a ∈ l, a ≤ z :=
  reads ▸ of_extreme true _ z ((table (extreme true) h tests target).trans e)

theorem smallest {z : Int} (reads : l = outputs box tests target) (h : reorders box order = true)
    (e : entry (extreme false) order tests target = some z) : z ∈ l ∧ ∀ a ∈ l, z ≤ a :=
  reads ▸ of_extreme false _ z ((table (extreme false) h tests target).trans e)

theorem nonempty {n : Nat} (h : l.length = n) (hn : n ≠ 0) : l ≠ [] := by
  rintro rfl; exact hn h.symm

theorem ratio {a b : Nat} {q : Rat} (hm : m.length = b) (hl : l.length = a) (hb : b ≠ 0)
    (e : (a : Rat) / b = q) : m ≠ [] ∧ (l.length : Rat) / m.length = q :=
  ⟨nonempty hm hb, by rw [hl, hm, e]⟩

theorem mean {n : Nat} {z : Int} {q : Rat} (h : l.length = n ∧ l.sum = z) (hn : n ≠ 0)
    (e : (z : Rat) / n = q) : l ≠ [] ∧ (l.sum : Rat) / l.length = q :=
  ⟨nonempty h.1 hn, by rw [h.1, h.2, e]⟩

end

end Nietslov.Table
