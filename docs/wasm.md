# WebAssembly module and JavaScript wrapper

The workspace member `wasm/` builds a WebAssembly module with a plain C ABI: no wasm-bindgen, no
import, one numbered call export. Argument and result lists are `f64`. An integer wider than 53 bits
travels as its bit pattern in an `f64` slot (`f64::from_bits`); the JavaScript wrapper gives `BigInt`.
The module is not published.

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Crate, call exports, field, poly, bch, bch_decode and bounds calls | done |
| 2 | The other calls | not done |
| 3 | JavaScript wrapper | not done |
| 4 | Gate step: types check and fixture replay | not done |
| 5 | This document and the example | not done |

A function number that part 2 adds gives status 100 until part 2.

## Module ABI

Build: `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-finite-fields-codes-wasm`.
The module has no import.

Exports (all `rm_finitefieldscodes_wasm_` plus the name; an address is a `u32` in module memory):

| Name | Use |
| --- | --- |
| `args(count) -> u32` | Make room for `count` values; returns the address of the list, or 0 above 16777216. |
| `call(function) -> i32` | Run function number `function` on the list; returns the status. |
| `result_ptr()`, `result_len()` | Address and value count of the result list; valid until the next `args` or `call`. |
| `error_ptr()` | Address of the detail record of the last call. |
| `function_count()`, `function_name(function)` | Number of functions, and the address of a null-terminated name (0 if unknown). |
| `status_name(status)` | Address of a null-terminated status name; `bad_call` for 100. |
| `version()` | Address of the null-terminated version text. |

Call order: `args(n)`, write `n` `f64` values at the address, `call(function)`, read the result list,
read the detail record if the status is not 0. A call clears the result list first.

Status: 0 is success. A core error gives the C library code of `docs/c-api.md` (kind in the low byte,
parameter position plus one in the next byte). 100 (`RM_FINITEFIELDSCODES_WASM_BAD_CALL`) is a wrong
value count, an unknown function number, a value that is not an exact `u32` where one is needed, or
a list above 16777216 values; its result list is empty.

Detail record: the layout of `RmFinitefieldscodesErrorDetail` of the C library (`code`, `set`, `expected`,
`found`, `index`, `expected_value`, `found_value`, `field`, `reason`); `code` is the status.

Argument layout: first the scalars and the length prefixes in the order of the Rust parameters (a slice
that is not the last one gives its length there), then the slices one after the other; the last slice
is the rest of the list. A `u32` is its value. A `u64` is `f64::from_bits`.
Results: a polynomial is its trimmed coefficients; a `u128` is two slots, high then low 64 bits, as bit patterns.

Function numbers are the order of the export lines of `capi/src/lib.rs` (57 names; `function_name`
gives them). Part 1 calls:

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
