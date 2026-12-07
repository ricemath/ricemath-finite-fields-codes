KEY_TAIL: SVERIF-FIX-1-BOUNDS-EVIDENCE
TITLE: Replace conditional bounds checks with independent formula checks
SIZE: m
DEPENDS_ON: none
TEXT:
F2. Keep tests/sverif.rs::bounds_order_has_a_real_counterexample enabled; no ignored test to turn on. May change tests/bounds.rs and tests/sverif.rs. Limits: tests only.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given q=2,n=4,d=4, when tests/sverif.rs::bounds_order_has_a_real_counterexample runs, then Hamming exceeds Singleton while both agree with independent exact formulas.
2. Given the small bounds grid, when tests/bounds.rs::bounds_order_on_small_grid runs, then every input is checked against independent definitions without a guard that hides failed comparisons.
KEY_TAIL: SVERIF-FIX-2-COMPLETE-AUDIT
TITLE: Complete independent oracle and binding evidence
SIZE: m
DEPENDS_ON: none
TEXT:
F1, F3 and F4. No ignored test to turn on. May change tools/sverif/fresh_points.py, tests/sverif.rs, tests/sverif/generated/fresh_points.tsv, docs/sverif/report.md, docs/sverif/followups.md, and scope documentation with separate owner authorization for protected paths. Resolve the Octave gate failure without weakening the gate; complete the missing per-function independent points, binding inventory/error coverage, item docs/examples and source comparisons; report unavailable sources honestly. Do not change src/ to resolve the false bounds-order statement.
Pass when: tools/gate.sh exits 0 and its last line is GATE GREEN.
CRITERIA:
1. Given the public spec inventory, when tests/sverif.rs::fresh_points_match_exactly runs, then every function has 3–6 independently checked fresh points or an explicit unavailable-source reason and no reference value is handwritten.
2. Given each present binding and each core error variant, when its replay tests run, then exact values, buffer semantics and error metadata are compared and any uncovered function or variant is named in docs/sverif/report.md.
3. Given current specs and present surfaces, when docs/sverif/report.md is reviewed, then every statement has evidence, all skipped checks are identified, and stale scope claims are resolved in an authorized documentation row.
