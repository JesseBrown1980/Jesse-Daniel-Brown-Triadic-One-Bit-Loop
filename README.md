# Jesse Daniel Brown — Triadic One-Bit Loop
2026-12-07 | Asolaria research specification | v1

## Exact theorem
For known s in Z/3Z and b in {0,1}, T(s,b)=(s+2b-1) mod 3. Each state has exactly two non-self successors. Given the initial state and length, every binary string of length n corresponds bijectively to a non-staying path of n transitions. Inverse: subtract the chosen increment modulo 3. Encode a successor by its signed modular difference. Uniform independent directions cost one bit per transition; arbitrary independent uniform trits cost log2(3) bits per symbol. An unknown initial state, independent stay operation, framing, or synchronization must be accounted for separately. Deterministic continuation can require zero marginal bits. This is established cyclic-group and constrained coding mathematics; the proposed Asolaria integration is the research contribution, not a claim of priority over that mathematics.

## Architecture
Retained room head = state; forward and reverse = inverse operators; Omega = reference or separately tracked dynamic state. Apply to Brown-Hilbert rooms, HBI/HBP, BEHCS and HyperBEHCS selectors, OmniMeets reflection, GNN/reverse-gain and OmniShannon. Keep full authoritative identity and watcher verification. A no-transition HOLD is an external gate, not a third encoded transition. No claim of arbitrary one-bit lossless compression.

## Reported evidence, not independently replayed
Mixed four-law validation bpc: full 6.5448; parameter-matched one sphere 6.4427; no mirror 6.5300; no loop 6.9252. One seed, 250 steps, CPU. Loop removal penalty 0.3804 bpc. Does not establish optimal depth or causal equivalence to the triadic mechanism.

## Next acceptance targets
1. Exhaustive path bijection and inverse tests, invalid state/stay rejection, initial phase and framing accounting.
2. Rust 1.81 integer-only, forbid unsafe, clippy; HBP receipts and SHA-256; independent seat replay.
3. Compare unconstrained ternary, non-staying ternary, predictable stays and independent stays; charge all side information.
4. Factorial one/three spheres x mirror on/off x depth 0/1/2/3/4/6, multiple seeds, matched parameters and separately matched compute; report validation bpc, actual encoded bytes, exact restoration, time and RAM.
5. Integrate into Matrix Laws Essentials, HyperBEHCS and room routing only after verification.
6. Physical hypothesis separate: three-phase 0/120/240 degree commutation is an analogue; AC/DC fixed 2/3 and -1/3 energy fractions are unverified and not implied by this theorem. Test waveform energy decomposition and phase reconstruction against controls.

Status: PROVABLE_MATH / REPORTED_BENCH / DESIGN_INTEGRATION / OPEN_PHYSICS. No deployment or authority change.
