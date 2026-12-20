Investigate the wheel publish checkout task and the reported gate failures.
Read the repository plan and provenance before changing source or tests.
Reproduce the relevant failure, make the smallest authorized correction, and run the declared gate.
Keep generated fixtures unchanged and record validation evidence here.
The publish job already starts with pinned checkout; all 73 focused Node regressions passed, including all five Ada tests. Running the full declared gate before deciding whether any source change is needed.
Focused workflow assertions passed: checkout is pinned, first, unique, and before artifact download and the pyproject version check. Full gate passed workflow, fixture, spec, Rust formatting/clippy, and initial lint checks; no source failure reproduced.
