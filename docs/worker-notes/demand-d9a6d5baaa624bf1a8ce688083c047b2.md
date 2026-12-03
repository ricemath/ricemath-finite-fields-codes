Investigate equal-degree and complete factor replay failures from denser oracle inputs.
Add explicit generator regressions, then make the smallest exact-arithmetic correction.
Preserve existing replay results and run fixture checks plus the project gate.
Both reported panics compare replay row totals, after all exact value comparisons succeeded; investigating count checks rather than arithmetic.
Regression reproduced the exact (44, 5) versus (8, 5) panic before the fix; coverage now uses independent minimums and rejects missing value or error rows.
Focused factor suite passed all 10 tests in 0.10 seconds; fixture hashes match. Full gate passed formatting, Clippy and lint checks and is continuing.
Full workspace tests and the unchanged validation report passed; gate is checking no_std and language bindings. No polynomial value failed, so no oracle input or tolerance change is needed.
Host no_std tests, documentation, and microcontroller build passed; gate is now checking Go, Perl and C bindings.
Gate stopped at staticcheck because its default cache is read-only in this sandbox; rerunning with XDG and Go lint caches under target/.
Gate rerun continues with caches confined to target/; awaiting completion.
Gate rerun continues with caches confined to target/; awaiting completion.
Gate rerun continues with caches confined to target/; awaiting completion.
Gate rerun continues with caches confined to target/; awaiting completion.
Gate rerun continues with caches confined to target/; awaiting completion.
Gate rerun continues with caches confined to target/; awaiting completion.
Gate rerun continues with caches confined to target/; awaiting completion.
Gate rerun continues with caches confined to target/; awaiting completion.
Gate rerun continues with caches confined to target/; awaiting completion.
Gate rerun continues with caches confined to target/; awaiting completion.
Complete: tools/gate.sh exited 0 with final line GATE GREEN using writable caches under target/. Regression tests cover both reported dense totals and missing coverage; arithmetic, oracle sources and fixtures are unchanged.
