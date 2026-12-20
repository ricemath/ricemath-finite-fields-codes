Investigate the wheel publish checkout task and the reported gate failures.
Read the repository plan and provenance before changing source or tests.
Reproduce the relevant failure, make the smallest authorized correction, and run the declared gate.
Keep generated fixtures unchanged and record validation evidence here.
The publish job already starts with pinned checkout; all 73 focused Node regressions passed, including all five Ada tests. Running the full declared gate before deciding whether any source change is needed.
Focused workflow assertions passed: checkout is pinned, first, unique, and before artifact download and the pyproject version check. Full gate passed workflow, fixture, spec, Rust formatting/clippy, and initial lint checks; no source failure reproduced.
- 2026-12-20T20:06:30Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: CHANGELOG.md, CITATION.cff, Cargo.lock, Cargo.toml, README.md, capi/Cargo.toml, capi/tests/smoke.c, docs/c-api.md, docs/matlab.md, docs/worker-notes/demand-b5fe2177d251457ba3876ddd7beae3e8.md, excel/manifest.xml, excel/package.json.
The full Rust workspace tests, documentation tests, and validation report check passed. Gate continues through no_std and language bindings; task implementation remains unchanged.
First gate run passed Rust/no_std/doc checks but Staticcheck could not write its default cache on the read-only filesystem. Rerunning with XDG_CACHE_HOME in target/gate-cache to keep build caches inside the writable checkout.
Rerun with writable cache passed prerequisite/workflow checks and the Rust workspace again; waiting for the remaining gate stages. No implementation or fixture files changed.
Writable cache resolved the Staticcheck failure; Go lint reports zero issues. Gate is running Go race tests and benchmarks, with no source changes required.
Go race tests and benchmarks passed; gate continues through cross builds. No failing test reproduced on the merged base.
Gate passed Go race tests, benchmarks and cross builds, then failed because git archive output was not a tar archive. Checking the environment's git executable before making any repository change.
The injected git shim emits only 12288 archive bytes; /usr/bin/git produces a valid archive. Rerunning the unchanged gate with a shell function selecting /usr/bin/git for read-only git operations and the writable cache.
Third gate run uses system Git and a writable cache; unchanged workflow and focused assertions remain valid. Waiting for full gate completion.
Gate continues with system Git and writable cache; no code change or fixture change has been necessary. Preserving the existing checkout-first implementation.
Full gate still running after successful Rust/no_std and Go lint checks; the previous environment failures have been addressed without changing repository files.
System Git fixed the standalone Go archive check; it passed. Perl syntax, POD and critic checks passed, and the gate is proceeding through remaining bindings.
Perl replay tests continue passing; full gate is still running. Only this mandatory worker note differs from the initial checkout.
All 6384 Perl repository tests passed. Gate is validating the standalone Perl distribution next; no source failure reproduced.
Standalone Perl, C smoke tests, Fortran replay, WebAssembly replay, Python ctypes and R checks passed. Gate is building the Python native extension; existing workflow remains unchanged.
Python native tests (113), native Rust binding tests (2), and installed-wheel replay (4) passed. MATLAB generated-file and lint checks passed; Octave tests are running.
Octave replay had zero differences; all 47 Excel tests passed. Gate reached XLL validation, followed by COBOL and Ada.
XLL replay and registration tests passed with zero failures; COBOL replay passed; all five Ada gate regression tests passed. Waiting for final Ada gate completion.
Final Ada validation remains active with no additional output or failure. Waiting for the declared gate result; no source changes made.
Ada proof stage remains active without new output. All earlier gate stages passed after local cache and Git environment adjustments.
Ada prover reported existing field loop-variant time limits while remaining active. No nonzero gate exit yet; waiting for final proof/test result.
Ada proof continued across other modules with unproved-check diagnostics. The declared gate remains active; no task source edits are justified by these diagnostics alone.
Gate reached AUnit and found the actual failure: Version equals Cargo.toml failed, while the other 13 Ada tests passed. Inspecting the Ada version declaration for a minimal release-version correction.
Corrected Ada Version from 0.1.1 to the existing Cargo.toml version 0.1.2. Rebuilt the AUnit runner with two jobs and reran its existing regression tests.
Focused AUnit rerun passed all 14 tests, including Version equals Cargo.toml, with zero failed assertions and zero unexpected errors. Started final full gate with the same local environment adjustments.
Final gate is running after the version fix; focused Ada tests are green and git diff --check passed. The launcher may snapshot changes during validation.
Final gate continues through Rust workspace and no_std checks without failures. The only implementation edit is the Ada release-version constant.
Final run passed Rust, docs, no_std and Go lint checks. Waiting for the remaining language binding tests and final Ada stage.
Final run passed Go tests, cross builds and standalone-module validation; Perl replay tests are running after successful lint/format checks.
Perl replay validation continues without a failure. Waiting for final gate completion after the focused Ada version test passed.
Perl repository suite passed on the final run. Standalone distribution tests are proceeding, with no regression reported.
Final run passed standalone Perl, C, Fortran, WebAssembly and Python ctypes validation. Remaining bindings and Ada will determine the final gate status.
Final run passed Python wheel replay, R, Octave, and all 47 Excel tests. Gate is validating XLL before COBOL and Ada.
Final run passed XLL, COBOL, and all five Ada gate regressions. Waiting for Ada proof and final AUnit execution with the corrected version.
Ada proof diagnostics repeat the existing unproved checks seen before the constant change. Awaiting the final gate exit; focused AUnit remains fully green.
Final full gate completed with exit 0 and GATE GREEN; all 14 AUnit tests passed with zero failed assertions or unexpected errors. Completed the minimal Ada version correction; checkout-first workflow and generated fixtures remain unchanged.
