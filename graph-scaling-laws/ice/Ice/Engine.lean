/-!
# The self-constructing gate engine (note §10)

A von Neumann engine keeps its own description `d` (the "tape"), builds the ICE gate it
describes (the "constructor"), and copies a description into each successor (the "copier").
A generator may propose any successor description; the controller adopts it only if the exact
soundness bound below holds, so every gate the engine ever builds meets its target.

`d.m` lock edges, `d.q` opening pairs (2·Σᵤ C(deg u, 2): pairs of edges whose openings share a
committed bit), `d.k` commitment width, `d.R` rounds, target soundness error `2^-d.s`.

Per-round bound (not formalised here; it composes `Ice.binding` and `Ice.sound`). Fix the
provers' shared randomness. P₂'s openings depend only on the queried edge, not on `r`, so two
openings of one committed bit to different values both verify only if `r` equals one fixed
value (`Ice.binding`); a union bound over the `q` pairs gives probability ≤ q·2⁻ᵏ. Outside that
event every committed bit has at most one value that opens, which defines a colouring χ. If χ is
not proper, some edge rejects (`Ice.sound`), so a round passes with probability at most
`(m − 1)/m + q·2⁻ᵏ`. Rounds use fresh pads and the bound holds given any history, so `R`
rounds pass with probability at most its `R`-th power.
-/
namespace Ice

structure Desc where
  m : Nat
  q : Nat
  k : Nat
  R : Nat
  s : Nat
deriving Repr, DecidableEq

/-- numerator and denominator of the per-round pass bound `(m − 1)/m + q/2ᵏ` -/
def Desc.num (d : Desc) : Nat := (d.m - 1) * 2 ^ d.k + d.q * d.m
def Desc.den (d : Desc) : Nat := d.m * 2 ^ d.k

/-- the round is informative (`num < den`) and `(num/den)^R ≤ 2^-s`, in exact arithmetic -/
def boundOk (d : Desc) : Bool :=
  1 ≤ d.m && d.num < d.den && d.num ^ d.R * 2 ^ d.s ≤ d.den ^ d.R

def adopt (cur nxt : Desc) : Desc := if boundOk nxt then nxt else cur

/-- whatever the proposals, the engine's description stays within its bound -/
theorem adopt_ok : ∀ (ps : List Desc) (d : Desc), boundOk d = true → boundOk (ps.foldl adopt d) = true
  | [], _, h => h
  | p :: ps, d, h => by
    simp only [List.foldl]
    apply adopt_ok ps
    unfold adopt
    split
    · assumption
    · exact h

theorem pow_step {a b t R : Nat} (hab : a ≤ b) (h : a ^ R * t ≤ b ^ R) : a ^ (R + 1) * t ≤ b ^ (R + 1) := by
  rw [Nat.pow_succ, Nat.pow_succ, Nat.mul_right_comm]
  exact Nat.le_trans (Nat.mul_le_mul_right _ h) (Nat.mul_le_mul_left _ hab)

/-- one more round never breaks the bound -/
theorem boundOk_succ (d : Desc) (h : boundOk d = true) : boundOk { d with R := d.R + 1 } = true := by
  simp only [boundOk, Bool.and_eq_true, decide_eq_true_eq] at h ⊢
  obtain ⟨⟨hm, hlt⟩, hb⟩ := h
  exact ⟨⟨hm, hlt⟩, pow_step (Nat.le_of_lt hlt) hb⟩

end Ice
