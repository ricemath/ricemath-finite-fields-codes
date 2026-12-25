Start: read AGENTS.md, inspect excel-xll/ and cobol/ for the 13 gf2m/rs2m functions, decide what exists.
Mapped: XLL replay driven by wasm fixture_results ids 0..61; gf2m data in tests/data/rs_gf2m.tsv. Checking cobol next.
Plan: cobol/tools/gen_gf2m_cases.py (from tests/data/rs_gf2m.tsv) + cobol/tests/gf2m.cob covering all 13 fns; then XLL.
COBOL gf2m.cob + gen_gf2m_cases.py written, compiles; building capi lib to run.
COBOL replay passes 1631 rows. Next: README sections, coverage check, gate step, functions.md, CHANGELOG; then XLL.
COBOL done: README, coverage check, gate step. Next docs/functions.md + CHANGELOG, then XLL.
XLL deferred (large shape machinery, time). Doing docs/functions.md + CHANGELOG for COBOL.
Final: COBOL complete and committed (replay 1631 rows ok, coverage ok, check_pages ok). XLL 13 functions NOT written (new UDF shapes + replay ids need own run). Whole gate not run.
