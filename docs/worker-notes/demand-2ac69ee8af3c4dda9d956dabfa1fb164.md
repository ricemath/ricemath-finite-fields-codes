Plan: fix gate failures in ada/tests/src/test_runner.adb (missing specs, nested access-to-subprogram).
Move Echo_Out and Wrong to a library package Replay_Fns; add specs for Manifest_Rows and Expect_Line.
Then run tools/gate.sh and check GATE GREEN.
Done: the edits above are in. The Ada AUnit step is not confirmed: the gate stalled at the Go cross-build step, before the Ada step.
Not done: the Ada libm ports and Float helpers (work item 2) are not written. They need a new run.
