/-!
# Critics and their self-constructed successors (note §10)

`better s' s` is the utility order of §9 (Pareto on gap and tr(L⁺)/n, abstracted to any strict
order). A critic is sound if it accepts only rewrites that are better. A von Neumann engine may
construct a successor critic from a new description, and adopts it only together with a proof
that the successor accepts nothing its parent refuses. Every critic in such a lineage is sound,
so the §9 measurement "0 harmful accepts" becomes a theorem for the whole lineage.
-/
namespace Ice

structure Critic (S : Type) where
  accept : S → S → Bool

def Sound (better : S → S → Prop) (C : Critic S) : Prop := ∀ s s', C.accept s s' = true → better s' s

/-- a successor that refines its parent: it accepts a subset of what the parent accepts -/
structure Successor (C : Critic S) where
  next : Critic S
  refines : ∀ s s', next.accept s s' = true → C.accept s s' = true

theorem Successor.sound {better : S → S → Prop} {C : Critic S} (σ : Successor C) (h : Sound better C) :
    Sound better σ.next := fun s s' a => h s s' (σ.refines s s' a)

/-- a lineage from root `R`: a chain of proof-carrying successors -/
inductive Lineage (R : Critic S) : Critic S → Type
  | root : Lineage R R
  | step {C : Critic S} (l : Lineage R C) (σ : Successor C) : Lineage R σ.next

/-- every critic reachable from a sound root by proof-carrying successors is sound -/
theorem Lineage.sound {better : S → S → Prop} {R : Critic S} (hR : Sound better R) :
    ∀ {C : Critic S}, Lineage R C → Sound better C
  | _, .root => hR
  | _, .step l σ => σ.sound (l.sound hR)

/-- runs of accepted rewrites from `s` to `t` -/
inductive Accepted (C : Critic S) : S → S → Prop
  | one {s t} : C.accept s t = true → Accepted C s t
  | step {s t u} : Accepted C s t → C.accept t u = true → Accepted C s u

/-- along any accepted run of a sound critic the end state is better than the start -/
theorem Accepted.better {better : S → S → Prop} {C : Critic S} (hC : Sound better C)
    (trans : ∀ a b c, better b a → better c b → better c a) {s t : S} (r : Accepted C s t) : better t s := by
  induction r with
  | one a => exact hC _ _ a
  | step _ a ih => exact trans _ _ _ ih (hC _ _ a)

end Ice
