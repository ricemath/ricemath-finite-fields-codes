# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Crate, ABI, field, poly, BCH, decoder, bounds | done |
| 2 | Remaining calls | pending |
| 3 | JavaScript wrapper | pending |
| 4 | Gate types check and fixture replay | pending |
| 5 | Document and example | pending |

## Module ABI

Build `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-finite-fields-codes-wasm`. The module has no imports and is not published. Export names start with `rm_finitefieldscodes_wasm_`. Addresses are `u32` offsets in module memory; names are null-terminated.
Call `args(count) -> u32`, write the argument slots at its returned address, then `call(function) -> i32`. `args` returns 0 above 16777216 values. Read `result_ptr() -> u32` and `result_len() -> u32`; the result is valid until the next `args` or `call`. Each call clears previous results.
`error_ptr() -> u32` addresses the last detail record: C library `RmFinitefieldscodesErrorDetail`, in field order `code`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`, `field`, `reason` (see [C ABI](c-api.md)). Success clears the record. `function_count() -> u32` returns 57; `function_name(function) -> u32` gives its name, or 0 for an unknown number. `version() -> u32` gives the version string.
`status_name(status) -> u32` gives the C kind name, or `bad_call` for 100 (`RM_FINITEFIELDSCODES_WASM_BAD_CALL`). Status 0 is success; core errors use the C code (kind in low byte, parameter position plus one in next byte). Status 100 means a wrong count, unknown or pending function number, invalid integer slot or oversized argument list; the result is empty. Part 2 calls return 100 until implemented.
Arguments and results are `f64` slots: `u32` is its exact numeric value; `u64` travels as `f64::from_bits` (the planned JavaScript wrapper returns `BigInt`). A `u128` uses two bit-pattern slots, high then low.
Arguments put scalars and slice lengths first in Rust parameter order, then slices consecutively; the last slice consumes the remaining slots. Polynomial results contain trimmed coefficients; records use field order.
Numbers follow computation-export order in `capi/src/lib.rs`; the 57 names are available through `function_name`. Implemented calls:

| No | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `is_prime` | n | 0 or 1 |
| 13 | `poly_degree` | a... | degree (0 for zero), found (0 or 1) |
| 14-18 | `poly_add`, `poly_sub`, `poly_mul`, `poly_rem`, `poly_gcd` | field, a_len, a..., b... | coefficients |
| 19, 20 | `poly_monic`, `poly_derivative` | field, a... | coefficients |
| 21 | `poly_scale` | field, c, a... | coefficients |
| 22 | `poly_div_rem` | field, a_len, a..., b... | q_len, q..., r... |
| 23 | `poly_eval` | field, x, a... | value |
| 24 | `poly_mul_mod` | field, a_len, b_len, a..., b..., m... | coefficients |
| 25 | `poly_pow_mod` | field, a_len, e (u64), a..., m... | coefficients |
| 26 | `bch_generator` | m, prim, t | generator (u64) |
| 27 | `bch_dimension` | m, prim, t | k |
| 28 | `bch_encode` | m, prim, t, message (u64) | codeword (u64) |
| 29 | `bch_syndromes` | m, prim, t, word (u64) | 2t syndromes |
| 30 | `qr_generators` | n | g1 (u64), g2 (u64) |
| 31 | `cyclic_encode` | n, g (u64), message (u64) | codeword (u64) |
| 32 | `bch_decode` | m, prim, t, word (u64) | codeword (u64), message (u64), errors |
| 33-36 | `sphere_volume` (q, n, r), `singleton_bound`, `hamming_bound`, `gilbert_varshamov_bound` (q, n, d) | q, n, r or d | high, low (u128) |
| 37 | `plotkin_bound` | n, d | high, low (u128) |
| 38 | `griesmer_length` | q, k, d (u64) | length (u64) |
