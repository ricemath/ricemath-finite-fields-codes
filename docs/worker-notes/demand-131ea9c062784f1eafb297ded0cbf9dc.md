# Worker notes: FFCODES-SCRATCH-AND-BUILD-FILES-LEAVE-GIT

- Plan: git rm the five tracked .scratch files (no reader found by git grep), add ignore patterns, add a gate step that fails on tracked scratch/build files.
- Gate is large and needs many toolchains; I will run only the new gate step and the ls-files check here, and say so.
- Removed .scratch/ (no script or test reads it).
