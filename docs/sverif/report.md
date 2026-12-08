# Release 0.1 verification report

Audit date 2026-12-07 (revision of the 2026-12-06 report). Provisional grade B. No implementation defect has been
found. This row did not change src/. A SKIPPED check is not a pass.

## Findings and their status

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

SKIPPED (not done, not assumed):
- Per-binding inventory against the 81 spec functions. The C, Octave and wasm replays name 57 functions. This row does not list the 24 functions outside that set.
- Wasm named-member parity for every member except isPrime, polyAdd and bchGenerator.
- The 815 unregistered XLL rows.
- An error-metadata comparison for each core `Error` variant in each binding other than C.
- An item-by-item audit of rustdoc text and examples. Only `python3 -I tools/lint/check_fn_docs.py` (all public functions documented) was run.
- The D2.x to D5.x statements and D1.20, D6.1, D6.2, D6.4, D7.4 stay SKIPPED. The fresh points are value evidence for each function, not a proof of each clause.

SVERIF: B 2026-12-07
