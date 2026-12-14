Plan: rewrite docs/matlab.md by a scratch generator: user sections, one section per function (plain words copied from functions.md), examples run in Octave, old build text moved to Technical notes.
Extend matlab/tests/test_docs.m to run each per-function example and compare with the block after it.
Step 1: build the C library and MEX with the gate commands.
