I will read PLAN.md and the repository instructions first.
Then I will inspect how existing user pages validate code examples.
I will write docs/pages/examples.md and add focused coverage only if needed.
I will run the relevant page checks and Rust tests without running the full gate.
Focused page and text checks passed; the first clippy run found import placement in the new test.
I moved those imports to the test scope and will rerun formatting, the focused test, and clippy.
The page checks, format check, focused worked-example test, and focused clippy check now pass.
The full tools/gate.sh was not run because this session's project instructions prohibit it; review runs it.
- 2026-12-31T07:16:28Z launcher: no commit for 60 s; 285 s elapsed. Files changed so far: CHANGELOG.d/worked-examples.md, README.md, docs/pages/examples.md, docs/worker-notes/demand-72767dd34bee489d8abd800d4de2e9f1.md, tests/doc_examples.rs.
