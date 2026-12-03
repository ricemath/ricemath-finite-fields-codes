Implement the twelve requested C ABI wrappers in capi/src/lib.rs using the existing ABI helpers.
Write unit tests first for core equivalence, diagnostics, null pointers, and result layouts.
Keep changes within the task paths, plus this required worker record; run focused tests and the project gate.
Inherited implementation already contains all twelve exports and initial tests. Reviewing output atomicity and fixture coverage before making targeted additions.
Focused baseline: 37 tests passed. A new invalid-field regression failed (code 1 versus 257); added the core p alias for C field parameters and expanded diagnostic tests.
All 39 focused tests passed. Gate caught cognitive-complexity lint in repetitive invalid-field tests; reduced them to the shared alias regression, retaining the existing per-module error tests.
Gate now passes formatting, clippy, lint baselines, and fixture integrity; workspace tests are running. No lint exception or dependency was added.
Workspace tests passed, including all 38 C ABI tests and 86 core doctests; validation report matches. Gate is checking no_std and language ports.
Additional C no_std host check found inherited test imports missing; adding test-only std imports and checking the unit-test target with --lib, since host static-library output needs a panic runtime.
C no_std unit tests passed. Full gate reached Go staticcheck but its default cache is read-only; rerunning with temporary cache environment paths, without changing repository configuration.
Final source retains 398 added lines relative to the supplied predecessor. Formatting, clippy, fixture checks, default tests and C no_std unit tests pass; waiting for the gate with writable caches.
Temporary caches resolved the gate environment failure; Go static analysis reports zero issues. Final C suite passes 37 default tests and 36 no_std tests; gate race tests and cross-builds remain.
Go race tests and benchmark smoke run passed. Gate is running cross-platform builds before the Perl checks; no source changes since the successful Rust checks.
Complete: all twelve C exports verified; fixed positional invalid-field diagnostics and success-detail clearing tests, enabled no_std unit-test imports. Final gate exited 0 with GATE GREEN using temporary cache paths; no publish, push, or git write performed.
