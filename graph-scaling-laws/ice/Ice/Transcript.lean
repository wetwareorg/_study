import Ice.Commit
import Ice.Color
import Ice.Engine
/-!
# `ice-verify`: re-checking Rust ICE transcripts with the definitions the theorems are about

Lines (space-separated):
- `gate <id> <m> <q> <k> <R> <s>`, then `m` lines `edge <u> <v>`
- `round <e> <u> <v> <c₀..c₃> <r₀..r₃> <w₀..w₃> <b₀..b₃> <acc>`; the four bits are
  (lo u, hi u, lo v, hi v), each opened with its own commitment `c`, challenge `r` and pad `w`
- `verdict <acc> <rounds>`: the gate stops at the first rejected round
- `lineage <m> <q> <k> <R> <s> <ok>`: one self-construction proposal and the judge's bound verdict

Every opening is checked with `Ice.opens`, every round with `Ice.dec` and `Ice.roundOk`, every
gate description and every lineage verdict with `Ice.boundOk`. The edge count and `q` are
recomputed from the edge list. Any disagreement with the Rust verdicts is an error.
-/
namespace Ice

structure Stats where
  gates : Nat := 0
  accepted : Nat := 0
  rounds : Nat := 0
  openings : Nat := 0
  lineage : Nat := 0
  adopted : Nat := 0
deriving Repr

structure Gate where
  id : String
  d : Desc
  edges : Array (Nat × Nat) := #[]
  rounds : Nat := 0
  failed : Bool := false

def bv (n : Nat) : BitVec 64 := BitVec.ofNat 64 n

/-- opening pairs: two openings of one bit through two different edges, 2 bits per vertex -/
def openingPairs (edges : Array (Nat × Nat)) : Nat := Id.run do
  let n := edges.foldl (fun a e => max a (max e.1 e.2 + 1)) 0
  let mut deg := Array.replicate n 0
  for (u, v) in edges do
    deg := (deg.modify u (· + 1)).modify v (· + 1)
  return deg.foldl (fun a x => a + x * (x - 1)) 0

def nats (ts : List String) : Except String (List Nat) :=
  ts.mapM fun t => match t.toNat? with
    | some n => .ok n
    | none => .error s!"not a number: {t}"

def bit : Nat → Except String Bool
  | 0 => .ok false
  | 1 => .ok true
  | n => .error s!"not a bit: {n}"

def roundCheck (g : Gate) (xs : List Nat) : Except String Bool := do
  let a := xs.toArray
  if a.size != 20 then throw s!"round: {a.size} fields, want 20"
  let e := a[0]!
  if h : e < g.edges.size then
    if g.edges[e] != (a[1]!, a[2]!) then throw s!"round: edge {e} is not ({a[1]!}, {a[2]!})"
  else throw s!"round: edge index {e} ≥ m"
  for i in [3:15] do
    if a[i]! ≥ 2 ^ g.d.k then throw s!"round: field {i} is wider than k = {g.d.k}"
  let bs ← (List.range 4).mapM fun i => bit a[15 + i]!
  let acc ← bit a[19]!
  let bs := bs.toArray
  let opened := (List.range 4).all fun i => opens (bv a[3 + i]!) (bv a[7 + i]!) bs[i]! (bv a[11 + i]!)
  let ok := opened && match dec bs[0]! bs[1]!, dec bs[2]! bs[3]! with
    | some x, some y => roundOk (x, y)
    | _, _ => false
  if ok != acc then throw s!"round: Rust says {acc}, Lean says {ok}"
  return ok

def closeGate (st : Stats) (g : Gate) (acc rounds : Nat) : Except String Stats := do
  if g.edges.size != g.d.m then throw s!"gate {g.id}: {g.edges.size} edges, header says {g.d.m}"
  if openingPairs g.edges != g.d.q then throw s!"gate {g.id}: q = {openingPairs g.edges}, header says {g.d.q}"
  if !boundOk g.d then throw s!"gate {g.id}: description fails its soundness bound"
  if rounds != g.rounds then throw s!"gate {g.id}: verdict counts {rounds} rounds, transcript has {g.rounds}"
  let ok := !g.failed && g.rounds == g.d.R
  if !g.failed && g.rounds != g.d.R then throw s!"gate {g.id}: stopped after {g.rounds} of {g.d.R} rounds without a rejection"
  if (acc == 1) != ok then throw s!"gate {g.id}: Rust verdict {acc}, Lean verdict {ok}"
  return { st with gates := st.gates + 1, accepted := st.accepted + (if ok then 1 else 0) }

def step (cur : Stats × Option Gate) (line : String) : Except String (Stats × Option Gate) := do
  let (st, g) := cur
  match line.splitOn " " |>.filter (· ≠ "") with
  | [] => return cur
  | "gate" :: id :: xs =>
    if g.isSome then throw s!"gate {id}: previous gate has no verdict"
    match ← nats xs with
    | [m, q, k, R, t] =>
      if k > 64 then throw s!"gate {id}: k > 64"
      return (st, some { id, d := { m, q, k, R, s := t } })
    | _ => throw s!"gate {id}: bad header"
  | "edge" :: xs =>
    let some g := g | throw "edge outside a gate"
    match ← nats xs with
    | [u, v] => return (st, some { g with edges := g.edges.push (u, v) })
    | _ => throw "bad edge"
  | "round" :: xs =>
    let some g := g | throw "round outside a gate"
    if g.failed then throw s!"gate {g.id}: round after a rejection"
    if g.rounds ≥ g.d.R then throw s!"gate {g.id}: more than R rounds"
    let ok ← roundCheck g (← nats xs)
    return ({ st with rounds := st.rounds + 1, openings := st.openings + 4 },
      some { g with rounds := g.rounds + 1, failed := !ok })
  | "verdict" :: xs =>
    let some g := g | throw "verdict outside a gate"
    match ← nats xs with
    | [acc, r] => return (← closeGate st g acc r, none)
    | _ => throw "bad verdict"
  | "lineage" :: xs =>
    match ← nats xs with
    | [m, q, k, R, t, a] =>
      let ok := boundOk { m, q, k, R, s := t }
      if ok != (a == 1) then throw s!"lineage ({m}, {q}, {k}, {R}, {t}): Rust says {a}, Lean says {ok}"
      return ({ st with lineage := st.lineage + 1, adopted := st.adopted + (if ok then 1 else 0) }, g)
    | _ => throw "bad lineage"
  | t :: _ => throw s!"unknown line kind {t}"

def checkLines (ls : Array String) : Except String Stats := do
  let mut acc : Stats × Option Gate := ({}, none)
  for (l, i) in ls.zipIdx do
    acc ← match step acc l with
      | .ok a => pure a
      | .error e => throw s!"line {i + 1}: {e}"
  if let some g := acc.2 then throw s!"gate {g.id}: no verdict"
  return acc.1

end Ice
