Add focused tests for the listed Hamming, polynomial, Reed–Muller and Reed–Solomon mutants.
Keep production code and generated fixtures unchanged.
Check mutations individually when cargo-mutants is unavailable, document equivalents and loop limits, then run the project gate.
cargo-mutants is installed; the six-file sweep contains 636 mutants. Added boundary tests while its baseline runs; checking which reported survivors are equivalent.
Focused boundary tests pass in 0.18 seconds; full sweep baseline took 47 seconds. Preparing an exact 28-mutant subset to keep verification within the session budget.
Stopped the 636-mutant sweep after its baseline and started exactly the 28 listed mutants with two workers. Added a missing-locator-root regression that checks the caller output on rejection.
Initial gate stopped at rustfmt; applied rustfmt and restarted the gate. The decoder root test checks an observable untouched output buffer, not just its final error status.
- 2026-12-04T12:28:32Z launcher: no commit for 60 s; 305 s elapsed. Files changed so far: docs/worker-notes/demand-0977ad8a4ee541adb5bead4d04e561b7.md, tests/mutants_4_hamming_poly.rs.
Drafted the 28-mutant classification and all 25 timeout audits; five distinguishable cases have regressions, including decoder output preservation. Awaiting mutation evidence and gate results.
Found another observable boundary: dimension-one RS generator needs exactly n coefficients; replacing subtraction with division demands n+1. Added its exact root-of-unity identity test; classification is now six killed and 22 equivalent.
All six new regressions pass. Full-suite mutation baseline took 187 seconds under concurrent load; switched mutation execution to the focused regression target while the full project gate continues independently.
Added an independent distance search over all 343 received words of the GF(7) [3,1,3] repetition code, with zero or one erasure, to cover rejection as well as correction.
Refined the timeout audit: the inverted search carry has a finite but potentially enormous binary enumeration; the division <= mutant can instead make Euclid alternate forever. Production source remains unchanged.
- 2026-12-04T12:33:09Z launcher: no commit for 60 s; 581 s elapsed. Files changed so far: docs/mutants/4-hamming-poly.md, docs/worker-notes/demand-0977ad8a4ee541adb5bead4d04e561b7.md, tests/mutants_4_hamming_poly.rs.
Focused mutant baseline passes and the first polynomial survivor matches the equivalence proof. Builds are slow under the shared build lock; waiting for the focused mutation run and gate without changing scope.
- 2026-12-04T12:34:41Z launcher: no commit for 61 s; 673 s elapsed. Files changed so far: docs/mutants/4-hamming-poly.md, docs/worker-notes/demand-0977ad8a4ee541adb5bead4d04e561b7.md, tests/mutants_4_hamming_poly.rs.
12:35 UTC: All eight focused checks pass in 0.51 seconds; waiting for mutant builds and the language-wide gate.
- 2026-12-04T12:36:12Z launcher: no commit for 60 s; 765 s elapsed. Files changed so far: docs/mutants/4-hamming-poly.md, docs/worker-notes/demand-0977ad8a4ee541adb5bead4d04e561b7.md, tests/mutants_4_hamming_poly.rs.
12:36 UTC: Full workspace tests passed, including all new checks; the gate is continuing through no_std and language ports. Polynomial and Hamming equivalence survivors match the documentation.
12:36 UTC: Started the requested full six-file command again with a 180-second external time limit; the focused 28-mutant run and gate remain the primary complete checks.
- 2026-12-04T12:37:46Z launcher: no commit for 61 s; 858 s elapsed. Files changed so far: docs/mutants/4-hamming-poly.md, docs/worker-notes/demand-0977ad8a4ee541adb5bead4d04e561b7.md, tests/mutants_4_hamming_poly.rs.
12:38 UTC: Waiting on final Reed–Solomon mutations and no_std/port gate stages; no test or production changes are pending.
12:38 UTC: Focused mutation run completed: 28 tested, six caught, 22 missed, all documented as equivalent; std and no_std tests passed. Awaiting remaining Go/Perl/MATLAB/Excel gate checks.
12:39 UTC: Mutation classifications are confirmed for all 28 packet entries. The repeated unrestricted run passed its baseline; its full 636-mutant census cannot finish within the allotted run budget.
12:39 UTC: Gate stopped on Staticcheck writing its read-only home cache, after Rust std/no_std success. Restarted the declared gate with XDG_CACHE_HOME under target; unrestricted mutation rerun reached its 180-second limit.
- 2026-12-04T12:40:49Z launcher: no commit for 60 s; 1041 s elapsed. Files changed so far: docs/mutants/4-hamming-poly.md, docs/worker-notes/demand-0977ad8a4ee541adb5bead4d04e561b7.md, tests/mutants_4_hamming_poly.rs.
12:41 UTC: Waiting for the gate with its writable cache; focused mutation verification is complete and no production changes are needed.
- 2026-12-04T12:42:20Z launcher: no commit for 60 s; 1132 s elapsed. Files changed so far: docs/mutants/4-hamming-poly.md, docs/worker-notes/demand-0977ad8a4ee541adb5bead4d04e561b7.md, tests/mutants_4_hamming_poly.rs.
12:42 UTC: Writable-cache gate passed Staticcheck and golangci-lint with zero issues; Go race tests and remaining port checks are running.
- 2026-12-04T12:43:53Z launcher: no commit for 61 s; 1225 s elapsed. Files changed so far: docs/mutants/4-hamming-poly.md, docs/worker-notes/demand-0977ad8a4ee541adb5bead4d04e561b7.md, tests/mutants_4_hamming_poly.rs.
12:44 UTC: Go race tests passed; cross-target builds and the remaining port checks continue. Test and mutation changes are final; awaiting GATE GREEN.
- 2026-12-04T12:45:23Z launcher: no commit for 60 s; 1316 s elapsed. Files changed so far: docs/mutants/4-hamming-poly.md, docs/worker-notes/demand-0977ad8a4ee541adb5bead4d04e561b7.md, tests/mutants_4_hamming_poly.rs.
12:45 UTC: Go cross builds passed; Perl syntax, documentation and static checks passed, and the Perl tests are running.
12:46 UTC: Existing Perl polynomial, BCH-decoder and Hamming tests passed; waiting for the rest of the declared gate.
12:46 UTC: Complete: seven new tests and the common helper pass; focused mutations confirm six caught and 22 equivalent, with all 25 timeout entries audited. Gate exited zero with GATE GREEN using a writable cache. The unrestricted 636-mutant census remains uncompleted after its time-limited rerun; production source is unchanged.
