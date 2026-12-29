Implement the Kotlin layer over the existing Java API within kotlin/.
Read the repository plan and current Java tests before choosing the wrapper shape.
Add coverage, replay, error and page checks, then run the standalone Kotlin gate and page checker.
Keep build outputs in target/; leave publishing and the full gate to the factory.
- 2026-12-29T13:30:52Z launcher: no commit for 61 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-070144ff07384ecfa2a3b9c0bcfc785b.md.
Java supplies exact-bit transport replay, GF(2^m) data and NTT data; Kotlin will reuse those contracts with no tolerance. Added the initial failing package test before implementation.
Added a Kotlin-local generator for forwarding methods and named result records, plus the standalone gate. The gate builds its own replay transport and checks Java/compiler prerequisites.
- 2026-12-29T13:32:57Z launcher: no commit for 60 s; 216 s elapsed. Files changed so far: docs/worker-notes/demand-070144ff07384ecfa2a3b9c0bcfc785b.md, kotlin/gate.sh, kotlin/generate.py, kotlin/not-in-this-package.tsv, kotlin/src/main/kotlin/com/ricemath/finitefieldscodes/kotlin/FiniteFieldsCodes.kt, kotlin/src/test/kotlin/TestMain.kt.
Implemented Kotlin-only replay of all three Java data contracts, including error rows, exact word patterns, byte forms, NTT properties, default arguments and live-header coverage with an injected missing bulk/batch export.
Wrote the complete page with a runnable example, function table, per-function reference words and JVM/error/result guidance. Started bash -n, the page checker and the standalone Kotlin gate.
The first package test failed as required before implementation. Added subprocess checks for missing kotlinc (the only skip), missing javac/java and missing stdlib (exit 1). The focused build is still running.
Corrected a Kotlin 2.5 unused-return warning in the error callback by making its return type Unit. Generator check, page checker and shell syntax pass; rerunning compilation and focused tests.
Reviewed live headers again: no bulk or batch calls are present, and each current export has a generated forwarder and a page section. Public wrapper result types use named Kotlin properties; all computations remain in Java/C.
Standalone Kotlin gate passed: coverage, 2950 transport rows, 1631 GF(2^m) rows, 213 NTT rows, errors, prerequisite cases and compiled page example. Removed compiler-generated default bridges from the no-replay report; checking the final tests and timing next.
Final review found the working page's Languages/footer differed from the pinned base, so restoring those exact fixed segments from that commit. Formatting and annotating the Kotlin-local Python generator to the repository lint standard.
Final Kotlin gate again ended Kotlin GATE GREEN with no SKIPPED output. Generator lint/format, isolated-mode generator check, shell syntax and page/user-text checks pass. The pinned git-show transport truncates long lines; git diff confirms the original Languages line and footer were preserved, so no restoration was made.
All task implementation is complete within kotlin/ plus the required worker notes. No core, Java, shared gate, fixture or other language files changed. Full tools/gate.sh was deliberately left to the factory as instructed.
Final timing: coverage 0.32 s, replay 2.38 s, errors/prerequisites 1.03 s and page 0.29 s; all satisfy the one-minute limit. All focused checks passed; ready for the factory's full gate.
