Implement the seven Perl BCH decode and bound functions plus the ExtField class.
Read the plan and existing ports, then write replay and edge tests before implementation.
Keep changes within the named Perl files, apart from this required work record.
Run focused Perl tests and the declared project gate; record replay totals and any blockers.

Read existing Perl helpers and Rust contracts; preparing exact fixture replay and edge tests before module changes.

Failing replay established on base (missing row modules); implemented checked bounds and Berlekamp-Massey/Chien BCH decoder next.
- 2026-12-03T11:59:46Z launcher: no commit for 60 s; 216 s elapsed. Files changed so far: docs/worker-notes/demand-76a9fc168c72426c8df026a2abce5c2c.md, perl/lib/Math/RiceMath/FiniteFieldsCodes/BchDecode.pm, perl/lib/Math/RiceMath/FiniteFieldsCodes/Bounds.pm, perl/t/14-bch_decode.t.

First focused run passed BCH and bounds, found nine minimal-polynomial failures; fixed elimination range precedence and rerunning with lint tools configured.

All 1,086 fixture rows now pass exactly in about seven seconds; addressing localized Perl lint findings and running the full gate.

Localized lint exceptions pass; reduced formatting overhead to respect the row size limit, and running all Perl importing tests.

All four Perl test files pass (3,719 assertions, 21 seconds total); replay count is 1,079 rows, with 18 function/method names covered.

The gate passed Rust std/no_std tests and documentation and is progressing through Go; Perl formatting and full-distribution lint are clean.

Full gate stopped only because Staticcheck tried its read-only default cache; rerunning with Staticcheck and golangci-lint caches under /tmp.

Final focused replay still passes after lint cleanup (1,562 assertions, six seconds); no fixture or non-Perl implementation files changed.

Gate rerun with writable lint caches is progressing through the existing Rust tests; replay, distribution tests and Perl lint remain green.

Final implementation uses only core Perl modules and preserves the Rust error variants; waiting for the declared full gate to complete.

Writable-cache rerun passed Staticcheck and golangci-lint with zero issues; Go race tests and benchmarks are running before the final Perl gate steps.

No implementation changes remain; full gate is still running the existing Go race suite, with all earlier stages successful.

Existing Go race tests and benchmarks passed; gate is checking cross builds before Perl syntax, POD, lint, formatting and prove.

Final gate finished; inspect the recorded exit code and final gate line before handoff.

COMPLETE: tools/gate.sh exited 0 and ended GATE GREEN with writable /tmp lint caches. Replayed 1,079 exact fixture rows; all four Perl files passed (3,719 assertions). Required work record is the only change outside the named Perl files.
