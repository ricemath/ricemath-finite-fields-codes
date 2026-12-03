Plan: add 13 `export!` functions for bch, bch_decode and bounds to capi/src/lib.rs.
New result structs: U128 (lo, hi), QrGenerators, BinaryDecoded. New abi kinds for u64, u128 and the structs.
Tests in a new test module read their inputs from the fixture files (no typed fixture values).
Next: write code, run cargo test -p capi, then tools/gate.sh, then commit.
- 2026-12-03T08:01:30Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-b10aea1af40c4cc599dbe92fe6c5e9a6.md.
- 2026-12-03T08:02:31Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: capi/src/lib.rs, docs/worker-notes/demand-b10aea1af40c4cc599dbe92fe6c5e9a6.md.
