use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use swarm::ice::*;

fn rngs(s: u64) -> (ChaCha8Rng, ChaCha8Rng) {
    (ChaCha8Rng::seed_from_u64(s), ChaCha8Rng::seed_from_u64(s ^ 1))
}

#[test]
fn colour_bits_roundtrip() {
    for c in 0..3 {
        assert_eq!(dec(enc(c)), Some(c));
    }
    assert_eq!(dec([true, true]), None);
}

#[test]
fn commitment_opens_and_binds() {
    let (w, r) = (0xdead_beef, 0x1234_5678);
    for b in [false, true] {
        let c = commit(w, r, b);
        assert!(opens(c, r, b, w));
        // the only pad that opens c to ¬b is w ⊕ r, which needs r
        assert!(opens(c, r, !b, w ^ r));
        assert!(!opens(c, r, !b, w));
    }
}

#[test]
fn planted_lock_is_proper_and_near_key_is_not() {
    let l = Lock::planted(48, 96, 3);
    assert_eq!(l.edges.len(), 96);
    assert_eq!(l.conflicts(&l.key), 0);
    assert!(l.conflicts(&l.near_key()) >= 1);
    let d = l.degrees();
    assert_eq!(l.q(), d.iter().map(|&x| x * x.saturating_sub(1)).sum::<u64>());
}

#[test]
fn honest_and_colluding_pass_isolated_cheaters_fail() {
    let l = Lock::planted(48, 96, 4);
    let d = Desc { m: 96, q: l.q(), k: 64, r: Desc::rounds_for(96, l.q(), 64, 20).unwrap(), s: 20 };
    assert!(d.bound_ok());
    for (p, want) in [(Prover::Honest, true), (Prover::Collude, true), (Prover::Keyless, false), (Prover::Near, false), (Prover::Equivocate, false)] {
        for i in 0..5 {
            let (mut pv, mut vv) = rngs(i);
            assert_eq!(gate(&l, &d, p, true, &mut pv, &mut vv, None).0, want, "{p:?}");
        }
    }
}

#[test]
fn bound_matches_lean_examples() {
    // the `ice-verify bound` cases in ../ice/README.md
    assert!(Desc { m: 96, q: 1000, k: 64, r: 1330, s: 20 }.bound_ok());
    assert!(!Desc { m: 96, q: 1000, k: 64, r: 1300, s: 20 }.bound_ok());
    assert!(!Desc { m: 96, q: 1000, k: 4, r: 1330, s: 20 }.bound_ok());
    assert!(!Desc { m: 0, q: 0, k: 4, r: 1, s: 0 }.bound_ok());
}

#[test]
fn zk_hides_the_key_and_baseline_leaks_it() {
    let l = Lock::planted(30, 60, 5);
    let (i_zk, _, _) = leakage(&l, true, 20_000, 1);
    let (i_raw, _, _) = leakage(&l, false, 20_000, 1);
    assert!(i_zk < 0.01, "{i_zk}");
    assert!(i_raw > 1.5, "{i_raw}");
}

#[test]
fn transcript_records_every_round() {
    let l = Lock::planted(12, 20, 6);
    let d = Desc { m: 20, q: l.q(), k: 64, r: 10, s: 0 };
    let (mut pv, mut vv) = rngs(7);
    let mut t = vec![];
    let (ok, r) = gate_logged("t", &l, &d, Prover::Honest, &mut pv, &mut vv, &mut t);
    let s = String::from_utf8(t).unwrap();
    assert!(ok && r == 10);
    assert_eq!(s.lines().filter(|x| x.starts_with("round ")).count(), 10);
    assert_eq!(s.lines().filter(|x| x.starts_with("edge ")).count(), 20);
    assert_eq!(s.lines().last().unwrap(), "verdict 1 10");
}
