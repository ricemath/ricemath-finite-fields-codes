I will read PLAN.md and the repository instructions first.
Then I will inspect how existing user pages validate code examples.
I will write docs/pages/examples.md and add focused coverage only if needed.
I will run the relevant page checks and Rust tests without running the full gate.
Focused page and text checks passed; the first clippy run found import placement in the new test.
I moved those imports to the test scope and will rerun formatting, the focused test, and clippy.
The page checks, format check, focused worked-example test, and focused clippy check now pass.
The full tools/gate.sh was not run because this session's project instructions prohibit it; review runs it.
