I will inspect the existing prerequisite gate implementation and its regression tests.
I will resolve the retained missing-target and concurrent Go lint findings without weakening required checks.
I will run focused Node tests and the complete declared gate, preserving the authorized paths.
The 37 existing prerequisite tests pass. The installed targets omit x86_64-pc-windows-gnu, so a complete gate is currently blocked by its intended prerequisite check. Go lint supports --allow-serial-runners; stale optional-tool assertions remain in excel/tests/dispatch.test.ts.
