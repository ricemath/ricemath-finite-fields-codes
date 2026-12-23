# Worker notes: FFCODES-GEN528-TEST-RENDERS-A-FIXED-SAMPLE-PAGE

- The test maps docs/pages/functions.md to tests/data/gen528/functions.md, which does not exist yet.
- Plan: copy the live page to tests/data/gen528/functions.md as a fixed sample (cp, no hand typing).
- Then run tests/gen528_refactor.rs, and pin the digest the test reports for the sample.
- The live-files check already exists in the test (LIVE_CHECK), so no new check is needed there.
- Run tools/gate.sh last and check that it ends with GATE GREEN.
- 2026-12-23T12:05:23Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: .gen528/gen.py, CHANGELOG.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-1d57ecfd9dc744b29ecad4f4f223824d.md, fortran/README.md.
- 2026-12-23T12:06:23Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: .gen528/gen.py, CHANGELOG.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-1d57ecfd9dc744b29ecad4f4f223824d.md, fortran/README.md.
- 2026-12-23T12:07:24Z launcher: no commit for 60 s; 211 s elapsed. Files changed so far: .gen528/gen.py, CHANGELOG.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-1d57ecfd9dc744b29ecad4f4f223824d.md, fortran/README.md.
- 2026-12-23T12:08:25Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: .gen528/gen.py, CHANGELOG.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-1d57ecfd9dc744b29ecad4f4f223824d.md, fortran/README.md.
- 2026-12-23T12:09:25Z launcher: no commit for 60 s; 332 s elapsed. Files changed so far: .gen528/gen.py, CHANGELOG.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-1d57ecfd9dc744b29ecad4f4f223824d.md, fortran/README.md.
- 2026-12-23T12:10:25Z launcher: no commit for 60 s; 393 s elapsed. Files changed so far: .gen528/gen.py, CHANGELOG.md, README.md, cobol/README.md, docs/ada.md, docs/c-api.md, docs/excel.md, docs/matlab.md, docs/pages/functions.md, docs/perl.md, docs/worker-notes/demand-1d57ecfd9dc744b29ecad4f4f223824d.md, fortran/README.md.
