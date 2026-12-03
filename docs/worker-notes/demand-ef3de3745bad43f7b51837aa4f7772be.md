Implement the twelve requested C ABI wrappers in capi/src/lib.rs using the existing ABI helpers.
Write unit tests first for core equivalence, diagnostics, null pointers, and result layouts.
Keep changes within the task paths, plus this required worker record; run focused tests and the project gate.
Inherited implementation already contains all twelve exports and initial tests. Reviewing output atomicity and fixture coverage before making targeted additions.
Focused baseline: 37 tests passed. A new invalid-field regression failed (code 1 versus 257); added the core p alias for C field parameters and expanded diagnostic tests.
All 39 focused tests passed. Gate caught cognitive-complexity lint in repetitive invalid-field tests; reduced them to the shared alias regression, retaining the existing per-module error tests.
Gate now passes formatting, clippy, lint baselines, and fixture integrity; workspace tests are running. No lint exception or dependency was added.
Workspace tests passed, including all 38 C ABI tests and 86 core doctests; validation report matches. Gate is checking no_std and language ports.
