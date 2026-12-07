# Worker notes: FFCODES-MUTANTS-7-BCH-FIELD-SQFREE-FACTOR
Plan: read AGENTS.md, inspect the MISSED mutant sites in src/bch.rs, field.rs, sqfree.rs, factor.rs.
Write tests in tests/mutants_7_bch_field.rs (public API) that kill them; document equivalents and TIMEOUT loop limits in docs/mutants/7-bch-field.md.
Tests only; no src change outside #[cfg(test)]. Run gate at the end.
- 2026-12-07T19:50:33Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md.
- turn 10: listed mutants; analysed sites; most MISSED look equivalent (disjoint-bit ^/|, odd n, unused last Frobenius). Writing tests now.
- turn 20: report drafted; cargo mutants (116 mutants on MISSED lines, 30 s timeout) and tools/gate.sh running in background.
- 2026-12-07T19:53:05Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T19:54:05Z launcher: no commit for 60 s; 302 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T19:55:07Z launcher: no commit for 60 s; 363 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T19:56:07Z launcher: no commit for 60 s; 424 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T19:57:08Z launcher: no commit for 60 s; 485 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T19:58:10Z launcher: no commit for 60 s; 546 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T19:59:11Z launcher: no commit for 60 s; 607 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:00:11Z launcher: no commit for 60 s; 668 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:01:13Z launcher: no commit for 61 s; 730 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:04:16Z launcher: no commit for 61 s; 912 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:05:17Z launcher: no commit for 60 s; 974 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:06:18Z launcher: no commit for 60 s; 1035 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:07:21Z launcher: no commit for 62 s; 1098 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:08:22Z launcher: no commit for 60 s; 1158 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:09:23Z launcher: no commit for 60 s; 1219 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:10:26Z launcher: no commit for 62 s; 1282 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:11:27Z launcher: no commit for 60 s; 1343 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:12:28Z launcher: no commit for 60 s; 1404 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:13:31Z launcher: no commit for 62 s; 1468 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- last: gate rerun after the clippy fix is still running at session end; mutants re-run partial (0 missed so far).
- 2026-12-07T20:15:02Z launcher: no commit for 60 s; 1558 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:16:03Z launcher: no commit for 60 s; 1619 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:17:03Z launcher: no commit for 60 s; 1680 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:18:03Z launcher: no commit for 60 s; 1740 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:19:34Z launcher: no commit for 60 s; 1831 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:20:35Z launcher: no commit for 60 s; 1891 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- 2026-12-07T20:21:35Z launcher: no commit for 60 s; 1952 s elapsed. Files changed so far: docs/mutants/7-bch-field.md, docs/worker-notes/demand-354d9da067e44796b6cc7cdca4df3acf.md, tests/mutants_7_bch_field.rs.
- final: tools/gate.sh ended with GATE GREEN; targeted mutant re-run: 53 caught, 1 missed (listed equivalent), 62 over 30 s.
