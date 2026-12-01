/-!
# BGKW two-prover bit commitment (note §10)

Provers P₁ and P₂ share a uniform pad `w : BitVec k` and cannot talk after the protocol starts.
To commit to a bit `b`, the verifier sends a uniform challenge `r` to P₁ only, and P₁ answers
`c = w ⊕ (b · r)`. To open, P₂ (who never sees `r`) sends `(b, w)`; the verifier accepts iff
`c = w ⊕ (b · r)`. No hash, no one-way function: hiding comes from the pad, binding from the
isolation of P₂ from `r` (Ben-Or–Goldwasser–Kilian–Wigderson 1988).
-/
namespace Ice

/-- `b · r` in GF(2)ᵏ -/
def mask (r : BitVec k) (b : Bool) : BitVec k := if b then r else 0#k

def commit (w r : BitVec k) (b : Bool) : BitVec k := w ^^^ mask r b

/-- the verifier's opening check -/
def opens (c r : BitVec k) (b : Bool) (w : BitVec k) : Bool := c == commit w r b

theorem opens_commit (w r : BitVec k) (b : Bool) : opens (commit w r b) r b w = true := by
  simp [opens]

/-- the pad shift that carries a commitment to `b` onto a commitment to `b'` -/
def shift (r : BitVec k) (b b' : Bool) (w : BitVec k) : BitVec k := w ^^^ mask r b ^^^ mask r b'

theorem shift_invol (r : BitVec k) (b b' : Bool) (w : BitVec k) : shift r b' b (shift r b b' w) = w := by
  simp only [shift, BitVec.xor_assoc]
  cases b <;> cases b' <;> simp [mask]

/-- **Perfect hiding.** For every challenge `r`, `shift` is a bijection on pads (an involution)
that turns each commitment to `b` into the same commitment to `b'`. So under a uniform pad the
commitment has the same law whatever bit is committed: P₁'s message carries no information. -/
theorem perfect_hiding (w r : BitVec k) (b b' : Bool) : commit (shift r b b' w) r b' = commit w r b := by
  simp only [commit, shift, BitVec.xor_assoc]
  cases b <;> cases b' <;> simp [mask]

/-- **Binding.** If one commitment opens both to `b` (pad `w`) and to `!b` (pad `w'`), the
challenge is `w ⊕ w'`. P₂ chooses `(w, w')` without seeing `r`, so for each of its choices at
most one of the 2ᵏ challenges lets it equivocate: success probability ≤ 2⁻ᵏ. -/
theorem binding {c r w w' : BitVec k} {b : Bool}
    (h₁ : opens c r b w = true) (h₂ : opens c r (!b) w' = true) : r = w ^^^ w' := by
  simp only [opens, beq_iff_eq, commit] at h₁ h₂
  have h := h₁.symm.trans h₂
  have cancel : ∀ x y z : BitVec k, x ^^^ y = z → y = x ^^^ z := fun x y z e => by
    rw [← e, ← BitVec.xor_assoc, BitVec.xor_self, BitVec.zero_xor]
  cases b
  · simp [mask] at h
    exact cancel w' r w h.symm |>.trans (BitVec.xor_comm _ _)
  · simp [mask] at h
    exact cancel w r w' h

theorem binding_unique {c₁ c₂ r₁ r₂ w w' : BitVec k} {b₁ b₂ : Bool}
    (h₁ : opens c₁ r₁ b₁ w = true) (h₁' : opens c₁ r₁ (!b₁) w' = true)
    (h₂ : opens c₂ r₂ b₂ w = true) (h₂' : opens c₂ r₂ (!b₂) w' = true) : r₁ = r₂ := by
  rw [binding h₁ h₁', binding h₂ h₂']

/-- **Collusion breaks binding.** If P₂ learns `r` (the provers communicate), it can open
every commitment to either bit. This is the whole security assumption of the regime. -/
theorem collusion (w r : BitVec k) (b : Bool) : opens (commit w r b) r (!b) (w ^^^ r) = true := by
  simp only [opens, commit, beq_iff_eq]
  cases b <;> simp [mask, BitVec.xor_assoc]

end Ice
