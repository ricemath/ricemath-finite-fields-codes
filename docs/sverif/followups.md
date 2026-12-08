KEY_TAIL: SVERIF-FIX-R2-1-PLAN-SCOPE-PROSE
TITLE: Correct the stale scope prose of PLAN.md
SIZE: m
DEPENDS_ON: none
TEXT:
F3. Turn on tests/sverif.rs::f3_plan_scope_prose_matches_tree (remove its #[ignore]). PLAN.md cut 4 says `no list decoding, no erasures` and cut 7 says Python and C come later, but the tree has src/rs_decode.rs::rs_decode_erasures, python/ and capi/. PLAN.md is a protected path: this row needs the owner's authorization to change it.
Files it may change: PLAN.md, tests/sverif.rs.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the head, when tests/sverif.rs::f3_plan_scope_prose_matches_tree runs without #[ignore], then it passes.
2. Given PLAN.md, when cuts 4 and 7 are read, then they name erasure decoding, the C ABI and the Python binding as present in the tree.
KEY_TAIL: SVERIF-FIX-R2-2-BINDING-FIELD-EXT-REPLAY
TITLE: Replay field and ext functions in every binding
SIZE: m
DEPENDS_ON: none
TEXT:
SKIPPED per-binding inventory of docs/sverif/report.md. No ignored test to turn on. A word search did not find ext::inv, ext::pow, ext::frobenius, ext::trace, ext::norm, ext::min_poly, field::modulus, field::reduce, field::neg, field::pow, field::inv, field::div and field::primitive_root in capi, python (and the same set without the two pow functions in wasm). Confirm for each function whether the binding exposes it, replay the shared rows where it does, and name each function that is not exposed in docs/sverif/report.md.
Files it may change: capi/tests/, wasm/tests/, python/tests/, tests/sverif.rs, docs/sverif/report.md.
Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the 81 spec functions, when the binding inventory test runs, then each function is either replayed in each of capi, wasm and python or is named as not exposed.
2. Given an exposed field or ext function, when its binding replay runs, then each shared row gives the exact core result.
3. Given docs/sverif/report.md, when it is read, then the per-binding inventory is no longer SKIPPED.
