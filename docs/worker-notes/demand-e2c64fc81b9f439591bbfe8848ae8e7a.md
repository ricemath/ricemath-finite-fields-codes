# Notes demand-e2c64fc81b9f439591bbfe8848ae8e7a

- Plan: replace .github/workflows/release.yml with the given text (light check + trusted publishing).
- Update the release tests in .github/workflows/gate-prerequisites.mjs (only release-related tests and helpers).
- Fix "not published" sentences in README.md, docs/go.md, go/README.md, go/INSTALL.md, docs/perl.md, perl/README.md; the release-checklist docs only if they tell the old way.
- Run node --test on gate-prerequisites.mjs and tools/gate.sh if the tools exist here.
