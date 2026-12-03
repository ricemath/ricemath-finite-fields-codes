# C library

`capi/` is a thin C boundary over `ricemath-finite-fields-codes`, with 60 exported
functions: 57 computation functions and three diagnostic/version helpers. It has no
formula of its own. Results preserve the bits of the Rust core's exact integers;
there is no floating-point approximation. The library is not published.

## Build and link

Run from the repository root with Rust and a C99 compiler installed:

```sh
cargo build --release -p ricemath-finite-fields-codes-capi
```

The package produces `target/release/libricemath_finite_fields_codes_capi.a` and,
on Linux, `target/release/libricemath_finite_fields_codes_capi.so`.
Include `ricemath_finitefieldscodes.h` from `capi/include/`. For a static link on Linux:

```sh
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include \
  capi/examples/example.c target/release/libricemath_finite_fields_codes_capi.a \
  -ldl -lpthread -lm -o target/capi-example-static
./target/capi-example-static
```

For a shared link on Linux, make the runtime loader find the release directory:

```sh
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include \
  capi/examples/example.c -L target/release -lricemath_finite_fields_codes_capi \
  -Wl,-rpath,"$PWD/target/release" -o target/capi-example-shared
./target/capi-example-shared
```

Shared-library suffixes and system link libraries depend on the target platform;
the commands above and the gate exercise Linux. The header also supports C++11
through `extern "C"`. Generate it with `python3 -I tools/gen_capi.py`, or check it
without rewriting it with `python3 -I tools/gen_capi.py --check`. The generator
reads the C boundary declarations; do not edit the header by hand.

## Names and arguments

Exported names start with `rm_finitefieldscodes_`, followed by the Rust function
name; polynomial operations add `poly_`. The table below gives the exact mapping.
`field` is the prime modulus passed to `Fp::new`, rather than an opaque handle.
This interface exposes a selected set of core operations; it has no extension-field
handle or GF(p) arithmetic-method wrappers.

Integers retain their widths: `uint32_t`, `uint64_t`, `int32_t` and `size_t` match
Rust `u32`, `u64`, `i32` and `usize`. Boolean results are 0 or 1. A slice is a
pointer and element count; capacities count elements, never bytes. Even an empty
slice needs a non-null, correctly aligned pointer. Non-null input pointers must
be valid for their lengths; output pointers must designate writable aligned
storage for their capacities. Keep input, output and detail storage distinct;
invalid memory or overlapping buffers are not diagnosed by return codes.

Polynomial coefficients are lowest degree first, below the prime modulus, with
trailing zeros allowed. The core limit is degree 64 (65 coefficients). Binary
words use bit `i` for coordinate `i`. Follow the [core specs](../spec/) for each
operation's checks and limits; the boundary calls those same functions.

Result structs are declared in the header:

| Struct | Meaning |
|---|---|
| `RmFinitefieldscodesU128` | Unsigned integer `hi * 2^64 + lo`, both halves `uint64_t`. |
| `RmFinitefieldscodesI128` | Signed integer `hi * 2^64 + lo`, signed `int64_t hi` and unsigned `uint64_t lo`. |
| `RmFinitefieldscodesBinaryDecoded` | `uint64_t codeword`, `uint64_t message`, `uint32_t errors`. |
| `RmFinitefieldscodesQrGenerators` | Two generator bit masks, `uint64_t g1` and `g2`. |
| `RmFinitefieldscodesFactor` | `uint32_t multiplicity`, `size_t len`, and `uint32_t coeffs[65]`, zero padded. Distinct-degree factorization uses multiplicity as its degree label. |

Use the halves directly for exact 128-bit results. A conversion to `double` can
lose integer bits; the example's `%.15g` conversions are only for small integers
that are represented exactly. Computation results themselves contain no floats.

## Codes and error details

The 57 computation functions return `int32_t`: zero means success. On failure,
`code & 255` is the kind and `code / 256` is the one-based C parameter position,
including pointers and lengths. Zero in the position part means no parameter
was identified. Thus `code / 256 - 1` gives a zero-based position, or -1 when
absent. The `field` parameter maps the core argument name `p` to its C position.
Required null pointers are checked first, in C signature order, before core
validation. Check the return code before using an output; do not assume that
output buffers are preserved on failure.

| Kind | Constant suffix (`RM_FINITEFIELDSCODES_`) | Kind name |
|---:|---|---|
| 0 | `OK` | `ok` |
| 1 | `INVALID_INPUT` | `invalid_input` |
| 2 | `BUFFER_TOO_SMALL` | `buffer_too_small` |
| 3 | `NO_INVERSE` | `no_inverse` |
| 4 | `NO_VALUE` | `no_value` |
| 5 | `OVERFLOW` | `overflow` |
| 6 | `DECODING_FAILURE` | `decoding_failure` |
| 7 | `NULL_POINTER` | `null_pointer` |
| 8 | `PANIC` | `panic` |
| 9 | `UNKNOWN_ERROR` | `unknown_error` |

`rm_finitefieldscodes_error_kind(code)` extracts the kind.
`rm_finitefieldscodes_error_kind_name(code)` returns a static null-terminated
string for that kind (`unknown` for an unrecognized kind).
`rm_finitefieldscodes_version()` returns a static null-terminated package version.
These three helpers take no detail argument; their string results must not be
freed or modified. The default `std` build catches unwinding panics at the C
boundary and reports kind 8; an abort cannot be caught.

Every computation function ends with `RmFinitefieldscodesErrorDetail *detail`.
Pass `NULL` to omit it, or pass a caller-owned object distinct from the outputs.
The boundary writes detail last, once per call. Success clears every field.

| Detail member | Meaning |
|---|---|
| `int32_t code` | Full return code, including position. |
| `uint32_t set` | Presence bits for numeric fields; test these before using a number. |
| `uint64_t expected` | Required integer or buffer length. |
| `uint64_t found` | Observed integer. |
| `uint64_t index` | Offending index. |
| `double expected_value`, `double found_value` | Reserved floating diagnostic slots; these exact-integer wrappers leave them unset. |
| `char field[32]` | Core argument name, or C argument name for a null pointer. Empty if no field applies. |
| `char reason[128]` | Explanation of the failure. |

Text arrays are zero padded and null terminated; truncation preserves UTF-8
character boundaries. Unset numeric fields are zero. Presence macros are
`RM_FINITEFIELDSCODES_DETAIL_EXPECTED` (1), `_FOUND` (2), `_INDEX` (4),
`_EXPECTED_VALUE` (8) and `_FOUND_VALUE` (16), with the same full prefix.
Currently only buffer-too-small errors set a numeric field: `expected` is the
required element count and `set` includes `DETAIL_EXPECTED`.

## Threads

The boundary stores no error state and has no mutable global state. Calls can run
concurrently when each uses its own writable buffers and detail object; immutable
inputs can be shared. There is no last-error function or thread-local diagnostic.
The helper strings have static lifetime.

## Function table

Each C function name below includes the export prefix. Arguments and outputs
retain their C types. For the 57 computation rows, append the common final
`RmFinitefieldscodesErrorDetail *detail` argument; it is omitted from the table
for space. Outputs are passed after inputs, in the order shown. `const` pointer
arguments are inputs; `*_cap` is the capacity of its corresponding output buffer.
The special `poly_div_rem` order is `q, q_cap, q_len, r, r_cap, r_len`.
The return code is described above; helper return values appear explicitly.

| C function | Arguments | Outputs | Rust function |
|---|---|---|---|
| `rm_finitefieldscodes_is_prime` | `uint32_t n` | `uint32_t *out` | `field::is_prime` |
| `rm_finitefieldscodes_rs_generator` | `uint32_t field`, `size_t n`, `size_t k`, `uint32_t alpha` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `reed_solomon::rs_generator` |
| `rm_finitefieldscodes_rs_encode` | `uint32_t field`, `size_t n`, `size_t k`, `uint32_t alpha`, `const uint32_t *message`, `size_t message_len` | `uint32_t *out`, `size_t out_cap` | `reed_solomon::rs_encode` |
| `rm_finitefieldscodes_rs_syndromes` | `uint32_t field`, `size_t n`, `size_t k`, `uint32_t alpha`, `const uint32_t *word`, `size_t word_len` | `uint32_t *out`, `size_t out_cap` | `reed_solomon::rs_syndromes` |
| `rm_finitefieldscodes_rs_decode` | `uint32_t field`, `size_t n`, `size_t k`, `uint32_t alpha`, `const uint32_t *word`, `size_t word_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_errors` | `rs_decode::rs_decode` |
| `rm_finitefieldscodes_rs_decode_erasures` | `uint32_t field`, `size_t n`, `size_t k`, `uint32_t alpha`, `const uint32_t *word`, `size_t word_len`, `const size_t *erasures`, `size_t erasures_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_errors` | `rs_decode::rs_decode_erasures` |
| `rm_finitefieldscodes_squarefree_factorization` | `uint32_t field`, `const uint32_t *f`, `size_t f_len` | `RmFinitefieldscodesFactor *out`, `size_t out_cap`, `size_t *out_len` | `sqfree::squarefree_factorization` |
| `rm_finitefieldscodes_distinct_degree_factorization` | `uint32_t field`, `const uint32_t *f`, `size_t f_len` | `RmFinitefieldscodesFactor *out`, `size_t out_cap`, `size_t *out_len` | `sqfree::distinct_degree_factorization` |
| `rm_finitefieldscodes_equal_degree_factorization` | `uint32_t field`, `const uint32_t *f`, `size_t f_len`, `size_t d` | `RmFinitefieldscodesFactor *out`, `size_t out_cap`, `size_t *out_len` | `factor::equal_degree_factorization` |
| `rm_finitefieldscodes_factor` | `uint32_t field`, `const uint32_t *f`, `size_t f_len` | `RmFinitefieldscodesFactor *out`, `size_t out_cap`, `size_t *out_len` | `factor::factor` |
| `rm_finitefieldscodes_weight_distribution` | `uint32_t field`, `size_t n`, `size_t k`, `const uint32_t *generator`, `size_t generator_len` | `uint64_t *out`, `size_t out_cap` | `weights::weight_distribution` |
| `rm_finitefieldscodes_krawtchouk` | `uint32_t q`, `uint32_t n`, `uint32_t j`, `uint32_t x` | `RmFinitefieldscodesI128 *out` | `weights::krawtchouk` |
| `rm_finitefieldscodes_macwilliams` | `uint32_t q`, `size_t n`, `uint32_t k`, `const uint64_t *a`, `size_t a_len` | `uint64_t *out`, `size_t out_cap` | `weights::macwilliams` |
| `rm_finitefieldscodes_poly_degree` | `const uint32_t *a`, `size_t a_len` | `size_t *out`, `int32_t *found` | `poly::degree` |
| `rm_finitefieldscodes_poly_scale` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `uint32_t c` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::scale` |
| `rm_finitefieldscodes_poly_div_rem` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `const uint32_t *b`, `size_t b_len` | `uint32_t *q`, `size_t q_cap`, `size_t *q_len`, `uint32_t *r`, `size_t r_cap`, `size_t *r_len` | `poly::div_rem` |
| `rm_finitefieldscodes_poly_eval` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `uint32_t x` | `uint32_t *out` | `poly::eval` |
| `rm_finitefieldscodes_poly_mul_mod` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `const uint32_t *b`, `size_t b_len`, `const uint32_t *m`, `size_t m_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::mul_mod` |
| `rm_finitefieldscodes_poly_pow_mod` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `uint64_t e`, `const uint32_t *m`, `size_t m_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::pow_mod` |
| `rm_finitefieldscodes_bch_generator` | `uint32_t m`, `uint32_t prim`, `uint32_t t` | `uint64_t *out` | `bch::bch_generator` |
| `rm_finitefieldscodes_bch_dimension` | `uint32_t m`, `uint32_t prim`, `uint32_t t` | `uint32_t *out` | `bch::bch_dimension` |
| `rm_finitefieldscodes_bch_encode` | `uint32_t m`, `uint32_t prim`, `uint32_t t`, `uint64_t message` | `uint64_t *out` | `bch::bch_encode` |
| `rm_finitefieldscodes_bch_syndromes` | `uint32_t m`, `uint32_t prim`, `uint32_t t`, `uint64_t word` | `uint32_t *out`, `size_t out_cap` | `bch::bch_syndromes` |
| `rm_finitefieldscodes_qr_generators` | `uint32_t n` | `RmFinitefieldscodesQrGenerators *out` | `bch::qr_generators` |
| `rm_finitefieldscodes_cyclic_encode` | `uint32_t n`, `uint64_t g`, `uint64_t message` | `uint64_t *out` | `bch::cyclic_encode` |
| `rm_finitefieldscodes_bch_decode` | `uint32_t m`, `uint32_t prim`, `uint32_t t`, `uint64_t word` | `RmFinitefieldscodesBinaryDecoded *out` | `bch_decode::bch_decode` |
| `rm_finitefieldscodes_sphere_volume` | `uint32_t q`, `uint32_t n`, `uint32_t r` | `RmFinitefieldscodesU128 *out` | `bounds::sphere_volume` |
| `rm_finitefieldscodes_plotkin_bound` | `uint32_t n`, `uint32_t d` | `RmFinitefieldscodesU128 *out` | `bounds::plotkin_bound` |
| `rm_finitefieldscodes_griesmer_length` | `uint32_t q`, `uint32_t k`, `uint64_t d` | `uint64_t *out` | `bounds::griesmer_length` |
| `rm_finitefieldscodes_hamming_encode` | `uint32_t r`, `uint64_t message` | `uint64_t *out` | `hamming::hamming_encode` |
| `rm_finitefieldscodes_hamming_syndrome` | `uint32_t r`, `uint64_t word` | `uint32_t *out` | `hamming::hamming_syndrome` |
| `rm_finitefieldscodes_hamming_decode` | `uint32_t r`, `uint64_t word` | `RmFinitefieldscodesBinaryDecoded *out` | `hamming::hamming_decode` |
| `rm_finitefieldscodes_extended_hamming_encode` | `uint32_t r`, `uint64_t message` | `uint64_t *out` | `hamming::extended_hamming_encode` |
| `rm_finitefieldscodes_extended_hamming_decode` | `uint32_t r`, `uint64_t word` | `RmFinitefieldscodesBinaryDecoded *out` | `hamming::extended_hamming_decode` |
| `rm_finitefieldscodes_is_irreducible` | `uint32_t field`, `const uint32_t *f`, `size_t f_len` | `int32_t *out` | `irreducible::is_irreducible` |
| `rm_finitefieldscodes_order_of_x` | `uint32_t field`, `const uint32_t *f`, `size_t f_len` | `uint64_t *out` | `irreducible::order_of_x` |
| `rm_finitefieldscodes_is_primitive` | `uint32_t field`, `const uint32_t *f`, `size_t f_len` | `int32_t *out` | `irreducible::is_primitive` |
| `rm_finitefieldscodes_first_irreducible` | `uint32_t field`, `size_t m` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `irreducible::first_irreducible` |
| `rm_finitefieldscodes_first_primitive` | `uint32_t field`, `size_t m` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `irreducible::first_primitive` |
| `rm_finitefieldscodes_count_irreducible` | `uint32_t field`, `size_t m` | `RmFinitefieldscodesU128 *out` | `irreducible::count_irreducible` |
| `rm_finitefieldscodes_count_primitive` | `uint32_t field`, `size_t m` | `uint64_t *out` | `irreducible::count_primitive` |
| `rm_finitefieldscodes_rm_dimension` | `uint32_t r`, `uint32_t m` | `uint32_t *out` | `reed_muller::rm_dimension` |
| `rm_finitefieldscodes_rm_generator` | `uint32_t r`, `uint32_t m` | `uint64_t *rows`, `size_t rows_cap`, `size_t *rows_len` | `reed_muller::rm_generator` |
| `rm_finitefieldscodes_rm_encode` | `uint32_t r`, `uint32_t m`, `uint64_t message` | `uint64_t *out` | `reed_muller::rm_encode` |
| `rm_finitefieldscodes_rm_decode` | `uint32_t r`, `uint32_t m`, `uint64_t word` | `RmFinitefieldscodesBinaryDecoded *out` | `reed_muller::rm_decode` |
| `rm_finitefieldscodes_rm1_decode_ml` | `uint32_t m`, `uint64_t word` | `RmFinitefieldscodesBinaryDecoded *out` | `reed_muller::rm1_decode_ml` |
| `rm_finitefieldscodes_rm1_decode_soft` | `uint32_t m`, `const int32_t *soft`, `size_t soft_len` | `RmFinitefieldscodesBinaryDecoded *out` | `reed_muller::rm1_decode_soft` |
| `rm_finitefieldscodes_poly_add` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `const uint32_t *b`, `size_t b_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::add` |
| `rm_finitefieldscodes_poly_sub` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `const uint32_t *b`, `size_t b_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::sub` |
| `rm_finitefieldscodes_poly_mul` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `const uint32_t *b`, `size_t b_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::mul` |
| `rm_finitefieldscodes_poly_rem` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `const uint32_t *b`, `size_t b_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::rem` |
| `rm_finitefieldscodes_poly_gcd` | `uint32_t field`, `const uint32_t *a`, `size_t a_len`, `const uint32_t *b`, `size_t b_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::gcd` |
| `rm_finitefieldscodes_poly_monic` | `uint32_t field`, `const uint32_t *a`, `size_t a_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::monic` |
| `rm_finitefieldscodes_poly_derivative` | `uint32_t field`, `const uint32_t *a`, `size_t a_len` | `uint32_t *out`, `size_t out_cap`, `size_t *out_len` | `poly::derivative` |
| `rm_finitefieldscodes_singleton_bound` | `uint32_t q`, `uint32_t n`, `uint32_t d` | `RmFinitefieldscodesU128 *out` | `bounds::singleton_bound` |
| `rm_finitefieldscodes_hamming_bound` | `uint32_t q`, `uint32_t n`, `uint32_t d` | `RmFinitefieldscodesU128 *out` | `bounds::hamming_bound` |
| `rm_finitefieldscodes_gilbert_varshamov_bound` | `uint32_t q`, `uint32_t n`, `uint32_t d` | `RmFinitefieldscodesU128 *out` | `bounds::gilbert_varshamov_bound` |
| `rm_finitefieldscodes_error_kind` | `int32_t code` | `returns int32_t` | `C boundary helper` |
| `rm_finitefieldscodes_error_kind_name` | `int32_t code` | `returns const char *` | `C boundary helper` |
| `rm_finitefieldscodes_version` | `void` | `returns const char *` | `C boundary helper` |

## Example

Source: [capi/examples/example.c](../capi/examples/example.c) (C99, standard library only).
It calls five modules, then reports an invalid Hamming parameter with its full
code, kind, name, zero-based position, field and reason. The gate builds static
and shared executables and compares both outputs exactly with this block.

<!-- expected output of capi/examples/example.c -->
```text
is_prime(17) = 1
poly_eval([1,2,3], 2, GF(5)) = 2
hamming_encode(3, 5) = 45
rm_dimension(1, 3) = 4
griesmer_length(2, 3, 4) = 7
error: code=257 kind=1 name=invalid_input position=0 field=r reason=must be in 2..=6
```
