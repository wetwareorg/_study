namespace AffineEdges

structure Rights where
  read : Bool
  edit : Bool

structure Cap where
  rights : Rights

def meet (old requested : Rights) : Rights :=
  ⟨old.read && requested.read, old.edit && requested.edit⟩

def permits (old narrowed : Bool) : Bool :=
  !narrowed || old

def subset (old narrowed : Rights) : Bool :=
  permits old.read narrowed.read && permits old.edit narrowed.edit

def attenuate (c : Cap) (requested : Rights) : Cap :=
  ⟨meet c.rights requested⟩

theorem bit_attenuation (old requested : Bool) :
    true = permits old (old && requested) := by
  cases old <;> cases requested <;> rfl

theorem meet_attenuation (old requested : Rights) :
    subset old (attenuate ⟨old⟩ requested).rights = true := by
  change (permits old.read (old.read && requested.read) &&
    permits old.edit (old.edit && requested.edit)) = true
  rw [← bit_attenuation old.read requested.read, ← bit_attenuation old.edit requested.edit]
  rfl

inductive Resource where
  | nonce
  | pad

structure State where
  nonceAvailable : Bool
  padAvailable : Bool

def initial : State := ⟨true, true⟩

def spend : Resource → State → Option State
  | .nonce, ⟨true, pad⟩ => some ⟨false, pad⟩
  | .pad, ⟨nonce, true⟩ => some ⟨nonce, false⟩
  | _, _ => none

theorem no_reuse (r : Resource) (before after : State)
    (accepted : spend r before = some after) : spend r after = none := by
  cases r <;> cases before with
  | mk nonce pad =>
    cases nonce <;> cases pad <;> simp [spend] at accepted <;> subst after <;> rfl

#guard ((spend .nonce initial).bind (spend .pad)).isSome
#guard ((spend .nonce initial).bind (spend .nonce)).isNone
#guard ((spend .pad initial).bind (spend .pad)).isNone

end AffineEdges

#print axioms AffineEdges.meet_attenuation
#print axioms AffineEdges.no_reuse
