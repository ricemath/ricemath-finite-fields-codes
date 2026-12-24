# Worker notes: FFCODES-SCRATCH-AND-BUILD-FILES-LEAVE-GIT

- Plan: git rm the five tracked .scratch files (no reader found by git grep), add ignore patterns, add a gate step that fails on tracked scratch/build files.
- Gate is large and needs many toolchains; I will run only the new gate step and the ls-files check here, and say so.
- Removed .scratch/ (no script or test reads it).
- 2026-12-24T20:10:51Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .gitignore, .scratch/commit-msg.txt, .scratch/d10/MANIFEST, .scratch/d10/values.tsv, .scratch/r_run.sh, .scratch/rpkg_gen.py, docs/worker-notes/demand-131ea9c062784f1eafb297ded0cbf9dc.md, tools/gate.sh.
- 2026-12-24T20:11:51Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .gitignore, .scratch/commit-msg.txt, .scratch/d10/MANIFEST, .scratch/d10/values.tsv, .scratch/r_run.sh, .scratch/rpkg_gen.py, docs/worker-notes/demand-131ea9c062784f1eafb297ded0cbf9dc.md, tools/gate.sh.
