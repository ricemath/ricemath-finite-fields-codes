# ricemath-finite-fields-codes, for C

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. For example, you can encode 4 data bits as 7 bits. If the receiver gets one of the 7 bits wrong, the library finds which bit is wrong and gives back the right 4 bits. Engineers, students and teachers of coding theory use it. So do people who need exact results and not rounded ones. All results are whole numbers, so they are always exact.

This page is for the C library in `capi/`. It has 60 functions: 57 computation functions and three helper functions. The header also works in C++ (C++11 and later). It has `extern "C"` guards.

## Install

The C library is in this repository. It is not in a package registry. Build it from a checkout. You need Rust 1.85 or later and a C99 compiler.

```sh
git clone https://github.com/ricemath/ricemath-finite-fields-codes
cd ricemath-finite-fields-codes
cargo build --release -p ricemath-finite-fields-codes-capi
```

- Platform: Linux is built and tested. Other platforms may work. The names and suffixes of the libraries depend on the platform.
- Output: `target/release/libricemath_finite_fields_codes_capi.a` (static) and, on Linux, `target/release/libricemath_finite_fields_codes_capi.so` (shared).
- Header: `capi/include/ricemath_finitefieldscodes.h`. Add the include line below to your code.

```c
#include "ricemath_finitefieldscodes.h"
```

Link a program with the static library:

```sh
cc -std=c99 -I capi/include my_program.c target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm -o my_program
```

Or link with the shared library. The loader must find the release folder:

```sh
cc -std=c99 -I capi/include my_program.c -L target/release -lricemath_finite_fields_codes_capi -Wl,-rpath,"$PWD/target/release" -o my_program
```

## Quick start

This program gets a result. The call returns 0 when it works, and it writes the result into `out`. The last argument is the error detail. Pass `NULL` when you do not need it.

<!-- quick start 1 -->
```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_hamming_encode(3, 5, &out, NULL);
    if (code != 0) { return 1; }
    printf("hamming_encode(3, 5) = %llu\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
hamming_encode(3, 5) = 45
```

This program shows an error. The call returns a code that is not 0. `code & 255` is the kind. `code / 256` is the one-based position of the argument at fault. The detail object tells which argument and why.

<!-- quick start 2 -->
```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t word = 0;
    RmFinitefieldscodesErrorDetail detail = {0};
    int32_t code = rm_finitefieldscodes_hamming_encode(1, 0, &word, &detail);
    if (code == 0) { return 1; }
    printf("code=%d kind=%d name=%s position=%d field=%s reason=%s\n", code,
           rm_finitefieldscodes_error_kind(code), rm_finitefieldscodes_error_kind_name(code),
           code / 256 - 1, detail.field, detail.reason);
    return 0;
}
```

Printed result:

```text
code=257 kind=1 name=invalid_input position=0 field=r reason=must be in 2..=6
```

The gate also builds [capi/examples/example.c](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/capi/examples/example.c) and compares its output with this block:

<!-- expected output of capi/examples/example.c -->
```text
is_prime(17) = 1
poly_eval([1,2,3], 2, GF(5)) = 2
hamming_encode(3, 5) = 45
rm_dimension(1, 3) = 4
griesmer_length(2, 3, 4) = 7
error: code=257 kind=1 name=invalid_input position=0 field=r reason=must be in 2..=6
```

## Functions

The index lists each function. Each name links to its section. Names start with `rm_finitefieldscodes_`; the index and the section titles leave this prefix out.

The C library has no handle for a prime field or an extension field. A prime field is the argument `field`, a prime number. So the methods of the field and extension-field types have no C function.

Not in this language: Fp::new, Fp::modulus, Fp::reduce, Fp::add, Fp::sub, Fp::neg, Fp::mul, Fp::pow, Fp::inv, Fp::div, Fp::order, Fp::primitive_root, ExtField::new, ExtField::add, ExtField::sub, ExtField::mul, ExtField::inv, ExtField::pow, ExtField::frobenius, ExtField::trace, ExtField::norm, ExtField::min_poly, ExtField::order

| Function | C name | Inputs |
|---|---|---|
| [`is_prime`](#is_prime) | `rm_finitefieldscodes_is_prime` | n |
| [`rs_generator`](#rs_generator) | `rm_finitefieldscodes_rs_generator` | field, n, k, alpha |
| [`rs_encode`](#rs_encode) | `rm_finitefieldscodes_rs_encode` | field, n, k, alpha, message, message_len |
| [`rs_syndromes`](#rs_syndromes) | `rm_finitefieldscodes_rs_syndromes` | field, n, k, alpha, word, word_len |
| [`rs_decode`](#rs_decode) | `rm_finitefieldscodes_rs_decode` | field, n, k, alpha, word, word_len |
| [`rs_decode_erasures`](#rs_decode_erasures) | `rm_finitefieldscodes_rs_decode_erasures` | field, n, k, alpha, word, word_len, erasures, erasures_len |
| [`squarefree_factorization`](#squarefree_factorization) | `rm_finitefieldscodes_squarefree_factorization` | field, f, f_len |
| [`distinct_degree_factorization`](#distinct_degree_factorization) | `rm_finitefieldscodes_distinct_degree_factorization` | field, f, f_len |
| [`equal_degree_factorization`](#equal_degree_factorization) | `rm_finitefieldscodes_equal_degree_factorization` | field, f, f_len, d |
| [`factor`](#factor) | `rm_finitefieldscodes_factor` | field, f, f_len |
| [`weight_distribution`](#weight_distribution) | `rm_finitefieldscodes_weight_distribution` | field, n, k, generator, generator_len |
| [`krawtchouk`](#krawtchouk) | `rm_finitefieldscodes_krawtchouk` | n, j, x |
| [`macwilliams`](#macwilliams) | `rm_finitefieldscodes_macwilliams` | n, k, a, a_len |
| [`poly_degree`](#poly_degree) | `rm_finitefieldscodes_poly_degree` | a, a_len |
| [`poly_scale`](#poly_scale) | `rm_finitefieldscodes_poly_scale` | field, a, a_len, c |
| [`poly_div_rem`](#poly_div_rem) | `rm_finitefieldscodes_poly_div_rem` | field, a, a_len, b, b_len |
| [`poly_eval`](#poly_eval) | `rm_finitefieldscodes_poly_eval` | field, a, a_len, x |
| [`poly_mul_mod`](#poly_mul_mod) | `rm_finitefieldscodes_poly_mul_mod` | field, a, a_len, b, b_len, m, m_len |
| [`poly_pow_mod`](#poly_pow_mod) | `rm_finitefieldscodes_poly_pow_mod` | field, a, a_len, e, m, m_len |
| [`bch_generator`](#bch_generator) | `rm_finitefieldscodes_bch_generator` | m, prim, t |
| [`bch_dimension`](#bch_dimension) | `rm_finitefieldscodes_bch_dimension` | m, prim, t |
| [`bch_encode`](#bch_encode) | `rm_finitefieldscodes_bch_encode` | m, prim, t, message |
| [`bch_syndromes`](#bch_syndromes) | `rm_finitefieldscodes_bch_syndromes` | m, prim, t, word |
| [`qr_generators`](#qr_generators) | `rm_finitefieldscodes_qr_generators` | n |
| [`cyclic_encode`](#cyclic_encode) | `rm_finitefieldscodes_cyclic_encode` | n, g, message |
| [`bch_decode`](#bch_decode) | `rm_finitefieldscodes_bch_decode` | m, prim, t, word |
| [`sphere_volume`](#sphere_volume) | `rm_finitefieldscodes_sphere_volume` | n |
| [`plotkin_bound`](#plotkin_bound) | `rm_finitefieldscodes_plotkin_bound` | n, d |
| [`griesmer_length`](#griesmer_length) | `rm_finitefieldscodes_griesmer_length` | k, d |
| [`hamming_encode`](#hamming_encode) | `rm_finitefieldscodes_hamming_encode` | message |
| [`hamming_syndrome`](#hamming_syndrome) | `rm_finitefieldscodes_hamming_syndrome` | word |
| [`hamming_decode`](#hamming_decode) | `rm_finitefieldscodes_hamming_decode` | word |
| [`extended_hamming_encode`](#extended_hamming_encode) | `rm_finitefieldscodes_extended_hamming_encode` | message |
| [`extended_hamming_decode`](#extended_hamming_decode) | `rm_finitefieldscodes_extended_hamming_decode` | word |
| [`is_irreducible`](#is_irreducible) | `rm_finitefieldscodes_is_irreducible` | field, f, f_len |
| [`order_of_x`](#order_of_x) | `rm_finitefieldscodes_order_of_x` | field, f, f_len |
| [`is_primitive`](#is_primitive) | `rm_finitefieldscodes_is_primitive` | field, f, f_len |
| [`first_irreducible`](#first_irreducible) | `rm_finitefieldscodes_first_irreducible` | field, m |
| [`first_primitive`](#first_primitive) | `rm_finitefieldscodes_first_primitive` | field, m |
| [`count_irreducible`](#count_irreducible) | `rm_finitefieldscodes_count_irreducible` | field, m |
| [`count_primitive`](#count_primitive) | `rm_finitefieldscodes_count_primitive` | field, m |
| [`rm_dimension`](#rm_dimension) | `rm_finitefieldscodes_rm_dimension` | m |
| [`rm_generator`](#rm_generator) | `rm_finitefieldscodes_rm_generator` | m |
| [`rm_encode`](#rm_encode) | `rm_finitefieldscodes_rm_encode` | m, message |
| [`rm_decode`](#rm_decode) | `rm_finitefieldscodes_rm_decode` | m, word |
| [`rm1_decode_ml`](#rm1_decode_ml) | `rm_finitefieldscodes_rm1_decode_ml` | m, word |
| [`rm1_decode_soft`](#rm1_decode_soft) | `rm_finitefieldscodes_rm1_decode_soft` | m, soft, soft_len |
| [`ntt`](#ntt) | `rm_finitefieldscodes_ntt` | field, data, data_len, root |
| [`intt`](#intt) | `rm_finitefieldscodes_intt` | field, data, data_len, root |
| [`convolve_mod`](#convolve_mod) | `rm_finitefieldscodes_convolve_mod` | field, a, a_len, b, b_len |
<<<<<<< HEAD
| [`ntt_root`](#ntt_root) | `rm_finitefieldscodes_ntt_root` | field, n |
| [`convolve_cyclic_mod`](#convolve_cyclic_mod) | `rm_finitefieldscodes_convolve_cyclic_mod` | field, a, a_len, b, b_len |
=======
| [`gf2m_add`](#gf2m_add) | `rm_finitefieldscodes_gf2m_add` | m, polynomial, a, b, out |
| [`gf2m_mul`](#gf2m_mul) | `rm_finitefieldscodes_gf2m_mul` | m, polynomial, a, b, out |
| [`gf2m_pow`](#gf2m_pow) | `rm_finitefieldscodes_gf2m_pow` | m, polynomial, a, e, out |
| [`gf2m_inv`](#gf2m_inv) | `rm_finitefieldscodes_gf2m_inv` | m, polynomial, a, out, detail |
| [`gf2m_fill_tables`](#gf2m_fill_tables) | `rm_finitefieldscodes_gf2m_fill_tables` | m, polynomial, exp, exp_cap, log |
| [`gf2m_mul_tables`](#gf2m_mul_tables) | `rm_finitefieldscodes_gf2m_mul_tables` | m, polynomial, exp, exp_len, log |
| [`rs2m_generator`](#rs2m_generator) | `rm_finitefieldscodes_rs2m_generator` | m, polynomial, parity, first_root, out |
| [`rs2m_encode`](#rs2m_encode) | `rm_finitefieldscodes_rs2m_encode` | m, polynomial, n, k, first_root |
| [`rs2m_syndromes`](#rs2m_syndromes) | `rm_finitefieldscodes_rs2m_syndromes` | m, polynomial, n, k, first_root |
| [`rs2m_decode`](#rs2m_decode) | `rm_finitefieldscodes_rs2m_decode` | m, polynomial, n, k, first_root |
| [`rs2m_encode_bytes`](#rs2m_encode_bytes) | `rm_finitefieldscodes_rs2m_encode_bytes` | m, polynomial, n, k, first_root |
| [`rs2m_syndromes_bytes`](#rs2m_syndromes_bytes) | `rm_finitefieldscodes_rs2m_syndromes_bytes` | m, polynomial, n, k, first_root |
| [`rs2m_decode_bytes`](#rs2m_decode_bytes) | `rm_finitefieldscodes_rs2m_decode_bytes` | m, polynomial, n, k, first_root |
>>>>>>> 048831d29c234d03e0bcf535a907e69d804486d9
| [`poly_add`](#poly_add) | `rm_finitefieldscodes_poly_add` | field, a, a_len, b, b_len |
| [`poly_sub`](#poly_sub) | `rm_finitefieldscodes_poly_sub` | field, a, a_len, b, b_len |
| [`poly_mul`](#poly_mul) | `rm_finitefieldscodes_poly_mul` | field, a, a_len, b, b_len |
| [`poly_rem`](#poly_rem) | `rm_finitefieldscodes_poly_rem` | field, a, a_len, b, b_len |
| [`poly_gcd`](#poly_gcd) | `rm_finitefieldscodes_poly_gcd` | field, a, a_len, b, b_len |
| [`poly_monic`](#poly_monic) | `rm_finitefieldscodes_poly_monic` | field, a, a_len |
| [`poly_derivative`](#poly_derivative) | `rm_finitefieldscodes_poly_derivative` | field, a, a_len |
| [`singleton_bound`](#singleton_bound) | `rm_finitefieldscodes_singleton_bound` | n, d |
| [`hamming_bound`](#hamming_bound) | `rm_finitefieldscodes_hamming_bound` | n, d |
| [`gilbert_varshamov_bound`](#gilbert_varshamov_bound) | `rm_finitefieldscodes_gilbert_varshamov_bound` | n, d |
| [`error_kind`](#error_kind) | `rm_finitefieldscodes_error_kind` | code |
| [`error_kind_name`](#error_kind_name) | `rm_finitefieldscodes_error_kind_name` | code |
| [`version`](#version) | `rm_finitefieldscodes_version` | none |

### `is_prime`

- **In plain words:** Tells you if a number is a prime. You need it before you make a field.

- **Call:** `rm_finitefieldscodes_is_prime`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_is_prime(
    uint32_t n,
    uint32_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `n`, a whole number from 0 to 4294967295.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | none | The number to test. | 0 to 4294967295. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** True when `n` is a prime, and false if not. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: It does not fail. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint32_t out = 0;
    int32_t code = rm_finitefieldscodes_is_prime(17, &out, NULL);
    if (code != 0) { return 1; }
    printf("is_prime(17) = %u\n", out);
    return 0;
}
```

Printed result:

```text
is_prime(17) = 1
```

- **Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

### `rs_generator`

- **In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

- **Call:** `rm_finitefieldscodes_rs_generator`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs_generator(
    uint32_t field,
    size_t n,
    size_t k,
    uint32_t alpha,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `n`, the length, from 2 to 64; `k`, the number of message symbols, from 1 to `n` - 1; `alpha`, a number of order `n`; `out`, a list of `n - k + 1` places.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `n` | `size_t` | symbols | The code length. | See the limits in the core text above. |
| `k` | `size_t` | symbols | The message length (the dimension of the code). | At most `n`. |
| `alpha` | `uint32_t` | none | A primitive root of the field. | An element of order `field - 1`. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The generator polynomial, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_rs_generator(7, 6, 4, 3, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu coefficients =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=3 coefficients = 6 2 1
```

- **Method:** It multiplies the factors `x` minus a power of `alpha`.

### `rs_encode`

- **In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

- **Call:** `rm_finitefieldscodes_rs_encode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs_encode(
    uint32_t field,
    size_t n,
    size_t k,
    uint32_t alpha,
    const uint32_t *message,
    size_t message_len,
    uint32_t *out,
    size_t out_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `n`; `k`; `alpha`; `message`, `k` symbols below `p`; `out`, a list of `n` places.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `n` | `size_t` | symbols | The code length. | See the limits in the core text above. |
| `k` | `size_t` | symbols | The message length (the dimension of the code). | At most `n`. |
| `alpha` | `uint32_t` | none | A primitive root of the field. | An element of order `field - 1`. |
| `message` | `const uint32_t *` | none | Message symbols. | Not NULL, even if empty. The caller owns it. The call only reads it. |
| `message_len` | `size_t` | elements | Number of elements in the array `message`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The codeword, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: The code is not valid, a symbol is not below `p`, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t message[] = {1, 2, 3, 4};
    uint32_t out[6] = {0};
    int32_t code = rm_finitefieldscodes_rs_encode(7, 6, 4, 3, message, 4, out, 6, NULL);
    if (code != 0) { return 1; }
    printf("codeword =");
    for (size_t i = 0; i < 6; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
codeword = 1 3 1 2 3 4
```

- **Method:** It divides the shifted message by the generator and subtracts the remainder.

### `rs_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

- **Call:** `rm_finitefieldscodes_rs_syndromes`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs_syndromes(
    uint32_t field,
    size_t n,
    size_t k,
    uint32_t alpha,
    const uint32_t *word,
    size_t word_len,
    uint32_t *out,
    size_t out_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n - k` places.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `n` | `size_t` | symbols | The code length. | See the limits in the core text above. |
| `k` | `size_t` | symbols | The message length (the dimension of the code). | At most `n`. |
| `alpha` | `uint32_t` | none | A primitive root of the field. | An element of order `field - 1`. |
| `word` | `const uint32_t *` | none | Received word, one symbol per element. | Not NULL, even if empty. The caller owns it. The call only reads it. |
| `word_len` | `size_t` | elements | Number of elements in the array `word`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The values, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: The code is not valid, the word has a wrong length or symbol, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t word[] = {1, 2, 3, 4, 5, 6};
    uint32_t out[2] = {0};
    int32_t code = rm_finitefieldscodes_rs_syndromes(7, 6, 4, 3, word, 6, out, 2, NULL);
    if (code != 0) { return 1; }
    printf("syndromes =");
    for (size_t i = 0; i < 2; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
syndromes = 3 6
```

- **Method:** It puts the powers of `alpha` into the word polynomial.

### `rs_decode`

- **In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

- **Call:** `rm_finitefieldscodes_rs_decode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs_decode(
    uint32_t field,
    size_t n,
    size_t k,
    uint32_t alpha,
    const uint32_t *word,
    size_t word_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_errors,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n` places.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `n` | `size_t` | symbols | The code length. | See the limits in the core text above. |
| `k` | `size_t` | symbols | The message length (the dimension of the code). | At most `n`. |
| `alpha` | `uint32_t` | none | A primitive root of the field. | An element of order `field - 1`. |
| `word` | `const uint32_t *` | none | Received word, one symbol per element. | Not NULL, even if empty. The caller owns it. The call only reads it. |
| `word_len` | `size_t` | elements | Number of elements in the array `word`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of repaired symbols. The repaired word is in `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_errors` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure). Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): the word has more damage than the code can repair, or it cannot be decoded. Ask for the word again.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t message[] = {1, 2, 3, 4};
    uint32_t word[6] = {0};
    uint32_t out[6] = {0};
    size_t errors = 0;
    int32_t code = rm_finitefieldscodes_rs_encode(7, 6, 4, 3, message, 4, word, 6, NULL);
    if (code != 0) { return 1; }
    word[1] = (word[1] + 1) % 7; /* damage one symbol */
    code = rm_finitefieldscodes_rs_decode(7, 6, 4, 3, word, 6, out, 6, &errors, NULL);
    if (code != 0) { return 1; }
    printf("errors=%zu codeword =", errors);
    for (size_t i = 0; i < 6; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
errors=1 codeword = 1 3 1 2 3 4
```

- **Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

### `rs_decode_erasures`

- **In plain words:** Repairs a Reed-Solomon word when you know which positions are lost, and it also repairs unknown wrong symbols. Known lost positions cost less than unknown ones.

- **Call:** `rm_finitefieldscodes_rs_decode_erasures`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs_decode_erasures(
    uint32_t field,
    size_t n,
    size_t k,
    uint32_t alpha,
    const uint32_t *word,
    size_t word_len,
    const size_t *erasures,
    size_t erasures_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_errors,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `field`, a prime; `n` and `k`, the code length and the message length; `alpha`, a primitive root of the field; `word`, `n` symbols; `erasures`, the zero-based positions known to be lost.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `n` | `size_t` | symbols | The code length. | See the limits in the core text above. |
| `k` | `size_t` | symbols | The message length (the dimension of the code). | At most `n`. |
| `alpha` | `uint32_t` | none | A primitive root of the field. | An element of order `field - 1`. |
| `word` | `const uint32_t *` | none | Received word, one symbol per element. | Not NULL, even if empty. The caller owns it. The call only reads it. |
| `word_len` | `size_t` | elements | Number of elements in the array `word`. | Must match the real array. For polynomials, at most 65. |
| `erasures` | `const size_t *` | none | Zero-based positions known to be lost. | Not NULL, even if empty. The caller owns it. The call only reads it. |
| `erasures_len` | `size_t` | elements | Number of elements in the array `erasures`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The corrected codeword of `n` symbols and the number of symbols that were repaired. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_errors` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: the code values are not valid, `word` has the wrong length, a position in `erasures` is outside the word, or there is more damage than the code can repair. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): the word has more damage than the code can repair, or it cannot be decoded. Ask for the word again.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t message[] = {1, 2, 3, 4};
    uint32_t word[6] = {0};
    uint32_t out[6] = {0};
    const size_t erasures[] = {1};
    size_t errors = 0;
    int32_t code = rm_finitefieldscodes_rs_encode(7, 6, 4, 3, message, 4, word, 6, NULL);
    if (code != 0) { return 1; }
    word[1] = 0; /* symbol 1 is lost; its position is known */
    code = rm_finitefieldscodes_rs_decode_erasures(7, 6, 4, 3, word, 6, erasures, 1, out, 6, &errors, NULL);
    if (code != 0) { return 1; }
    printf("errors=%zu codeword =", errors);
    for (size_t i = 0; i < 6; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
errors=1 codeword = 1 3 1 2 3 4
```

- **Method:** It finds the error locator with the known positions included, then it computes the symbol values.

### `squarefree_factorization`

- **In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

- **Call:** `rm_finitefieldscodes_squarefree_factorization`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_squarefree_factorization(
    uint32_t field,
    const uint32_t *f,
    size_t f_len,
    RmFinitefieldscodesFactor *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `f`, a non-zero polynomial; `out`, a list of factor entries.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `f` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`f`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `f_len` | `size_t` | elements | Number of elements in the array `f`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesFactor *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0. Each `RmFinitefieldscodesFactor` has `multiplicity` (`uint32_t`), `len` (`size_t`, the number of coefficients) and `coeffs` (`uint32_t[65]`, lowest power first, padded with zeros).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t f[] = {2, 0, 4, 1};
    RmFinitefieldscodesFactor out[4];
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_squarefree_factorization(5, f, 4, out, 4, &len, NULL);
    if (code != 0) { return 1; }
    printf("count=%zu\n", len);
    for (size_t i = 0; i < len; i++) {
        printf("multiplicity %u, coefficients:", out[i].multiplicity);
        for (size_t j = 0; j < out[i].len; j++) { printf(" %u", out[i].coeffs[j]); }
        printf("\n");
    }
    return 0;
}
```

Printed result:

```text
count=2
multiplicity 1, coefficients: 2 1
multiplicity 2, coefficients: 1 1
```

- **Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

### `distinct_degree_factorization`

- **In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

- **Call:** `rm_finitefieldscodes_distinct_degree_factorization`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_distinct_degree_factorization(
    uint32_t field,
    const uint32_t *f,
    size_t f_len,
    RmFinitefieldscodesFactor *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `f`, a non-zero polynomial without a repeated factor; `out`, a list of factor entries.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `f` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`f`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `f_len` | `size_t` | elements | Number of elements in the array `f`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of entries written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesFactor *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0. Each `RmFinitefieldscodesFactor` has `multiplicity` (`uint32_t`), `len` (`size_t`, the number of coefficients) and `coeffs` (`uint32_t[65]`, lowest power first, padded with zeros).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `f` has a repeated factor, an input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t f[] = {1, 0, 0, 1};
    RmFinitefieldscodesFactor out[4];
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_distinct_degree_factorization(2, f, 4, out, 4, &len, NULL);
    if (code != 0) { return 1; }
    printf("count=%zu\n", len);
    for (size_t i = 0; i < len; i++) {
        printf("multiplicity %u, coefficients:", out[i].multiplicity);
        for (size_t j = 0; j < out[i].len; j++) { printf(" %u", out[i].coeffs[j]); }
        printf("\n");
    }
    return 0;
}
```

Printed result:

```text
count=2
multiplicity 1, coefficients: 1 1
multiplicity 2, coefficients: 1 1 1
```

- **Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

### `equal_degree_factorization`

- **In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

- **Call:** `rm_finitefieldscodes_equal_degree_factorization`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_equal_degree_factorization(
    uint32_t field,
    const uint32_t *f,
    size_t f_len,
    size_t d,
    RmFinitefieldscodesFactor *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `f`, a non-constant polynomial without a repeated factor; `d`, the degree of each factor, which divides the degree of `f`; `out`, a list of factor entries.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `f` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`f`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `f_len` | `size_t` | elements | Number of elements in the array `f`. | Must match the real array. For polynomials, at most 65. |
| `d` | `size_t` | symbols | The degree of each factor. | At least 1. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of factors written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesFactor *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0. Each `RmFinitefieldscodesFactor` has `multiplicity` (`uint32_t`), `len` (`size_t`, the number of coefficients) and `coeffs` (`uint32_t[65]`, lowest power first, padded with zeros).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t f[] = {2, 3, 1};
    RmFinitefieldscodesFactor out[4];
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_equal_degree_factorization(5, f, 3, 1, out, 4, &len, NULL);
    if (code != 0) { return 1; }
    printf("count=%zu\n", len);
    for (size_t i = 0; i < len; i++) {
        printf("multiplicity %u, coefficients:", out[i].multiplicity);
        for (size_t j = 0; j < out[i].len; j++) { printf(" %u", out[i].coeffs[j]); }
        printf("\n");
    }
    return 0;
}
```

Printed result:

```text
count=2
multiplicity 1, coefficients: 1 1
multiplicity 1, coefficients: 2 1
```

- **Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

### `factor`

- **In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

- **Call:** `rm_finitefieldscodes_factor`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_factor(
    uint32_t field,
    const uint32_t *f,
    size_t f_len,
    RmFinitefieldscodesFactor *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `f`, a non-zero polynomial of degree at most 64; `out`, a list of factor entries.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `f` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`f`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `f_len` | `size_t` | elements | Number of elements in the array `f`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of entries written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesFactor *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0. Each `RmFinitefieldscodesFactor` has `multiplicity` (`uint32_t`), `len` (`size_t`, the number of coefficients) and `coeffs` (`uint32_t[65]`, lowest power first, padded with zeros).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t f[] = {2, 0, 4, 1};
    RmFinitefieldscodesFactor out[4];
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_factor(5, f, 4, out, 4, &len, NULL);
    if (code != 0) { return 1; }
    printf("count=%zu\n", len);
    for (size_t i = 0; i < len; i++) {
        printf("multiplicity %u, coefficients:", out[i].multiplicity);
        for (size_t j = 0; j < out[i].len; j++) { printf(" %u", out[i].coeffs[j]); }
        printf("\n");
    }
    return 0;
}
```

Printed result:

```text
count=2
multiplicity 2, coefficients: 1 1
multiplicity 1, coefficients: 2 1
```

- **Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

### `weight_distribution`

- **In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

- **Call:** `rm_finitefieldscodes_weight_distribution`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_weight_distribution(
    uint32_t field,
    size_t n,
    size_t k,
    const uint32_t *generator,
    size_t generator_len,
    uint64_t *out,
    size_t out_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `n`, from 1 to 64; `k`, from 1 to `n`; `generator`, `k` times `n` symbols below `p`; `out`, a list of `n + 1` places.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `n` | `size_t` | symbols | The code length. | See the limits in the core text above. |
| `k` | `size_t` | symbols | The message length (the dimension of the code). | At most `n`. |
| `generator` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`generator`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `generator_len` | `size_t` | elements | Number of elements in the array `generator`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is outside its range, there are too many codewords, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    /* The 4 by 7 generator matrix of a Hamming code, row by row. */
    const uint32_t generator[] = {1, 1, 0, 1, 0, 0, 0,  0, 1, 1, 0, 1, 0, 0,
                                  0, 0, 1, 1, 0, 1, 0,  0, 0, 0, 1, 1, 0, 1};
    uint64_t out[8] = {0};
    int32_t code = rm_finitefieldscodes_weight_distribution(2, 7, 4, generator, 28, out, 8, NULL);
    if (code != 0) { return 1; }
    printf("counts by weight =");
    for (size_t i = 0; i < 8; i++) { printf(" %llu", (unsigned long long)out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
counts by weight = 1 0 0 7 7 0 0 1
```

- **Method:** It makes every codeword from the generator rows and counts its weight.

### `krawtchouk`

- **In plain words:** Computes a number that you need to move between a code and its dual code.

- **Call:** `rm_finitefieldscodes_krawtchouk`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_krawtchouk(
    uint32_t q,
    uint32_t n,
    uint32_t j,
    uint32_t x,
    RmFinitefieldscodesI128 *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `q`, at least 2; `n`, from 0 to 64; `j`, from 0 to `n`; `x`, from 0 to `n`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | symbols | The code length. | See the limits in the core text above. |
| `j` | `uint32_t` | none | The degree of the Krawtchouk polynomial. | 0 up to `n`. |
| `x` | `uint32_t` | none | The number of wrong positions (the weight `x`). | 0 up to `n`. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A whole number, which can be negative. The call returns an `int32_t` status code: 0 means success. The result goes into `q` (`uint32_t`), `out` (`RmFinitefieldscodesI128 *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesI128` has `lo` (`uint64_t`) and `hi` (`int64_t`): the value is `hi * 2^64 + lo`.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is outside its range, or the result is too large. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    RmFinitefieldscodesI128 out = {0, 0};
    int32_t code = rm_finitefieldscodes_krawtchouk(2, 4, 2, 1, &out, NULL);
    if (code != 0) { return 1; }
    printf("hi=%lld lo=%llu\n", (long long)out.hi, (unsigned long long)out.lo);
    return 0;
}
```

Printed result:

```text
hi=0 lo=0
```

- **Method:** It sums products of binomial numbers with signs.

### `macwilliams`

- **In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

- **Call:** `rm_finitefieldscodes_macwilliams`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_macwilliams(
    uint32_t q,
    size_t n,
    uint32_t k,
    const uint64_t *a,
    size_t a_len,
    uint64_t *out,
    size_t out_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `q`, at least 2; `n`, from 0 to 64; `k`, the dimension; `a`, the counts of the code, `n + 1` places; `out`, a list of `n + 1` places.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `size_t` | symbols | The code length. | See the limits in the core text above. |
| `k` | `uint32_t` | symbols | The message length (the dimension of the code). | At most `n`. |
| `a` | `const uint64_t *` | none | Weight distribution: `a[i]` is the number of codewords of weight `i`. | Not NULL, even if empty. The caller owns it. The call only reads it. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The counts of the dual code, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `q` (`uint32_t`), `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is outside its range, `a` is not a valid count list, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint64_t a[] = {1, 0, 0, 7, 7, 0, 0, 1};
    uint64_t out[8] = {0};
    int32_t code = rm_finitefieldscodes_macwilliams(2, 7, 4, a, 8, out, 8, NULL);
    if (code != 0) { return 1; }
    printf("dual counts by weight =");
    for (size_t i = 0; i < 8; i++) { printf(" %llu", (unsigned long long)out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
dual counts by weight = 1 0 0 0 7 0 0 0
```

- **Method:** It applies the MacWilliams transform with Krawtchouk numbers.

### `poly_degree`

- **In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

- **Call:** `rm_finitefieldscodes_poly_degree`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_degree(
    const uint32_t *a,
    size_t a_len,
    size_t *out,
    int32_t *found,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `a`, a list of coefficients.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The degree, or nothing for the zero polynomial. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`size_t *`), `found` (`int32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: It does not fail. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3};
    size_t out = 0;
    int32_t found = 0;
    int32_t code = rm_finitefieldscodes_poly_degree(a, 3, &out, &found, NULL);
    if (code != 0) { return 1; }
    printf("degree=%zu found=%d\n", out, found);
    return 0;
}
```

Printed result:

```text
degree=2 found=1
```

- **Method:** It finds the last coefficient that is not zero.

### `poly_scale`

- **In plain words:** Multiplies each coefficient of a polynomial by one number.

- **Call:** `rm_finitefieldscodes_poly_scale`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_scale(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    uint32_t c,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a`, a list of coefficients below `p`; `c`, a number below `p`; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `c` | `uint32_t` | none | The constant factor. | 0 up to `field - 1`. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the answer, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_scale(5, a, 3, 2, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=3 out = 2 4 1
```

- **Method:** It multiplies each coefficient by `c`.

### `poly_div_rem`

- **In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

- **Call:** `rm_finitefieldscodes_poly_div_rem`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_div_rem(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    const uint32_t *b,
    size_t b_len,
    uint32_t *q,
    size_t q_cap,
    size_t *q_len,
    uint32_t *r,
    size_t r_cap,
    size_t *r_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `quotient` and `remainder`, lists to hold the answers.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `b` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`b`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `b_len` | `size_t` | elements | Number of elements in the array `b`. | Must match the real array. For polynomials, at most 65. |
| `q_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `q`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `r_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `r`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The lengths of the quotient and of the remainder. The call returns an `int32_t` status code: 0 means success. The result goes into `q` (`uint32_t *`), `q_len` (`size_t *`), `r` (`uint32_t *`), `r_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `b` is the zero polynomial, an input is not valid, or an output list is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3, 4};
    const uint32_t b[] = {1, 1};
    uint32_t q[8] = {0};
    uint32_t r[8] = {0};
    size_t q_len = 0;
    size_t r_len = 0;
    int32_t code = rm_finitefieldscodes_poly_div_rem(5, a, 4, b, 2, q, 8, &q_len, r, 8, &r_len, NULL);
    if (code != 0) { return 1; }
    printf("quotient =");
    for (size_t i = 0; i < q_len; i++) { printf(" %u", q[i]); }
    printf("\n");
    printf("remainder =");
    for (size_t i = 0; i < r_len; i++) { printf(" %u", r[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
quotient = 3 4 4
remainder = 3
```

- **Method:** It uses polynomial long division.

### `poly_eval`

- **In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

- **Call:** `rm_finitefieldscodes_poly_eval`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_eval(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    uint32_t x,
    uint32_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a`, a list of coefficients below `p`; `x`, a number below `p`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `x` | `uint32_t` | none | The point to evaluate at. | 0 up to `field - 1`. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A number from 0 to `p` - 1. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3};
    uint32_t out = 0;
    int32_t code = rm_finitefieldscodes_poly_eval(5, a, 3, 2, &out, NULL);
    if (code != 0) { return 1; }
    printf("poly_eval([1,2,3], 2, GF(5)) = %u\n", out);
    return 0;
}
```

Printed result:

```text
poly_eval([1,2,3], 2, GF(5)) = 2
```

- **Method:** It uses Horner's rule.

### `poly_mul_mod`

- **In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

- **Call:** `rm_finitefieldscodes_poly_mul_mod`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_mul_mod(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    const uint32_t *b,
    size_t b_len,
    const uint32_t *m,
    size_t m_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `b` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`b`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `b_len` | `size_t` | elements | Number of elements in the array `b`. | Must match the real array. For polynomials, at most 65. |
| `m` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`m`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `m_len` | `size_t` | elements | Number of elements in the array `m`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the answer, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `m` is the zero polynomial, an input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2};
    const uint32_t b[] = {3, 4};
    const uint32_t m[] = {2, 0, 1};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_mul_mod(5, a, 2, b, 2, m, 3, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=1 out = 2
```

- **Method:** It multiplies and then takes the remainder.

### `poly_pow_mod`

- **In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

- **Call:** `rm_finitefieldscodes_poly_pow_mod`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_pow_mod(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    uint64_t e,
    const uint32_t *m,
    size_t m_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a`, a list of coefficients below `p`; `e`, the power, from 0 to 2^64 - 1; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `e` | `uint64_t` | none | The exponent. | 0 to 2^64 - 1. |
| `m` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`m`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `m_len` | `size_t` | elements | Number of elements in the array `m`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the answer, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `m` is the zero polynomial, an input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 1};
    const uint32_t m[] = {2, 0, 1};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_pow_mod(5, a, 2, 10, m, 3, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=2 out = 4 3
```

- **Method:** It uses repeated squaring with a remainder at each step.

### `bch_generator`

- **In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

- **Call:** `rm_finitefieldscodes_bch_generator`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_bch_generator(
    uint32_t m,
    uint32_t prim,
    uint32_t t,
    uint64_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`, written as bits; `t`, the number of bit errors to repair.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The extension degree (GF(2^m)). | See the core text above. |
| `prim` | `uint32_t` | bits | The primitive polynomial of GF(2^m), as a bit mask. | Degree `m`. |
| `t` | `uint32_t` | symbols | The number of errors to correct. | At least 1. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The generator polynomial, written as bits. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_bch_generator(4, 19, 2, &out, NULL);
    if (code != 0) { return 1; }
    printf("generator bits = 0x%llx\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
generator bits = 0x1d1
```

- **Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### `bch_dimension`

- **In plain words:** Tells you how many message bits one word of a BCH code holds.

- **Call:** `rm_finitefieldscodes_bch_dimension`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_bch_dimension(
    uint32_t m,
    uint32_t prim,
    uint32_t t,
    uint32_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`; `t`, the number of errors to repair.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The extension degree (GF(2^m)). | See the core text above. |
| `prim` | `uint32_t` | bits | The primitive polynomial of GF(2^m), as a bit mask. | Degree `m`. |
| `t` | `uint32_t` | symbols | The number of errors to correct. | At least 1. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of message bits, `n` minus the degree of the generator. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: The code is not valid, as for the generator. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint32_t out = 0;
    int32_t code = rm_finitefieldscodes_bch_dimension(4, 19, 2, &out, NULL);
    if (code != 0) { return 1; }
    printf("message bits = %u\n", out);
    return 0;
}
```

Printed result:

```text
message bits = 7
```

- **Method:** It subtracts the generator degree from `n`.

### `bch_encode`

- **In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

- **Call:** `rm_finitefieldscodes_bch_encode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_bch_encode(
    uint32_t m,
    uint32_t prim,
    uint32_t t,
    uint64_t message,
    uint64_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `m`, from 2 to 6; `prim`; `t`; `message`, a number below `2^k`, where `k` is the dimension.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The extension degree (GF(2^m)). | See the core text above. |
| `prim` | `uint32_t` | bits | The primitive polynomial of GF(2^m), as a bit mask. | Degree `m`. |
| `t` | `uint32_t` | symbols | The number of errors to correct. | At least 1. |
| `message` | `uint64_t` | bits | Message bits. Bit `i` is message bit `i`. | Fewer bits than the code dimension. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A codeword of `n` bits. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: The code is not valid, or the message is too large. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_bch_encode(4, 19, 2, 5, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword bits = 0x%llx\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
codeword bits = 0x537
```

- **Method:** It shifts the message, divides by the generator and appends the remainder.

### `bch_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

- **Call:** `rm_finitefieldscodes_bch_syndromes`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_bch_syndromes(
    uint32_t m,
    uint32_t prim,
    uint32_t t,
    uint64_t word,
    uint32_t *out,
    size_t out_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`; `out`, a list for `2t` values.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The extension degree (GF(2^m)). | See the core text above. |
| `prim` | `uint32_t` | bits | The primitive polynomial of GF(2^m), as a bit mask. | Degree `m`. |
| `t` | `uint32_t` | symbols | The number of errors to correct. | At least 1. |
| `word` | `uint64_t` | bits | Received word bits. Bit `i` is position `i`. | Fewer bits than the code length. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The values, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: The code is not valid, the word is too large, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t word = 0;
    uint32_t out[4] = {0};
    int32_t code = rm_finitefieldscodes_bch_encode(4, 19, 2, 5, &word, NULL);
    if (code != 0) { return 1; }
    word ^= 1; /* flip bit 0 */
    code = rm_finitefieldscodes_bch_syndromes(4, 19, 2, word, out, 4, NULL);
    if (code != 0) { return 1; }
    printf("syndromes =");
    for (size_t i = 0; i < 4; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
syndromes = 1 1 1 1
```

- **Method:** It puts the powers of the root into the word polynomial.

### `qr_generators`

- **In plain words:** Gives the two generator polynomials of the binary quadratic-residue code of a given length.

- **Call:** `rm_finitefieldscodes_qr_generators`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_qr_generators(
    uint32_t n,
    RmFinitefieldscodesQrGenerators *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `n`, the code length: a prime from 7 to 63 that is 1 or 7 modulo 8.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | symbols | The code length. | See the limits in the core text above. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** Two bit masks, `g1` and `g2`. Each is a generator polynomial of the code. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesQrGenerators *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesQrGenerators` has `g1` and `g2` (`uint64_t`, bit masks).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `n` is not a prime in 7 to 63 that is 1 or 7 modulo 8, or the code has no two generators. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    RmFinitefieldscodesQrGenerators out = {0, 0};
    int32_t code = rm_finitefieldscodes_qr_generators(7, &out, NULL);
    if (code != 0) { return 1; }
    printf("g1=0x%llx g2=0x%llx\n", (unsigned long long)out.g1, (unsigned long long)out.g2);
    return 0;
}
```

Printed result:

```text
g1=0xb g2=0xd
```

- **Method:** It builds the two generators from the idempotents of the quadratic-residue code.

### `cyclic_encode`

- **In plain words:** Turns a message into a codeword of a binary cyclic code. The message bits stay in the codeword.

- **Call:** `rm_finitefieldscodes_cyclic_encode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_cyclic_encode(
    uint32_t n,
    uint64_t g,
    uint64_t message,
    uint64_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `n`, the code length, from 2 to 63; `g`, a generator polynomial as a bit mask, with a degree from 1 to `n - 1` that divides `x^n + 1`; `message`, a bit mask with fewer than `n - deg(g)` bits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | symbols | The code length. | See the limits in the core text above. |
| `g` | `uint64_t` | bits | The generator polynomial as a bit mask. | Fewer bits than `n + 1`. |
| `message` | `uint64_t` | bits | Message bits. Bit `i` is message bit `i`. | Fewer bits than the code dimension. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The codeword, as a bit mask of `n` bits. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `n` is outside 2 to 63, `g` has a wrong degree or does not divide `x^n + 1`, or `message` has too many bits. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_cyclic_encode(7, 11, 5, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword bits = 0x%llx\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
codeword bits = 0x2c
```

- **Method:** It shifts the message up by the degree of `g` and adds the remainder of the division by `g`.

### `bch_decode`

- **In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

- **Call:** `rm_finitefieldscodes_bch_decode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_bch_decode(
    uint32_t m,
    uint32_t prim,
    uint32_t t,
    uint64_t word,
    RmFinitefieldscodesBinaryDecoded *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The extension degree (GF(2^m)). | See the core text above. |
| `prim` | `uint32_t` | bits | The primitive polynomial of GF(2^m), as a bit mask. | Degree `m`. |
| `t` | `uint32_t` | symbols | The number of errors to correct. | At least 1. |
| `word` | `uint64_t` | bits | Received word bits. Bit `i` is position `i`. | Fewer bits than the code length. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The message, the repaired codeword and the number of repaired bits. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesBinaryDecoded *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesBinaryDecoded` has `codeword` (`uint64_t`, bits), `message` (`uint64_t`, bits) and `errors` (`uint32_t`, the number of bits that differ).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: The code is not valid, the word is too large, or there are more than `t` wrong bits. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): the word has more damage than the code can repair, or it cannot be decoded. Ask for the word again.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t word = 0;
    int32_t code = rm_finitefieldscodes_bch_encode(4, 19, 2, 5, &word, NULL);
    if (code != 0) { return 1; }
    word ^= 0x6; /* flip bits 1 and 2 */
    RmFinitefieldscodesBinaryDecoded out = {0, 0, 0};
    code = rm_finitefieldscodes_bch_decode(4, 19, 2, word, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword=%llu message=%llu errors=%u\n", (unsigned long long)out.codeword,
           (unsigned long long)out.message, out.errors);
    return 0;
}
```

Printed result:

```text
codeword=1335 message=5 errors=2
```

- **Method:** It finds the error positions from the syndromes and flips those bits.

### `sphere_volume`

- **In plain words:** Counts the words that differ from a given word in at most `r` places.

- **Call:** `rm_finitefieldscodes_sphere_volume`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_sphere_volume(
    uint32_t q,
    uint32_t n,
    uint32_t r,
    RmFinitefieldscodesU128 *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `q`, at least 2; `n`, a length from 0; `r`, from 0 to `n`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | symbols | The code length. | See the limits in the core text above. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A whole number. The call returns an `int32_t` status code: 0 means success. The result goes into `q` (`uint32_t`), `r` (`uint32_t`), `out` (`RmFinitefieldscodesU128 *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesU128` has `lo` and `hi` (`uint64_t`): the value is `hi * 2^64 + lo`.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    RmFinitefieldscodesU128 out = {0, 0};
    int32_t code = rm_finitefieldscodes_sphere_volume(2, 7, 1, &out, NULL);
    if (code != 0) { return 1; }
    printf("hi=%llu lo=%llu\n", (unsigned long long)out.hi, (unsigned long long)out.lo);
    return 0;
}
```

Printed result:

```text
hi=0 lo=8
```

- **Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### `plotkin_bound`

- **In plain words:** Tells you the most codewords of a binary code when the distance is large.

- **Call:** `rm_finitefieldscodes_plotkin_bound`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_plotkin_bound(
    uint32_t n,
    uint32_t d,
    RmFinitefieldscodesU128 *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `n`, at least 1; `d`, from 1 to `n`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | symbols | The code length. | See the limits in the core text above. |
| `d` | `uint32_t` | symbols | The minimum distance. | At least 1. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The largest number of codewords. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesU128 *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesU128` has `lo` and `hi` (`uint64_t`): the value is `hi * 2^64 + lo`.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is outside its range, or the bound does not hold for these values. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    RmFinitefieldscodesU128 out = {0, 0};
    int32_t code = rm_finitefieldscodes_plotkin_bound(8, 5, &out, NULL);
    if (code != 0) { return 1; }
    printf("hi=%llu lo=%llu\n", (unsigned long long)out.hi, (unsigned long long)out.lo);
    return 0;
}
```

Printed result:

```text
hi=0 lo=4
```

- **Method:** It uses the Plotkin formula for `2d > n`.

### `griesmer_length`

- **In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

- **Call:** `rm_finitefieldscodes_griesmer_length`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_griesmer_length(
    uint32_t q,
    uint32_t k,
    uint64_t d,
    uint64_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `q`, at least 2; `k`, at least 1; `d`, at least 1.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `k` | `uint32_t` | symbols | The message length (the dimension of the code). | At most `n`. |
| `d` | `uint64_t` | symbols | The minimum distance. | At least 1. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The least length. The call returns an `int32_t` status code: 0 means success. The result goes into `q` (`uint32_t`), `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is outside its range, or the result is too large. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_griesmer_length(2, 3, 4, &out, NULL);
    if (code != 0) { return 1; }
    printf("griesmer_length(2, 3, 4) = %llu\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
griesmer_length(2, 3, 4) = 7
```

- **Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

### `hamming_encode`

- **In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

- **Call:** `rm_finitefieldscodes_hamming_encode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_hamming_encode(
    uint32_t r,
    uint64_t message,
    uint64_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `r`, the number of check bits, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `message` | `uint64_t` | bits | Message bits. Bit `i` is message bit `i`. | Fewer bits than the code dimension. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A codeword of `2^r - 1` bits. The call returns an `int32_t` status code: 0 means success. The result goes into `r` (`uint32_t`), `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `r` is outside 2 to 6, or `message` has too many bits. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_hamming_encode(3, 5, &out, NULL);
    if (code != 0) { return 1; }
    printf("hamming_encode(3, 5) = %llu\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
hamming_encode(3, 5) = 45
```

- **Method:** It places the data bits and sets each check bit to the parity of its group.

### `hamming_syndrome`

- **In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

- **Call:** `rm_finitefieldscodes_hamming_syndrome`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_hamming_syndrome(
    uint32_t r,
    uint64_t word,
    uint32_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `word` | `uint64_t` | bits | Received word bits. Bit `i` is position `i`. | Fewer bits than the code length. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A number from 0 to `2^r - 1`. The call returns an `int32_t` status code: 0 means success. The result goes into `r` (`uint32_t`), `out` (`uint32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `r` is outside 2 to 6, or `word` has too many bits. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t word = 0;
    uint32_t out = 0;
    int32_t code = rm_finitefieldscodes_hamming_encode(3, 5, &word, NULL);
    if (code != 0) { return 1; }
    word ^= 4; /* flip bit 2 */
    code = rm_finitefieldscodes_hamming_syndrome(3, word, &out, NULL);
    if (code != 0) { return 1; }
    printf("syndrome = %u\n", out);
    return 0;
}
```

Printed result:

```text
syndrome = 3
```

- **Method:** It adds, with exclusive or, the positions of all bits that are set.

### `hamming_decode`

- **In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

- **Call:** `rm_finitefieldscodes_hamming_decode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_hamming_decode(
    uint32_t r,
    uint64_t word,
    RmFinitefieldscodesBinaryDecoded *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `word` | `uint64_t` | bits | Received word bits. Bit `i` is position `i`. | Fewer bits than the code length. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The message, the repaired codeword and the number of repaired bits. The call returns an `int32_t` status code: 0 means success. The result goes into `r` (`uint32_t`), `out` (`RmFinitefieldscodesBinaryDecoded *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesBinaryDecoded` has `codeword` (`uint64_t`, bits), `message` (`uint64_t`, bits) and `errors` (`uint32_t`, the number of bits that differ).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `r` is outside 2 to 6, or `word` has too many bits. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): the word has more damage than the code can repair, or it cannot be decoded. Ask for the word again.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t word = 0;
    int32_t code = rm_finitefieldscodes_hamming_encode(3, 5, &word, NULL);
    if (code != 0) { return 1; }
    word ^= 4; /* flip bit 2 */
    RmFinitefieldscodesBinaryDecoded out = {0, 0, 0};
    code = rm_finitefieldscodes_hamming_decode(3, word, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword=%llu message=%llu errors=%u\n", (unsigned long long)out.codeword,
           (unsigned long long)out.message, out.errors);
    return 0;
}
```

Printed result:

```text
codeword=45 message=5 errors=1
```

- **Method:** It computes the syndrome and flips the bit that it points to.

### `extended_hamming_encode`

- **In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

- **Call:** `rm_finitefieldscodes_extended_hamming_encode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_extended_hamming_encode(
    uint32_t r,
    uint64_t message,
    uint64_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `r`, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `message` | `uint64_t` | bits | Message bits. Bit `i` is message bit `i`. | Fewer bits than the code dimension. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A codeword of `2^r` bits. The call returns an `int32_t` status code: 0 means success. The result goes into `r` (`uint32_t`), `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `r` is outside 2 to 6, or `message` has too many bits. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_extended_hamming_encode(3, 5, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword bits = %llu\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
codeword bits = 45
```

- **Method:** It encodes with Hamming and adds an overall parity bit.

### `extended_hamming_decode`

- **In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

- **Call:** `rm_finitefieldscodes_extended_hamming_decode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_extended_hamming_decode(
    uint32_t r,
    uint64_t word,
    RmFinitefieldscodesBinaryDecoded *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `r`, from 2 to 6; `word`, a number with `2^r` bits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `word` | `uint64_t` | bits | Received word bits. Bit `i` is position `i`. | Fewer bits than the code length. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The message, the repaired codeword and the number of repaired bits. The call returns an `int32_t` status code: 0 means success. The result goes into `r` (`uint32_t`), `out` (`RmFinitefieldscodesBinaryDecoded *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesBinaryDecoded` has `codeword` (`uint64_t`, bits), `message` (`uint64_t`, bits) and `errors` (`uint32_t`, the number of bits that differ).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure). Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): the word has more damage than the code can repair, or it cannot be decoded. Ask for the word again.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t word = 0;
    int32_t code = rm_finitefieldscodes_extended_hamming_encode(3, 5, &word, NULL);
    if (code != 0) { return 1; }
    word ^= 4; /* flip bit 2 */
    RmFinitefieldscodesBinaryDecoded out = {0, 0, 0};
    code = rm_finitefieldscodes_extended_hamming_decode(3, word, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword=%llu message=%llu errors=%u\n", (unsigned long long)out.codeword,
           (unsigned long long)out.message, out.errors);
    return 0;
}
```

Printed result:

```text
codeword=45 message=5 errors=1
```

- **Method:** It compares the syndrome with the overall parity.

### `is_irreducible`

- **In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

- **Call:** `rm_finitefieldscodes_is_irreducible`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_is_irreducible(
    uint32_t field,
    const uint32_t *f,
    size_t f_len,
    int32_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `f`, a list of coefficients below `p`, with degree from 1 to 64.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `f` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`f`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `f_len` | `size_t` | elements | Number of elements in the array `f`. | Must match the real array. For polynomials, at most 65. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** True or false. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`int32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: The degree of `f` is below 1, or a coefficient is not below `p`. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t f[] = {1, 1, 1};
    int32_t out = 0;
    int32_t code = rm_finitefieldscodes_is_irreducible(2, f, 3, &out, NULL);
    if (code != 0) { return 1; }
    printf("is_irreducible = %d\n", out);
    return 0;
}
```

Printed result:

```text
is_irreducible = 1
```

- **Method:** It uses the test of Rabin with powers of `x`.

### `order_of_x`

- **In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

- **Call:** `rm_finitefieldscodes_order_of_x`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_order_of_x(
    uint32_t field,
    const uint32_t *f,
    size_t f_len,
    uint64_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `f`, a polynomial with a non-zero constant coefficient.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `f` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`f`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `f_len` | `size_t` | elements | Number of elements in the array `f`. | Must match the real array. For polynomials, at most 65. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A whole number. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, or `x` has no order modulo `f`. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t f[] = {1, 1, 0, 1};
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_order_of_x(2, f, 4, &out, NULL);
    if (code != 0) { return 1; }
    printf("order of x = %llu\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
order of x = 7
```

- **Method:** It finds the order from the prime factors of the size of the group.

### `is_primitive`

- **In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

- **Call:** `rm_finitefieldscodes_is_primitive`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_is_primitive(
    uint32_t field,
    const uint32_t *f,
    size_t f_len,
    int32_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `f`, a list of coefficients below `p`, with degree `m` from 1 to 64.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `f` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`f`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `f_len` | `size_t` | elements | Number of elements in the array `f`. | Must match the real array. For polynomials, at most 65. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** True or false. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`int32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t f[] = {1, 1, 0, 1};
    int32_t out = 0;
    int32_t code = rm_finitefieldscodes_is_primitive(2, f, 4, &out, NULL);
    if (code != 0) { return 1; }
    printf("is_primitive = %d\n", out);
    return 0;
}
```

Printed result:

```text
is_primitive = 1
```

- **Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### `first_irreducible`

- **In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

- **Call:** `rm_finitefieldscodes_first_irreducible`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_first_irreducible(
    uint32_t field,
    size_t m,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `m` | `size_t` | none | The degree. | See the core text above. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the polynomial, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `m` is outside 1 to 64, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_first_irreducible(2, 3, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu coefficients =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=4 coefficients = 1 1 0 1
```

- **Method:** It tries monic polynomials in order and tests each one.

### `first_primitive`

- **In plain words:** Finds the first primitive polynomial of a given degree.

- **Call:** `rm_finitefieldscodes_first_primitive`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_first_primitive(
    uint32_t field,
    size_t m,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `m` | `size_t` | none | The degree. | See the core text above. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the polynomial, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `m` is outside 1 to 64, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_first_primitive(2, 4, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu coefficients =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=5 coefficients = 1 1 0 0 1
```

- **Method:** It tries monic polynomials in order and tests each one.

### `count_irreducible`

- **In plain words:** Counts the monic irreducible polynomials of a given degree over a prime field.

- **Call:** `rm_finitefieldscodes_count_irreducible`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_count_irreducible(
    uint32_t field,
    size_t m,
    RmFinitefieldscodesU128 *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `field`, a prime; `m`, the degree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `m` | `size_t` | none | The degree. | See the core text above. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of monic irreducible polynomials of degree `m`, as a 128-bit whole number. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesU128 *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesU128` has `lo` and `hi` (`uint64_t`): the value is `hi * 2^64 + lo`.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `field` is not a prime, or `m` is 0 or too large. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    RmFinitefieldscodesU128 out = {0, 0};
    int32_t code = rm_finitefieldscodes_count_irreducible(2, 4, &out, NULL);
    if (code != 0) { return 1; }
    printf("hi=%llu lo=%llu\n", (unsigned long long)out.hi, (unsigned long long)out.lo);
    return 0;
}
```

Printed result:

```text
hi=0 lo=3
```

- **Method:** It sums the Moebius formula over the divisors of `m`.

### `count_primitive`

- **In plain words:** Counts the monic primitive polynomials of a given degree over a prime field.

- **Call:** `rm_finitefieldscodes_count_primitive`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_count_primitive(
    uint32_t field,
    size_t m,
    uint64_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `field`, a prime; `m`, the degree.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `m` | `size_t` | none | The degree. | See the core text above. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of monic primitive polynomials of degree `m`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `field` is not a prime, or `m` is 0 or too large. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_count_primitive(2, 4, &out, NULL);
    if (code != 0) { return 1; }
    printf("count = %llu\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
count = 2
```

- **Method:** It divides Euler's totient of `field^m - 1` by `m`.

### `rm_dimension`

- **In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

- **Call:** `rm_finitefieldscodes_rm_dimension`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rm_dimension(
    uint32_t r,
    uint32_t m,
    uint32_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `r`, from 0 to `m`; `m`, from 1 to 6.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The number of variables. | See the core text above. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of message bits. The call returns an `int32_t` status code: 0 means success. The result goes into `r` (`uint32_t`), `out` (`uint32_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `m` is outside 1 to 6, or `r` is above `m`. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint32_t out = 0;
    int32_t code = rm_finitefieldscodes_rm_dimension(1, 3, &out, NULL);
    if (code != 0) { return 1; }
    printf("rm_dimension(1, 3) = %u\n", out);
    return 0;
}
```

Printed result:

```text
rm_dimension(1, 3) = 4
```

- **Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### `rm_generator`

- **In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

- **Call:** `rm_finitefieldscodes_rm_generator`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rm_generator(
    uint32_t r,
    uint32_t m,
    uint64_t *rows,
    size_t rows_cap,
    size_t *rows_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `r`; `m`; `rows`, a list of places for the rows.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The number of variables. | See the core text above. |
| `rows_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `rows`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits. The call returns an `int32_t` status code: 0 means success. The result goes into `r` (`uint32_t`), `rows` (`uint64_t *`), `rows_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `r` or `m` is outside its range, or `rows` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t rows[8] = {0};
    size_t rows_len = 0;
    int32_t code = rm_finitefieldscodes_rm_generator(1, 3, rows, 8, &rows_len, NULL);
    if (code != 0) { return 1; }
    printf("rows=%zu bits =", rows_len);
    for (size_t i = 0; i < rows_len; i++) { printf(" 0x%llx", (unsigned long long)rows[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
rows=4 bits = 0xff 0xaa 0xcc 0xf0
```

- **Method:** It makes one row for each product of at most `r` variables.

### `rm_encode`

- **In plain words:** Turns a message into a Reed-Muller codeword.

- **Call:** `rm_finitefieldscodes_rm_encode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rm_encode(
    uint32_t r,
    uint32_t m,
    uint64_t message,
    uint64_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `r`; `m`; `message`, a number below `2^k`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The number of variables. | See the core text above. |
| `message` | `uint64_t` | bits | Message bits. Bit `i` is message bit `i`. | Fewer bits than the code dimension. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A codeword of `2^m` bits. The call returns an `int32_t` status code: 0 means success. The result goes into `r` (`uint32_t`), `out` (`uint64_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `r` or `m` is outside its range, or the message is too large. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t out = 0;
    int32_t code = rm_finitefieldscodes_rm_encode(1, 3, 5, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword bits = 0x%llx\n", (unsigned long long)out);
    return 0;
}
```

Printed result:

```text
codeword bits = 0x33
```

- **Method:** It adds the rows of the generator that the message bits select.

### `rm_decode`

- **In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

- **Call:** `rm_finitefieldscodes_rm_decode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rm_decode(
    uint32_t r,
    uint32_t m,
    uint64_t word,
    RmFinitefieldscodesBinaryDecoded *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `r`; `m`; `word`, a number below `2^(2^m)`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The number of variables. | See the core text above. |
| `word` | `uint64_t` | bits | Received word bits. Bit `i` is position `i`. | Fewer bits than the code length. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The message, the repaired codeword and the number of repaired bits. The call returns an `int32_t` status code: 0 means success. The result goes into `r` (`uint32_t`), `out` (`RmFinitefieldscodesBinaryDecoded *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesBinaryDecoded` has `codeword` (`uint64_t`, bits), `message` (`uint64_t`, bits) and `errors` (`uint32_t`, the number of bits that differ).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure). Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): the word has more damage than the code can repair, or it cannot be decoded. Ask for the word again.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t word = 0;
    int32_t code = rm_finitefieldscodes_rm_encode(1, 3, 5, &word, NULL);
    if (code != 0) { return 1; }
    word ^= 8; /* flip bit 3 */
    RmFinitefieldscodesBinaryDecoded out = {0, 0, 0};
    code = rm_finitefieldscodes_rm_decode(1, 3, word, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword=%llu message=%llu errors=%u\n", (unsigned long long)out.codeword,
           (unsigned long long)out.message, out.errors);
    return 0;
}
```

Printed result:

```text
codeword=51 message=5 errors=1
```

- **Method:** It uses majority votes, one level after the other.

### `rm1_decode_ml`

- **In plain words:** Repairs a damaged word of a first-order Reed-Muller code. It picks the codeword that is closest to the word.

- **Call:** `rm_finitefieldscodes_rm1_decode_ml`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rm1_decode_ml(
    uint32_t m,
    uint64_t word,
    RmFinitefieldscodesBinaryDecoded *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `m`, the number of variables; `word`, a number with `2^m` bits.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The number of variables. | See the core text above. |
| `word` | `uint64_t` | bits | Received word bits. Bit `i` is position `i`. | Fewer bits than the code length. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The chosen codeword, its message and the number of bits that differ. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesBinaryDecoded *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesBinaryDecoded` has `codeword` (`uint64_t`, bits), `message` (`uint64_t`, bits) and `errors` (`uint32_t`, the number of bits that differ).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `m` is outside the allowed range, or `word` has too many bits. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): the word has more damage than the code can repair, or it cannot be decoded. Ask for the word again.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint64_t word = 0;
    int32_t code = rm_finitefieldscodes_rm_encode(1, 3, 5, &word, NULL);
    if (code != 0) { return 1; }
    word ^= 8; /* flip bit 3 */
    RmFinitefieldscodesBinaryDecoded out = {0, 0, 0};
    code = rm_finitefieldscodes_rm1_decode_ml(3, word, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword=%llu message=%llu errors=%u\n", (unsigned long long)out.codeword,
           (unsigned long long)out.message, out.errors);
    return 0;
}
```

Printed result:

```text
codeword=51 message=5 errors=1
```

- **Method:** It uses a fast Walsh-Hadamard transform and picks the largest correlation.

### `rm1_decode_soft`

- **In plain words:** Repairs a first-order Reed-Muller word from soft samples. A soft sample is a signed number: its sign gives the bit and its size gives the confidence.

- **Call:** `rm_finitefieldscodes_rm1_decode_soft`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rm1_decode_soft(
    uint32_t m,
    const int32_t *soft,
    size_t soft_len,
    RmFinitefieldscodesBinaryDecoded *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `m`, the number of variables; `soft`, `2^m` signed whole numbers, positive for bit 0.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `uint32_t` | none | The number of variables. | See the core text above. |
| `soft` | `const int32_t *` | none | Soft samples, one per word position; positive means bit 0. | Not NULL, even if empty. The caller owns it. The call only reads it. |
| `soft_len` | `size_t` | elements | Number of elements in the array `soft`. | Must match the real array. For polynomials, at most 65. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The chosen codeword, its message and the number of bits that differ. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`RmFinitefieldscodesBinaryDecoded *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesBinaryDecoded` has `codeword` (`uint64_t`, bits), `message` (`uint64_t`, bits) and `errors` (`uint32_t`, the number of bits that differ).

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `m` is outside the allowed range, or `soft` does not hold `2^m` samples. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): the word has more damage than the code can repair, or it cannot be decoded. Ask for the word again.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const int32_t soft[8] = {7, 6, -5, 8, -7, 6, 5, -9};
    RmFinitefieldscodesBinaryDecoded out = {0, 0, 0};
    int32_t code = rm_finitefieldscodes_rm1_decode_soft(3, soft, 8, &out, NULL);
    if (code != 0) { return 1; }
    printf("codeword=%llu message=%llu errors=%u\n", (unsigned long long)out.codeword,
           (unsigned long long)out.message, out.errors);
    return 0;
}
```

Printed result:

```text
codeword=150 message=14 errors=1
```

- **Method:** It uses a fast Walsh-Hadamard transform on the samples and picks the largest correlation.

### `ntt`

- **In plain words:** Turns a list of numbers into its transform, in place.

- **Call:** `rm_finitefieldscodes_ntt`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_ntt(
    uint32_t field,
    const uint32_t *data,
    size_t data_len,
    uint32_t root,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `data`, a list of `data_len` values below `p`; `root`, a primitive root of unity of that order; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `data` | `const uint32_t *` | none | The values to transform. | Not NULL, even if empty. Each value below `field`. |
| `data_len` | `size_t` | elements | Number of elements in the array `data`. | Must match the real array. |
| `root` | `uint32_t` | none | A primitive root of unity of order `data_len` in the field. | For `data_len` 4 and `field` 17, use 4. |
| `out` | `uint32_t *` | none | Room for the result. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | Must match the real array. |
| `out_len` | `size_t *` | elements | Receives the number of values written. | Not NULL. Not one of the other outputs. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The result goes into `out`, and the number of values goes into `out_len`. The length is `data_len`. Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): `data_len` is not a power of two that divides `p - 1`, a value is not below `field`, or `root` is not a primitive root of that order. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): `out_cap` is less than `data_len`. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t data[4] = {1, 2, 3, 4};
    uint32_t out[4] = {0, 0, 0, 0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_ntt(17, data, 4, 4, out, 4, &len, NULL);
    if (code != 0) { return 1; }
    printf("%u %u %u %u (%zu values)\n", out[0], out[1], out[2], out[3], len);
    return 0;
}
```

Printed result:

```text
10 7 15 6 (4 values)
```

- **Method:** It uses a radix-2 transform with exact modular arithmetic, so no value is ever rounded.

### `intt`

- **In plain words:** Undoes the forward transform and gives back the original list.

- **Call:** `rm_finitefieldscodes_intt`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_intt(
    uint32_t field,
    const uint32_t *data,
    size_t data_len,
    uint32_t root,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `data`, a list of `data_len` values below `p`; `root`, a primitive root of unity of that order; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `data` | `const uint32_t *` | none | The values to transform. | Not NULL, even if empty. Each value below `field`. |
| `data_len` | `size_t` | elements | Number of elements in the array `data`. | Must match the real array. |
| `root` | `uint32_t` | none | A primitive root of unity of order `data_len` in the field. | For `data_len` 4 and `field` 17, use 4. |
| `out` | `uint32_t *` | none | Room for the result. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | Must match the real array. |
| `out_len` | `size_t *` | elements | Receives the number of values written. | Not NULL. Not one of the other outputs. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The result goes into `out`, and the number of values goes into `out_len`. The length is `data_len`. Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): `data_len` is not a power of two that divides `p - 1`, a value is not below `field`, or `root` is not a primitive root of that order. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): `out_cap` is less than `data_len`. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t data[4] = {10, 7, 15, 6};
    uint32_t out[4] = {0, 0, 0, 0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_intt(17, data, 4, 4, out, 4, &len, NULL);
    if (code != 0) { return 1; }
    printf("%u %u %u %u (%zu values)\n", out[0], out[1], out[2], out[3], len);
    return 0;
}
```

Printed result:

```text
1 2 3 4 (4 values)
```

- **Method:** It uses a radix-2 transform with exact modular arithmetic, so no value is ever rounded.

### `convolve_mod`

- **In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

- **Call:** `rm_finitefieldscodes_convolve_mod`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_convolve_mod(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    const uint32_t *b,
    size_t b_len,
    uint32_t *out,
    size_t out_cap,
    uint32_t *scratch,
    size_t scratch_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a` and `b`, lists of coefficients below `p`, lowest power first; `out` and `scratch`, lists that each hold at least the next power of two at or above `a_len + b_len - 1`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Coefficients of the first polynomial. | Not NULL, even if empty. Each value below `field`. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. |
| `b` | `const uint32_t *` | none | Coefficients of the second polynomial. | Not NULL, even if empty. Each value below `field`. |
| `b_len` | `size_t` | elements | Number of elements in the array `b`. | Must match the real array. |
| `out` | `uint32_t *` | none | Room for the product. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | At least the transform length. |
| `scratch` | `uint32_t *` | none | Work space of the same size. | Not NULL. Not the same as `out`. |
| `scratch_cap` | `size_t` | elements | Number of elements that `scratch` can hold. | At least the transform length. |
| `out_len` | `size_t *` | elements | Receives the length of the product. | Not NULL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The first `out_len` values of `out` are the product, lowest power first. Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): `a` or `b` is empty, a value is not below `field`, or the transform length does not divide `p - 1`. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): `out_cap` or `scratch_cap` is below the transform length. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[3] = {1, 2, 3};
    const uint32_t b[2] = {4, 5};
    uint32_t out[4] = {0, 0, 0, 0};
    uint32_t scratch[4] = {0, 0, 0, 0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_convolve_mod(17, a, 3, b, 2, out, 4, scratch, 4, &len, NULL);
    if (code != 0) { return 1; }
    printf("%u %u %u %u (%zu values)\n", out[0], out[1], out[2], out[3], len);
    return 0;
}
```

Printed result:

```text
4 13 5 15 (4 values)
```

- **Method:** It transforms both lists with a root of unity, multiplies them point by point and transforms back. The result is exact.

<<<<<<< HEAD
### `ntt_root`

- **In plain words:** Finds a number that you can use as the root for a transform of a given length.

- **Call:** `rm_finitefieldscodes_ntt_root`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_ntt_root(
    uint32_t field,
    size_t n,
    uint32_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `n`, the transform length.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `n` | `size_t` | elements | The transform length. | A power of two that divides `p - 1`. |
| `out` | `uint32_t *` | none | Receives the root. | Not NULL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. `out` holds a number below `p` whose order is `n`. Read it only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): `n` is zero, is not a power of two, or does not divide `p - 1`. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): `out` is NULL. Pass a valid pointer.
=======
### `gf2m_add`

- **In plain words:** Adds two symbols of GF(2^m). The sum is the bitwise exclusive or.

- **Call:** `rm_finitefieldscodes_gf2m_add`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_gf2m_add(
    size_t m,
    uint32_t polynomial,
    uint16_t a,
    uint16_t b,
    uint16_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field (m and polynomial) and two symbols.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `a` | `uint16_t` | none | A field symbol. | Below 2^m. |
| `b` | `uint16_t` | none | A field symbol. | Below 2^m. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The sum of the two symbols. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): Symbols that are not below 2^m, or an invalid field. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
>>>>>>> 048831d29c234d03e0bcf535a907e69d804486d9

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
<<<<<<< HEAD
    uint32_t root = 0;
    int32_t code = rm_finitefieldscodes_ntt_root(17, 4, &root, NULL);
    if (code != 0) { return 1; }
    printf("%u\n", root);
=======
    uint16_t r = 0;
    int32_t code = rm_finitefieldscodes_gf2m_add(4, 19, 7, 9, &r, NULL);
    if (code != 0) { return 1; }
    printf("%u\n", (unsigned)r);
>>>>>>> 048831d29c234d03e0bcf535a907e69d804486d9
    return 0;
}
```

Printed result:

```text
<<<<<<< HEAD
13
```

- **Method:** It raises the smallest primitive root to the power `(p - 1) / n`.

### `convolve_cyclic_mod`

- **In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

- **Call:** `rm_finitefieldscodes_convolve_cyclic_mod`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_convolve_cyclic_mod(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    const uint32_t *b,
    size_t b_len,
    uint32_t *out,
    size_t out_cap,
    uint32_t *scratch,
    size_t scratch_cap,
=======
14
```

- **Method:** It adds each bit without carry.

### `gf2m_mul`

- **In plain words:** Multiplies two symbols of GF(2^m) modulo the field polynomial.

- **Call:** `rm_finitefieldscodes_gf2m_mul`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_gf2m_mul(
    size_t m,
    uint32_t polynomial,
    uint16_t a,
    uint16_t b,
    uint16_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field and two symbols.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `a` | `uint16_t` | none | A field symbol. | Below 2^m. |
| `b` | `uint16_t` | none | A field symbol. | Below 2^m. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The product symbol. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): Symbols that are not below 2^m, or an invalid field. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint16_t r = 0;
    int32_t code = rm_finitefieldscodes_gf2m_mul(4, 19, 7, 9, &r, NULL);
    if (code != 0) { return 1; }
    printf("%u\n", (unsigned)r);
    return 0;
}
```

Printed result:

```text
10
```

- **Method:** It multiplies as polynomials over GF(2) and reduces modulo the field polynomial.

### `gf2m_pow`

- **In plain words:** Raises a symbol of GF(2^m) to an integer power.

- **Call:** `rm_finitefieldscodes_gf2m_pow`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_gf2m_pow(
    size_t m,
    uint32_t polynomial,
    uint16_t a,
    uint64_t e,
    uint16_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field, a symbol and an exponent.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `a` | `uint16_t` | none | A field symbol. | Below 2^m. |
| `e` | `uint64_t` | none | The exponent. | Any value. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The power as a symbol. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): A symbol that is not below 2^m, or an invalid field. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint16_t r = 0;
    int32_t code = rm_finitefieldscodes_gf2m_pow(4, 19, 2, 5, &r, NULL);
    if (code != 0) { return 1; }
    printf("%u\n", (unsigned)r);
    return 0;
}
```

Printed result:

```text
6
```

- **Method:** It squares and multiplies.

### `gf2m_inv`

- **In plain words:** Finds the inverse of a non-zero symbol of GF(2^m).

- **Call:** `rm_finitefieldscodes_gf2m_inv`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_gf2m_inv(
    size_t m,
    uint32_t polynomial,
    uint16_t a,
    uint16_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field and a symbol.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `a` | `uint16_t` | none | A field symbol. | Below 2^m. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The inverse symbol. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): The symbol is not below 2^m, or the field is invalid. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NO_INVERSE` (kind 3): the symbol is zero and has no inverse.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint16_t r = 0;
    int32_t code = rm_finitefieldscodes_gf2m_inv(4, 19, 7, &r, NULL);
    if (code != 0) { return 1; }
    printf("%u\n", (unsigned)r);
    return 0;
}
```

Printed result:

```text
6
```

- **Method:** It raises the symbol to the power 2^m - 2.

### `gf2m_fill_tables`

- **In plain words:** Fills the exponent and logarithm tables of GF(2^m). The tables make a faster product.

- **Call:** `rm_finitefieldscodes_gf2m_fill_tables`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_gf2m_fill_tables(
    size_t m,
    uint32_t polynomial,
    uint16_t *exp,
    size_t exp_cap,
    uint16_t *log,
    size_t log_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field and two tables of at least 2^m entries.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `exp` | `uint16_t *` | symbols | Exponent table. | Not NULL. The caller owns it. |
| `exp_cap` | `size_t` | elements | Number of elements that `exp` can hold. | At least 2^m. |
| `log` | `uint16_t *` | symbols | Logarithm table. | Not NULL. The caller owns it. |
| `log_cap` | `size_t` | elements | Number of elements that `log` can hold. | At least 2^m. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The tables are written. Use them with `gf2m_mul_tables`. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): The field is invalid or x is not primitive for it. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): a capacity is too small. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint16_t exp[16], log[16];
    int32_t code = rm_finitefieldscodes_gf2m_fill_tables(4, 19, exp, 16, log, 16, NULL);
    if (code != 0) { return 1; }
    printf("%u %u %u\n", (unsigned)exp[1], (unsigned)exp[4], (unsigned)log[7]);
    return 0;
}
```

Printed result:

```text
2 3 10
```

- **Method:** It multiplies by x again and again and records each power.

### `gf2m_mul_tables`

- **In plain words:** Multiplies two symbols of GF(2^m) with the tables of `gf2m_fill_tables`.

- **Call:** `rm_finitefieldscodes_gf2m_mul_tables`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_gf2m_mul_tables(
    size_t m,
    uint32_t polynomial,
    const uint16_t *exp,
    size_t exp_len,
    const uint16_t *log,
    size_t log_len,
    uint16_t a,
    uint16_t b,
    uint16_t *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field, both tables, and two symbols.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `exp` | `const uint16_t *` | symbols | Exponent table. | Not NULL. Not NULL, even if empty. |
| `exp_len` | `size_t` | elements | Number of elements of `exp`. | Must match the real array. |
| `log` | `const uint16_t *` | symbols | Logarithm table. | Not NULL. Not NULL, even if empty. |
| `log_len` | `size_t` | elements | Number of elements of `log`. | Must match the real array. |
| `a` | `uint16_t` | none | A field symbol. | Below 2^m. |
| `b` | `uint16_t` | none | A field symbol. | Below 2^m. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The product symbol. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): Tables that are too short, or symbols that are not below 2^m. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    uint16_t exp[16], log[16], r = 0;
    if (rm_finitefieldscodes_gf2m_fill_tables(4, 19, exp, 16, log, 16, NULL) != 0) { return 1; }
    int32_t code = rm_finitefieldscodes_gf2m_mul_tables(4, 19, exp, 16, log, 16, 7, 9, &r, NULL);
    if (code != 0) { return 1; }
    printf("%u\n", (unsigned)r);
    return 0;
}
```

Printed result:

```text
10
```

- **Method:** It adds the logarithms and reads the exponent table.

### `rs2m_generator`

- **In plain words:** Writes the generator polynomial of a Reed-Solomon code over GF(2^m).

- **Call:** `rm_finitefieldscodes_rs2m_generator`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs2m_generator(
    size_t m,
    uint32_t polynomial,
    size_t parity,
    size_t first_root,
    uint16_t *out,
    size_t out_cap,
>>>>>>> 048831d29c234d03e0bcf535a907e69d804486d9
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

<<<<<<< HEAD
- **Inputs:** A field; `a` and `b`, lists of the same length, a power of two that divides `p - 1`; `out` and `scratch`, lists that each hold at least `a_len` values.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | The first list. | Not NULL. Each value below `field`. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | A power of two that divides `p - 1`. |
| `b` | `const uint32_t *` | none | The second list. | Not NULL. Each value below `field`. |
| `b_len` | `size_t` | elements | Number of elements in the array `b`. | Equal to `a_len`. |
| `out` | `uint32_t *` | none | Room for the product. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | At least `a_len`. |
| `scratch` | `uint32_t *` | none | Work space of the same size. | Not NULL. Not the same as `out`. |
| `scratch_cap` | `size_t` | elements | Number of elements that `scratch` can hold. | At least `a_len`. |
| `out_len` | `size_t *` | elements | Receives the length of the product. | Not NULL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The first `out_len` values of `out` are the product; `out_len` is `a_len`. Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the lengths differ, a value is not below `field`, or the length does not divide `p - 1`. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): `out_cap` or `scratch_cap` is below `a_len`. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. Pass a valid pointer.
=======
- **Inputs:** The field, the parity count and the first root exponent.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `parity` | `size_t` | symbols | Number of parity symbols, n - k. | 1 to 2^m - 2. |
| `first_root` | `size_t` | none | Exponent of the first root of the generator. | Below 2^m - 1. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | Large enough for the result. |
| `out_len` | `size_t *` | elements | Receives the count of values written. | Not NULL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The coefficients, lowest power first, and their count. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): A parity count or first root that is out of range. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): a capacity is too small. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
>>>>>>> 048831d29c234d03e0bcf535a907e69d804486d9

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
<<<<<<< HEAD
    const uint32_t a[2] = {1, 2};
    const uint32_t b[2] = {3, 4};
    uint32_t out[2] = {0, 0};
    uint32_t scratch[2] = {0, 0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_convolve_cyclic_mod(17, a, 2, b, 2, out, 2, scratch, 2, &len, NULL);
    if (code != 0) { return 1; }
    printf("%u %u (%zu values)\n", out[0], out[1], len);
=======
    uint16_t out[8];
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_rs2m_generator(4, 19, 4, 0, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    for (size_t i = 0; i < len; i++) { printf("%s%u", i ? " " : "", (unsigned)out[i]); }
    printf(" (%zu values)\n", len);
>>>>>>> 048831d29c234d03e0bcf535a907e69d804486d9
    return 0;
}
```

Printed result:

```text
<<<<<<< HEAD
11 10 (2 values)
```

- **Method:** It transforms both lists, multiplies them point by point and transforms back. The result is exact.
=======
12 1 3 15 1 (5 values)
```

- **Method:** It multiplies the factors (x - a^(first_root + i)).

### `rs2m_encode`

- **In plain words:** Encodes a message as a systematic Reed-Solomon word over GF(2^m). The parity symbols come first, then the message.

- **Call:** `rm_finitefieldscodes_rs2m_encode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs2m_encode(
    size_t m,
    uint32_t polynomial,
    size_t n,
    size_t k,
    size_t first_root,
    const uint16_t *message,
    size_t message_len,
    uint16_t *out,
    size_t out_cap,
    uint16_t *scratch,
    size_t scratch_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field, n, k, the first root exponent, k message symbols, an `out` for n symbols and a `scratch` of 2(n-k)+1 entries.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `n` | `size_t` | symbols | Code length. | At most 2^m - 1. |
| `k` | `size_t` | symbols | Message length. | Below n. |
| `first_root` | `size_t` | none | Exponent of the first root of the generator. | Below 2^m - 1. |
| `message` | `const uint16_t *` | symbols | Message symbols. | Not NULL. Not NULL, even if empty. |
| `message_len` | `size_t` | elements | Number of elements in `message`. | Must be k. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | Large enough for the result. |
| `scratch` | `uint16_t *` | symbols | Work space. | Not NULL. The caller owns it. |
| `scratch_cap` | `size_t` | elements | Number of elements that `scratch` can hold. | 2(n-k)+1 for encoding, 8(n-k+1) for decoding. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The word of n symbols in `out`. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): A bad code size, a message of the wrong length or a symbol that is not below 2^m. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): a capacity is too small. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint16_t msg[11] = {7, 14, 14, 2, 8, 14, 8, 11, 5, 14, 2};
    uint16_t out[15], scratch[9] = {0};
    int32_t code = rm_finitefieldscodes_rs2m_encode(4, 19, 15, 11, 0, msg, 11, out, 15, scratch, 9, NULL);
    if (code != 0) { return 1; }
    for (int i = 0; i < 15; i++) { printf("%s%u", i ? " " : "", (unsigned)out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
4 3 10 4 7 14 14 2 8 14 8 11 5 14 2
```

- **Method:** It divides the shifted message by the generator and keeps the remainder as parity.

### `rs2m_syndromes`

- **In plain words:** Computes the n-k syndromes of a word. All syndromes are zero for a code word.

- **Call:** `rm_finitefieldscodes_rs2m_syndromes`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs2m_syndromes(
    size_t m,
    uint32_t polynomial,
    size_t n,
    size_t k,
    size_t first_root,
    const uint16_t *word,
    size_t word_len,
    uint16_t *out,
    size_t out_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field, n, k, the first root exponent and a word of n symbols.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `n` | `size_t` | symbols | Code length. | At most 2^m - 1. |
| `k` | `size_t` | symbols | Message length. | Below n. |
| `first_root` | `size_t` | none | Exponent of the first root of the generator. | Below 2^m - 1. |
| `word` | `const uint16_t *` | symbols | Received word, `word[i]` is the coefficient of x^i. | Not NULL. Not NULL, even if empty. |
| `word_len` | `size_t` | elements | Number of elements in `word`. | Must be n. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | Large enough for the result. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The n-k syndromes in `out`. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): A bad code size, a word of the wrong length or a symbol that is not below 2^m. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): a capacity is too small. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint16_t word[15] = {4, 3, 10, 4, 7, 14, 14, 2, 8, 11, 8, 11, 15, 14, 2};
    uint16_t out[4];
    int32_t code = rm_finitefieldscodes_rs2m_syndromes(4, 19, 15, 11, 0, word, 15, out, 4, NULL);
    if (code != 0) { return 1; }
    printf("%u %u %u %u\n", (unsigned)out[0], (unsigned)out[1], (unsigned)out[2], (unsigned)out[3]);
    return 0;
}
```

Printed result:

```text
15 8 6 7
```

- **Method:** It evaluates the word at each root of the generator.

### `rs2m_decode`

- **In plain words:** Corrects a received word over GF(2^m). You may name positions that are known to be bad (erasures).

- **Call:** `rm_finitefieldscodes_rs2m_decode`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs2m_decode(
    size_t m,
    uint32_t polynomial,
    size_t n,
    size_t k,
    size_t first_root,
    const uint16_t *word,
    size_t word_len,
    const size_t *erasures,
    size_t erasures_len,
    uint16_t *out,
    size_t out_cap,
    uint16_t *scratch,
    size_t scratch_cap,
    size_t *out_errors,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field, n, k, the first root exponent, the word, the erasure positions, an `out` for n symbols and a `scratch` of 8(n-k+1) entries.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `n` | `size_t` | symbols | Code length. | At most 2^m - 1. |
| `k` | `size_t` | symbols | Message length. | Below n. |
| `first_root` | `size_t` | none | Exponent of the first root of the generator. | Below 2^m - 1. |
| `word` | `const uint16_t *` | symbols | Received word, `word[i]` is the coefficient of x^i. | Not NULL. Not NULL, even if empty. |
| `word_len` | `size_t` | elements | Number of elements in `word`. | Must be n. |
| `erasures` | `const size_t *` | positions | Known bad positions in the word. | Not NULL, even if empty. No duplicates. At most n - k. |
| `erasures_len` | `size_t` | elements | Number of elements in `erasures`. | Must match the real array. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | Large enough for the result. |
| `scratch` | `uint16_t *` | symbols | Work space. | Not NULL. The caller owns it. |
| `scratch_cap` | `size_t` | elements | Number of elements that `scratch` can hold. | 2(n-k)+1 for encoding, 8(n-k+1) for decoding. |
| `out_errors` | `size_t *` | elements | Receives the count of corrected symbols. | Not NULL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The corrected word in `out` and the count of corrected symbols in `out_errors`. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): A bad code size, a word of the wrong length, or bad erasure positions. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): a capacity is too small. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): no code word is within the correction radius. `out` is not changed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint16_t word[15] = {4, 3, 10, 6, 7, 14, 14, 2, 8, 14, 8, 11, 14, 14, 2};
    const size_t er[2] = {3, 12};
    uint16_t out[15], scratch[40] = {0};
    size_t fixed = 0;
    int32_t code = rm_finitefieldscodes_rs2m_decode(4, 19, 15, 11, 0, word, 15, er, 2, out, 15, scratch, 40, &fixed, NULL);
    if (code != 0) { return 1; }
    for (int i = 0; i < 15; i++) { printf("%s%u", i ? " " : "", (unsigned)out[i]); }
    printf(" (%zu fixed)\n", fixed);
    return 0;
}
```

Printed result:

```text
4 3 10 4 7 14 14 2 8 14 8 11 5 14 2 (2 fixed)
```

- **Method:** It finds the error locator and the error values from the syndromes, then fixes the symbols.

### `rs2m_encode_bytes`

- **In plain words:** Encodes bytes as a systematic Reed-Solomon word over GF(2^8). The parity comes first.

- **Call:** `rm_finitefieldscodes_rs2m_encode_bytes`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs2m_encode_bytes(
    size_t m,
    uint32_t polynomial,
    size_t n,
    size_t k,
    size_t first_root,
    const uint8_t *message,
    size_t message_len,
    uint8_t *out,
    size_t out_cap,
    uint16_t *scratch,
    size_t scratch_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field (m is 8), n, k, the first root exponent, k message bytes, an `out` for n bytes and a `scratch` of 2(n-k)+1 entries.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `n` | `size_t` | symbols | Code length. | At most 2^m - 1. |
| `k` | `size_t` | symbols | Message length. | Below n. |
| `first_root` | `size_t` | none | Exponent of the first root of the generator. | Below 2^m - 1. |
| `message` | `const uint8_t *` | none | Message symbols. | Not NULL. Not NULL, even if empty. |
| `message_len` | `size_t` | elements | Number of elements in `message`. | Must be k. |
| `out` | `uint8_t *` | none | Result. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | Large enough for the result. |
| `scratch` | `uint16_t *` | symbols | Work space. | Not NULL. The caller owns it. |
| `scratch_cap` | `size_t` | elements | Number of elements that `scratch` can hold. | 2(n-k)+1 for encoding, 8(n-k+1) for decoding. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The word of n bytes in `out`. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): m is not 8, or a bad code size or message length. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): a capacity is too small. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint8_t msg[5] = {1, 2, 3, 4, 5};
    uint8_t out[9];
    uint16_t scratch[9] = {0};
    int32_t code = rm_finitefieldscodes_rs2m_encode_bytes(8, 285, 9, 5, 0, msg, 5, out, 9, scratch, 9, NULL);
    if (code != 0) { return 1; }
    for (int i = 0; i < 9; i++) { printf("%s%u", i ? " " : "", (unsigned)out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
237 140 1 97 1 2 3 4 5
```

- **Method:** It is `rs2m_encode` with byte symbols.

### `rs2m_syndromes_bytes`

- **In plain words:** Computes the n-k syndromes of a byte word over GF(2^8).

- **Call:** `rm_finitefieldscodes_rs2m_syndromes_bytes`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs2m_syndromes_bytes(
    size_t m,
    uint32_t polynomial,
    size_t n,
    size_t k,
    size_t first_root,
    const uint8_t *word,
    size_t word_len,
    uint16_t *out,
    size_t out_cap,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field (m is 8), n, k, the first root exponent and a word of n bytes.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `n` | `size_t` | symbols | Code length. | At most 2^m - 1. |
| `k` | `size_t` | symbols | Message length. | Below n. |
| `first_root` | `size_t` | none | Exponent of the first root of the generator. | Below 2^m - 1. |
| `word` | `const uint8_t *` | none | Received word, `word[i]` is the coefficient of x^i. | Not NULL. Not NULL, even if empty. |
| `word_len` | `size_t` | elements | Number of elements in `word`. | Must be n. |
| `out` | `uint16_t *` | symbols | Result. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | Large enough for the result. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The n-k syndromes in `out`. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): m is not 8, or a bad code size or word length. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): a capacity is too small. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint8_t word[9] = {0, 0, 0, 0, 1, 2, 3, 4, 5};
    uint16_t out[4];
    int32_t code = rm_finitefieldscodes_rs2m_syndromes_bytes(8, 285, 9, 5, 0, word, 9, out, 4, NULL);
    if (code != 0) { return 1; }
    printf("%u %u %u %u\n", (unsigned)out[0], (unsigned)out[1], (unsigned)out[2], (unsigned)out[3]);
    return 0;
}
```

Printed result:

```text
1 195 146 182
```

- **Method:** It is `rs2m_syndromes` with byte symbols.

### `rs2m_decode_bytes`

- **In plain words:** Corrects a received byte word over GF(2^8). You may name erasure positions.

- **Call:** `rm_finitefieldscodes_rs2m_decode_bytes`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_rs2m_decode_bytes(
    size_t m,
    uint32_t polynomial,
    size_t n,
    size_t k,
    size_t first_root,
    const uint8_t *word,
    size_t word_len,
    const size_t *erasures,
    size_t erasures_len,
    uint8_t *out,
    size_t out_cap,
    uint16_t *scratch,
    size_t scratch_cap,
    size_t *out_errors,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** The field (m is 8), n, k, the first root exponent, the word, the erasure positions, an `out` for n bytes and a `scratch` of 8(n-k+1) entries.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `size_t` | none | Bit width of a symbol: the field has 2^m elements. | 2 to 16 (8 for the bytes functions). |
| `polynomial` | `uint32_t` | none | Field polynomial as a bit mask, including the top bit. | Irreducible of degree m; x must be primitive for the codes. |
| `n` | `size_t` | symbols | Code length. | At most 2^m - 1. |
| `k` | `size_t` | symbols | Message length. | Below n. |
| `first_root` | `size_t` | none | Exponent of the first root of the generator. | Below 2^m - 1. |
| `word` | `const uint8_t *` | none | Received word, `word[i]` is the coefficient of x^i. | Not NULL. Not NULL, even if empty. |
| `word_len` | `size_t` | elements | Number of elements in `word`. | Must be n. |
| `erasures` | `const size_t *` | positions | Known bad positions in the word. | Not NULL, even if empty. No duplicates. At most n - k. |
| `erasures_len` | `size_t` | elements | Number of elements in `erasures`. | Must match the real array. |
| `out` | `uint8_t *` | none | Result. | Not NULL. The caller owns it. |
| `out_cap` | `size_t` | elements | Number of elements that `out` can hold. | Large enough for the result. |
| `scratch` | `uint16_t *` | symbols | Work space. | Not NULL. The caller owns it. |
| `scratch_cap` | `size_t` | elements | Number of elements that `scratch` can hold. | 2(n-k)+1 for encoding, 8(n-k+1) for decoding. |
| `out_errors` | `size_t *` | elements | Receives the count of corrected symbols. | Not NULL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The call returns an `int32_t` status code: 0 means success. The corrected bytes in `out` and the count of corrected symbols in `out_errors`. Write to these only after you check that the code is 0. This function has no `float` version: the crate has no float type.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`.
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): m is not 8, or a bad code size, word length or erasure positions. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): a capacity is too small. `detail->reason` gives the size that is needed.
  - `RM_FINITEFIELDSCODES_DECODING_FAILURE` (kind 6): no code word is within the correction radius. `out` is not changed.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint8_t word[9] = {7, 0, 0, 0, 0, 0, 0, 0, 0};
    const size_t er[1] = {0};
    uint8_t out[9];
    uint16_t scratch[40] = {0};
    size_t fixed = 0;
    int32_t code = rm_finitefieldscodes_rs2m_decode_bytes(8, 285, 9, 5, 0, word, 9, er, 1, out, 9, scratch, 40, &fixed, NULL);
    if (code != 0) { return 1; }
    for (int i = 0; i < 9; i++) { printf("%s%u", i ? " " : "", (unsigned)out[i]); }
    printf(" (%zu fixed)\n", fixed);
    return 0;
}
```

Printed result:

```text
0 0 0 0 0 0 0 0 0 (1 fixed)
```

- **Method:** It is `rs2m_decode` with byte symbols.
>>>>>>> 048831d29c234d03e0bcf535a907e69d804486d9

### `poly_add`

- **In plain words:** Adds two polynomials.

- **Call:** `rm_finitefieldscodes_poly_add`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_add(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    const uint32_t *b,
    size_t b_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `b` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`b`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `b_len` | `size_t` | elements | Number of elements in the array `b`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the answer, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3};
    const uint32_t b[] = {4, 4};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_add(5, a, 3, b, 2, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=3 out = 0 1 3
```

- **Method:** It adds the coefficients one by one.

### `poly_sub`

- **In plain words:** Subtracts one polynomial from another.

- **Call:** `rm_finitefieldscodes_poly_sub`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_sub(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    const uint32_t *b,
    size_t b_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `b` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`b`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `b_len` | `size_t` | elements | Number of elements in the array `b`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the answer, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3};
    const uint32_t b[] = {4, 4};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_sub(5, a, 3, b, 2, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=3 out = 2 3 3
```

- **Method:** It subtracts the coefficients one by one.

### `poly_mul`

- **In plain words:** Multiplies two polynomials.

- **Call:** `rm_finitefieldscodes_poly_mul`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_mul(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    const uint32_t *b,
    size_t b_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `b` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`b`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `b_len` | `size_t` | elements | Number of elements in the array `b`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the answer, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, the answer has a degree above 64, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3};
    const uint32_t b[] = {1, 1};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_mul(5, a, 3, b, 2, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=4 out = 1 3 0 3
```

- **Method:** It uses the school method, with a sum for each power.

### `poly_rem`

- **In plain words:** Gives the remainder when you divide one polynomial by another.

- **Call:** `rm_finitefieldscodes_poly_rem`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_rem(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    const uint32_t *b,
    size_t b_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `b` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`b`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `b_len` | `size_t` | elements | Number of elements in the array `b`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the remainder, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: `b` is the zero polynomial, an input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3, 4};
    const uint32_t b[] = {1, 1};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_rem(5, a, 4, b, 2, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=1 out = 3
```

- **Method:** It does long division and keeps the remainder.

### `poly_gcd`

- **In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

- **Call:** `rm_finitefieldscodes_poly_gcd`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_gcd(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    const uint32_t *b,
    size_t b_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `b` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`b`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `b_len` | `size_t` | elements | Number of elements in the array `b`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the answer (a monic polynomial), written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {2, 3, 1};
    const uint32_t b[] = {1, 1};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_gcd(5, a, 3, b, 2, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=2 out = 1 1
```

- **Method:** It uses the Euclidean algorithm.

### `poly_monic`

- **In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

- **Call:** `rm_finitefieldscodes_poly_monic`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_monic(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the answer, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_monic(5, a, 3, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=3 out = 2 4 1
```

- **Method:** It multiplies by the inverse of the highest coefficient.

### `poly_derivative`

- **In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

- **Call:** `rm_finitefieldscodes_poly_derivative`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_poly_derivative(
    uint32_t field,
    const uint32_t *a,
    size_t a_len,
    uint32_t *out,
    size_t out_cap,
    size_t *out_len,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `uint32_t` | none | The prime modulus `p`. | A prime, 2 to 4294967295. |
| `a` | `const uint32_t *` | none | Polynomial coefficients, lowest power first (`a`). | Not NULL, even if empty. Each value below `field`. Up to 65 values. |
| `a_len` | `size_t` | elements | Number of elements in the array `a`. | Must match the real array. For polynomials, at most 65. |
| `out_cap` | `size_t` | elements | Room, in elements (not bytes), in the output array `out`. | Must be large enough, else the call gives BUFFER_TOO_SMALL. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The length of the answer, written to `out`. The call returns an `int32_t` status code: 0 means success. The result goes into `out` (`uint32_t *`), `out_len` (`size_t *`). Write to these only after you check that the code is 0.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is not valid, or `out` is too short. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_BUFFER_TOO_SMALL` (kind 2): an output array is too small. `detail->expected` holds the number of elements that you need. Give a larger array and a larger `_cap`.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    const uint32_t a[] = {1, 2, 3};
    uint32_t out[8] = {0};
    size_t len = 0;
    int32_t code = rm_finitefieldscodes_poly_derivative(5, a, 3, out, 8, &len, NULL);
    if (code != 0) { return 1; }
    printf("len=%zu out =", len);
    for (size_t i = 0; i < len; i++) { printf(" %u", out[i]); }
    printf("\n");
    return 0;
}
```

Printed result:

```text
len=2 out = 2 1
```

- **Method:** It multiplies each coefficient by its power and lowers the power by 1.

### `singleton_bound`

- **In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

- **Call:** `rm_finitefieldscodes_singleton_bound`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_singleton_bound(
    uint32_t q,
    uint32_t n,
    uint32_t d,
    RmFinitefieldscodesU128 *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | symbols | The code length. | See the limits in the core text above. |
| `d` | `uint32_t` | symbols | The minimum distance. | At least 1. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The largest number of codewords, `q^(n - d + 1)`. The call returns an `int32_t` status code: 0 means success. The result goes into `q` (`uint32_t`), `out` (`RmFinitefieldscodesU128 *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesU128` has `lo` and `hi` (`uint64_t`): the value is `hi * 2^64 + lo`.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is outside its range, or the result is too large. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    RmFinitefieldscodesU128 out = {0, 0};
    int32_t code = rm_finitefieldscodes_singleton_bound(2, 7, 3, &out, NULL);
    if (code != 0) { return 1; }
    printf("hi=%llu lo=%llu\n", (unsigned long long)out.hi, (unsigned long long)out.lo);
    return 0;
}
```

Printed result:

```text
hi=0 lo=32
```

- **Method:** It computes the power.

### `hamming_bound`

- **In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

- **Call:** `rm_finitefieldscodes_hamming_bound`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_hamming_bound(
    uint32_t q,
    uint32_t n,
    uint32_t d,
    RmFinitefieldscodesU128 *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | symbols | The code length. | See the limits in the core text above. |
| `d` | `uint32_t` | symbols | The minimum distance. | At least 1. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** The largest number of codewords. The call returns an `int32_t` status code: 0 means success. The result goes into `q` (`uint32_t`), `out` (`RmFinitefieldscodesU128 *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesU128` has `lo` and `hi` (`uint64_t`): the value is `hi * 2^64 + lo`.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is outside its range, or the result is too large. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    RmFinitefieldscodesU128 out = {0, 0};
    int32_t code = rm_finitefieldscodes_hamming_bound(2, 7, 3, &out, NULL);
    if (code != 0) { return 1; }
    printf("hi=%llu lo=%llu\n", (unsigned long long)out.hi, (unsigned long long)out.lo);
    return 0;
}
```

Printed result:

```text
hi=0 lo=16
```

- **Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### `gilbert_varshamov_bound`

- **In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

- **Call:** `rm_finitefieldscodes_gilbert_varshamov_bound`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_gilbert_varshamov_bound(
    uint32_t q,
    uint32_t n,
    uint32_t d,
    RmFinitefieldscodesU128 *out,
    RmFinitefieldscodesErrorDetail *detail);
```

- **Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `uint32_t` | symbols | The code length. | See the limits in the core text above. |
| `d` | `uint32_t` | symbols | The minimum distance. | At least 1. |
| `detail` | `RmFinitefieldscodesErrorDetail *` | none | Optional error detail. | May be NULL. Else a caller-owned object that is not one of the outputs. |

- **Result:** A whole number. The call returns an `int32_t` status code: 0 means success. The result goes into `q` (`uint32_t`), `out` (`RmFinitefieldscodesU128 *`). Write to these only after you check that the code is 0. The struct `RmFinitefieldscodesU128` has `lo` and `hi` (`uint64_t`): the value is `hi * 2^64 + lo`.

- **Errors:** Each error is a status code that you read with `rm_finitefieldscodes_error_kind`. 
  - `RM_FINITEFIELDSCODES_INVALID_INPUT` (kind 1): the core rule fails: An input is outside its range, or the result is too large. Correct the argument that `detail->field` names.
  - `RM_FINITEFIELDSCODES_NULL_POINTER` (kind 7): a required pointer is NULL. The position part of the code and `detail->field` name it. Pass a valid pointer.
  - `RM_FINITEFIELDSCODES_OVERFLOW` (kind 5): an exact result or a step does not fit its integer type. Use smaller values.

- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    RmFinitefieldscodesU128 out = {0, 0};
    int32_t code = rm_finitefieldscodes_gilbert_varshamov_bound(2, 7, 3, &out, NULL);
    if (code != 0) { return 1; }
    printf("hi=%llu lo=%llu\n", (unsigned long long)out.hi, (unsigned long long)out.lo);
    return 0;
}
```

Printed result:

```text
hi=0 lo=5
```

- **Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### `error_kind`

- **In plain words:** Gets the error kind from a status code.

- **Call:** `rm_finitefieldscodes_error_kind`, from `ricemath_finitefieldscodes.h`:

```c
int32_t rm_finitefieldscodes_error_kind(
    int32_t code);
```

- **Inputs:** `code`, a status code from any function.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | A status code. | Any `int32_t`. |

- **Result:** The kind, from 0 to 9, as an `int32_t`.

- **Errors:** None. This function does not return a status code.


- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    int32_t code = 257; /* kind 1, parameter 1 */
    printf("kind = %d\n", rm_finitefieldscodes_error_kind(code));
    return 0;
}
```

Printed result:

```text
kind = 1
```

- **Method:** It returns the low byte of the code.

### `error_kind_name`

- **In plain words:** Gets the name of an error kind from a status code.

- **Call:** `rm_finitefieldscodes_error_kind_name`, from `ricemath_finitefieldscodes.h`:

```c
const char * rm_finitefieldscodes_error_kind_name(
    int32_t code);
```

- **Inputs:** `code`, a status code from any function.

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `code` | `int32_t` | none | A status code. | Any `int32_t`. |

- **Result:** A fixed text such as `invalid_input`, or `unknown`. Do not free it or change it.

- **Errors:** None. This function does not return a status code.


- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    printf("name = %s\n", rm_finitefieldscodes_error_kind_name(257));
    return 0;
}
```

Printed result:

```text
name = invalid_input
```

- **Method:** It looks up the kind in a fixed list.

### `version`

- **In plain words:** Gets the version of the library as text.

- **Call:** `rm_finitefieldscodes_version`, from `ricemath_finitefieldscodes.h`:

```c
const char * rm_finitefieldscodes_version(void);
```

- **Inputs:** None.

None.

- **Result:** A fixed text, for example `0.1.2`. Do not free it or change it.

- **Errors:** None. This function does not return a status code.


- **Example:**

```c
#include "ricemath_finitefieldscodes.h"
#include <stdio.h>

int main(void) {
    printf("version = %s\n", rm_finitefieldscodes_version());
    return 0;
}
```

Printed result:

```text
version = 0.1.2
```

- **Method:** It returns the package version that was built into the library.

## Errors

Every computation function returns an `int32_t`. Zero means success. A value that is not zero is an error: `code & 255` is the kind, and `code / 256` is the one-based position of the argument at fault (0 means none). So `code / 256 - 1` is the zero-based position, or -1.

| Kind | Constant (`RM_FINITEFIELDSCODES_` and the suffix) | Name | Meaning |
|---:|---|---|---|
| 0 | `OK` | `ok` | Success. |
| 1 | `INVALID_INPUT` | `invalid_input` | An argument breaks a rule of the function. |
| 2 | `BUFFER_TOO_SMALL` | `buffer_too_small` | An output array is too small. |
| 3 | `NO_INVERSE` | `no_inverse` | A number has no inverse. |
| 4 | `NO_VALUE` | `no_value` | The function has no value for these inputs. |
| 5 | `OVERFLOW` | `overflow` | An exact result does not fit its type. |
| 6 | `DECODING_FAILURE` | `decoding_failure` | The word has more damage than the code can repair. |
| 7 | `NULL_POINTER` | `null_pointer` | A required pointer is NULL. |
| 8 | `PANIC` | `panic` | An internal panic. The boundary catches it. |
| 9 | `UNKNOWN_ERROR` | `unknown_error` | A core error that this header does not know. |

Required pointers are checked first, in the order of the C arguments. Check the code before you use an output. Output buffers are not kept on failure.

The last argument of each computation function is `RmFinitefieldscodesErrorDetail *detail`. Pass `NULL` to leave it out. Or pass an object that you own and that is not one of the outputs. The function writes it once, last. A success clears all fields.

| Member | Meaning |
|---|---|
| `int32_t code` | The full return code, with the position. |
| `uint32_t set` | Bits that tell which numbers are present. Test them before you use a number. |
| `uint64_t expected` | The needed integer or buffer length. |
| `uint64_t found` | The integer that was found. |
| `uint64_t index` | The position at fault. |
| `double expected_value`, `double found_value` | Not used by this library. They stay unset. |
| `char field[32]` | The name of the argument at fault. Empty when none. |
| `char reason[128]` | The cause, in words. |

The presence macros are `RM_FINITEFIELDSCODES_DETAIL_EXPECTED` (1), `_FOUND` (2), `_INDEX` (4), `_EXPECTED_VALUE` (8) and `_FOUND_VALUE` (16). Only BUFFER_TOO_SMALL sets a number: `expected`, with the bit `DETAIL_EXPECTED` in `set`. Text arrays end with a zero byte.

The helper `rm_finitefieldscodes_error_kind_name(code)` gives the kind name. Its text is fixed: do not free it. The default build catches an unwinding panic and gives kind 8. An abort cannot be caught.

## Number types

- `uint32_t`, `uint64_t`, `int32_t` and `size_t` are the same widths as the Rust types `u32`, `u64`, `i32` and `usize`.
- A boolean result is 0 or 1.
- An array is a pointer and an element count. A capacity counts elements, not bytes. Even an empty array needs a non-NULL pointer that is aligned.
- You own all memory. Input pointers must be valid for their lengths. Output pointers must point to aligned memory that you can write. Do not let input, output and detail memory overlap. A return code does not report bad memory.
- Polynomials are arrays of coefficients, lowest power first. Each value is below the prime modulus. Trailing zeros are allowed. The highest degree is 64 (65 coefficients).
- A binary word uses bit `i` for position `i`.
- `RmFinitefieldscodesU128` is `hi * 2^64 + lo`. `RmFinitefieldscodesI128` is the same, with a signed `hi`. Use the two halves. A conversion to `double` can lose bits.
- `RmFinitefieldscodesBinaryDecoded` has `codeword`, `message` and `errors`. `RmFinitefieldscodesQrGenerators` has `g1` and `g2`. `RmFinitefieldscodesFactor` has `multiplicity`, `len` and `coeffs[65]`.
- There is no single-precision type. All results are exact whole numbers.
- Calls are thread safe when each thread uses its own output buffers and detail object. The library has no global error state.

## Accuracy

All results are exact whole numbers. There is no rounding, so the largest error is 0. The [validation report](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/validation-report.json) covers 69 functions with 3755 test rows (3359 value rows and 396 error rows) and has 0 failed rows. Each row was compared by equality with a definition or textbook method in Python integers. Most rows were also compared with a second method, such as a brute-force search, and 1663 rows with sympy 1.14.0. These tests show agreement on these cases. They are not a proof for all inputs. Speed is not measured. The C library returns the same bits as the Rust library.

## Prebuilt archives

Prebuilt archives are on the [releases page](https://github.com/ricemath/ricemath-finite-fields-codes/releases).
Each archive holds the C99 header, the shared library, the static library and the licence files.

The archive name is `ricemath-finite-fields-codes-capi-<version>-<target>.tar.gz`.
On Windows, the name ends in `.zip`.

The supported targets are:

- `x86_64-unknown-linux-gnu`
- `aarch64-unknown-linux-gnu`
- `x86_64-apple-darwin`
- `aarch64-apple-darwin`
- `x86_64-pc-windows-msvc`

- `aarch64-pc-windows-msvc`

The archives of two targets also come in builds for a fixed processor level:

| Archive name ends with | Target | Processor | Use |
| --- | --- | --- | --- |
| `<target>` (no level) | all 6 targets | any processor of the target | Normal archive. Recommended. |
| `<target>-x86-64-v3` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | x86-64-v3 (AVX2, BMI2, FMA) | Only if your processor has the level. |
| `<target>-x86-64-v4` | `x86_64-unknown-linux-gnu`, `x86_64-pc-windows-msvc` | x86-64-v4 (AVX-512) | Only if your processor has the level. |

The level builds are made with `-C target-feature=-fma`, so that no fused multiply-add can change a result bit. Each was replayed against the baseline results. If a build machine has no x86-64-v4 processor, the release text says `<target> x86-64-v4: built and not run`.

To see the level of a processor on Linux, run `/lib64/ld-linux-x86-64.so.2 --help`. The list at the end marks each level with `(supported)`.
A program stops on a processor below the level of its archive. When you are not sure, use the normal archive.

Each release has a file `SHA256SUMS.txt`.
Download it into the same folder as the archives.
Then run `sha256sum -c SHA256SUMS.txt`.

## Release notes

Newest first. This is what a C user can see. The [full change log](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md) has all notes.

- Unreleased: the C library is in this repository only. It has no release number of its own. Its version text is the package version, `0.1.2`.
- Rust 0.1.1 (2026-12-08): a small fix release of the crate `ricemath-finite-fields-codes`.
- Rust 0.1.0 (2026-12-08): first release of the crate on crates.io. The C library wraps its functions. They use whole numbers only, with no floating point. Licence: MIT or Apache-2.0, at your option.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-finite-fields-codes/issues).

## Technical notes

Notes for maintainers.

### Build and link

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

### Names and arguments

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
words use bit `i` for coordinate `i`. Follow the [core specs](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/spec/) for each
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

### Codes and error details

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

### Threads

The boundary stores no error state and has no mutable global state. Calls can run
concurrently when each uses its own writable buffers and detail object; immutable
inputs can be shared. There is no last-error function or thread-local diagnostic.
The helper strings have static lifetime.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
