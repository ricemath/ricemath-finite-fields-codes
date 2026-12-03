# Changelog

## Unreleased

- `capi/`: 60 C functions, caller-owned error details, replay and thread tests, and a documented example checked with static and shared libraries.
- `wasm/`: WebAssembly module with 57 functions, a JavaScript wrapper, a fixture replay with equal bits, and a documented Node example checked by the gate.
- `python/`: ctypes package over the C library, a fixture replay with equal bits, a thread test, and a documented example checked by pytest (`docs/python.md`); not published.

## 0.1.0

- Exact finite-field and coding-theory functions with no allocation, no unsafe code, no float,
  no dependencies, and `no_std` support. MIT OR Apache-2.0; publication remains an owner step.
- Shared API: `Error`, `Factor`, `BinaryDecoded`, `MAX_DEGREE`, `MAX_LEN`, `MAX_EXT_DEGREE`,
  and `VERSION`; field, factoring, and coding functions re-exported at the crate root.
- Exact fixtures for all 69 fixture functions (routes O, S, X), property tests (P), and the
  validation report. The gate checks fixture integrity, specs, lint standard v1, tests, and docs.
- `bch`: `bch_generator`, `bch_dimension`, `bch_encode`, `bch_syndromes`.
- `bch_decode`: `bch_decode`.
- `bounds`: `sphere_volume`, `singleton_bound`, `hamming_bound`, `gilbert_varshamov_bound`, `plotkin_bound`, `griesmer_length`.
- `ext`: `new`, `degree`, `add`, `sub`, `mul`, `inv`, `pow`, `frobenius`, `trace`, `norm`.
- `factor`: `equal_degree_factorization`, `factor`.
- `field`: `new`, `modulus`, `reduce`, `add`, `sub`, `neg`, `mul`, `pow`, `inv`, `div`, `order`, `primitive_root`, `is_prime`.
- `hamming`: `hamming_encode`, `hamming_syndrome`, `hamming_decode`, `extended_hamming_encode`, `extended_hamming_decode`.
- `irreducible`: `is_irreducible`, `order_of_x`, `is_primitive`, `first_irreducible`, `first_primitive`.
- `poly`: `degree`, `add`, `sub`, `scale`, `mul`, `div_rem`, `rem`, `monic`, `gcd`, `eval`, `derivative`, `mul_mod`, `pow_mod`.
- `reed_muller`: `rm_dimension`, `rm_generator`, `rm_encode`, `rm_decode`.
- `reed_solomon`: `rs_generator`, `rs_encode`, `rs_syndromes`.
- `rs_decode`: `rs_decode`.
- `sqfree`: `squarefree_factorization`, `distinct_degree_factorization`.
- `weights`: `weight_distribution`, `krawtchouk`, `macwilliams`.
- README function table, release metadata, completed plan rows, and the release checklist.
- Repository rules, licences, oracle provenance, and the gate are included from the seed.
