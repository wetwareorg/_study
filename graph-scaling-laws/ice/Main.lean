import Ice

/-- `ice-verify <file>...` re-checks transcripts; `ice-verify bound m q k R s` prints 1 iff
`Ice.boundOk` holds (the self-construction judge the Rust engine calls). -/
def main (args : List String) : IO UInt32 := do
  match args with
  | ["bound", m, q, k, R, s] =>
    match Ice.nats [m, q, k, R, s] with
    | .ok [m, q, k, R, s] =>
      IO.println (if Ice.boundOk { m, q, k, R, s } then "1" else "0")
      return 0
    | _ => IO.eprintln "bound: want five naturals"; return 2
  | [] => IO.eprintln "usage: ice-verify <transcript>... | ice-verify bound m q k R s"; return 2
  | files =>
    let mut bad := 0
    for f in files do
      match Ice.checkLines (← IO.FS.lines f) with
      | .ok st =>
        IO.println s!"{f}: ok, {st.gates} gates ({st.accepted} accepted), {st.rounds} rounds, {st.openings} openings, {st.lineage} lineage proposals ({st.adopted} meet the bound)"
      | .error e =>
        IO.eprintln s!"{f}: {e}"
        bad := bad + 1
    return if bad == 0 then 0 else 1
