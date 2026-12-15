Plan: fix gate failures in ada/tests/src/test_runner.adb (missing specs, nested access-to-subprogram).
Move Echo_Out and Wrong to a library package Replay_Fns; add specs for Manifest_Rows and Expect_Line.
Then run tools/gate.sh and check GATE GREEN.
