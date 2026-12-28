# Finite fields and codes for PHP

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This package does exact arithmetic in finite fields and builds codes that repair damaged data.
It supports Hamming, BCH, Reed-Solomon and Reed-Muller codes, polynomials and code bounds.
All mathematical results are integers. There is no rounding tolerance.

## Install

Use 64-bit PHP 8.2 or later with the FFI extension. No other PHP package is required.
Copy the `php/` folder to your application. Keep its `src/declarations.h` file.
Build the C library from the repository root:

```sh
cargo build --offline --locked -j 2 --release -p ricemath-finite-fields-codes-capi
```

Set `RICEMATH_FINITE_FIELDS_CODES_LIB` to the full path of
`target/release/libricemath_finite_fields_codes_capi.so` on Linux.
Use `libricemath_finite_fields_codes_capi.dylib` on macOS or
`ricemath_finite_fields_codes_capi.dll` on Windows.
The loader tries this variable, then the library in `php/lib/`, then the system library search.
A load error names each path tried.

For Composer, use a path repository. Add this to your application's `composer.json`,
with the path of your copied folder:

```json
{
  "repositories": [{"type": "path", "url": "./php"}],
  "require": {"ricemath/finite-fields-codes": "0.1.2"}
}
```

Run `composer update` locally and load `vendor/autoload.php` in your application.
You can also load `php/src/FiniteFieldsCodes.php` directly, as the example does.

For the command line, run with `php -d ffi.enable=1`.
For a web server, the default `ffi.enable=preload` can prevent runtime declarations.
This adapter uses `FFI::cdef` at runtime. Set `ffi.enable=true` in the server's `php.ini`
for a trusted application and restart that server. Preloading PHP class files alone does not
permit `FFI::cdef` when `ffi.enable=preload`. Do not give untrusted code access to FFI.

## Example

From the repository root, save and run this complete program with
`php -d ffi.enable=1 example.php` after you set the library variable:

```php
<?php
declare(strict_types=1);
require_once 'php/src/FiniteFieldsCodes.php';
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodes as Codes;
use RiceMath\FiniteFieldsCodes\FiniteFieldsCodesException;

$word = Codes::hamming_encode(3, 5);
$result = Codes::hamming_decode(3, $word ^ 4);
echo "$word {$result->message} {$result->errors}\n";
try {
    Codes::hamming_encode(7, 1);
} catch (FiniteFieldsCodesException $error) {
    echo $error->getMessage(), "\n";
}
```

Output:

```text
45 5 1
InvalidInput: r: must be in 2..=6
```

## Errors and results

Catch `FiniteFieldsCodesException`. Its `kind` is a `Kind` enum. `getCode()` gives the full C code.
`parameter` is the one-based input position, or zero when there is no position.
`field` names the input and `reason` explains the error. The message combines these fields.
`set` has presence bits: 1 for `expected`, 2 for `found`, 4 for `index`,
8 for `expected_value`, and 16 for `found_value`. An unset numeric field is zero.
The numeric values come from the C error detail. No shared error state is stored.
A PHP value with the wrong type or width raises `InvalidArgumentException` before the C call.

Use static methods with the C name after `rm_finitefieldscodes_`, such as `Codes::poly_add`.
Pass input values in the order in the table. Do not pass lengths, capacities, output buffers or scratch space.
Use positional arguments. A list must have consecutive integer keys starting at zero.
Polynomials list the constant coefficient first. Counts, field elements, symbols and bit masks
are dimensionless. A 64-bit unsigned value uses the PHP integer with the same bits;
values above the signed range appear negative. No conversion to a floating value is needed.

A single output is an integer, list or readonly `Result`. For several outputs, a readonly
`Result` has properties with the C output names: `out`, `out_errors`, `q`, `r`, `found`, `exp`, or `log`.
A decoded binary result has `codeword`, `message`, and `errors`.
A factor has `multiplicity`, `len` and `coeffs`. A wide integer has `hi` and `lo`,
with value `hi * 2^64 + lo`; each unsigned half uses the same bit convention.
All lists and results are copies. They remain valid after the next call.
There are no standard-deviation or uncertain-result calls in this C library.

## Functions

All inputs and results below have dimensionless units, including symbol and bit counts.
`error_kind_name` and `version` return text. An error raises the exception described above.

| Static method and inputs (dimensionless) | Result (dimensionless unless text) |
|---|---|
| `is_prime(n)` | Test primality of an unsigned 32-bit integer; out is 0 or 1 (dimensionless). |
| `rs_generator(field, n, k, alpha)` | RS generator coefficients, lowest first; out_len is their count. |
| `rs_encode(field, n, k, alpha, message[])` | rs_encode: writes symbols and zeros the remaining capacity. |
| `rs_syndromes(field, n, k, alpha, word[])` | rs_syndromes: writes symbols and zeros the remaining capacity. |
| `rs_decode(field, n, k, alpha, word[])` | rs_decode: writes symbols and zeros the remaining capacity; out_errors counts corrected symbols. |
| `rs_decode_erasures(field, n, k, alpha, word[], erasures[])` | rs_decode_erasures: writes symbols and zeros the remaining capacity; out_errors counts corrected symbols. |
| `squarefree_factorization(field, f[])` | squarefree_factorization: writes padded factor entries; out_len counts entries. |
| `distinct_degree_factorization(field, f[])` | distinct_degree_factorization: writes padded factor entries; out_len counts entries. |
| `equal_degree_factorization(field, f[], d)` | equal_degree_factorization: writes padded factor entries; out_len counts entries. |
| `factor(field, f[])` | factor: writes padded factor entries; out_len counts entries. |
| `weight_distribution(field, n, k, generator[])` | Weight distribution; writes n+1 counts and zeros remaining capacity. |
| `krawtchouk(q, n, j, x)` | Krawtchouk value in signed high and unsigned low halves. |
| `macwilliams(q, n, k, a[])` | Dual weight distribution; writes n+1 counts and zeros remaining capacity. |
| `poly_degree(a[])` | Degree of a polynomial; found is 0 for the zero polynomial (dimensionless). |
| `poly_scale(field, a[], c)` | Scale a polynomial by a constant over GF(p); out_len is the trimmed length. |
| `poly_div_rem(field, a[], b[])` | Quotient and remainder of a / b over GF(p); lengths are trimmed. |
| `poly_eval(field, a[], x)` | Evaluate a polynomial at x over GF(p). |
| `poly_mul_mod(field, a[], b[], m[])` | Product a * b modulo m over GF(p); out_len is the trimmed length. |
| `poly_pow_mod(field, a[], e, m[])` | Power a^e modulo m over GF(p); out_len is the trimmed length. |
| `bch_generator(m, prim, t)` | BCH generator polynomial bit mask of the narrow-sense code over GF(2^m); out is a bit mask (dimensionless). |
| `bch_dimension(m, prim, t)` | BCH message length k of the narrow-sense code; out is a count (dimensionless). |
| `bch_encode(m, prim, t, message)` | Systematic BCH encoding of a message bit mask; out is a codeword bit mask (dimensionless). |
| `bch_syndromes(m, prim, t, word)` | The 2t syndromes of a received word; the first 2t entries of out are written (dimensionless). |
| `qr_generators(n)` | Both generators of the binary quadratic-residue code of length n (bit masks). |
| `cyclic_encode(n, g, message)` | Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless). |
| `bch_decode(m, prim, t, word)` | Bounded-distance BCH decoding of a received word (bit masks and a count). |
| `sphere_volume(q, n, r)` | Volume of a Hamming ball of radius r in the space of length n over q symbols (dimensionless count). |
| `plotkin_bound(n, d)` | Binary Plotkin upper bound on the number of codewords (dimensionless count). |
| `griesmer_length(q, k, d)` | Griesmer lower bound on the length of a linear code (dimensionless count). |
| `hamming_encode(r, message)` | Hamming codeword bit mask with parity at power-of-two positions. |
| `hamming_syndrome(r, word)` | Hamming syndrome as an unsigned integer. |
| `hamming_decode(r, word)` | Hamming decoding with codeword, message and corrected bit count. |
| `extended_hamming_encode(r, message)` | Extended Hamming codeword bit mask with overall parity. |
| `extended_hamming_decode(r, word)` | Extended Hamming decoding, detecting double errors. |
| `is_irreducible(field, f[])` | Test irreducibility; f is lowest-degree-first coefficients, out is 0 or 1. |
| `order_of_x(field, f[])` | Order of x modulo f over GF(field); f is lowest-degree-first coefficients. |
| `is_primitive(field, f[])` | Test primitivity; f is lowest-degree-first coefficients, out is 0 or 1. |
| `first_irreducible(field, m)` | First monic irreducible of degree m; out holds coefficients, out_len the written count. |
| `first_primitive(field, m)` | First monic primitive of degree m; out holds coefficients, out_len the written count. |
| `count_irreducible(field, m)` | Number of monic irreducibles of degree m, as low and high 64-bit halves. |
| `count_primitive(field, m)` | Number of monic primitive polynomials of degree m. |
| `rm_dimension(r, m)` | Dimension of the binary Reed-Muller code RM(r,m), in bits. |
| `rm_generator(r, m)` | Reed-Muller generator bit masks; rows_len is the written count, unused rows are zero. |
| `rm_encode(r, m, message)` | Reed-Muller encoding of message bits into a codeword bit mask. |
| `rm_decode(r, m, word)` | Reed-Muller majority decoding with codeword, message and differing bit count. |
| `rm1_decode_ml(m, word)` | First-order Reed-Muller maximum-likelihood decoding of a word bit mask. |
| `rm1_decode_soft(m, soft[])` | First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero. |
| `ntt(field, data[], root)` | Number-theoretic transform of data over GF(p) with a primitive root of unity; out_len is the length of the result (a count). |
| `intt(field, data[], root)` | Inverse number-theoretic transform of data over GF(p); out_len is the length of the result (a count). |
| `convolve_mod(field, a[], b[])` | Exact product of two polynomials over GF(p) by the transform; out and scratch each need the next power of two at or above the product length; out_len is the product length. |
| `ntt_root(field, n)` | Root of unity of order n for the transform over GF(p); out is a field element. |
| `convolve_cyclic_mod(field, a[], b[])` | Cyclic convolution of two equal-length power-of-two sequences over GF(p); out and scratch each need a_len values; out_len is a_len (a count). |
| `gf2m_add(m, polynomial, a, b)` | Sum of two symbols of GF(2^m) (bitwise exclusive or); out is a symbol. |
| `gf2m_mul(m, polynomial, a, b)` | Product of two symbols of GF(2^m) modulo the field polynomial; out is a symbol. |
| `gf2m_pow(m, polynomial, a, e)` | Power a^e in GF(2^m); out is a symbol. |
| `gf2m_inv(m, polynomial, a)` | Inverse of a non-zero symbol of GF(2^m); out is a symbol. |
| `gf2m_fill_tables(m, polynomial)` | Fill the exponent and logarithm tables of GF(2^m); each table needs 2^m entries. |
| `gf2m_mul_tables(m, polynomial, exp[], log[], a, b)` | Product of two symbols by the tables of gf2m_fill_tables; out is a symbol. |
| `rs2m_generator(m, polynomial, parity, first_root)` | Generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first; out_len is the coefficient count. |
| `rs2m_encode(m, polynomial, n, k, first_root, message[])` | Systematic Reed-Solomon encoding over GF(2^m); the word has n symbols, parity first; scratch needs 2(n-k)+1 entries. |
| `rs2m_syndromes(m, polynomial, n, k, first_root, word[])` | The n-k syndromes of a word over GF(2^m). |
| `rs2m_decode(m, polynomial, n, k, first_root, word[], erasures[])` | Reed-Solomon decoding over GF(2^m) with errors and known erasure positions; scratch needs 8(n-k+1) entries; out_errors counts corrected symbols. |
| `rs2m_encode_bytes(m, polynomial, n, k, first_root, message[])` | Systematic Reed-Solomon encoding over GF(2^8) on bytes; scratch needs 2(n-k)+1 entries. |
| `rs2m_syndromes_bytes(m, polynomial, n, k, first_root, word[])` | The n-k syndromes of a byte word over GF(2^8). |
| `rs2m_decode_bytes(m, polynomial, n, k, first_root, word[], erasures[])` | Reed-Solomon decoding on bytes over GF(2^8) with erasure positions; scratch needs 8(n-k+1) entries; out_errors counts corrected symbols. |
| `poly_add(field, a[], b[])` | Sum of polynomials over GF(p); out_len is the trimmed length. |
| `poly_sub(field, a[], b[])` | Difference of polynomials over GF(p); out_len is the trimmed length. |
| `poly_mul(field, a[], b[])` | Product of polynomials over GF(p); out_len is the trimmed length. |
| `poly_rem(field, a[], b[])` | Remainder of a / b over GF(p); out_len is the trimmed length. |
| `poly_gcd(field, a[], b[])` | Monic greatest common divisor over GF(p); out_len is the trimmed length. |
| `poly_monic(field, a[])` | Monic scaling of a polynomial over GF(p); out_len is the trimmed length. |
| `poly_derivative(field, a[])` | Derivative of a polynomial over GF(p); out_len is the trimmed length. |
| `singleton_bound(q, n, d)` | Singleton upper bound on the number of codewords (dimensionless count). |
| `hamming_bound(q, n, d)` | Hamming upper bound on the number of codewords (dimensionless count). |
| `gilbert_varshamov_bound(q, n, d)` | Gilbert-Varshamov lower bound on the number of codewords (dimensionless count). |
| `error_kind(code)` | Return the low-byte error kind. |
| `error_kind_name(code)` | Return a static null-terminated error kind name. |
| `version()` | Return the static null-terminated library version. |

### is_prime

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

### poly::degree

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

### poly::add

**In plain words:** Adds two polynomials.

### poly::sub

**In plain words:** Subtracts one polynomial from another.

### poly::scale

**In plain words:** Multiplies each coefficient of a polynomial by one number.

### poly::mul

**In plain words:** Multiplies two polynomials.

### poly::div_rem

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

### poly::rem

**In plain words:** Gives the remainder when you divide one polynomial by another.

### poly::monic

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

### poly::gcd

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

### poly::eval

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

### poly::derivative

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

### poly::mul_mod

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

### poly::pow_mod

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

### is_irreducible

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

### order_of_x

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

### is_primitive

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

### first_irreducible

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

### first_primitive

**In plain words:** Finds the first primitive polynomial of a given degree.

### squarefree_factorization

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

### distinct_degree_factorization

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

### equal_degree_factorization

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

### factor

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

### ntt_root

**In plain words:** Finds a number that you can use as the root for a transform of a given length.

### ntt

**In plain words:** Turns a list of numbers into its transform, in place.

### intt

**In plain words:** Undoes the forward transform and gives back the original list.

### convolve_mod

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

### convolve_cyclic_mod

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

### hamming_encode

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

### hamming_syndrome

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

### hamming_decode

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

### extended_hamming_encode

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

### extended_hamming_decode

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

### bch_generator

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

### bch_dimension

**In plain words:** Tells you how many message bits one word of a BCH code holds.

### bch_encode

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

### bch_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

### bch_decode

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

### rs_generator

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

### rs_encode

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

### rs_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

### rs_decode

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

### rm_dimension

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

### rm_generator

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

### rm_encode

**In plain words:** Turns a message into a Reed-Muller codeword.

### rm_decode

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

### sphere_volume

**In plain words:** Counts the words that differ from a given word in at most `r` places.

### singleton_bound

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

### hamming_bound

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

### gilbert_varshamov_bound

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

### plotkin_bound

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

### griesmer_length

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

### weight_distribution

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

### krawtchouk

**In plain words:** Computes a number that you need to move between a code and its dual code.

### macwilliams

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

Not in this language: `Fp::new`, `Fp::modulus`, `Fp::reduce`, `Fp::add`, `Fp::sub`, `Fp::neg`, `Fp::mul`, `Fp::pow`, `Fp::inv`, `Fp::div`, `Fp::order`, `Fp::primitive_root`, `ExtField::new`, `ExtField::add`, `ExtField::sub`, `ExtField::mul`, `ExtField::inv`, `ExtField::pow`, `ExtField::frobenius`, `ExtField::trace`, `ExtField::norm`, `ExtField::min_poly`, `ExtField::order`

These additional Rust operations have no entry in the C interface.

## Release notes

0.1.2: Add the PHP FFI package, exact integer results and caller error details.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
