structure Mat3 (K : Type) where
  a : K
  b : K
  c : K
  d : K
  e : K
  f : K
  g : K
  h : K
  i : K

variable {K : Type} [Lean.Grind.Field K] [Lean.Grind.IsCharP K 0]

def tr (m : Mat3 K) := m.a + m.e + m.i
def det (m : Mat3 K) :=
  m.a*(m.e*m.i-m.f*m.h) - m.b*(m.d*m.i-m.f*m.g) + m.c*(m.d*m.h-m.e*m.g)
def mm (m x : Mat3 K) : Mat3 K :=
  ⟨m.a*x.a+m.b*x.d+m.c*x.g, m.a*x.b+m.b*x.e+m.c*x.h, m.a*x.c+m.b*x.f+m.c*x.i,
   m.d*x.a+m.e*x.d+m.f*x.g, m.d*x.b+m.e*x.e+m.f*x.h, m.d*x.c+m.e*x.f+m.f*x.i,
   m.g*x.a+m.h*x.d+m.i*x.g, m.g*x.b+m.h*x.e+m.i*x.h, m.g*x.c+m.h*x.f+m.i*x.i⟩
def mp (m : Mat3 K) : Nat → Mat3 K
  | 0 => ⟨1,0,0,0,1,0,0,0,1⟩
  | n+1 => mm m (mp m n)

theorem step (m x : Mat3 K) :
    tr (mm m (mm m (mm m x))) = tr m * tr (mm m (mm m x))
    - (tr m ^ 2 - tr (mm m m)) / 2 * tr (mm m x) + det m * tr x := by
  simp only [tr, mm, det]
  grind (ringSteps := 500000)

theorem recurrence (m : Mat3 K) (n : Nat) :
    tr (mp m (n+3)) = tr m * tr (mp m (n+2))
    - (tr m ^ 2 - tr (mm m m)) / 2 * tr (mp m (n+1)) + det m * tr (mp m n) :=
  step m (mp m n)
