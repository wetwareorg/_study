/-!
# One round of the zero-knowledge 3-colouring proof (note §10)

The lock is a graph `edges`; the key is a proper 3-colouring `col`. Each round the provers commit
to `π ∘ col` for a fresh uniform permutation `π` of the three colours, the verifier picks a
uniform edge `(u, v)` and the provers open the two endpoint colours. The verifier accepts the
round iff the opened colours differ (Goldreich–Micali–Wigderson 1991, with BGKW commitments in
the two-prover form). Commitment binding is `Ice.binding`; this file is the colouring part.
-/
namespace Ice

abbrev Color := Fin 3
/-- a permutation of the three colours, as the images of 0, 1, 2 -/
abbrev Perm3 := Color × Color × Color

def ap (p : Perm3) (i : Color) : Color :=
  if i.val = 0 then p.1 else if i.val = 1 then p.2.1 else p.2.2

def perms : List Perm3 := [(0, 1, 2), (0, 2, 1), (1, 0, 2), (1, 2, 0), (2, 0, 1), (2, 1, 0)]

theorem perms_length : perms.length = 6 := rfl

theorem perm_inj : ∀ p ∈ perms, ∀ a b : Color, ap p a = ap p b → a = b := by decide

/-- every ordered pair of distinct colours is hit by exactly one permutation -/
theorem perm_transitive : ∀ a b x y : Color, a ≠ b → x ≠ y →
    (perms.filter (fun p => ap p a == x && ap p b == y)).length = 1 := by decide

def Proper (edges : List (Nat × Nat)) (col : Nat → Color) : Prop := ∀ e ∈ edges, col e.1 ≠ col e.2

/-- what an honest prover opens on edge `e` under permutation `p` -/
def reveal (col : Nat → Color) (p : Perm3) (e : Nat × Nat) : Color × Color := (ap p (col e.1), ap p (col e.2))

/-- the verifier's round check on the opened colours -/
def roundOk (o : Color × Color) : Bool := o.1 != o.2

/-- **Completeness.** With a proper colouring, every round passes for every edge and permutation. -/
theorem complete {edges : List (Nat × Nat)} {col : Nat → Color} (h : Proper edges col) :
    ∀ e ∈ edges, ∀ p ∈ perms, roundOk (reveal col p e) = true := by
  intro e he p hp
  simp only [roundOk, reveal, bne_iff_ne, ne_eq]
  exact fun hc => h e he (perm_inj p hp _ _ hc)

/-- **Soundness of one round.** If the colouring the provers are bound to is not proper, some edge
rejects under every permutation. With a uniform edge the round rejects with probability
≥ 1/|E|; with ℓ bad edges, ≥ ℓ/|E|. -/
theorem sound {edges : List (Nat × Nat)} {col : Nat → Color} (h : ¬ Proper edges col) :
    ∃ e ∈ edges, ∀ p : Perm3, roundOk (reveal col p e) = false := by
  apply Classical.byContradiction
  intro hn
  apply h
  intro e he hc
  exact hn ⟨e, he, fun p => by simp [roundOk, reveal, hc]⟩

/-- **Perfect zero knowledge of the opened pair.** On any edge of a proper colouring, each ordered
pair of distinct colours is opened by exactly one of the six permutations. So the opened pair is
uniform on the six distinct pairs whatever the key is, and the simulator that draws a uniform
distinct pair (with fresh pads, `Ice.perfect_hiding`) has exactly the verifier's view. -/
theorem zero_knowledge {edges : List (Nat × Nat)} {col : Nat → Color} (h : Proper edges col)
    {e : Nat × Nat} (he : e ∈ edges) (x y : Color) (hxy : x ≠ y) :
    (perms.filter (fun p => reveal col p e == (x, y))).length = 1 := by
  have := perm_transitive (col e.1) (col e.2) x y (h e he) hxy
  simp only [reveal]
  rw [← this]
  congr 1

/-- two committed bits per colour: (lo, hi); (true, true) is not a colour -/
def enc (c : Color) : Bool × Bool := (c.val % 2 == 1, c.val / 2 == 1)

def dec : Bool → Bool → Option Color
  | false, false => some 0
  | true, false => some 1
  | false, true => some 2
  | true, true => none

theorem dec_enc : ∀ c : Color, dec (enc c).1 (enc c).2 = some c := by decide

end Ice
