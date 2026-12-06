# Expansion after release 0.1: convenience, sibling and adjacent functions

Scope plan only; no code. Crate `ricemath-finite-fields-codes` (catalog shelf row DISC-4).
Read: PLAN.md (section "Scope of release 0.1" and its cut list), spec/, the `pub use` lines of src/lib.rs,
PROVENANCE.md. SKIPPED: download of upstream sources (no download tried); the repository was used.
No reference value is typed here; fixtures come from the tools/oracle generators.

Oracle routes as in spec/: O = exact Python integers (formulas.py), X = sympy 1.14.0 (BSD-3-Clause),
S = independent search, P = property checks. Size is in rows of size m for the Rust function with spec,
oracle and fixtures; each done-bar binding (C, wasm, Go, ctypes, pyo3) adds about one row per binding
family, shared by the functions of the same row.

## Candidates

| # | Kind | Name and Rust signature sketch | Why a user wants it (source) | Source and licence | Oracle | Size | Needs |
|---|---|---|---|---|---|---|---|
| 1 | Convenience | `hamming_parity_check(r, out: &mut [u64]) -> Result<usize, Error>` | Users build their own decoders from H (textbook topic) | MacWilliams-Sloane, book; no code | O, P | 1 | none |
| 2 | Convenience | `weight_distribution_from_generator(p, k, n, g: &[u32], out: &mut [u128])` | Users hold a generator matrix, not a message map (frequent use) | MacWilliams-Sloane, book | O, S | 1 | check the 2^24 cap in `weights` |
| 3 | Convenience | `dual_weight_distribution(p, n, a: &[u128], out: &mut [u128])` | Dual spectrum in one call, from the primal (textbook topic) | MacWilliams-Sloane, book | O | 1 | none |
| 4 | Convenience | `rs_decode_counted`: `rs_decode` that also returns the number of corrected symbols | Callers log channel quality (frequent use) | in-crate | P | 1 | none |
| 5 | Convenience | `rs_encode_batch`, `bch_syndromes_batch` over a slice of messages | Block streams (frequent use) | in-crate | P | 1 | decide the output layout |
| 6 | Convenience | `min_distance_bounds(p, n, k) -> Result<(u128, u128), Error>` joining the existing bounds | One call for the bound table (frequent use) | in-crate, over `bounds` | O | 1 | none |
| 7 | Sibling | `rs_decode_erasures(p, n, k, word, erased, out)` | PLAN.md cut 4 (no erasures). Reason given: slice size. Still a cut, not a block; now small | MacWilliams-Sloane, book | O, S, P | 2 | decoder design note |
| 8 | Sibling | GF(2^m) Reed-Solomon: `rs2_encode`, `rs2_decode` over `ExtField` | PLAN.md cut 2 (the storage case, the main RS use). Reason given: needed `ext`; `ext` now exists, so it no longer holds | MacWilliams-Sloane; Lidl-Niederreiter; books | O, X, P | 2 | check `ExtField` speed at n up to 255 |
| 9 | Sibling | `golay_encode`, `golay_decode` ([23,12,7] and [24,12,8]) | PLAN.md list: Golay constructors. Reason given: scope only; still holds as a small fixed code | MacWilliams-Sloane, book | O, S, P | 1 | none |
| 10 | Sibling | `qr_code_generator`: quadratic-residue codes | PLAN.md list. tests/data/qr_codes.tsv and gen_qr_codes.py exist, so an oracle exists | MacWilliams-Sloane, book | O, S | 2 | check what the generator covers |
| 11 | Sibling | `berlekamp_factor(p, f, out)` | PLAN.md D8 list (Berlekamp matrix method). Reason given: slice size; it still holds, value is a cross-check | von zur Gathen-Gerhard, book | O, X | 2 | none |
| 12 | Sibling | `lp_bound(n, d)`: Delsarte linear-programming bound | PLAN.md list. Needs exact rational simplex; holds | MacWilliams-Sloane, book | O | 3 | exact rational arithmetic; research |
| 13 | Adjacent | `conway_polynomial(p, m)` | Common field representation across systems; PLAN.md cut 6 (data with its own terms) | Conway table data from Frank Luebeck; terms need an owner check | X | 2 | owner check of data terms |
| 14 | Adjacent | `goppa_generator`: binary Goppa codes | Code-based cryptography users. Owner if not this crate: a cryptography crate | MacWilliams-Sloane, book | O, P | 3 | research; owner choice of crate |
| 15 | Adjacent | `resultant(p, f, g)` over GF(p) | Elimination and discriminants. Owner if not this crate: the polynomial crate of D8 | von zur Gathen-Gerhard, book | O, X | 1 | none |
| 16 | Adjacent | Convolutional encoder and Viterbi decoder | Next code family. Owner if not this crate: a new stream-codes crate | Textbooks | O, P | 3 | new crate decision |
| 17 | Adjacent | LDPC parity-check construction | Next code family. Owner as for 16 | Papers | P | 3 | research; new crate decision |
| 18 | Adjacent | Karatsuba polynomial product | PLAN.md D8 list. Owner if not this crate: the crate of D1 (fast bigint) | von zur Gathen-Gerhard, book | O, X | 2 | D1 |

## Ranked list (best use to size first)

1. `golay` (#9): draft `proposed/golay.yaml`. Decide: one row or two (23 and 24).
2. `dual_weight_distribution` (#3): draft `proposed/dual_weight_distribution.yaml`. Decide: a named wrapper
   beside `macwilliams`, or only a doc example.
3. `hamming_parity_check` (#1): draft `proposed/hamming_parity_check.yaml`. Decide: row layout (one u64 per row).
4. `rs_decode_erasures` (#7): draft `proposed/rs_decode_erasures.yaml`. Decide: the bound `2e + s <= n - k`
   and the output layout.
5. `min_distance_bounds` (#6): draft `proposed/min_distance_bounds.yaml`. Decide: which bounds give lower and upper.
6. `rs2_encode` (#8): draft `proposed/rs2_encode.yaml`. Decide: field representation and the cap on n.
7. `weight_distribution_from_generator` (#2): no draft. Decide: matrix layout and the cap.
8. `berlekamp_factor` (#11): no draft. Decide: is it worth it beside Cantor-Zassenhaus.
9. Others (#4, #5, #10, #12 to #18): no draft. Each needs the decision in its needs column.
