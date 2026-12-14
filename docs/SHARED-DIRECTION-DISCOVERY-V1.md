# Shared Direction Discovery — v1

## Problem
Given observed transitions (s_i,t_i) in (Z/3Z)^N, determine whether one fixed nonzero vector v explains every transition up to a single global orientation bit.

## Acceptance rule
Compute d_i = t_i - s_i mod 3. Accept iff every state coordinate is in {0,1,2}, every d_i is nonzero as a vector, and there is one nonzero v such that each d_i is either v or -v mod 3. The first observed delta is the canonical v; this fixes an arbitrary orientation convention. Return one bit per observation indicating v or -v.

## Important scope
This is a consistency test for a fixed shared direction up to sign. It does not discover a causal law from arbitrary data, prove that the vector generalizes, or establish that one bit describes arbitrary state transitions. The observed transitions must be supplied, and the vector itself costs information unless shared, learned and amortized. For N coordinates, transmitting a previously unknown vector may cost up to N log2(3) bits before compression.

## Tests
- 60D shared vector with alternating orientation.
- Reject incompatible direction vectors.
- Reject invalid trits, zero/stay transitions and empty sample sets.
- Rust 1.81, integer-only, no unsafe; CI executes tests and Clippy.

## Next
Add held-out transition prediction, noise-tolerant discovery with explicit residual cost, and comparisons against per-coordinate directions and independent trit transitions. Never silently accept approximate matches.
