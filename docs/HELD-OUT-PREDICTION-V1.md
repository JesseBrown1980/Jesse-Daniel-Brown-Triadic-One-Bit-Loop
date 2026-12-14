# Held-Out Prediction — v1

## Purpose
Test whether a shared ternary direction inferred from training transitions predicts transitions that were not used during inference.

## Protocol
1. Generate or provide a state sequence and its one-bit direction commands.
2. Split the transitions into a training prefix and a held-out suffix.
3. Pass only the training state-pairs to `infer_shared_direction`.
4. Use the inferred vector and the held-out command bits to predict each held-out next state.
5. Compare predictions with the held-out observed states exactly.

The first training transition fixes the canonical sign of the inferred vector. Therefore the held-out command bit is translated into that canonical convention: it selects the inferred direction when it matches the first training command, and its inverse otherwise.

## What this establishes
A passing test establishes exact out-of-sample consistency for the fixed-vector transition rule on the tested held-out sequence, conditional on the held-out command bits and current states being supplied.

## What it does not establish
- It does not predict the command bits.
- It does not infer unknown current states.
- It does not show that arbitrary real-world sequences obey this rule.
- It does not eliminate the information cost of transmitting or learning the shared vector.
- Synthetic held-out data generated from the same rule is a controlled test, not independent empirical evidence.

## Negative control
A held-out transition altered so it no longer follows the inferred shared direction must fail exact prediction.

## Reproduction
Run with Rust 1.81:
`cargo +1.81.0 test`
and:
`cargo +1.81.0 clippy --all-targets -- -D warnings`

The integration tests are in `tests/held_out_prediction.rs`.
