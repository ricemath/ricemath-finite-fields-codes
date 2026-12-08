# Release 0.1 verification report

Audit date 2026-12-08 (recheck 2, after the fix rows SVERIF-FIX-R2-1 and SVERIF-FIX-R2-2). Grade A: no finding
is open. No implementation defect has been found. This row did not change src/. A SKIPPED check is not a pass.

## Recheck 2 (2026-12-08)

Base of this row: commit 86fe5710, the merge of a0ae0e86 (the dev-001 merge of both fix rows) into the earlier
recheck-2 head 07fba0a4 (base 78f1b2e5). `git diff --stat 07fba0a4 86fe5710` is empty, so the merge changed no
file that this check reads. The heads of both fix rows are ancestors of this base:
`git merge-base --is-ancestor 6590b41f HEAD` exits 0 (SVERIF-FIX-R2-1-PLAN-SCOPE-PROSE), and
`git merge-base --is-ancestor c0fb7e24 HEAD` exits 0 (SVERIF-FIX-R2-2-BINDING-FIELD-EXT-REPLAY).

Command: `cargo test --offline --test sverif`. Result on 86fe5710: 11 passed, 0 failed, 0 ignored (0.21 s).
`cargo test --offline --test bounds`: 6 passed. No test in tests/sverif.rs has `#[ignore]`.

| Finding | Grade | Status 2026-12-08 (recheck 2) | Evidence |
|---|---|---|---|
| F3: stale scope prose (D6.5) | - | closed (yes) | The fix row SVERIF-FIX-R2-1 removed the `#[ignore]` of tests/sverif.rs::f3_plan_scope_prose_matches_tree, and the test passes. PLAN.md cut 4 now says `no list decoding. Erasure decoding is present in the tree: src/rs_decode.rs::rs_decode_erasures`, and cut 7 names erasure decoding, the C ABI (`capi/`) and the Python binding as present in the tree. |
| Per-binding inventory (SKIPPED in recheck 0) | - | checked (yes) | tests/sverif.rs::per_binding_inventory_covers_every_spec_function, ::report_names_each_function_that_is_not_exposed and ::wasm_replay_covers_every_numbered_function pass (row SVERIF-FIX-R2-2). |
| F1, F1 exemption, F2, F4 | - | closed (unchanged) | Their tests pass in the run above; see recheck 1. |

Gate: `bash tools/gate.sh` with a run-local `XDG_CACHE_HOME` exited 0, last line `GATE GREEN`. With `TMPDIR` set to a
folder inside the checkout (target/sverif-tmp), the gate exits 1 at the Octave step: matlab/tests/test_pkg.m stops
with `Output directory must be outside the checkout` (test_pkg.m 1 of 2 blocks passed). This is a deliberate check
of the test, not a code defect and not a recurrence of F4, so the gate was run with the default TMPDIR.

SKIPPED statements, tried again in recheck 2:
- mpmath: `python3 -I -c 'import mpmath'` succeeds (mpmath 1.3.0). No SKIPPED statement depends on a numeric
  oracle, so mpmath and tools/oracle/ do not change any of them.
- Still SKIPPED, with the same reasons as recheck 1: wasm named-member parity beyond isPrime, polyAdd and
  bchGenerator (needs a row that may change wasm/tests/); the 815 unregistered XLL rows (needs a row that may
  change the XLL layer); the error-metadata comparison for each core `Error` variant in each binding other than
  C (same reason); the item-by-item rustdoc audit and D2.x to D5.x, D1.20, D6.1, D6.2, D6.4, D7.4 (the fresh
  points are value evidence for each function, not a proof of each clause). These are stated coverage limits
  (D1.19), not findings: no check found a wrong value or a wrong statement. They do not lower the grade.

## Recheck 1 (2026-12-08)

Base of this row: commit df5130bf, the merge of dev-001 (commit 93b6c931) into this row. The merged heads of both
fix rows are ancestors of this base: `git merge-base --is-ancestor 2c62b0e1 HEAD` exits 0 (SVERIF-FIX-1), and
afcb863c is in the history (SVERIF-FIX-2).

Command: `cargo test --offline --test sverif`. Result: 7 passed, 0 failed, 1 ignored (0.28 s). The ignored test is
tests/sverif.rs::f3_plan_scope_prose_matches_tree of the open finding F3. `cargo test --offline --test bounds`:
6 passed.

| Finding | Grade | Status 2026-12-08 | Evidence |
|---|---|---|---|
| F1: fresh points missing for 14 functions | - | closed (yes) | tests/sverif.rs::every_spec_function_has_three_to_six_fresh_points and ::fresh_points_match_exactly pass: 80 of 81 spec functions have 3 to 6 oracle points, compared as exact text. |
| F1 exemption: `bch::qr_generators` | - | closed (unavailable source, stated) | The oracle accepts only the six committed lengths. The test asserts no fresh row and at least 3 committed value rows. |
| F4: gate failed at Octave shutdown (D7.7) | - | closed (yes) | The gate of this row exited 0 with last line `GATE GREEN`, as on 2026-12-07. No root cause is known, so the fault can occur again on another host. |
| F2: guarded bounds-order check (D4.16, D7.5) | - | closed (yes) | The #[ignore] of tests/sverif.rs::f2_bounds_grid_has_no_guard is removed and the test passes: tests/bounds.rs (from SVERIF-FIX-1, commit 2c62b0e1) has no `if gv <= ham && ham <= sing`. tests/bounds.rs passes (6 tests), and tests/sverif.rs::bounds_order_has_a_real_counterexample passes (q=2, n=4, d=4: Hamming 3 > Singleton 2, each equal to its exact formula). |
| F3: stale scope prose (D6.5) | B | open (no) | tests/sverif.rs::f3_plan_scope_prose_matches_tree is ignored and fails: PLAN.md cut 4 says `no list decoding, no erasures`, and src/rs_decode.rs has `fn rs_decode_erasures`. PLAN.md is outside the scope of this row. |

### SKIPPED statements, tried again

- mpmath: `python3 -I -c 'import mpmath'` now succeeds (mpmath 1.3.0). No SKIPPED statement depends on mpmath. The
  statements below need binding or prose evidence, not a numeric oracle.
- Per-binding inventory against the 81 spec functions: checked (row SVERIF-FIX-R2-2). The test
  tests/sverif.rs::per_binding_inventory_covers_every_spec_function reads the call table of each binding
  (capi/src/lib.rs `rm_finitefieldscodes_*` exports, the TABLE of wasm/js/finite-fields-codes.js, the CALLS
  string of python/pyrmathfinitefieldscodes/_types.py) and requires each spec function to be exposed (plain or
  prefixed name, for example `pow` or `field_pow`) or named as not exposed, never both. Result: capi, wasm and
  python each expose 57 of the 81 functions, the same 57. capi/tests/replay.rs and python/tests/test_replay.py
  name each of the 57; wasm/tests/replay.mjs replays every function number 0 to 56
  (::wasm_replay_covers_every_numbered_function). The earlier word-search counts (wasm 70, capi 68, python 68)
  were too high: bare names such as `add`, `new` and `order` matched other words.
- Not exposed in capi, wasm or python (24 functions, all methods of `Fp` or `ExtField`; the bindings take the
  prime as the parameter `field`/`p` and call `Fp::new` inside, but give no field or ext method its own export):
  `field::new`, `field::modulus`, `field::reduce`, `field::add`, `field::sub`, `field::neg`, `field::mul`,
  `field::pow`, `field::inv`, `field::div`, `field::order`, `field::primitive_root`, `ext::new`, `ext::degree`,
  `ext::add`, `ext::sub`, `ext::mul`, `ext::inv`, `ext::pow`, `ext::frobenius`, `ext::trace`, `ext::norm`,
  `ext::min_poly`, `ext::order`. `field::is_prime` is exposed as `is_prime` and replayed in all three. So no
  field or ext function other than `is_prime` has a binding replay; the core tests and the fresh points
  (::fresh_points_match_exactly) are their value evidence.
- Wasm named-member parity beyond isPrime, polyAdd and bchGenerator: SKIPPED (needs a row that may change
  wasm/tests/).
- The 815 unregistered XLL rows: SKIPPED (needs a row that may change the XLL layer).
- Error-metadata comparison for each core `Error` variant in each binding other than C: SKIPPED (same reason).
- Item-by-item rustdoc audit; D2.x to D5.x, D1.20, D6.1, D6.2, D6.4, D7.4: SKIPPED. The fresh points are value
  evidence for each function, not a proof of each clause.

## Record of 2026-12-07 (before the fix rows)

| Finding | Status 2026-12-07 | Evidence |
|---|---|---|
| F4: gate failed at Octave shutdown (D7.7) | resolved in this environment | `bash tools/gate.sh` on the base of this row exited 0. Its last line was `GATE GREEN`. The gate runs the MATLAB/Octave step (tools/gate.sh lines 402-407) before the XLL step, which printed `XLL replay: 2950 rows, 2135 replayed, 815 unregistered, 0 differences`. The gate was not changed. The earlier `error: ignoring const execution_exception&` at Octave exit did not occur again. This row found no root cause, so the fault can occur again on another host. |
| F1: fresh points missing for 14 functions | resolved, with one stated exemption | tools/sverif/fresh_points.py now generates 471 points for 80 of the 81 spec functions (`generated 471 fresh points for 80 functions`). tests/sverif.rs::every_spec_function_has_three_to_six_fresh_points reads spec/*.yaml (81 functions) and requires 3 to 6 points for each function. tests/sverif.rs::fresh_points_match_exactly compares each point with the Rust result as exact text. All 6 sverif tests pass (0.11 s). |
| F1 exemption: `bch::qr_generators` | unavailable source, stated | The oracle `tools/oracle/gen_qr_codes.py::qr` accepts n = 7, 17, 23, 31, 41, 47 and raises `ValueError` for 71 and 73. All six lengths are already committed in tests/data/qr_codes.tsv, so no fresh input exists. The test asserts that there is no fresh row and at least 3 committed value rows. |
| F2: bounds order (D4.16, D7.5) | no (unchanged; row SVERIF-FIX-1) | tests/sverif.rs::bounds_order_has_a_real_counterexample: for q=2, n=4, d=4, Hamming = 3 and Singleton = 2. The universal ordering statement is false. This row did not change src/. |
| F3: stale scope prose (D6.5) | open; needs an authorized documentation row | PLAN.md cut 7 says Python/C come later, and cut 4 says no erasures. The base has python/, capi/ and `rs_decode::rs_decode_erasures`. PLAN.md is not in the scope of this row, so the prose is not changed. See docs/sverif/followups.md. |

## How the fresh points are made (no handwritten reference value)

- Perturbed fixture inputs go to tools/oracle/formulas.py, gen_ext_minpoly.py and gen_qr_codes.py (route O). This method gives the 67 functions of the 2026-12-06 report.
- For the 13 functions that perturbation missed, inputs are enumerated and the outputs are computed as follows:
  `bch::bch_generator`, `bch::bch_dimension`, `reed_solomon::rs_generator` and `factor::equal_degree_factorization`
  use formulas.py. `weights::macwilliams` uses formulas.py on fresh weight distributions. `field::modulus` and
  `field::reduce` use `formulas.field_new` and `a mod p`. `ext::degree` uses `formulas.ext_new`.
  `irreducible::count_irreducible` and `irreducible::count_primitive` use `gen_poly_counts.rows` (necklace formula
  and brute enumeration). `reed_muller::rm1_decode_ml` and `reed_muller::rm1_decode_soft` use `gen_rm1_ml.row`
  (transform and exhaustive search must agree). `rs_decode::rs_decode_erasures` uses `gen_rs_erasures.row` (decoder
  compared with brute force).
- Each fresh input is excluded if it occurs in tests/fixtures/values.tsv or tests/data/*.tsv.
- Generator header: mpmath 1.3.0 and sympy 1.14.0 are now installed. The generator only records their versions and does not call them. Upstream source-code reading is still refused (`--upstream-src`, PROVENANCE.md).

## Bindings and error variants: what is covered and what is SKIPPED

Evidence that was read and not changed in this row:
- C: capi/tests/replay.rs compares 57 declared functions with core results and buffers. capi/tests/mutants_1_error_kind.rs checks error kinds 0-9, position bits, text truncation, null outputs and detail clearing.
- Octave/MATLAB: 2950 rows, 57 functions, 0 differences (2026-12-06 report). The 2026-12-07 gate passed this step.
- wasm: wasm/tests/replay.mjs compares slot bits for every numbered function. Named-member parity runs only isPrime, polyAdd and bchGenerator.
- Excel XLL: 2950 rows, 2135 replayed, **815 unregistered**, 0 differences (gate output 2026-12-07).
- Python: python/tests/test_replay.py makes an inventory of the native-call layouts. Go replay uses the shared rows.

The per-binding inventory is no longer SKIPPED: see "SKIPPED statements, tried again" above.

SKIPPED (not done, not assumed):
- Wasm named-member parity for every member except isPrime, polyAdd and bchGenerator.
- The 815 unregistered XLL rows.
- An error-metadata comparison for each core `Error` variant in each binding other than C.
- An item-by-item audit of rustdoc text and examples. Only `python3 -I tools/lint/check_fn_docs.py` (all public functions documented) was run.
- The D2.x to D5.x statements and D1.20, D6.1, D6.2, D6.4, D7.4 stay SKIPPED. The fresh points are value evidence for each function, not a proof of each clause.

SVERIF: A 2026-12-08 86fe5710
