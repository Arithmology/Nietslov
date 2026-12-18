import Std

/- A polynomial's Horner expansion gives a bounded quadratic remainder.
   This proves an ordinary difference quotient limit and controls arbitrary
   tagged partitions, including nonuniform partitions. -/
open Std Lean.Grind
namespace Nietslov
set_option maxHeartbeats 4000000
variable {K : Type} [Field K] [LE K] [LT K]
  [LawfulOrderLT K] [IsLinearOrder K] [OrderedRing K]

abbrev Within (x a : K) := -a ≤ x ∧ x ≤ a

theorem scale {x a m : K} (h : Within x a) (hm : 0 ≤ m) : Within (m * x) (m * a) := by
  have := OrderedRing.mul_le_mul_of_nonneg_left h.1 hm
  have := OrderedRing.mul_le_mul_of_nonneg_left h.2 hm
  grind

theorem times {x y a b : K} (hx : Within x a) (hy : Within y b) :
    Within (x * y) (a * b) := by
  have hb : 0 ≤ b := by grind
  have := scale hx hb
  by_cases h : 0 ≤ x
  · have := scale hy h
    grind
  · have := scale (m := -x) hy (by grind)
    grind

def Bounded (f : K → K → K) :=
  ∀ l r : K, ∃ c : K, ∀ x h : K, l ≤ x → x ≤ r → Within h 1 → Within (f x h) c

theorem constant (a : K) : Bounded (fun _ _ => a) := by
  intro l r
  by_cases h : 0 ≤ a
  · exact ⟨a, by intros; grind⟩
  · exact ⟨-a, by intros; grind⟩

theorem coord : Bounded (fun (x _ : K) => x) := by
  intro l r
  by_cases a : -l ≤ r
  · exact ⟨r, by intros; grind⟩
  · exact ⟨-l, by intros; grind⟩

omit [LT K] [LawfulOrderLT K] [IsLinearOrder K] [OrderedRing K] in
theorem step : Bounded (fun (_ h : K) => h) :=
  fun _ _ => ⟨1, fun _ _ _ _ h => h⟩

theorem Bounded.add {f g : K → K → K} (a : Bounded f) (b : Bounded g) :
    Bounded (fun x h => f x h + g x h) := by
  intro l r
  obtain ⟨u,hu⟩ := a l r
  obtain ⟨v,hv⟩ := b l r
  refine ⟨u+v, ?_⟩
  intro x h hx hy hh
  have := hu x h hx hy hh
  have := hv x h hx hy hh
  grind

theorem Bounded.mul {f g : K → K → K} (a : Bounded f) (b : Bounded g) :
    Bounded (fun x h => f x h * g x h) := by
  intro l r
  obtain ⟨u,hu⟩ := a l r
  obtain ⟨v,hv⟩ := b l r
  exact ⟨u*v, fun x h hx hy hh => times (hu x h hx hy hh) (hv x h hx hy hh)⟩

def poly : List K → K → K
| [], _ => 0
| c :: cs, x => c + x * poly cs x

def slope : List K → K → K
| [], _ => 0
| _ :: cs, x => poly cs x + x * slope cs x

def Expansion (F f : K → K) :=
  ∃ R : K → K → K, Bounded R ∧ ∀ x h, F (x+h) = F x + h * (f x + h * R x h)

theorem horner (cs : List K) :
    Bounded (fun x _ => poly cs x) ∧ Bounded (fun x _ => slope cs x) ∧
    Expansion (poly cs) (slope cs) := by
  induction cs with
  | nil =>
    exact ⟨constant 0, constant 0, fun _ _ => 0, constant 0, by intros; simp [poly,slope]; grind⟩
  | cons c cs ih =>
    obtain ⟨a,b,R,d,e⟩ := ih
    refine ⟨(constant c).add (coord.mul a), a.add (coord.mul b),
      fun x h => slope cs x + (x+h)*R x h, b.add ((coord.add step).mul d), ?_⟩
    intro x h
    simp only [poly,slope]
    rw [e x h]
    grind


theorem radius {c ε : K} (hc : 0 ≤ c) (he : 0 < ε) :
    ∃ d : K, 0 < d ∧ d ≤ 1 ∧ d * c < ε := by
  let d := ε / (1 + ε + c)
  have eq : d * (1 + ε + c) = ε := Field.div_mul_cancel (by grind)
  have hd : 0 < d := by
    apply Classical.byContradiction; intro hn
    have := OrderedRing.mul_nonneg (show 0 ≤ -d by grind) (show 0 ≤ 1 + ε + c by grind)
    grind
  have := OrderedRing.mul_nonneg (le_of_lt hd) hc
  have := OrderedRing.mul_pos hd he
  refine ⟨d,hd,?_,by grind⟩
  apply Classical.byContradiction; intro hn
  have := OrderedRing.mul_pos (show 0 < d-1 by grind) he
  grind

theorem uniform {F f : K → K} (p : Expansion F f) {l r ε : K}
    (lr : l ≤ r) (he : 0 < ε) :
    ∃ d : K, 0 < d ∧ ∀ x h, l ≤ x → x ≤ r → Within h d →
    ∃ u, -ε < u ∧ u < ε ∧ F (x+h) = F x + h * (f x + u) := by
  obtain ⟨R,b,eq⟩ := p
  obtain ⟨c,hc⟩ := b l r
  have := hc l 0 (by grind) lr (by grind)
  obtain ⟨d,hd,h1,h2⟩ := radius (c := c) (by grind) he
  refine ⟨d,hd,?_⟩
  intro x h hx hy hh
  have := times hh (hc x h hx hy (by grind))
  exact ⟨h * R x h, by grind, by grind, eq x h⟩

def Derivative (F f : K → K) :=
  ∀ x ε : K, 0 < ε → ∃ d : K, 0 < d ∧ ∀ h : K, h ≠ 0 → -d < h → h < d →
    -ε < (F (x+h) - F x) / h - f x ∧ (F (x+h) - F x) / h - f x < ε

theorem derivative {F f : K → K} (p : Expansion F f) : Derivative F f := by
  intro x ε he
  obtain ⟨d,hd,e⟩ := uniform p (show x ≤ x by grind) he
  refine ⟨d,hd,?_⟩
  intro h hn hl hr
  obtain ⟨u,hl',hr',eq⟩ := e x h (by grind) (by grind) (by grind)
  have t : (F (x+h) - F x) / h - f x = u := by
    rw [Field.div_eq_mul_inv,eq]
    have := Field.mul_inv_cancel hn
    grind
  rw [t]
  exact ⟨hl',hr'⟩


-- A tagged sum covering [x,b], with every subinterval of length at most d.
inductive Mesh (f : K → K) (d b : K) : K → K → Prop
| stop : Mesh f d b b 0
| next {x t y s : K} : x ≤ t → t ≤ y → y ≤ b → y-x ≤ d →
    Mesh f d b y s → Mesh f d b x ((y-x) * f t + s)

def Integrates (f : K → K) (a b v : K) :=
  ∀ ε : K, 0 < ε → ∃ d : K, 0 < d ∧ ∀ s, Mesh f d b a s → -ε < s-v ∧ s-v < ε

def Oriented (f : K → K) (a b v : K) :=
  (a ≤ b ∧ Integrates f a b v) ∨ (b < a ∧ Integrates f b a (-v))

theorem integral {F f : K → K} (p : Expansion F f) {a b : K} (ab : a ≤ b) :
    Integrates f a b (F b - F a) := by
  intro ε he
  obtain ⟨e,he',_,bound⟩ := radius (show 0 ≤ b-a by grind) he
  obtain ⟨d,hd,h⟩ := uniform p ab he'
  have error : ∀ x s, Mesh f d b x s → a ≤ x → Within (s - (F b - F x)) ((b-x)*e) := by
    intro x s part
    induction part with
    | stop => intro; grind
    | @next x t y s xt ty yb width _ ih =>
      intro ax
      have tail := ih (by grind)
      obtain ⟨u,hu,hu',eu⟩ := h t (x-t) (by grind) (by grind) (by grind)
      obtain ⟨v,hv,hv',ev⟩ := h t (y-t) (by grind) (by grind) (by grind)
      rw [show t + (x-t) = x by grind] at eu
      rw [show t + (y-t) = y by grind] at ev
      have := scale (show Within u e by grind) (show 0 ≤ t-x by grind)
      have := scale (show Within v e by grind) (show 0 ≤ y-t by grind)
      grind
  refine ⟨d,hd,?_⟩
  intro s part
  have := error a s part (by grind)
  grind

end Nietslov
open Nietslov
