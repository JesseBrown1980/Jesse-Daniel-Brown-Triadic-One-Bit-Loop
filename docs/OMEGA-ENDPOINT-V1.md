# Omega endpoint checkpoint v1

For fixed additive translations in F3^N, a signed command contributes v or -v. The endpoint displacement is the sum modulo 3. Independent segments compose by addition, and reverse displacement negates each coordinate. Command counts add with checked overflow; reversing a segment preserves its count, so displacement plus count is a monoid, not a group. Inverse refers only to state action.

For N=60, 12 groups of five trits fit in 12 bytes (3^5=243), with 8 additional bytes for a u64 count, before authentication and framing. This is a proposed serialization, not the current in-memory layout. It stores an endpoint action, not the command history. Arbitrary state-dependent maps need separate composition proofs. Source room integration requires an authenticated mapping into F3^60 and original transition comparisons.

Native direction collective run 49312780396 passed. Omega module adds a synthetic 4096-command comparison and inverse, invalid input, overflow and history collision controls. Omega CI pending. No original room source replay or standalone compression claim.
