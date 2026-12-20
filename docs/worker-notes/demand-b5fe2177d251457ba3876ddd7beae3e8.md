I will inspect the wheel publishing workflow and its regression checks against the merged base.
I will reproduce the relevant failure and make the smallest change within the publishing scope.
I will run focused checks and the declared project gate, recording results here.
The publish job already starts with pinned checkout; 73 prerequisite and Ada regression tests passed. The full gate is running with no failure so far.
Confirmed commit be718f2d already added checkout as the publish job's first step. The gate has passed workflow checks and is continuing through the existing test suite.
The full gate has passed the workspace Rust and C tests; no source change is needed for checkout ordering. Continuing the complete gate to verify the reported timeout.
The first gate run stopped at staticcheck because its default cache is read-only in this sandbox. Rerunning unchanged gate with XDG_CACHE_HOME under target/cache.
- 2026-12-20T21:00:35Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/src/ricemath_finite_fields_codes.ads, capi/Cargo.toml, capi/tests/smoke.c, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-b5fe2177d251457ba3876ddd7beae3e8.md, excel/manifest.xml.
The cache-adjusted rerun has passed workflow checks and is progressing through Rust tests; production files remain unchanged.
With a writable cache, Go lint and race tests passed. The next failure is a malformed archive from the launcher git shim; checking the system git archive before rerunning the unchanged gate.
- 2026-12-20T21:02:36Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/src/ricemath_finite_fields_codes.ads, capi/Cargo.toml, capi/tests/smoke.c, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-b5fe2177d251457ba3876ddd7beae3e8.md, excel/manifest.xml.
System git produces a valid 55-entry Go archive. The unchanged full gate is running with system git and a writable cache; its workflow and Rust checks remain green.
- 2026-12-20T21:04:07Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, README.md, ada/src/ricemath_finite_fields_codes.ads, capi/Cargo.toml, capi/tests/smoke.c, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-b5fe2177d251457ba3876ddd7beae3e8.md, excel/manifest.xml.
The system-git rerun passed Go lint, race tests, cross builds, and standalone-module tests. It has reached Perl checks without a test failure.
Perl syntax, lint, and formatting checks passed; prove is progressing through the existing fixture tests.
All 6,384 Perl tests passed. The standalone CPAN distribution builds and its independent replay tests are running.
Standalone Perl, C smoke (531 checks), Fortran, WebAssembly (2,950 fixture rows), and R (34 tests) passed. The gate is validating the Python binding and wheel.
Python binding tests, wheel build/install/replay, MATLAB checks, and 47 Excel tests passed. The gate is running XLL checks before COBOL and Ada.
Finished: unchanged tools/gate.sh exited 0 with GATE GREEN using XDG_CACHE_HOME under target/cache and system git for read-only archives. Checkout-first is already implemented in be718f2d; no source, test, gate, fixture, or lint changes were needed.
