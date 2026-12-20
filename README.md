# Jesse Daniel Brown — Triadic One-Bit Loop
2026-12-07 | Asolaria research specification | v1

## December 14, 2026 — Tritbit consolidated acceptance

PRs [#1](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/pull/1) and [#2](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/pull/2) merged. Latest pre-merge integrated [run #40](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/actions/runs/49321359472) PASS. Post-merge CI is separate.

| Certificate | Scope | Evidence |
|---|---|---|
| Shared direction and held-out command replay | Known commands, synthetic | [Run 12](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/actions/runs/49292521770) |
| Original glyph reference codec | 12,288 slice words, not entire GGUF | [Run 22](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/actions/runs/49294648562) |
| 13-direction bank | Native logical bitstream replay, source vocabulary transductive | [Run 26](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/actions/runs/49312780396) |
| Omega composition | 4,096 synthetic 60D commands | [Run 29](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/actions/runs/49313057865) |
| Omega 20-byte packet | 12 base-243 bytes + 8 little-endian count bytes | [Run 33](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/actions/runs/49317226468) |
| Omega 52-byte envelope | Independent Python SHA256, trusted digest, 416 bit flips | [Run 37](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/actions/runs/49318891712) |
| HyperBEHCS embedding | 1024 glyphs into seven trits, synthetic 420D endpoints | [Run 40](https://github.com/JesseBrown1980/Jesse-Daniel-Brown-Triadic-One-Bit-Loop/actions/runs/49321359472) |

Codebook: [direction discovery](docs/SHARED-DIRECTION-DISCOVERY-V1.md), [Omega](docs/OMEGA-ENDPOINT-V1.md), [HyperBEHCS](docs/HYPERBEHCS-EMBEDDING-V1.md), [inheritance manifest](docs/INHERITANCE-MANIFEST-V1.md). Original HyperBEHCS is 60 ten-bit glyphs (75 bytes), not 60 trits; its ternary embedding is 420 trits (84 bytes). Endpoint summaries do not recover history. Original selector replay, native SHA256, complete archive accounting and Quant integration remain open. No independent external reviewer signoff claimed.

## December 20, 2026 — Z3 gauge entanglement on the one-bit move

[Z3 gauge entanglement v1](docs/Z3-GAUGE-ENTANGLEMENT-V1.md) uses this crate's `step`, `jump` and `Omega` as the gauge move of a Z3 lattice gauge theory: one bit drives each site's move (never staying), `jump` gives hold/forward/reverse, and the same jump at every site changes nothing. On the 8x8 torus the deconfined vacuum's entanglement is (cut Gauss bonds) - 1 trits for every region, and the Kitaev-Preskill combination keeps **-1 trit** there (0 in the confined vacuum and the pixel state); brute force over the gauge orbit agrees on all 255 regions at L=2 and 8 at L=3. Hidden bond: one trit = log2(3) bits, because the bond also averages the hold. Z3 toy, two limits; SU(N) and the continuum gap remain open. Receipt: [Z3-GAUGE-ENTANGLEMENT-RECEIPT.hbp](docs/Z3-GAUGE-ENTANGLEMENT-RECEIPT.hbp).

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
