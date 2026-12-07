# Worker notes demand-e9cd3ce4

Plan: make wasm/js an npm package (package.json files/version/publishConfig), load() with no arg reads packaged .wasm,
wasm/build-npm.sh builds+copies, README, .github/workflows/npm.yml (OIDC), wasm/tests/package.mjs (npm pack + install + load()).
Why: owner order 2026-12-07 to make the wrapper installable; nothing is published here.
- package.mjs passes in 5 s (pack, offline install, load() and load(bytes) vs fixture row); next npm.yml + tsc
- wrote .github/workflows/npm.yml (OIDC, sha pins); running gate
