# ricemath-finite-fields-codes, for MATLAB and Octave

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. For example, you can encode 4 data bits as 7 bits. If the receiver gets one of the 7 bits wrong, the library finds which bit is wrong and gives back the right 4 bits. Engineers, students and teachers of coding theory use it. So do people who need exact results and not rounded ones. All results are whole numbers, so they are always exact.

In MATLAB and Octave you call each function as `ricemath.finitefieldscodes.<function>`. One compiled MEX file (a C program that MATLAB and Octave load) does the work.

## Install

The package is in no registry. You build it from a checkout of the repository. Version 0.1.2.

- Supported: Octave 8.0.0 or later on Linux, which the tests cover. MATLAB R2018a or later, built by hand with `mex`.
- You need Rust, Python 3 (for the build only), Octave with `mkoctfile`, and a C compiler.

Build with Octave, from the repository root:

```sh
cargo build --release -p ricemath-finite-fields-codes-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_finitefieldscodes_mex.mex
```

Build with MATLAB: build the same C library, then run this in MATLAB:

```text
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_finite_fields_codes_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_finitefieldscodes_mex');
```

Import line (both MATLAB and Octave):

```text
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

Then call `ricemath.finitefieldscodes.is_prime(17)`. The [Technical notes](#technical-notes) show how to make an Octave package.

Differences between MATLAB and Octave:

- Octave builds the MEX file with `mkoctfile`; MATLAB builds it with `mex`.
- The gate runs only Octave. The MATLAB build is a manual step and is not tested here.
- Octave can install the result as a package with `pkg`; MATLAB cannot.
- Link options differ outside Linux.

## Quick start

This complete program gets five results and then shows one error. It uses `[result, err] = ...`, which returns the error and does not raise it.

```matlab
% EXAMPLE Typical calls through the MATLAB/Octave C gateway.
% Copyright (c) 2026 Kevin J. Rice

fprintf('is_prime(17) = %.12g\n', ricemath.finitefieldscodes.is_prime(17));
fprintf('poly_eval([1,2,3], 2, GF(5)) = %.12g\n', ...
        ricemath.finitefieldscodes.poly_eval(5, [1, 2, 3], 2));
fprintf('hamming_encode(3, 5) = %.12g\n', ...
        ricemath.finitefieldscodes.hamming_encode(3, 5));
fprintf('rm_dimension(1, 3) = %.12g\n', ricemath.finitefieldscodes.rm_dimension(1, 3));
fprintf('griesmer_length(2, 3, 4) = %.12g\n', ...
        ricemath.finitefieldscodes.griesmer_length(2, 3, 4));
[result, err] = ricemath.finitefieldscodes.hamming_encode(0, 0);
fprintf('error: code=%.12g name=%s field=%s reason=%s\n', ...
        err.status, err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
is_prime(17) = 1
poly_eval([1,2,3], 2, GF(5)) = 2
hamming_encode(3, 5) = 45
rm_dimension(1, 3) = 4
griesmer_length(2, 3, 4) = 7
error: code=257 name=invalid_input field=r reason=must be in 2..=6
```

To catch an error with `try`, call the function in the one-output form:

```text
try
    ricemath.finitefieldscodes.hamming_encode(0, 0);
catch failure
    disp(failure.identifier);   % ricemath:finitefieldscodes:invalid_input
end
```

## Functions

The table is the index. Each name links to its section. Polynomial coefficients are lowest degree first. A *field* is a set of numbers with a fixed size; here `field` is its prime modulus.

| C export | MATLAB call (prefix `ricemath.finitefieldscodes.`) | Arguments | Result |
|---|---|---|---|
| `rm_finitefieldscodes_bch_decode` | [`bch_decode(m, prim, t, word)`](#bch_decode) | `m, prim, t, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_bch_dimension` | [`bch_dimension(m, prim, t)`](#bch_dimension) | `m, prim, t` | uint32 array |
| `rm_finitefieldscodes_bch_encode` | [`bch_encode(m, prim, t, message)`](#bch_encode) | `m, prim, t, message` | uint64 array |
| `rm_finitefieldscodes_bch_generator` | [`bch_generator(m, prim, t)`](#bch_generator) | `m, prim, t` | uint64 array |
| `rm_finitefieldscodes_bch_syndromes` | [`bch_syndromes(m, prim, t, word)`](#bch_syndromes) | `m, prim, t, word` | uint32 column |
| `rm_finitefieldscodes_convolve_cyclic_mod` | [`convolve_cyclic_mod(field, a, b)`](#convolve_cyclic_mod) | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_convolve_mod` | [`convolve_mod(field, a, b)`](#convolve_mod) | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_count_irreducible` | [`count_irreducible(field, m)`](#count_irreducible) | `field, m` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_count_primitive` | [`count_primitive(field, m)`](#count_primitive) | `field, m` | uint64 array |
| `rm_finitefieldscodes_cyclic_encode` | [`cyclic_encode(n, g, message)`](#cyclic_encode) | `n, g, message` | uint64 array |
| `rm_finitefieldscodes_distinct_degree_factorization` | [`distinct_degree_factorization(field, f)`](#distinct_degree_factorization) | `field, f` | Factor column |
| `rm_finitefieldscodes_equal_degree_factorization` | [`equal_degree_factorization(field, f, d)`](#equal_degree_factorization) | `field, f, d` | Factor column |
| `rm_finitefieldscodes_extended_hamming_decode` | [`extended_hamming_decode(r, word)`](#extended_hamming_decode) | `r, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_extended_hamming_encode` | [`extended_hamming_encode(r, message)`](#extended_hamming_encode) | `r, message` | uint64 array |
| `rm_finitefieldscodes_factor` | [`factor(field, f)`](#factor) | `field, f` | Factor column |
| `rm_finitefieldscodes_first_irreducible` | [`first_irreducible(field, m)`](#first_irreducible) | `field, m` | uint32 column |
| `rm_finitefieldscodes_first_primitive` | [`first_primitive(field, m)`](#first_primitive) | `field, m` | uint32 column |
| `rm_finitefieldscodes_gilbert_varshamov_bound` | [`gilbert_varshamov_bound(q, n, d)`](#gilbert_varshamov_bound) | `q, n, d` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_griesmer_length` | [`griesmer_length(q, k, d)`](#griesmer_length) | `q, k, d` | uint64 array |
| `rm_finitefieldscodes_hamming_bound` | [`hamming_bound(q, n, d)`](#hamming_bound) | `q, n, d` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_hamming_decode` | [`hamming_decode(r, word)`](#hamming_decode) | `r, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_hamming_encode` | [`hamming_encode(r, message)`](#hamming_encode) | `r, message` | uint64 array |
| `rm_finitefieldscodes_hamming_syndrome` | [`hamming_syndrome(r, word)`](#hamming_syndrome) | `r, word` | uint32 array |
| `rm_finitefieldscodes_intt` | [`intt(field, data, root)`](#intt) | `field, data, root` | uint32 column |
| `rm_finitefieldscodes_is_irreducible` | [`is_irreducible(field, f)`](#is_irreducible) | `field, f` | int32 array |
| `rm_finitefieldscodes_is_prime` | [`is_prime(n)`](#is_prime) | `n` | uint32 array |
| `rm_finitefieldscodes_is_primitive` | [`is_primitive(field, f)`](#is_primitive) | `field, f` | int32 array |
| `rm_finitefieldscodes_krawtchouk` | [`krawtchouk(q, n, j, x)`](#krawtchouk) | `q, n, j, x` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_macwilliams` | [`macwilliams(q, n, k, a)`](#macwilliams) | `q, n, k, a` | uint64 column |
| `rm_finitefieldscodes_order_of_x` | [`order_of_x(field, f)`](#order_of_x) | `field, f` | uint64 array |
| `rm_finitefieldscodes_plotkin_bound` | [`plotkin_bound(n, d)`](#plotkin_bound) | `n, d` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_ntt_root` | [`ntt_root(field, n)`](#ntt_root) | `field, n` | uint32 scalar |
| `rm_finitefieldscodes_ntt` | [`ntt(field, data, root)`](#ntt) | `field, data, root` | uint32 column |
| `rm_finitefieldscodes_poly_add` | [`poly_add(field, a, b)`](#poly_add) | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_poly_degree` | [`poly_degree(a)`](#poly_degree) | `a` | struct: `out`, `found` |
| `rm_finitefieldscodes_poly_derivative` | [`poly_derivative(field, a)`](#poly_derivative) | `field, a` | uint32 column |
| `rm_finitefieldscodes_poly_div_rem` | [`poly_div_rem(field, a, b)`](#poly_div_rem) | `field, a, b` | struct: `q`, `r` |
| `rm_finitefieldscodes_poly_eval` | [`poly_eval(field, a, x)`](#poly_eval) | `field, a, x` | uint32 array |
| `rm_finitefieldscodes_poly_gcd` | [`poly_gcd(field, a, b)`](#poly_gcd) | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_poly_monic` | [`poly_monic(field, a)`](#poly_monic) | `field, a` | uint32 column |
| `rm_finitefieldscodes_poly_mul` | [`poly_mul(field, a, b)`](#poly_mul) | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_poly_mul_mod` | [`poly_mul_mod(field, a, b, m)`](#poly_mul_mod) | `field, a, b, m` | uint32 column |
| `rm_finitefieldscodes_poly_pow_mod` | [`poly_pow_mod(field, a, e, m)`](#poly_pow_mod) | `field, a, e, m` | uint32 column |
| `rm_finitefieldscodes_poly_rem` | [`poly_rem(field, a, b)`](#poly_rem) | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_poly_scale` | [`poly_scale(field, a, c)`](#poly_scale) | `field, a, c` | uint32 column |
| `rm_finitefieldscodes_poly_sub` | [`poly_sub(field, a, b)`](#poly_sub) | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_qr_generators` | [`qr_generators(n)`](#qr_generators) | `n` | struct: `g1`, `g2` |
| `rm_finitefieldscodes_rm1_decode_ml` | [`rm1_decode_ml(m, word)`](#rm1_decode_ml) | `m, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_rm1_decode_soft` | [`rm1_decode_soft(m, soft)`](#rm1_decode_soft) | `m, soft` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_rm_decode` | [`rm_decode(r, m, word)`](#rm_decode) | `r, m, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_rm_dimension` | [`rm_dimension(r, m)`](#rm_dimension) | `r, m` | uint32 array |
| `rm_finitefieldscodes_rm_encode` | [`rm_encode(r, m, message)`](#rm_encode) | `r, m, message` | uint64 array |
| `rm_finitefieldscodes_rm_generator` | [`rm_generator(r, m)`](#rm_generator) | `r, m` | uint64 column |
| `rm_finitefieldscodes_rs_decode` | [`rs_decode(field, n, k, alpha, word)`](#rs_decode) | `field, n, k, alpha, word` | struct: `out`, `errors` |
| `rm_finitefieldscodes_rs_decode_erasures` | [`rs_decode_erasures(field, n, k, alpha, word, erasures)`](#rs_decode_erasures) | `field, n, k, alpha, word, erasures` | struct: `out`, `errors` |
| `rm_finitefieldscodes_rs_encode` | [`rs_encode(field, n, k, alpha, message)`](#rs_encode) | `field, n, k, alpha, message` | uint32 column |
| `rm_finitefieldscodes_rs_generator` | [`rs_generator(field, n, k, alpha)`](#rs_generator) | `field, n, k, alpha` | uint32 column |
| `rm_finitefieldscodes_rs_syndromes` | [`rs_syndromes(field, n, k, alpha, word)`](#rs_syndromes) | `field, n, k, alpha, word` | uint32 column |
| `rm_finitefieldscodes_singleton_bound` | [`singleton_bound(q, n, d)`](#singleton_bound) | `q, n, d` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_sphere_volume` | [`sphere_volume(q, n, r)`](#sphere_volume) | `q, n, r` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_squarefree_factorization` | [`squarefree_factorization(field, f)`](#squarefree_factorization) | `field, f` | Factor column |
| `rm_finitefieldscodes_version` | [`version()`](#version) | `none` | character vector |
| `rm_finitefieldscodes_weight_distribution` | [`weight_distribution(field, n, k, generator)`](#weight_distribution) | `field, n, k, generator` | uint64 column |

Not in this language: `Fp::new`, `Fp::modulus`, `Fp::reduce`, `Fp::add`, `Fp::sub`, `Fp::neg`, `Fp::mul`, `Fp::pow`, `Fp::inv`, `Fp::div`, `Fp::order`, `Fp::primitive_root`, `ExtField::new`, `ExtField::add`, `ExtField::sub`, `ExtField::mul`, `ExtField::inv`, `ExtField::pow`, `ExtField::frobenius`, `ExtField::trace`, `ExtField::norm`, `ExtField::min_poly`, `ExtField::order`

Reed-Solomon over GF(2^m) is in MATLAB and Octave. The field is given by the two arguments `m` and `polynomial`. Symbols are whole numbers below 2^m. The functions return uint16 values (bytes versions: the word and the codeword are bytes, the syndromes are uint16). An input that is not valid gives the error `ricemath:finitefieldscodes:invalid_input`; a word that has too many errors gives `ricemath:finitefieldscodes:decoding_failure`; the inverse of zero is an error. With two output arguments, the second one holds the diagnostic, as for the other functions. The test `matlab/tests/test_gf2m_rs2m.m` replays `tests/data/rs_gf2m.tsv`.

| C function | MATLAB and Octave call | Result |
|---|---|---|
| `rm_finitefieldscodes_gf2m_add` | `gf2m_add(m, polynomial, a, b)` | uint16 array: the sum |
| `rm_finitefieldscodes_gf2m_mul` | `gf2m_mul(m, polynomial, a, b)` | uint16 array: the product |
| `rm_finitefieldscodes_gf2m_pow` | `gf2m_pow(m, polynomial, a, e)` | uint16 array: `a^e` |
| `rm_finitefieldscodes_gf2m_inv` | `gf2m_inv(m, polynomial, a)` | uint16 array: the inverse |
| `rm_finitefieldscodes_gf2m_fill_tables` | `gf2m_fill_tables(m, polynomial)` | struct: `exp`, `log` (uint16 columns) |
| `rm_finitefieldscodes_gf2m_mul_tables` | `gf2m_mul_tables(m, polynomial, exp, log, a, b)` | uint16: the product by the tables |
| `rm_finitefieldscodes_rs2m_generator` | `rs2m_generator(m, polynomial, parity, first_root)` | uint16 column: the generator, lowest power first |
| `rm_finitefieldscodes_rs2m_encode` | `rs2m_encode(m, polynomial, n, k, first_root, message)` | uint16 column: the codeword, parity first |
| `rm_finitefieldscodes_rs2m_syndromes` | `rs2m_syndromes(m, polynomial, n, k, first_root, word)` | uint16 column: the `n - k` syndromes |
| `rm_finitefieldscodes_rs2m_decode` | `rs2m_decode(m, polynomial, n, k, first_root, word, erasures)` | struct: `out`, `errors` |
| `rm_finitefieldscodes_rs2m_encode_bytes` | `rs2m_encode_bytes(m, polynomial, n, k, first_root, message)` | uint8 column: the codeword |
| `rm_finitefieldscodes_rs2m_syndromes_bytes` | `rs2m_syndromes_bytes(m, polynomial, n, k, first_root, word)` | uint16 column: the syndromes |
| `rm_finitefieldscodes_rs2m_decode_bytes` | `rs2m_decode_bytes(m, polynomial, n, k, first_root, word, erasures)` | struct: `out` (uint8), `errors` |

These functions work on single numbers in one prime or extension field. MATLAB and Octave give the array and polynomial functions instead.

There is no single-precision form: all results are exact whole numbers.

### `bch_decode`

- **In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

- **Call:** `ricemath.finitefieldscodes.bch_decode(m, prim, t, word)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.bch_decode(m, prim, t, word)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | numeric scalar or array (broadcast) | none | from 2 to 6 | as in the meaning |
  | `prim` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `t` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `word` | uint64 scalar (bit pattern) | bits | a number below `2^n` | as in the meaning |

- **Result:** Type: struct: `codeword`, `message`, `errors`. The message, the repaired codeword and the number of repaired bits.
  - `codeword`: uint64: the repaired codeword as a bit pattern
  - `message`: uint64: the message as a bit pattern
  - `errors`: the number of repaired places (uint32 for binary codes, uint64 for Reed-Solomon)
- **Errors:** It fails when: The code is not valid, the word is too large, or there are more than `t` wrong bits. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It finds the error positions from the syndromes and flips those bits.

### `bch_dimension`

- **In plain words:** Tells you how many message bits one word of a BCH code holds.

- **Call:** `ricemath.finitefieldscodes.bch_dimension(m, prim, t)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.bch_dimension(m, prim, t)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | numeric scalar or array (broadcast) | none | from 2 to 6 | as in the meaning |
  | `prim` | numeric scalar or array (broadcast) | none | a primitive polynomial of degree `m` | as in the meaning |
  | `t` | numeric scalar or array (broadcast) | none | the number of errors to repair | as in the meaning |

- **Result:** Type: uint32 array. The number of message bits, `n` minus the degree of the generator.
- **Errors:** It fails when: The code is not valid, as for the generator. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It subtracts the generator degree from `n`.

### `bch_encode`

- **In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

- **Call:** `ricemath.finitefieldscodes.bch_encode(m, prim, t, message)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.bch_encode(m, prim, t, message)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | numeric scalar or array (broadcast) | none | from 2 to 6 | as in the meaning |
  | `prim` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `t` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `message` | uint64 scalar (bit pattern) | bits | a number below `2^k`, where `k` is the dimension | as in the meaning |

- **Result:** Type: uint64 array. A codeword of `n` bits.
- **Errors:** It fails when: The code is not valid, or the message is too large. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It shifts the message, divides by the generator and appends the remainder.

### `bch_generator`

- **In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

- **Call:** `ricemath.finitefieldscodes.bch_generator(m, prim, t)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.bch_generator(m, prim, t)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | numeric scalar or array (broadcast) | none | from 2 to 6 | as in the meaning |
  | `prim` | numeric scalar or array (broadcast) | none | a primitive polynomial of degree `m`, written as bits | as in the meaning |
  | `t` | numeric scalar or array (broadcast) | none | the number of bit errors to repair | as in the meaning |

- **Result:** Type: uint64 array. The generator polynomial, written as bits.
- **Errors:** It fails when: `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### `bch_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

- **Call:** `ricemath.finitefieldscodes.bch_syndromes(m, prim, t, word)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.bch_syndromes(m, prim, t, word)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | numeric scalar or array (broadcast) | none | from 2 to 6 | as in the meaning |
  | `prim` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `t` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `word` | uint64 scalar (bit pattern) | bits | a number below `2^n` | as in the meaning |

- **Result:** Type: uint32 column. The values.
- **Errors:** It fails when: The code is not valid, the word is too large. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It puts the powers of the root into the word polynomial.

### `convolve_cyclic_mod`

- **In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

- **Call:** `ricemath.finitefieldscodes.convolve_cyclic_mod(field, a, b)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.convolve_cyclic_mod(field, a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | first list of values | values below `p`; the count is a power of two |
  | `b` | numeric row or column vector | field elements | second list of values | values below `p`; same count as `a` |

- **Result:** Type: uint32 column. The cyclic convolution, with the same count as `a`.
- **Errors:** It fails when: An input is not valid, the modulus is not prime, a value is not below the modulus, or the length is not allowed. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses the transform and the inverse transform with exact whole-number arithmetic.


### `convolve_mod`

- **In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

- **Call:** `ricemath.finitefieldscodes.convolve_mod(field, a, b)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.convolve_mod(field, a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | first list of coefficients | values below `p` |
  | `b` | numeric row or column vector | field elements | second list of coefficients | values below `p` |

- **Result:** Type: uint32 column. The coefficients of the product.
- **Errors:** It fails when: An input is not valid, the modulus is not prime, a value is not below the modulus, the length is not allowed, or the root does not have order equal to the length. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses the transform and the inverse transform with exact whole-number arithmetic.


### `count_irreducible`

- **What it does:** Counts the irreducible polynomials of a given degree over a field.
- **Call:** `ricemath.finitefieldscodes.count_irreducible(field, m)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.count_irreducible(field, m)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | see Errors |
  | `m` | numeric scalar or array (broadcast) | none | the degree, a positive whole number | see Errors |

- **Result:** Type: struct: `lo`, `hi`. The count as `hi * 2^64 + lo`.
  - `lo`: uint64: the low 64 bits of the number
  - `hi`: uint64: the high 64 bits of the number (int64 for `krawtchouk`)
- **Errors:** It fails when: An input is outside its range. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It returns the count as two 64-bit halves.

### `count_primitive`

- **What it does:** Counts the primitive polynomials of a given degree over a field.
- **Call:** `ricemath.finitefieldscodes.count_primitive(field, m)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.count_primitive(field, m)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | see Errors |
  | `m` | numeric scalar or array (broadcast) | none | the degree, a positive whole number | see Errors |

- **Result:** Type: uint64 array. The count.
- **Errors:** It fails when: An input is outside its range. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It returns the count as a 64-bit number.

### `cyclic_encode`

- **What it does:** Turns a message into a codeword of a binary cyclic code that has a given generator polynomial.
- **Call:** `ricemath.finitefieldscodes.cyclic_encode(n, g, message)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.cyclic_encode(n, g, message)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | numeric scalar or array (broadcast) | none | the code length in bits | see Errors |
  | `g` | uint64 scalar (bit pattern) | bits | the generator polynomial as a bit pattern | see Errors |
  | `message` | uint64 scalar (bit pattern) | bits | the message as a bit pattern | see Errors |

- **Result:** Type: uint64 array. The codeword as a bit pattern.
- **Errors:** It fails when: An input is outside its range. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It multiplies the message polynomial by the generator.

### `distinct_degree_factorization`

- **In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

- **Call:** `ricemath.finitefieldscodes.distinct_degree_factorization(field, f)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.distinct_degree_factorization(field, f)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `f` | numeric row or column vector | field elements | a non-zero polynomial without a repeated factor | as in the meaning |

- **Result:** Type: Factor column. The number of entries.
- **Errors:** It fails when: `f` has a repeated factor, an input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

### `equal_degree_factorization`

- **In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

- **Call:** `ricemath.finitefieldscodes.equal_degree_factorization(field, f, d)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.equal_degree_factorization(field, f, d)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `f` | numeric row or column vector | field elements | a non-constant polynomial without a repeated factor | as in the meaning |
  | `d` | numeric scalar or array (broadcast) | none | the degree of each factor, which divides the degree of `f` | as in the meaning |

- **Result:** Type: Factor column. The number of factors.
- **Errors:** It fails when: `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

### `extended_hamming_decode`

- **In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

- **Call:** `ricemath.finitefieldscodes.extended_hamming_decode(r, word)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.extended_hamming_decode(r, word)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | numeric scalar or array (broadcast) | none | from 2 to 6 | as in the meaning |
  | `word` | uint64 scalar (bit pattern) | bits | a number with `2^r` bits | as in the meaning |

- **Result:** Type: struct: `codeword`, `message`, `errors`. The message, the repaired codeword and the number of repaired bits.
  - `codeword`: uint64: the repaired codeword as a bit pattern
  - `message`: uint64: the message as a bit pattern
  - `errors`: the number of repaired places (uint32 for binary codes, uint64 for Reed-Solomon)
- **Errors:** It fails when: `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure). The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It compares the syndrome with the overall parity.

### `extended_hamming_encode`

- **In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

- **Call:** `ricemath.finitefieldscodes.extended_hamming_encode(r, message)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.extended_hamming_encode(r, message)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | numeric scalar or array (broadcast) | none | from 2 to 6 | as in the meaning |
  | `message` | uint64 scalar (bit pattern) | bits | a number with `2^r - r - 1` bits | as in the meaning |

- **Result:** Type: uint64 array. A codeword of `2^r` bits.
- **Errors:** It fails when: `r` is outside 2 to 6, or `message` has too many bits. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It encodes with Hamming and adds an overall parity bit.

### `factor`

- **In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

- **Call:** `ricemath.finitefieldscodes.factor(field, f)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.factor(field, f)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `f` | numeric row or column vector | field elements | a non-zero polynomial of degree at most 64 | as in the meaning |

- **Result:** Type: Factor column. The number of entries.
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

### `first_irreducible`

- **In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

- **Call:** `ricemath.finitefieldscodes.first_irreducible(field, m)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.first_irreducible(field, m)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `m` | numeric scalar or array (broadcast) | none | the degree, from 1 to 64 | as in the meaning |

- **Result:** Type: uint32 column. The length of the polynomial.
- **Errors:** It fails when: `m` is outside 1 to 64. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It tries monic polynomials in order and tests each one.

### `first_primitive`

- **In plain words:** Finds the first primitive polynomial of a given degree.

- **Call:** `ricemath.finitefieldscodes.first_primitive(field, m)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.first_primitive(field, m)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `m` | numeric scalar or array (broadcast) | none | the degree, from 1 to 64 | as in the meaning |

- **Result:** Type: uint32 column. The length of the polynomial.
- **Errors:** It fails when: `m` is outside 1 to 64. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It tries monic polynomials in order and tests each one.

### `gilbert_varshamov_bound`

- **In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

- **Call:** `ricemath.finitefieldscodes.gilbert_varshamov_bound(q, n, d)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.gilbert_varshamov_bound(q, n, d)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | numeric scalar or array (broadcast) | none | at least 2 | as in the meaning |
  | `n` | numeric scalar or array (broadcast) | none | at least 1 | as in the meaning |
  | `d` | numeric scalar or array (broadcast) | none | from 1 to `n` | as in the meaning |

- **Result:** Type: struct: `lo`, `hi`. A whole number.
  - `lo`: uint64: the low 64 bits of the number
  - `hi`: uint64: the high 64 bits of the number (int64 for `krawtchouk`)
- **Errors:** It fails when: An input is outside its range, or the result is too large. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### `griesmer_length`

- **In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

- **Call:** `ricemath.finitefieldscodes.griesmer_length(q, k, d)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.griesmer_length(q, k, d)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | numeric scalar or array (broadcast) | none | at least 2 | as in the meaning |
  | `k` | numeric scalar or array (broadcast) | none | at least 1 | as in the meaning |
  | `d` | numeric scalar or array (broadcast) | none | at least 1 | as in the meaning |

- **Result:** Type: uint64 array. The least length.
- **Errors:** It fails when: An input is outside its range, or the result is too large. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Example:**

```octave
fprintf('griesmer_length(2, 3, 4) = %.12g\n', ...
        ricemath.finitefieldscodes.griesmer_length(2, 3, 4));
```

Printed result:

```text
griesmer_length(2, 3, 4) = 7
```

- **Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

### `hamming_bound`

- **In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

- **Call:** `ricemath.finitefieldscodes.hamming_bound(q, n, d)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.hamming_bound(q, n, d)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | numeric scalar or array (broadcast) | none | at least 2 | as in the meaning |
  | `n` | numeric scalar or array (broadcast) | none | at least 1 | as in the meaning |
  | `d` | numeric scalar or array (broadcast) | none | from 1 to `n` | as in the meaning |

- **Result:** Type: struct: `lo`, `hi`. The largest number of codewords.
  - `lo`: uint64: the low 64 bits of the number
  - `hi`: uint64: the high 64 bits of the number (int64 for `krawtchouk`)
- **Errors:** It fails when: An input is outside its range, or the result is too large. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### `hamming_decode`

- **In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

- **Call:** `ricemath.finitefieldscodes.hamming_decode(r, word)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.hamming_decode(r, word)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | numeric scalar or array (broadcast) | none | from 2 to 6 | as in the meaning |
  | `word` | uint64 scalar (bit pattern) | bits | a number with `2^r - 1` bits | as in the meaning |

- **Result:** Type: struct: `codeword`, `message`, `errors`. The message, the repaired codeword and the number of repaired bits.
  - `codeword`: uint64: the repaired codeword as a bit pattern
  - `message`: uint64: the message as a bit pattern
  - `errors`: the number of repaired places (uint32 for binary codes, uint64 for Reed-Solomon)
- **Errors:** It fails when: `r` is outside 2 to 6, or `word` has too many bits. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It computes the syndrome and flips the bit that it points to.

### `hamming_encode`

- **In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

- **Call:** `ricemath.finitefieldscodes.hamming_encode(r, message)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.hamming_encode(r, message)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | numeric scalar or array (broadcast) | none | the number of check bits, from 2 to 6 | as in the meaning |
  | `message` | uint64 scalar (bit pattern) | bits | a number with `2^r - r - 1` bits | as in the meaning |

- **Result:** Type: uint64 array. A codeword of `2^r - 1` bits.
- **Errors:** It fails when: `r` is outside 2 to 6, or `message` has too many bits. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Example:**

```octave
fprintf('hamming_encode(3, 5) = %.12g\n', ...
        ricemath.finitefieldscodes.hamming_encode(3, 5));
```

Printed result:

```text
hamming_encode(3, 5) = 45
```

- **Method:** It places the data bits and sets each check bit to the parity of its group.

### `hamming_syndrome`

- **In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

- **Call:** `ricemath.finitefieldscodes.hamming_syndrome(r, word)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.hamming_syndrome(r, word)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | numeric scalar or array (broadcast) | none | from 2 to 6 | as in the meaning |
  | `word` | uint64 scalar (bit pattern) | bits | a number with `2^r - 1` bits | as in the meaning |

- **Result:** Type: uint32 array. A number from 0 to `2^r - 1`.
- **Errors:** It fails when: `r` is outside 2 to 6, or `word` has too many bits. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It adds, with exclusive or, the positions of all bits that are set.

### `intt`

- **In plain words:** Undoes the forward transform and gives back the original list.

- **Call:** `ricemath.finitefieldscodes.intt(field, data, root)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.intt(field, data, root)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `data` | numeric row or column vector | field elements | the values | values below `p`; the count is a power of two |
  | `root` | numeric scalar | field element | root of unity whose order is the length | below `p` |

- **Result:** Type: uint32 column. The original values.
- **Errors:** It fails when: An input is not valid, the modulus is not prime, a value is not below the modulus, the length is not allowed, or the root does not have order equal to the length. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It runs the transform with the inverse root and divides by the length, modulo the prime.


### `is_irreducible`

- **In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

- **Call:** `ricemath.finitefieldscodes.is_irreducible(field, f)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.is_irreducible(field, f)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `f` | numeric row or column vector | field elements | a list of coefficients below `p`, with degree from 1 to 64 | as in the meaning |

- **Result:** Type: int32 array. True or false.
- **Errors:** It fails when: The degree of `f` is below 1, or a coefficient is not below `p`. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses the test of Rabin with powers of `x`.

### `is_prime`

- **In plain words:** Tells you if a number is a prime. You need it before you make a field.

- **Call:** `ricemath.finitefieldscodes.is_prime(n)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.is_prime(n)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | numeric scalar or array (broadcast) | none | a whole number from 0 to 4294967295 | as in the meaning |

- **Result:** Type: uint32 array. True when `n` is a prime, and false if not.
- **Errors:** The C library gives no error. A wrong argument class or size still raises `ricemath:finitefieldscodes:invalid_input`. Correct the argument.
- **Example:**

```octave
fprintf('is_prime(17) = %.12g\n', ricemath.finitefieldscodes.is_prime(17));
```

Printed result:

```text
is_prime(17) = 1
```

- **Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

### `is_primitive`

- **In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

- **Call:** `ricemath.finitefieldscodes.is_primitive(field, f)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.is_primitive(field, f)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `f` | numeric row or column vector | field elements | a list of coefficients below `p`, with degree `m` from 1 to 64 | as in the meaning |

- **Result:** Type: int32 array. True or false.
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### `krawtchouk`

- **In plain words:** Computes a number that you need to move between a code and its dual code.

- **Call:** `ricemath.finitefieldscodes.krawtchouk(q, n, j, x)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.krawtchouk(q, n, j, x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | numeric scalar or array (broadcast) | none | at least 2 | as in the meaning |
  | `n` | numeric scalar or array (broadcast) | none | from 0 to 64 | as in the meaning |
  | `j` | numeric scalar or array (broadcast) | none | from 0 to `n` | as in the meaning |
  | `x` | numeric scalar or array (broadcast) | none | from 0 to `n` | as in the meaning |

- **Result:** Type: struct: `lo`, `hi`. A whole number, which can be negative.
  - `lo`: uint64: the low 64 bits of the number
  - `hi`: uint64: the high 64 bits of the number (int64 for `krawtchouk`)
- **Errors:** It fails when: An input is outside its range, or the result is too large. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It sums products of binomial numbers with signs.

### `macwilliams`

- **In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

- **Call:** `ricemath.finitefieldscodes.macwilliams(q, n, k, a)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.macwilliams(q, n, k, a)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | numeric scalar or array (broadcast) | none | at least 2 | as in the meaning |
  | `n` | numeric scalar or array (broadcast) | none | from 0 to 64 | as in the meaning |
  | `k` | numeric scalar or array (broadcast) | none | the dimension | as in the meaning |
  | `a` | numeric row or column vector | count | the counts of the code, `n + 1` places | as in the meaning |

- **Result:** Type: uint64 column. The counts of the dual code.
- **Errors:** It fails when: An input is outside its range, `a` is not a valid count list. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It applies the MacWilliams transform with Krawtchouk numbers.

### `order_of_x`

- **In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

- **Call:** `ricemath.finitefieldscodes.order_of_x(field, f)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.order_of_x(field, f)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `f` | numeric row or column vector | field elements | a polynomial with a non-zero constant coefficient | as in the meaning |

- **Result:** Type: uint64 array. A whole number.
- **Errors:** It fails when: An input is not valid, or `x` has no order modulo `f`. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It finds the order from the prime factors of the size of the group.

### `plotkin_bound`

- **In plain words:** Tells you the most codewords of a binary code when the distance is large.

- **Call:** `ricemath.finitefieldscodes.plotkin_bound(n, d)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.plotkin_bound(n, d)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | numeric scalar or array (broadcast) | none | at least 1 | as in the meaning |
  | `d` | numeric scalar or array (broadcast) | none | from 1 to `n` | as in the meaning |

- **Result:** Type: struct: `lo`, `hi`. The largest number of codewords.
  - `lo`: uint64: the low 64 bits of the number
  - `hi`: uint64: the high 64 bits of the number (int64 for `krawtchouk`)
- **Errors:** It fails when: An input is outside its range, or the bound does not hold for these values. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses the Plotkin formula for `2d > n`.

### `ntt_root`

- **In plain words:** Finds a number that you can use as the root for a transform of a given length.

- **Call:** `ricemath.finitefieldscodes.ntt_root(field, n)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.ntt_root(field, n)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `n` | numeric scalar | count | the order of the root | a power of two that divides `p - 1` |

- **Result:** Type: uint32 scalar. A field element of order `n`.
- **Errors:** It fails when: An input is not valid, the modulus is not prime, or no root of that order exists. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It raises a primitive root of the field to the power `(p - 1) / n`, modulo the prime.


### `ntt`

- **In plain words:** Turns a list of numbers into its transform, in place.

- **Call:** `ricemath.finitefieldscodes.ntt(field, data, root)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.ntt(field, data, root)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `data` | numeric row or column vector | field elements | the values | values below `p`; the count is a power of two |
  | `root` | numeric scalar | field element | root of unity whose order is the length | below `p` |

- **Result:** Type: uint32 column. The transformed values.
- **Errors:** It fails when: An input is not valid, the modulus is not prime, a value is not below the modulus, the length is not allowed, or the root does not have order equal to the length. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It computes the sum of each value times a power of the root, modulo the prime.


### `poly_add`

- **In plain words:** Adds two polynomials.

- **Call:** `ricemath.finitefieldscodes.poly_add(field, a, b)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_add(field, a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | and `b`, lists of coefficients below `p` | as in the meaning |
  | `b` | numeric row or column vector | field elements | see the plain words above | see Errors |

- **Result:** Type: uint32 column. The length of the answer.
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It adds the coefficients one by one.

### `poly_degree`

- **In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

- **Call:** `ricemath.finitefieldscodes.poly_degree(a)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_degree(a)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | numeric row or column vector | field elements | a list of coefficients | as in the meaning |

- **Result:** Type: struct: `out`, `found`. The degree, or nothing for the zero polynomial.
  - `out`: the main result (uint64 for `poly_degree`, uint32 column for Reed-Solomon)
  - `found`: int32: 0 for the zero polynomial, 1 otherwise
- **Errors:** The C library gives no error. A wrong argument class or size still raises `ricemath:finitefieldscodes:invalid_input`. Correct the argument.
- **Method:** It finds the last coefficient that is not zero.

### `poly_derivative`

- **In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

- **Call:** `ricemath.finitefieldscodes.poly_derivative(field, a)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_derivative(field, a)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | a list of coefficients below `p` | as in the meaning |

- **Result:** Type: uint32 column. The length of the answer.
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It multiplies each coefficient by its power and lowers the power by 1.

### `poly_div_rem`

- **In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

- **Call:** `ricemath.finitefieldscodes.poly_div_rem(field, a, b)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_div_rem(field, a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | the polynomial to divide | as in the meaning |
  | `b` | numeric row or column vector | field elements | the divisor, not zero | as in the meaning |

- **Result:** Type: struct: `q`, `r`. The lengths of the quotient and of the remainder.
  - `q`: uint32 column: the quotient polynomial
  - `r`: uint32 column: the remainder polynomial
- **Errors:** It fails when: `b` is the zero polynomial, an input is not valid, or an output list is too short. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses polynomial long division.

### `poly_eval`

- **In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

- **Call:** `ricemath.finitefieldscodes.poly_eval(field, a, x)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_eval(field, a, x)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | a list of coefficients below `p` | as in the meaning |
  | `x` | numeric scalar or array (broadcast) | field elements | a number below `p` | as in the meaning |

- **Result:** Type: uint32 array. A number from 0 to `p` - 1.
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Example:**

```octave
fprintf('poly_eval([1,2,3], 2, GF(5)) = %.12g\n', ...
        ricemath.finitefieldscodes.poly_eval(5, [1, 2, 3], 2));
```

Printed result:

```text
poly_eval([1,2,3], 2, GF(5)) = 2
```

- **Method:** It uses Horner's rule.

### `poly_gcd`

- **In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

- **Call:** `ricemath.finitefieldscodes.poly_gcd(field, a, b)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_gcd(field, a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | and `b`, lists of coefficients below `p` | as in the meaning |
  | `b` | numeric row or column vector | field elements | see the plain words above | see Errors |

- **Result:** Type: uint32 column. The length of the answer (a monic polynomial).
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses the Euclidean algorithm.

### `poly_monic`

- **In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

- **Call:** `ricemath.finitefieldscodes.poly_monic(field, a)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_monic(field, a)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | a list of coefficients below `p` | as in the meaning |

- **Result:** Type: uint32 column. The length of the answer.
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It multiplies by the inverse of the highest coefficient.

### `poly_mul`

- **In plain words:** Multiplies two polynomials.

- **Call:** `ricemath.finitefieldscodes.poly_mul(field, a, b)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_mul(field, a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | and `b`, lists of coefficients below `p` | as in the meaning |
  | `b` | numeric row or column vector | field elements | see the plain words above | see Errors |

- **Result:** Type: uint32 column. The length of the answer.
- **Errors:** It fails when: An input is not valid, the answer has a degree above 64. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses the school method, with a sum for each power.

### `poly_mul_mod`

- **In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

- **Call:** `ricemath.finitefieldscodes.poly_mul_mod(field, a, b, m)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_mul_mod(field, a, b, m)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | and `b`, lists of coefficients below `p` | as in the meaning |
  | `b` | numeric row or column vector | field elements | see the plain words above | see Errors |
  | `m` | numeric row or column vector | field elements | the modulus polynomial, not zero | as in the meaning |

- **Result:** Type: uint32 column. The length of the answer.
- **Errors:** It fails when: `m` is the zero polynomial, an input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It multiplies and then takes the remainder.

### `poly_pow_mod`

- **In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

- **Call:** `ricemath.finitefieldscodes.poly_pow_mod(field, a, e, m)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_pow_mod(field, a, e, m)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | a list of coefficients below `p` | as in the meaning |
  | `e` | numeric scalar (uint64 for full width) | none | the power, from 0 to 2^64 - 1 | as in the meaning |
  | `m` | numeric row or column vector | field elements | the modulus polynomial, not zero | as in the meaning |

- **Result:** Type: uint32 column. The length of the answer.
- **Errors:** It fails when: `m` is the zero polynomial, an input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses repeated squaring with a remainder at each step.

### `poly_rem`

- **In plain words:** Gives the remainder when you divide one polynomial by another.

- **Call:** `ricemath.finitefieldscodes.poly_rem(field, a, b)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_rem(field, a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | the polynomial to divide | as in the meaning |
  | `b` | numeric row or column vector | field elements | the divisor, not zero | as in the meaning |

- **Result:** Type: uint32 column. The length of the remainder.
- **Errors:** It fails when: `b` is the zero polynomial, an input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It does long division and keeps the remainder.

### `poly_scale`

- **In plain words:** Multiplies each coefficient of a polynomial by one number.

- **Call:** `ricemath.finitefieldscodes.poly_scale(field, a, c)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_scale(field, a, c)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | a list of coefficients below `p` | as in the meaning |
  | `c` | numeric scalar or array (broadcast) | field elements | a number below `p` | as in the meaning |

- **Result:** Type: uint32 column. The length of the answer.
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It multiplies each coefficient by `c`.

### `poly_sub`

- **In plain words:** Subtracts one polynomial from another.

- **Call:** `ricemath.finitefieldscodes.poly_sub(field, a, b)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.poly_sub(field, a, b)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `a` | numeric row or column vector | field elements | and `b`, lists of coefficients below `p` | as in the meaning |
  | `b` | numeric row or column vector | field elements | see the plain words above | see Errors |

- **Result:** Type: uint32 column. The length of the answer.
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It subtracts the coefficients one by one.

### `qr_generators`

- **What it does:** Gives the two generator polynomials of the binary quadratic-residue code of a given length.
- **Call:** `ricemath.finitefieldscodes.qr_generators(n)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.qr_generators(n)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | numeric scalar or array (broadcast) | none | the code length, a prime | see Errors |

- **Result:** Type: struct: `g1`, `g2`. The two generator polynomials as bit patterns.
  - `g1`: uint64: the first generator polynomial
  - `g2`: uint64: the second generator polynomial
- **Errors:** It fails when: `n` is outside its range. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It builds them from the quadratic residues of the length.

### `rm1_decode_ml`

- **What it does:** Repairs a received word of a first-order Reed-Muller code, and picks the nearest codeword.
- **Call:** `ricemath.finitefieldscodes.rm1_decode_ml(m, word)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rm1_decode_ml(m, word)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | numeric scalar or array (broadcast) | none | the size parameter of the code | see Errors |
  | `word` | uint64 scalar (bit pattern) | bits | the received word as a bit pattern | see Errors |

- **Result:** Type: struct: `codeword`, `message`, `errors`. The message, the repaired codeword and the number of repaired bits.
  - `codeword`: uint64: the repaired codeword as a bit pattern
  - `message`: uint64: the message as a bit pattern
  - `errors`: the number of repaired places (uint32 for binary codes, uint64 for Reed-Solomon)
- **Errors:** It fails when: An input is outside its range. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It finds the nearest codeword by maximum likelihood.

### `rm1_decode_soft`

- **What it does:** Repairs a received word of a first-order Reed-Muller code when each bit comes with a confidence value.
- **Call:** `ricemath.finitefieldscodes.rm1_decode_soft(m, soft)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rm1_decode_soft(m, soft)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | numeric scalar or array (broadcast) | none | the size parameter of the code | see Errors |
  | `soft` | double row or column vector | none | one real number for each bit of the received word | see Errors |

- **Result:** Type: struct: `codeword`, `message`, `errors`. The message, the repaired codeword and the number of repaired bits.
  - `codeword`: uint64: the repaired codeword as a bit pattern
  - `message`: uint64: the message as a bit pattern
  - `errors`: the number of repaired places (uint32 for binary codes, uint64 for Reed-Solomon)
- **Errors:** It fails when: An input is outside its range. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It correlates the soft values with all codewords.

### `rm_decode`

- **In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

- **Call:** `ricemath.finitefieldscodes.rm_decode(r, m, word)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rm_decode(r, m, word)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `m` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `word` | uint64 scalar (bit pattern) | bits | a number below `2^(2^m)` | as in the meaning |

- **Result:** Type: struct: `codeword`, `message`, `errors`. The message, the repaired codeword and the number of repaired bits.
  - `codeword`: uint64: the repaired codeword as a bit pattern
  - `message`: uint64: the message as a bit pattern
  - `errors`: the number of repaired places (uint32 for binary codes, uint64 for Reed-Solomon)
- **Errors:** It fails when: `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure). The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses majority votes, one level after the other.

### `rm_dimension`

- **In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

- **Call:** `ricemath.finitefieldscodes.rm_dimension(r, m)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rm_dimension(r, m)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | numeric scalar or array (broadcast) | none | from 0 to `m` | as in the meaning |
  | `m` | numeric scalar or array (broadcast) | none | from 1 to 6 | as in the meaning |

- **Result:** Type: uint32 array. The number of message bits.
- **Errors:** It fails when: `m` is outside 1 to 6, or `r` is above `m`. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Example:**

```octave
fprintf('rm_dimension(1, 3) = %.12g\n', ricemath.finitefieldscodes.rm_dimension(1, 3));
```

Printed result:

```text
rm_dimension(1, 3) = 4
```

- **Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### `rm_encode`

- **In plain words:** Turns a message into a Reed-Muller codeword.

- **Call:** `ricemath.finitefieldscodes.rm_encode(r, m, message)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rm_encode(r, m, message)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `m` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `message` | uint64 scalar (bit pattern) | bits | a number below `2^k` | as in the meaning |

- **Result:** Type: uint64 array. A codeword of `2^m` bits.
- **Errors:** It fails when: `r` or `m` is outside its range, or the message is too large. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It adds the rows of the generator that the message bits select.

### `rm_generator`

- **In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

- **Call:** `ricemath.finitefieldscodes.rm_generator(r, m)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rm_generator(r, m)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `m` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |

- **Result:** Type: uint64 column. The number of rows, written to `rows`. Each row is a number of `2^m` bits.
- **Errors:** It fails when: `r` or `m` is outside its range, or `rows` is too short. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It makes one row for each product of at most `r` variables.

### `rs_decode`

- **In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

- **Call:** `ricemath.finitefieldscodes.rs_decode(field, n, k, alpha, word)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rs_decode(field, n, k, alpha, word)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `n` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `k` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `alpha` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `word` | numeric row or column vector | field elements | `n` symbols below `p` | as in the meaning |

- **Result:** Type: struct: `out`, `errors`. The number of repaired symbols. The repaired word is in `out`.
  - `out`: the main result (uint64 for `poly_degree`, uint32 column for Reed-Solomon)
  - `errors`: the number of repaired places (uint32 for binary codes, uint64 for Reed-Solomon)
- **Errors:** It fails when: The code is not valid, the word is not valid, , or there are too many wrong symbols (a decoding failure). The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

### `rs_decode_erasures`

- **What it does:** Repairs a Reed-Solomon word when you know the places of some lost symbols.
- **Call:** `ricemath.finitefieldscodes.rs_decode_erasures(field, n, k, alpha, word, erasures)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rs_decode_erasures(field, n, k, alpha, word, erasures)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | see Errors |
  | `n` | numeric scalar or array (broadcast) | none | see the C API limits | see Errors |
  | `k` | numeric scalar or array (broadcast) | none | see the C API limits | see Errors |
  | `alpha` | numeric scalar or array (broadcast) | none | see the C API limits | see Errors |
  | `word` | numeric row or column vector | field elements | see the C API limits | see Errors |
  | `erasures` | numeric row or column vector | field elements | the places of the lost symbols | see Errors |

- **Result:** Type: struct: `out`, `errors`. The repaired word and the number of repaired symbols.
  - `out`: the main result (uint64 for `poly_degree`, uint32 column for Reed-Solomon)
  - `errors`: the number of repaired places (uint32 for binary codes, uint64 for Reed-Solomon)
- **Errors:** It fails when: An input is outside its range, or there are too many errors to repair. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It decodes with the known erasure places and the syndromes.

### `rs_encode`

- **In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

- **Call:** `ricemath.finitefieldscodes.rs_encode(field, n, k, alpha, message)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rs_encode(field, n, k, alpha, message)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `n` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `k` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `alpha` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `message` | numeric row or column vector | field elements | `k` symbols below `p` | as in the meaning |

- **Result:** Type: uint32 column. The codeword.
- **Errors:** It fails when: The code is not valid, a symbol is not below `p`. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It divides the shifted message by the generator and subtracts the remainder.

### `rs_generator`

- **In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

- **Call:** `ricemath.finitefieldscodes.rs_generator(field, n, k, alpha)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rs_generator(field, n, k, alpha)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `n` | numeric scalar or array (broadcast) | none | the length, from 2 to 64 | as in the meaning |
  | `k` | numeric scalar or array (broadcast) | none | the number of message symbols, from 1 to `n` - 1 | as in the meaning |
  | `alpha` | numeric scalar or array (broadcast) | none | a number of order `n` | as in the meaning |

- **Result:** Type: uint32 column. The generator polynomial.
- **Errors:** It fails when: `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It multiplies the factors `x` minus a power of `alpha`.

### `rs_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

- **Call:** `ricemath.finitefieldscodes.rs_syndromes(field, n, k, alpha, word)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.rs_syndromes(field, n, k, alpha, word)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `n` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `k` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `alpha` | numeric scalar or array (broadcast) | none | see the Call line | as in the meaning |
  | `word` | numeric row or column vector | field elements | `n` symbols below `p` | as in the meaning |

- **Result:** Type: uint32 column. The values.
- **Errors:** It fails when: The code is not valid, the word has a wrong length or symbol. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It puts the powers of `alpha` into the word polynomial.

### `singleton_bound`

- **In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

- **Call:** `ricemath.finitefieldscodes.singleton_bound(q, n, d)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.singleton_bound(q, n, d)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | numeric scalar or array (broadcast) | none | at least 2 | as in the meaning |
  | `n` | numeric scalar or array (broadcast) | none | at least 1 | as in the meaning |
  | `d` | numeric scalar or array (broadcast) | none | from 1 to `n` | as in the meaning |

- **Result:** Type: struct: `lo`, `hi`. The largest number of codewords, `q^(n - d + 1)`.
  - `lo`: uint64: the low 64 bits of the number
  - `hi`: uint64: the high 64 bits of the number (int64 for `krawtchouk`)
- **Errors:** It fails when: An input is outside its range, or the result is too large. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It computes the power.

### `sphere_volume`

- **In plain words:** Counts the words that differ from a given word in at most `r` places.

- **Call:** `ricemath.finitefieldscodes.sphere_volume(q, n, r)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.sphere_volume(q, n, r)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | numeric scalar or array (broadcast) | none | at least 2 | as in the meaning |
  | `n` | numeric scalar or array (broadcast) | none | a length from 0 | as in the meaning |
  | `r` | numeric scalar or array (broadcast) | none | from 0 to `n` | as in the meaning |

- **Result:** Type: struct: `lo`, `hi`. A whole number.
  - `lo`: uint64: the low 64 bits of the number
  - `hi`: uint64: the high 64 bits of the number (int64 for `krawtchouk`)
- **Errors:** It fails when: `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### `squarefree_factorization`

- **In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

- **Call:** `ricemath.finitefieldscodes.squarefree_factorization(field, f)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.squarefree_factorization(field, f)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `f` | numeric row or column vector | field elements | a non-zero polynomial | as in the meaning |

- **Result:** Type: Factor column. The number of entries Each entry holds a polynomial and a multiplicity.
- **Errors:** It fails when: An input is not valid. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

### `version`

- **What it does:** Gives the version text of the library.
- **Call:** `ricemath.finitefieldscodes.version()`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.version()`.
- **Inputs:**

  This function takes no input.

- **Result:** Type: character vector. The version text.
- **Errors:** The C library gives no error. A wrong argument class or size still raises `ricemath:finitefieldscodes:invalid_input`. Correct the argument.
- **Method:** It returns the version text of the C library.

### `weight_distribution`

- **In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

- **Call:** `ricemath.finitefieldscodes.weight_distribution(field, n, k, generator)`; with a diagnostic: `[result, err] = ricemath.finitefieldscodes.weight_distribution(field, n, k, generator)`.
- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | numeric scalar | none | the prime modulus `p` | a prime below 2^32 |
  | `n` | numeric scalar or array (broadcast) | none | from 1 to 64 | as in the meaning |
  | `k` | numeric scalar or array (broadcast) | none | from 1 to `n` | as in the meaning |
  | `generator` | numeric row or column vector | field elements | `k` times `n` symbols below `p` | as in the meaning |

- **Result:** Type: uint64 column. The counts Place `i` holds the number of codewords of weight `i`.
- **Errors:** It fails when: An input is outside its range, there are too many codewords. The identifier is `ricemath:finitefieldscodes:<kind>`, for example `invalid_input`; see [Errors](#errors). Correct the argument that is outside its limit.
- **Method:** It makes every codeword from the generator rows and counts its weight.

## Errors

- A C error raises `ricemath:finitefieldscodes:<kind_name>` in the form `result = function(...)`.
- The form `[result, err] = function(...)` returns `err = []` on success. On a C error it returns `result = []` and a diagnostic struct in `err`.
- A bad argument class or size always raises, in both forms. Complex, sparse, fractional, non-finite and out-of-range inputs raise `ricemath:finitefieldscodes:invalid_input`.
- Kinds: `invalid_input`, `buffer_too_small`, `no_inverse`, `no_value`, `overflow`, `decoding_failure`, `null_pointer`, `panic`, `unknown_error`.
- The diagnostic has `status` (int32), `kind_name`, `field`, `reason`, `set` (uint32) and `message`. The bits of `set` show which of `expected`, `found` and `index` (uint64) are set.
- To catch an error: `try ... catch failure, disp(failure.identifier); end`. The program does not store a last error.

## Number types

- Numeric and logical inputs become `double`. Give whole numbers that `double` holds exactly.
- Use `uint64` for full-width words and exponents. A non-negative `int64` slice keeps its bits through `uint64`.
- Scalar operations broadcast compatible arrays and singleton dimensions. Slice operations need scalar parameters and row or column vectors. Their outputs are columns, even when empty.
- Binary coordinate `i` is bit `i`, at MATLAB position `i+1`. Use `bitset`, `bitget`, `bitxor` and `uint64`.
- A 128-bit result has two `uint64` fields, `hi` and `lo`, for `hi * 2^64 + lo`. Keep the halves apart for exact work: `double` loses bits above 2^53.
- A factor struct has `multiplicity` (uint32; the degree for distinct-degree factoring), `len` (uint64) and `coeffs` (uint32 column, trimmed).

## Accuracy

All results are exact whole numbers. No result is rounded. The tests compared each function with recorded reference values that came from independent generators. They compared the bits of each result and each error diagnostic. The largest error is 0: every result matched bit for bit. The 128-bit results come as two exact halves. Only a conversion to `double` by the caller can lose bits above 2^53.

## Release notes

This list shows only what a MATLAB or Octave user can see. The newest entry is first.

- **Unreleased:** nothing yet.
- **0.1.1:** the MATLAB and Octave binding is in this repository only. It is in no package registry. The Rust, Python and JavaScript packages have their own releases.

The full list is in the [CHANGELOG](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md).

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-finite-fields-codes/issues).

## Technical notes

- One MEX file, `ricemath_finitefieldscodes_mex`, does all the work. It calls a C library that is built from the Rust code.
- The wrapper files in `matlab/src` and `matlab/generated` check each input and turn each C error into a MATLAB or Octave error.
- To make an Octave package, put the `matlab` files and the built MEX file in one folder with a `DESCRIPTION` file. Then run `pkg install` on that folder.
- Run the check in the repository with `matlab/tests/run_tests.m`.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
