# Worker notes: FFCODES-GEN528-TEST-RENDERS-A-FIXED-SAMPLE-PAGE

- The test maps docs/pages/functions.md to tests/data/gen528/functions.md, which does not exist yet.
- Plan: copy the live page to tests/data/gen528/functions.md as a fixed sample (cp, no hand typing).
- Then run tests/gen528_refactor.rs, and pin the digest the test reports for the sample.
- The live-files check already exists in the test (LIVE_CHECK), so no new check is needed there.
- Run tools/gate.sh last and check that it ends with GATE GREEN.
