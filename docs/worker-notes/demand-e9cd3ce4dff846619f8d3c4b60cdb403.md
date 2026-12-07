# Worker notes demand-e9cd3ce4

Plan: make wasm/js an npm package (package.json files/version/publishConfig), load() with no arg reads packaged .wasm,
wasm/build-npm.sh builds+copies, README, .github/workflows/npm.yml (OIDC), wasm/tests/package.mjs (npm pack + install + load()).
Why: owner order 2026-12-07 to make the wrapper installable; nothing is published here.
- package.mjs passes in 5 s (pack, offline install, load() and load(bytes) vs fixture row); next npm.yml + tsc
- wrote .github/workflows/npm.yml (OIDC, sha pins); running gate
- 2026-12-07T23:08:28Z launcher: no commit for 61 s; 244 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e9cd3ce4dff846619f8d3c4b60cdb403.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/finite-fields-codes.d.ts, wasm/js/finite-fields-codes.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:09:37Z launcher: no commit for 62 s; 313 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e9cd3ce4dff846619f8d3c4b60cdb403.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/finite-fields-codes.d.ts, wasm/js/finite-fields-codes.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:10:45Z launcher: no commit for 61 s; 381 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e9cd3ce4dff846619f8d3c4b60cdb403.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/finite-fields-codes.d.ts, wasm/js/finite-fields-codes.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:11:47Z launcher: no commit for 60 s; 443 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e9cd3ce4dff846619f8d3c4b60cdb403.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/finite-fields-codes.d.ts, wasm/js/finite-fields-codes.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:12:48Z launcher: no commit for 60 s; 504 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e9cd3ce4dff846619f8d3c4b60cdb403.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/finite-fields-codes.d.ts, wasm/js/finite-fields-codes.js, wasm/js/package.json, wasm/tests/package.mjs.
- 2026-12-07T23:13:49Z launcher: no commit for 60 s; 565 s elapsed. Files changed so far: .github/workflows/npm.yml, .gitignore, docs/worker-notes/demand-e9cd3ce4dff846619f8d3c4b60cdb403.md, wasm/build-npm.sh, wasm/js/README.md, wasm/js/finite-fields-codes.d.ts, wasm/js/finite-fields-codes.js, wasm/js/package.json, wasm/tests/package.mjs.
