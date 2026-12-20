# Z3 gauge entanglement on the one-bit gauge move — v1

Date: 2026-12-20. Rust 1.81, integer only, no unsafe, no dependencies. Predictions were frozen at `4b11384` before the module existed.

## The correspondence

| Tritbit | Z₃ lattice gauge theory |
|---|---|
| state in (Z/3Z)^N | values of the N = 2L² links of an L × L torus |
| `step(s, v, bit)` with fixed nonzero v | the gauge move at one site: v puts 1 on the two links leaving it and 2 on the two arriving; one bit chooses forward or reverse; it never stays |
| `jump(s, v, a)`, a ∈ {0, 1, 2} | hold, forward, reverse |
| `Omega` endpoint | the net gauge rotation; any history with the same endpoint gives the same state |
| HOLD kept outside the one-bit code | the Gauss law averages hold + forward + reverse, so the bond includes the hold |

## What is measured (receipt `Z3-GAUGE-ENTANGLEMENT-RECEIPT.hbp`)

1. **The gauge move is a tritbit step.** At each of the 64 sites of the 8 × 8 torus, both bits move the register and invert exactly (128 checks).
   - `jump` gives three distinct views, with a = 0 the identity.
   - A 600-command stream of site moves has an `Omega` endpoint equal to direct stepping, and the reversed history reaches the same endpoint.
2. **The global hold.** Applying the same jump at every site (a = 1 or 2) changes nothing.
   - So the 64 site rotations generate only 3⁶³ distinct gauge moves. One trit of the rotation is invisible everywhere.
3. **Entanglement.** For the deconfined vacuum (the Z₃ toric code: every star and plaquette plus two Wilson loops), every region has S = (Gauss bonds cut by its boundary) − 1 trits.
   - Method: for these stabilizer states S = |A| − dim S_A trits, which is an F₃ rank computation.
4. **The hidden trit.** The Kitaev–Preskill combination of three disk sectors cancels every local term:
   - **−1 trit** in the deconfined vacuum;
   - **0** in the confined (electric) vacuum;
   - **0** in the pixel product state, which also fails the Gauss law.
   - This holds for both disk sizes tested (R = 2 and R = 3).
5. **Locality.** A disk reads no Wilson-loop content; a strip that wraps the torus reads one.
6. **Brute force.**
   - The deconfined vacuum is a uniform superposition over the gauge orbit of the all-zero register, generated with `jump`: 27 states at L = 2, 6561 at L = 3.
   - For every region, the integer Gram matrix satisfies G² = c·G exactly (flat Schmidt spectrum), and tr G / c is a power of 3 equal to 3^S.
   - All 255 regions at L = 2, and 8 regions at L = 3, agree.

## Meaning

- The Z₂ version (HEB-C, `/ent/z2`) hides exactly **one bit**. The Z₃ version hides exactly **one trit** = log₂ 3 ≈ 1.585 bits.
- The one-bit code is enough to drive the gauge moves, because they never stay. The vacuum's hidden bond also averages the hold, so its alphabet is three, and it costs a full trit.
- This is the repository's own split between one bit per non-staying move and log₂ 3 per arbitrary trit, appearing as the vacuum's global constraint.

## Scope

- Z₃ toy, in the limits of zero and infinite electric coupling.
- Intermediate couplings, SU(2) or SU(3), and the continuum mass gap are not tested. The continuum gap is OPEN.

Reproduce:

```bash
cargo +1.81.0 test
cargo +1.81.0 run --release --example z3_receipt
```
