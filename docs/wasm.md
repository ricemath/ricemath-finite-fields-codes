# WebAssembly module and JavaScript wrapper

## Status

| Part | Content | State |
| --- | --- | --- |
| 1 | Crate, ABI, field, poly, BCH, decoder, bounds | done |
| 2 | Remaining calls | done |
| 3 | JavaScript wrapper | done |
| 4 | Gate types check and fixture replay | done |
| 5 | Document and example | done |

## Install from npm

The package is on npm. Install it with this command:

```sh
npm install @ricemath/finite-fields-codes
```

Use Node 22 or later. The npm page is https://www.npmjs.com/package/@ricemath/finite-fields-codes

## Build

Adding the target is an owner step: `rustup target add wasm32-unknown-unknown`.
Then build from the repository root:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-finite-fields-codes-wasm
```

The module is `target/wasm32-unknown-unknown/release/ricemath_finite_fields_codes_wasm.wasm`.

## Use from Node

With Node 22, import `load` from `wasm/js/finite-fields-codes.js`, pass the bytes
of the `.wasm` file, and call the members of `f64`. Use `BigInt` for `u64`
arguments and results; polynomial coefficients and other `u32` values are numbers.
Run the example from the repository root:

```sh
node wasm/js/example.mjs target/wasm32-unknown-unknown/release/ricemath_finite_fields_codes_wasm.wasm
```

## Reed-Solomon over GF(2^m)

The module has the 13 functions of the Rust module `rs_gf2m` (see the [functions page](pages/functions.md)) as the call numbers 62 to 74: `gf2m_add`, `gf2m_mul`, `gf2m_pow`, `gf2m_inv`, `gf2m_fill_tables`, `gf2m_mul_tables`, `rs2m_generator`, `rs2m_encode`, `rs2m_syndromes`, `rs2m_decode` and the three byte versions. In JavaScript they are `gf2mAdd` and so on, with a section for each in the [package README](../wasm/js/README.md). The field is the two arguments `m` and `polynomial`; symbols are numbers below 65536 (below 256 for bytes). The module sizes its own buffers, so there is no `scratch` argument. The call numbers 0 to 61 and the fixture replay are unchanged; the test `wasm/tests/rs_gf2m.mjs` replays `tests/data/rs_gf2m.tsv` (exact, no tolerance) and tests invalid input, and an error is a thrown `FiniteFieldsCodesError`, never a trap. Go and Ada have the functions too. The Excel add-in has the six `gf2m_` functions (see the [Excel page](excel.md)); the `rs2m_` functions are not in it yet.

## Rules

- Use one module instance per thread. The module has one set of buffers and is not thread safe.
- The module import list is empty; `load` instantiates it with `{}`.
- There is no f32 interface or f32 rounding: `f64` carries exact integers. Soft
  samples are `i32` values sent as exact numbers. Do not round them through f32,
  which cannot represent every `i32` exactly.
- Calls have at most 16777216 argument slots, including scalars, list lengths
  and list entries; more gives status 100 (`bad_call`).
- A panic in the module is a `WebAssembly.RuntimeError`. Make a new instance after it.
- The package is private and is not published.

## Module ABI

Build `cargo build --offline --locked --release --target wasm32-unknown-unknown -p ricemath-finite-fields-codes-wasm`. The module has no imports and is not published. Export names start with `rm_finitefieldscodes_wasm_`. Addresses are `u32` offsets in module memory; names are null-terminated.
Call `args(count) -> u32`, write the argument slots at its returned address, then `call(function) -> i32`. `args` returns 0 above 16777216 values. Read `result_ptr() -> u32` and `result_len() -> u32`; the result is valid until the next `args` or `call`. Each call clears previous results.
`error_ptr() -> u32` addresses the last detail record: C library `RmFinitefieldscodesErrorDetail`, in field order `code`, `set`, `expected`, `found`, `index`, `expected_value`, `found_value`, `field`, `reason` (see [C ABI](c-api.md)). Success clears the record. `function_count() -> u32` returns 57; `function_name(function) -> u32` gives its name, or 0 for an unknown number. `version() -> u32` gives the version string.
`status_name(status) -> u32` gives the C kind name, or `bad_call` for 100 (`RM_FINITEFIELDSCODES_WASM_BAD_CALL`). Status 0 is success; core errors use the C code (kind in low byte, parameter position plus one in next byte). Status 100 means a wrong count, unknown or pending function number, invalid integer slot or oversized argument list; the result is empty. Part 2 calls return 100 until implemented.
Arguments and results are `f64` slots: `u32` is its exact numeric value; `u64` travels as `f64::from_bits` (the JavaScript wrapper returns `BigInt`). A `u128` uses two bit-pattern slots, high then low. An `i128` uses the same order with two’s-complement bits; signed `i32` soft samples use exact numeric slots.
Arguments put scalars and slice lengths first in Rust parameter order, then slices consecutively; the last slice consumes the remaining slots. Polynomial results contain trimmed coefficients; records use field order.
Numbers follow computation-export order in `capi/src/lib.rs`; the 57 names are available through `function_name`. Implemented calls:

| No | Function | Arguments | Result |
| --- | --- | --- | --- |
| 0 | `is_prime` | n | 0 or 1 |
| 1 | `rs_generator` | field, n, k, alpha | generator coefficients |
| 2, 3 | `rs_encode`, `rs_syndromes` | field, n, k, alpha, message... or word... | n codeword symbols or n-k syndromes |
| 4 | `rs_decode` | field, n, k, alpha, word... | errors, n codeword symbols |
| 5 | `rs_decode_erasures` | field, n, k, alpha, word_len, word..., erasures... | errors, n codeword symbols |
| 6, 7, 9 | `squarefree_factorization`, `distinct_degree_factorization`, `factor` | field, f... | factor records: multiplicity, len, len coefficients; repeated to result end |
| 8 | `equal_degree_factorization` | field, d, f... | factor records as above |
| 10 | `weight_distribution` | field, n, k, generator... | n+1 counts (u64) |
| 11 | `krawtchouk` | q, n, j, x | high, low (i128) |
| 12 | `macwilliams` | q, n, k, a... (u64) | n+1 counts (u64) |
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
| 39, 42 | `hamming_encode`, `extended_hamming_encode` | r, message (u64) | codeword (u64) |
| 40 | `hamming_syndrome` | r, word (u64) | syndrome |
| 41, 43 | `hamming_decode`, `extended_hamming_decode` | r, word (u64) | codeword (u64), message (u64), errors |
| 44, 46 | `is_irreducible`, `is_primitive` | field, f... | 0 or 1 |
| 45 | `order_of_x` | field, f... | order (u64) |
| 47, 48 | `first_irreducible`, `first_primitive` | field, m | coefficients |
| 49 | `count_irreducible` | field, m | high, low (u128) |
| 50 | `count_primitive` | field, m | count (u64) |
| 51 | `rm_dimension` | r, m | dimension |
| 52 | `rm_generator` | r, m | generator rows (u64) |
| 53 | `rm_encode` | r, m, message (u64) | codeword (u64) |
| 54 | `rm_decode` | r, m, word (u64) | codeword (u64), message (u64), errors |
| 55 | `rm1_decode_ml` | m, word (u64) | codeword (u64), message (u64), errors |
| 56 | `rm1_decode_soft` | m, soft... (i32) | codeword (u64), message (u64), errors |

## JavaScript wrapper

`wasm/js/finite-fields-codes.js` is an ES module for Node 22 and browsers (no `require`, no import, no network). `wasm/js/finite-fields-codes.d.ts` holds the hand-written types and `wasm/js/package.json` the private package `@ricemath/finite-fields-codes`. The wrapper computes nothing: every number comes from the module.

Exports:
- `STATUS`: frozen; the C kinds (`OK` 0 to `UNKNOWN_ERROR` 9) and `BAD_CALL: 100`.
- `FiniteFieldsCodesError extends Error`: `status` (full code), `code` (kind name), `input` (detail field), `reason`.
- `load(source)`: `source` is an `ArrayBuffer`, a typed array or a `WebAssembly.Module`. It returns `version`, `exports`, `functionNames` and `f64`. A function number is found by its name in `functionNames`.

`f64.call(name, args)` calls a function by its C name with an array of arguments; an unknown name throws status 100 and makes no call. Each function also has a camelCase member (`f64.polyMul(...)`) made from one table of member, function name and arguments. Lengths are not arguments: the wrapper writes them. Lists are arrays or typed arrays. `u64` arguments (marked `u64` above) take a `BigInt` or an integer `Number`; `u64` and `u128` results are `BigInt`, `krawtchouk` is a signed `BigInt`. Booleans: `isPrime`, `isIrreducible`, `isPrimitive`. Polynomials are frozen arrays of numbers.

| Result | Members | Value |
| --- | --- | --- |
| decoded | `bchDecode`, `hammingDecode`, `extendedHammingDecode`, `rmDecode`, `rm1DecodeMl`, `rm1DecodeSoft` | `{codeword, message, errors}` |
| RS decoded | `rsDecode`, `rsDecodeErasures` | `{errors, codeword}` |
| factors | `squarefreeFactorization`, `distinctDegreeFactorization`, `equalDegreeFactorization`, `factor` | array of `{multiplicity, len, coeffs}` |
| division | `polyDivRem` | `{quotient, remainder}` |
| degree | `polyDegree` | `{degree, found}` |
| generators | `qrGenerators` | `{g1, g2}` |

A core error throws `FiniteFieldsCodesError` with the C code in `status`, the kind name in `code` and the detail `field` and `reason`; a call the module refuses has status 100.

```js
import { readFile } from "node:fs/promises";
import { load } from "./finite-fields-codes.js";

const m = await load(await readFile("ricemath_finite_fields_codes_wasm.wasm"));
console.log(m.f64.isPrime(7), m.f64.sphereVolume(2, 7, 3));
```

## Tests and proof of equal bits

The WebAssembly step of `tools/gate.sh` builds the release module for
`wasm32-unknown-unknown`, copies it into `target/wasm/`, and runs two Node scripts.
It prints `SKIPPED:` if Node or the Rust target is missing.

`wasm/tests/check-types.mjs` compares the JavaScript value exports with the imported
module and the declarations, compares every `Functions` member with `f64`, and
checks that the package is private and has no dependencies.

`wasm/examples/fixture_results.rs` embeds all six fixture tables and calls the
native numbered dispatcher. It emits tab-separated `R` records containing the
function number, case, argument bits, result bits, status and detail field, followed
by `END <count>`. It rejects unexpected core errors and every `BadCall`.
The current ABI covers 57 functions and emits 2950 records. Rows for functions
outside that ABI (including extension-field methods and `Fp` methods) and
`BufferTooSmall` rows are omitted: the module owns its output buffers and exposes
no capacity argument. The Rust fixture tests cover those rows; the replay proves
equal bits for the records emitted by the native dispatcher.

`wasm/tests/replay.mjs` rejects module imports, compares each record's status,
result bits and detail field, verifies the final count and coverage of all function
numbers, and compares three named wrapper members with numbered calls. Bitwise
comparison preserves integer patterns carried in NaN slots. At most 20 differences
are printed on failure. A passing run prints `types check:` and
`wasm replay: 2950 fixture rows with equal bits`.

## Limits of the number theoretic transform

- Every value is an integer below the modulus of the field (a 32-bit prime). An integer above 2^53, and 2^53 itself, is never rounded: the call throws `FiniteFieldsCodesError` (`invalid_input`). Pass large values as `BigInt` or `Number`; both are rejected the same way.
- The length of a transform is a power of two that divides `p - 1`. For `convolveMod`, `a.length + b.length - 1` is rounded up to a power of two, and that length must divide `p - 1`. Two lists that are each short enough can together be too long: the call throws. Inputs at exactly the limit succeed.
- `tools/gate.sh` runs `wasm/tests/ntt-precision.mjs` and `wasm/tests/ntt-limits.mjs`; the gate fails when one fails.

## Example

Source: [wasm/js/example.mjs](../wasm/js/example.mjs) (Node, standard library only).
It calls five members from the field, bounds, polynomial, Hamming and Reed-Muller
modules, then prints an invalid input's status, code, input and reason. Every
result comes from the module. BigInt results are printed as strings ending in `n`.
The gate compares its output exactly with this block.

<!-- expected output of wasm/js/example.mjs -->
```text
isPrime(97): true
sphereVolume(2, 7, 3): "64n"
polyMul(5, [1, 2], [3, 4]): [3,0,3]
hammingEncode(3, 11): "85n"
rmDimension(1, 3): 4
error: status=257 code=invalid_input input=q reason=must be at least 2
```
