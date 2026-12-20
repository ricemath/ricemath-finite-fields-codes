Read PLAN.md, AGENTS.md and the workflow before changing anything.
The publish job currently downloads artifacts before checking out the repository.
Add the requested pinned checkout as its first step, leaving the other steps intact.
Verify the step order and uniqueness, then run the declared project gate.
This required session note is the only planned file outside the workflow.
The focused assertion failed before the edit and passed afterward; the workflow diff is exactly one checkout line. The optional checker is absent. The project gate is running.
Workflow validation, action-pin checks, fixture integrity, formatting and Rust Clippy passed. The gate is still running its language checks; no further workflow changes are needed.
The gate passed C, JavaScript, Python and shell lint checks and reached cargo test. Continue waiting for the complete gate result.
Rust compilation completed and the running test suites are passing so far. Wait for the remaining gate checks before handing in the change.
The standard Rust tests and doctests passed; the validation report is current. The gate is compiling no_std tests and will continue through binding checks.
- 2026-12-20T18:35:16Z launcher: no commit for 60 s; 335 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-42aafc7e2cc74dc0a5563f225c62e7fa.md.
The no_std build completed and its test suites are passing so far; the gate has reported no failure. Continue waiting for all required checks.
The gate passed Rust tests, no_std tests, docs and the microcontroller build, then failed because Staticcheck tried to write its read-only external cache. Rerun with XDG_CACHE_HOME directed under target/; no source fix is needed.
The gate rerun uses a writable cache under target/ and is progressing through cached Rust checks without failure. The workflow remains unchanged after the one-line fix.
The rerun passed standard Rust tests and is finishing the no_std suite. No further failures have appeared; continue to the Go and binding checks.
The writable cache resolved the Staticcheck failure: Go linters report zero issues. Rust, no_std, docs and the embedded build passed again; Go race tests are next.
Go race tests and the benchmark check passed. The gate is cross-building the Go targets before continuing to the remaining bindings.
Go cross-builds passed. The gate then stopped because git archive did not produce a tar stream for the standalone Go module check; investigate the command wrapper without changing project files.
The launcher's Git shim returned an incomplete archive; /usr/bin/git produced a valid archive with 55 Go entries. Rerun the declared gate with system Git first on PATH and the writable cache retained.
The third gate run uses system Git and a writable cache. Workflow validation and the standard test suites are passing; wait for the previously blocked standalone-module check.
The third run passed Rust, no_std, docs, embedded compilation and Go lint. Go race tests are running before the archive check; no new failures appeared.
- 2026-12-20T18:44:55Z launcher: no commit for 60 s; 913 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-42aafc7e2cc74dc0a5563f225c62e7fa.md.
System Git resolved the archive failure: the standalone Go module check passed. Perl syntax, POD and lint checks passed; formatting and later binding checks remain.
Perl formatting passed. The prove test run is progressing with the completed dist, types, polynomial and BCH decoder tests passing; continue the gate.
All 6,384 Perl repository tests passed. The gate built the standalone distribution and is testing it outside the repository; no project changes were needed.
The standalone Perl distribution tests remain in progress; polynomial, BCH decoder and Hamming tests passed. Continue waiting for the full gate.
Standalone Perl tests passed, as did C smoke tests, Fortran fixture replay and WebAssembly checks. Python lint passed and binding tests are running.
Python ctypes tests passed (161 passed, one skipped); R checks passed (34); PyO3 tests passed (113). The gate is building and testing the Python wheel.
- 2026-12-20T18:51:28Z launcher: no commit for 60 s; 1307 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-42aafc7e2cc74dc0a5563f225c62e7fa.md.
Wheel build and installed-wheel tests passed. MATLAB/Octave replay found zero differences across 2,950 rows; Excel type, lint and formatting checks are running.
Wheel and MATLAB checks passed; Excel lint and formatting passed. Excel runtime tests failed because the selected system Node lacks TypeScript support. Check the original Node executable before deciding whether the gate can finish here.
The original /usr/local/bin/node supports TypeScript; /usr/bin/node does not. Rerun with /usr/local/bin before /usr/bin to retain the working Node and system Git, plus the writable cache.
The final-environment gate run passed workflow validation and main Rust tests. The only workflow change remains the added publish checkout; continue waiting for the full gate.
- 2026-12-20T18:54:00Z launcher: no commit for 60 s; 1459 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-42aafc7e2cc74dc0a5563f225c62e7fa.md.
The final-environment run passed no_std tests, documentation, embedded compilation and Go lint. Go race tests are in progress; no new failures.
All Go checks passed again, including the standalone archive test. Perl syntax, lint and formatting passed; the repository Perl tests are running.
The Perl repository tests are still progressing without failure; polynomial, BCH decoder, Hamming and Reed-Muller tests passed. Continue the declared gate.
All 6,384 Perl repository tests passed again. The standalone distribution tests are progressing without failure; the remaining gate steps follow them.
Standalone Perl, C, Fortran, WebAssembly, Python ctypes and R checks passed in the final-environment run. PyO3 is rebuilding before the wheel, MATLAB and Excel checks.
PyO3, installed-wheel tests and MATLAB replay passed again. The gate has reached Excel with the TypeScript-capable Node selected.
All 47 Excel runtime tests passed with the original Node, and the add-in built. Windows XLL compilation passed; XLL lint checks are running.
- 2026-12-20T19:01:40Z launcher: no commit for 64 s; 1919 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-42aafc7e2cc74dc0a5563f225c62e7fa.md.
Windows XLL replay and document checks passed with zero failures; COBOL replay also passed. The gate is now running Ada checks.
The gate remains active in the Ada stage with no new output or failure. Continue waiting for its final result; no further source changes are planned.
Ada remains active and silent; all earlier stages passed in this run. The focused checkout checks also passed; continue waiting for the complete gate result.
About five minutes remain in the session. Ada proof analysis is still running and has reported timeouts on existing obligations; wait for the gate's actual status and do not claim GATE GREEN without it.
- 2026-12-20T19:06:17Z launcher: no commit for 60 s; 2196 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/worker-notes/demand-42aafc7e2cc74dc0a5563f225c62e7fa.md.
Final result: the declared gate ended GATE GREEN with a writable cache and system Git plus the original Node on PATH. Final focused checks passed: pinned checkout first, before download, exactly once; the workflow diff is one added line. Only the workflow and this mandatory session note changed. Work is complete.
