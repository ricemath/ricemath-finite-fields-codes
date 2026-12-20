I will inspect the wheel publish workflow and existing regression tests, then reproduce the reported gate issue.
I will preserve the authorized branch and existing gate checks, and change only what the failure requires.
I will run focused tests and the declared project gate, recording their observed results here.
The publish job already checks out first; running existing prerequisite/Ada tests and the full gate to distinguish an existing failure from the reported timeout.
All 73 prerequisite/Ada regression tests pass. An isolated Node check confirms checkout-first ordering and executes the unchanged tag/version shell block: matching version passes, mismatch fails. Full gate is running.
Gate workflow and lint checks pass; Rust test suites are passing so far. No source change is justified by the current results.
First full gate stopped at Go staticcheck because its default cache directory is read-only in this sandbox. Rust/std/no_std/docs passed. Retrying unchanged gate with XDG_CACHE_HOME in writable /tmp.
The retry has passed workflow, fixture, spec, formatting, and core lint checks using the writable cache. Waiting for the remaining language gates; no production files changed.
The unchanged gate retry continues through no_std tests with no failures; the original report has not reproduced as a code failure.
Writable cache resolved staticcheck; Go lint reports 0 issues and race tests pass. Gate now stops because git archive does not supply a tar stream; checking the command environment before retrying.
The launcher git wrapper truncates binary archive output. Retrying the unchanged full gate with system git for read-only archive commands and the writable XDG cache; no repository check is bypassed.
Final gate retry is running with the two environment-only workarounds. Existing checkout-first behavior and 73 focused regressions remain verified.
Final rerun has passed workspace tests and documentation tests; awaiting remaining gate stages.
Go lint, race tests, and cross builds pass. Native read-only git archive allows the standalone module stage to run; remaining language checks are in progress.
Standalone Go tests pass. Gate passed the formerly reported timeout point; Perl syntax, POD, lint, and formatting are green and tests are running.
Perl tests through Hamming pass; the remaining Perl suite is still running without a reported failure.
All 6384 in-repository Perl tests pass. Standalone CPAN package built successfully and its tests are running.
Standalone Perl passed 6143 tests; C passed 531 checks; Fortran and WASM replay passed. Gate is now testing Python bindings.
Python ctypes passed 161 tests, pyo3 parity passed 113, and the built wheel passed 4 installed-wheel replay tests. R passed 34 tests. MATLAB checks are running.
Octave replay found zero differences and all 47 Excel tests passed. XLL checks are running, followed by COBOL and Ada.
