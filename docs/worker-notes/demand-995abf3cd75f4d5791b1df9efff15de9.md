Plan: write wasm/js wrapper (table-driven), d.ts, package.json, docs/wasm.md section.
Built the wasm module with cargo (ok). Wrote all four files.
Node smoke test and tools/gate.sh were refused (needed approval), so neither was run.
Not verified by execution: wrapper output, d.ts/f64 member match, gate.
