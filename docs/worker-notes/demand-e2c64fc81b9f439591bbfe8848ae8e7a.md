# Notes demand-e2c64fc81b9f439591bbfe8848ae8e7a

- Plan: replace .github/workflows/release.yml with the given text (light check + trusted publishing).
- Update the release tests in .github/workflows/gate-prerequisites.mjs (only release-related tests and helpers).
- Fix "not published" sentences in README.md, docs/go.md, go/README.md, go/INSTALL.md, docs/perl.md, perl/README.md; the release-checklist docs only if they tell the old way.
- Run node --test on gate-prerequisites.mjs and tools/gate.sh if the tools exist here.
- Done: release.yml replaced; release tests rewritten; node --test gate-prerequisites.mjs = 73 pass, 0 fail.
- Done: go/README.md (3 sentences), docs/perl.md (1 sentence). No release-checklist edit needed for the old-way sentence? See next line.
- Running tools/gate.sh in background (log in the tasks output, not committed).
- Last line (before stop): gate result pending.
- 2026-12-24T07:04:41Z launcher: no commit for 60 s; 181 s elapsed. Files changed so far: .git-msg/demand-e2c64fc81b9f439591bbfe8848ae8e7a.txt, .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/perl.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-e2c64fc81b9f439591bbfe8848ae8e7a.md, go/README.md.
- 2026-12-24T07:05:42Z launcher: no commit for 60 s; 242 s elapsed. Files changed so far: .git-msg/demand-e2c64fc81b9f439591bbfe8848ae8e7a.txt, .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/perl.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-e2c64fc81b9f439591bbfe8848ae8e7a.md, go/README.md.
- 2026-12-24T07:06:43Z launcher: no commit for 60 s; 303 s elapsed. Files changed so far: .git-msg/demand-e2c64fc81b9f439591bbfe8848ae8e7a.txt, .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/perl.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-e2c64fc81b9f439591bbfe8848ae8e7a.md, go/README.md.
- 2026-12-24T07:07:44Z launcher: no commit for 60 s; 364 s elapsed. Files changed so far: .git-msg/demand-e2c64fc81b9f439591bbfe8848ae8e7a.txt, .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/perl.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-e2c64fc81b9f439591bbfe8848ae8e7a.md, go/README.md.
- 2026-12-24T07:08:45Z launcher: no commit for 60 s; 425 s elapsed. Files changed so far: .git-msg/demand-e2c64fc81b9f439591bbfe8848ae8e7a.txt, .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/perl.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-e2c64fc81b9f439591bbfe8848ae8e7a.md, go/README.md.
- 2026-12-24T07:09:46Z launcher: no commit for 60 s; 486 s elapsed. Files changed so far: .git-msg/demand-e2c64fc81b9f439591bbfe8848ae8e7a.txt, .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/perl.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-e2c64fc81b9f439591bbfe8848ae8e7a.md, go/README.md.
- 2026-12-24T07:10:46Z launcher: no commit for 60 s; 547 s elapsed. Files changed so far: .git-msg/demand-e2c64fc81b9f439591bbfe8848ae8e7a.txt, .github/workflows/gate-prerequisites.mjs, .github/workflows/release.yml, docs/perl.md, docs/release-checklist-0.1.md, docs/worker-notes/demand-e2c64fc81b9f439591bbfe8848ae8e7a.md, go/README.md.
