Implement the twelve C ABI wrappers for Reed–Solomon, factorization, and weights.
Read the plan and existing ABI rules, then add tests before implementing exports.
Use core results and generated fixture inputs to verify values and error diagnostics.
Run the focused C library tests and the repository gate; keep changes within the named scope plus this required note.
- 2026-12-03T12:01:50Z launcher: no commit for 60 s; 92 s elapsed. Files changed so far: docs/worker-notes/demand-c8b968a2339545dead5db2f0aa7016db.md.
Added fixture-driven value and ABI layout tests first; focused compilation fails because the twelve exports and mirrors are absent, as expected. Implementing wrappers with staged factor and weight outputs next.
Implemented all twelve exports and the two C result mirrors. Added null-output coverage for every export and module-level error preservation checks; running focused tests and formatting before the full gate.
Value and layout checks pass. Corrected the test's expected zero-polynomial diagnostic to match the core text; added count-pointer, small-buffer, null-input, and late MacWilliams error checks. Kept the implementation and tests within the row's 400-line budget.
First gate stopped at strict Clippy checks: replaced large array literals with from_fn, fixed documentation markup, and split test tables to meet cognitive complexity limits without exceptions. Rechecking Clippy before the gate.
Clippy and lint standard v1 now pass with no baseline edits or exceptions. The full gate is running workspace tests, documentation, and language checks; final changes remain below 400 added lines including these notes.
- 2026-12-03T12:09:08Z launcher: no commit for 61 s; 530 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-c8b968a2339545dead5db2f0aa7016db.md.
Workspace tests and fixture validation passed; the gate is proceeding through no_std, rustdoc, and the Go/Perl checks. Final review found all twelve wrappers, both result layouts, and error/no-write coverage present.
Rust workspace tests, no_std tests, rustdoc, and the microcontroller build passed. The gate is finishing the Go and Perl checks; no further implementation changes are needed.
Gate reached Go staticcheck and hit a read-only user cache, unrelated to the change. Retrying the declared gate with XDG_CACHE_HOME set to a writable temporary directory; repository configuration stays unchanged.
The retry passes Rust checks again and is running Go linters with the writable cache. Awaiting the declared gate result; implementation and all requested tests are complete.
Go staticcheck and golangci-lint pass with zero issues using the temporary cache. The gate has advanced to race tests, benchmarks, cross-builds, and Perl validation.
Go race tests and benchmarks passed. The gate is running the required cross-builds before Perl validation; no code or lint exceptions changed during verification.
Final: all twelve exports and tests are complete; the full declared gate exits 0 with last line GATE GREEN using a writable XDG cache. No lint exceptions, fixture changes, dependencies, or git writes were added.
