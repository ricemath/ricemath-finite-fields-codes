# ricemath-finite-fields-codes for Fortran

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

## What it does

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. You can work with polynomials over a prime field, factor them, and encode and decode Hamming, BCH, Reed-Solomon and Reed-Muller codes. All results are whole numbers, so they are always exact.

## Install

You need gfortran, fpm (the Fortran package manager), Rust with cargo, and git.

1. Get the source and build the C library:

```sh
git clone https://github.com/ricemath/ricemath-finite-fields-codes
cd ricemath-finite-fields-codes
cargo build --release -p ricemath-finite-fields-codes-capi
```

2. Run the example:

```sh
cd fortran
fpm run --example --link-flag "-L$PWD/../target/release -Wl,-rpath,$PWD/../target/release"
```

3. In your own fpm project, add this to `fpm.toml`, with the path to your copy:

```toml
[dependencies]
ricemath_finite_fields_codes = { path = "../ricemath-finite-fields-codes/fortran" }
```

Then give `fpm build` and `fpm run` the same `--link-flag` as above, with the full path of `target/release`.

## Example

```fortran
program example
    use, intrinsic :: iso_c_binding
    use ricemath_finite_fields_codes
    implicit none
    integer(c_int64_t) :: word
    integer(c_int32_t) :: code
    type(ffc_binary_decoded) :: decoded
    type(ffc_error_detail) :: detail

    code = ffc_hamming_encode(3, 5_c_int64_t, word)
    if (code /= FFC_OK) error stop "encode failed"
    print "(a, i0)", "codeword: ", word

    ! Damage one bit, then repair it.
    word = ieor(word, 4_c_int64_t)
    code = ffc_hamming_decode(3, word, decoded)
    if (code /= FFC_OK) error stop "decode failed"
    print "(a, i0, a, i0)", "message: ", decoded%message, ", bits repaired: ", decoded%errors

    ! A wrong input gives an error code.
    code = ffc_hamming_encode(1, 0_c_int64_t, word, detail)
    print "(4a)", "error: ", ffc_error_kind_name(code), ", argument: ", ffc_field(detail)
end program example
```

It prints:

<!-- expected output of fortran/example/example.f90 -->
```text
codeword: 45
message: 5, bits repaired: 1
error: invalid_input, argument: r
```

## How to read an error

Each function returns a number, `code`. `FFC_OK` (0) means success. Any other number is an error. The program does not stop.

- `ffc_error_kind(code)` gives the kind: `FFC_INVALID_INPUT`, `FFC_BUFFER_TOO_SMALL`, `FFC_NO_INVERSE`, `FFC_NO_VALUE`, `FFC_OVERFLOW`, `FFC_DECODING_FAILURE`, `FFC_NULL_POINTER`, `FFC_PANIC` or `FFC_UNKNOWN_ERROR`.
- `ffc_error_kind_name(code)` gives the kind as text.
- Pass a `type(ffc_error_detail)` variable as the last argument to learn more. `ffc_field(detail)` names the input at fault and `ffc_reason(detail)` explains the problem. You can leave this argument out.

## How to pass numbers

- All inputs and results are whole numbers without units. Lengths and degrees count symbols. Bit words are numbers whose bits are the symbols.
- Use the kinds of `iso_c_binding`: `c_int32_t` for symbols and the prime, `c_size_t` for lengths, and `c_int64_t` for bit words and large counts.
- Fortran has no unsigned numbers. A value above the signed limit keeps its bits. `ffc_from_unsigned` and `ffc_to_unsigned` convert 32-bit values, and `ffc_u128_string` writes a 128-bit count.
- A list is an array with its length. A polynomial starts with the lowest power. An output array comes with its size (`out_cap`), and `out_len` tells you how many places were filled.
- The answer goes into the output arguments, such as `out`, `out_len`, `q` and `r`. A yes or no answer is 1 for true and 0 for false. For a degree, `found` is 0 when the polynomial is zero.
- `ffc_version()` gives the version of the C library.

## Prime fields

### is_prime

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

```fortran
code = ffc_is_prime(n, out [, detail])
```

**Inputs:** `n`, a whole number from 0 to 4294967295.

**Result:** True when `n` is a prime, and false if not.

**It fails when:** It does not fail.

## Polynomials over a prime field

### poly::degree

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

```fortran
code = ffc_poly_degree(a, a_len, out, found [, detail])
```

**Inputs:** `a`, a list of coefficients.

**Result:** The degree, or nothing for the zero polynomial.

**It fails when:** It does not fail.

### poly::add

**In plain words:** Adds two polynomials.

```fortran
code = ffc_poly_add(field, a, a_len, b, b_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

### poly::sub

**In plain words:** Subtracts one polynomial from another.

```fortran
code = ffc_poly_sub(field, a, a_len, b, b_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

### poly::scale

**In plain words:** Multiplies each coefficient of a polynomial by one number.

```fortran
code = ffc_poly_scale(field, a, a_len, c, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a`, a list of coefficients below `p`; `c`, a number below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

### poly::mul

**In plain words:** Multiplies two polynomials.

```fortran
code = ffc_poly_mul(field, a, a_len, b, b_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, the answer has a degree above 64, or `out` is too short.

### poly::div_rem

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

```fortran
code = ffc_poly_div_rem(field, a, a_len, b, b_len, q, q_cap, q_len, r, r_cap, r_len [, detail])
```

**Inputs:** `field`, the prime; `a`, the polynomial to divide; `b`, the divisor, not zero; `q` and `r`, lists to hold the answers.

**Result:** The lengths of the quotient and of the remainder.

**It fails when:** `b` is the zero polynomial, an input is not valid, or an output list is too short.

### poly::rem

**In plain words:** Gives the remainder when you divide one polynomial by another.

```fortran
code = ffc_poly_rem(field, a, a_len, b, b_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a`, the polynomial to divide; `b`, the divisor, not zero; `out`, a list to hold the answer.

**Result:** The length of the remainder, written to `out`.

**It fails when:** `b` is the zero polynomial, an input is not valid, or `out` is too short.

### poly::monic

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

```fortran
code = ffc_poly_monic(field, a, a_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

### poly::gcd

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

```fortran
code = ffc_poly_gcd(field, a, a_len, b, b_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer (a monic polynomial), written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

### poly::eval

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

```fortran
code = ffc_poly_eval(field, a, a_len, x, out [, detail])
```

**Inputs:** `field`, the prime; `a`, a list of coefficients below `p`; `x`, a number below `p`.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

### poly::derivative

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

```fortran
code = ffc_poly_derivative(field, a, a_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

### poly::mul_mod

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

```fortran
code = ffc_poly_mul_mod(field, a, a_len, b, b_len, m, m_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a` and `b`, lists of coefficients below `p`; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

### poly::pow_mod

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

```fortran
code = ffc_poly_pow_mod(field, a, a_len, e, m, m_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `a`, a list of coefficients below `p`; `e`, the power, from 0 to 2^64 - 1; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

## Factoring and irreducible polynomials

### is_irreducible

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

```fortran
code = ffc_is_irreducible(field, f, f_len, out [, detail])
```

**Inputs:** `field`, the prime; `f`, a list of coefficients below `p`, with degree from 1 to 64.

**Result:** True or false.

**It fails when:** The degree of `f` is below 1, or a coefficient is not below `p`.

### order_of_x

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

```fortran
code = ffc_order_of_x(field, f, f_len, out [, detail])
```

**Inputs:** `field`, the prime; `f`, a polynomial with a non-zero constant coefficient.

**Result:** A whole number.

**It fails when:** An input is not valid, or `x` has no order modulo `f`.

### is_primitive

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

```fortran
code = ffc_is_primitive(field, f, f_len, out [, detail])
```

**Inputs:** `field`, the prime; `f`, a list of coefficients below `p`, with degree `m` from 1 to 64.

**Result:** True or false.

**It fails when:** An input is not valid.

### first_irreducible

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

```fortran
code = ffc_first_irreducible(field, m, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

### first_primitive

**In plain words:** Finds the first primitive polynomial of a given degree.

```fortran
code = ffc_first_primitive(field, m, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

### squarefree_factorization

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

```fortran
code = ffc_squarefree_factorization(field, f, f_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `f`, a non-zero polynomial; `out`, a list of factor entries.

**Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.

**It fails when:** An input is not valid, or `out` is too short.

### distinct_degree_factorization

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

```fortran
code = ffc_distinct_degree_factorization(field, f, f_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `f`, a non-zero polynomial without a repeated factor; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** `f` has a repeated factor, an input is not valid, or `out` is too short.

### equal_degree_factorization

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

```fortran
code = ffc_equal_degree_factorization(field, f, f_len, d, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `f`, a non-constant polynomial without a repeated factor; `d`, the degree of each factor, which divides the degree of `f`; `out`, a list of factor entries.

**Result:** The number of factors written to `out`.

**It fails when:** `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.

### factor

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

```fortran
code = ffc_factor(field, f, f_len, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `f`, a non-zero polynomial of degree at most 64; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

## Hamming codes

### hamming_encode

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

```fortran
code = ffc_hamming_encode(r, message, out [, detail])
```

**Inputs:** `r`, the number of check bits, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r - 1` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

### hamming_syndrome

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

```fortran
code = ffc_hamming_syndrome(r, word, out [, detail])
```

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** A number from 0 to `2^r - 1`.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

### hamming_decode

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

```fortran
code = ffc_hamming_decode(r, word, out [, detail])
```

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

### extended_hamming_encode

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

```fortran
code = ffc_extended_hamming_encode(r, message, out [, detail])
```

**Inputs:** `r`, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

### extended_hamming_decode

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

```fortran
code = ffc_extended_hamming_decode(r, word, out [, detail])
```

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).

## BCH codes

### bch_generator

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

```fortran
code = ffc_bch_generator(m, prim, t, out [, detail])
```

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`, written as bits; `t`, the number of bit errors to repair.

**Result:** The generator polynomial, written as bits.

**It fails when:** `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.

### bch_dimension

**In plain words:** Tells you how many message bits one word of a BCH code holds.

```fortran
code = ffc_bch_dimension(m, prim, t, out [, detail])
```

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`; `t`, the number of errors to repair.

**Result:** The number of message bits, `n` minus the degree of the generator.

**It fails when:** The code is not valid, as for the generator.

### bch_encode

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

```fortran
code = ffc_bch_encode(m, prim, t, message, out [, detail])
```

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `message`, a number below `2^k`, where `k` is the dimension.

**Result:** A codeword of `n` bits.

**It fails when:** The code is not valid, or the message is too large.

### bch_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

```fortran
code = ffc_bch_syndromes(m, prim, t, word, out, out_cap [, detail])
```

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`; `out`, a list for `2t` values.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word is too large, or `out` is too short.

### bch_decode

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

```fortran
code = ffc_bch_decode(m, prim, t, word, out [, detail])
```

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** The code is not valid, the word is too large, or there are more than `t` wrong bits.

## Reed-Solomon codes

### rs_generator

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

```fortran
code = ffc_rs_generator(field, n, k, alpha, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime; `n`, the length, from 2 to 64; `k`, the number of message symbols, from 1 to `n` - 1; `alpha`, a number of order `n`; `out`, a list of `n - k + 1` places.

**Result:** The generator polynomial, written to `out`.

**It fails when:** `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.

### rs_encode

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

```fortran
code = ffc_rs_encode(field, n, k, alpha, message, message_len, out, out_cap [, detail])
```

**Inputs:** `field`, the prime; `n`; `k`; `alpha`; `message`, `k` symbols below `p`; `out`, a list of `n` places.

**Result:** The codeword, written to `out`.

**It fails when:** The code is not valid, a symbol is not below `p`, or `out` is too short.

### rs_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

```fortran
code = ffc_rs_syndromes(field, n, k, alpha, word, word_len, out, out_cap [, detail])
```

**Inputs:** `field`, the prime; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n - k` places.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word has a wrong length or symbol, or `out` is too short.

### rs_decode

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

```fortran
code = ffc_rs_decode(field, n, k, alpha, word, word_len, out, out_cap, out_errors [, detail])
```

**Inputs:** `field`, the prime; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n` places.

**Result:** The number of repaired symbols. The repaired word is in `out`.

**It fails when:** The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).

## Reed-Muller codes

### rm_dimension

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

```fortran
code = ffc_rm_dimension(r, m, out [, detail])
```

**Inputs:** `r`, from 0 to `m`; `m`, from 1 to 6.

**Result:** The number of message bits.

**It fails when:** `m` is outside 1 to 6, or `r` is above `m`.

### rm_generator

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

```fortran
code = ffc_rm_generator(r, m, rows, rows_cap, rows_len [, detail])
```

**Inputs:** `r`; `m`; `rows`, a list of places for the rows.

**Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or `rows` is too short.

### rm_encode

**In plain words:** Turns a message into a Reed-Muller codeword.

```fortran
code = ffc_rm_encode(r, m, message, out [, detail])
```

**Inputs:** `r`; `m`; `message`, a number below `2^k`.

**Result:** A codeword of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or the message is too large.

### rm_decode

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

```fortran
code = ffc_rm_decode(r, m, word, out [, detail])
```

**Inputs:** `r`; `m`; `word`, a number below `2^(2^m)`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).

## Bounds on codes

### sphere_volume

**In plain words:** Counts the words that differ from a given word in at most `r` places.

```fortran
code = ffc_sphere_volume(q, n, r, out [, detail])
```

**Inputs:** `q`, at least 2; `n`, a length from 0; `r`, from 0 to `n`.

**Result:** A whole number.

**It fails when:** `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.

### singleton_bound

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

```fortran
code = ffc_singleton_bound(q, n, d, out [, detail])
```

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords, `q^(n - d + 1)`.

**It fails when:** An input is outside its range, or the result is too large.

### hamming_bound

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

```fortran
code = ffc_hamming_bound(q, n, d, out [, detail])
```

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the result is too large.

### gilbert_varshamov_bound

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

```fortran
code = ffc_gilbert_varshamov_bound(q, n, d, out [, detail])
```

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** A whole number.

**It fails when:** An input is outside its range, or the result is too large.

### plotkin_bound

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

```fortran
code = ffc_plotkin_bound(n, d, out [, detail])
```

**Inputs:** `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the bound does not hold for these values.

### griesmer_length

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

```fortran
code = ffc_griesmer_length(q, k, d, out [, detail])
```

**Inputs:** `q`, at least 2; `k`, at least 1; `d`, at least 1.

**Result:** The least length.

**It fails when:** An input is outside its range, or the result is too large.

## Weights and duals

### weight_distribution

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

```fortran
code = ffc_weight_distribution(field, n, k, generator, generator_len, out, out_cap [, detail])
```

**Inputs:** `field`, the prime; `n`, from 1 to 64; `k`, from 1 to `n`; `generator`, `k` times `n` symbols below `p`; `out`, a list of `n + 1` places.

**Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.

**It fails when:** An input is outside its range, there are too many codewords, or `out` is too short.

### krawtchouk

**In plain words:** Computes a number that you need to move between a code and its dual code.

```fortran
code = ffc_krawtchouk(q, n, j, x, out [, detail])
```

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `j`, from 0 to `n`; `x`, from 0 to `n`.

**Result:** A whole number, which can be negative.

**It fails when:** An input is outside its range, or the result is too large.

### macwilliams

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

```fortran
code = ffc_macwilliams(q, n, k, a, a_len, out, out_cap [, detail])
```

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `k`, the dimension; `a`, the counts of the code, `n + 1` places; `out`, a list of `n + 1` places.

**Result:** The counts of the dual code, written to `out`.

**It fails when:** An input is outside its range, `a` is not a valid count list, or `out` is too short.

## More decoders and counts

### rs_decode_erasures

**In plain words:** Repairs a Reed-Solomon word when you know some damaged places.

```fortran
code = ffc_rs_decode_erasures(field, n, k, alpha, word, word_len, erasures, erasures_len, out, out_cap, out_errors [, detail])
```

**Inputs:** `field`; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `erasures`, the damaged places, counted from 0.

**Result:** `out` holds the `n` repaired symbols and `out_errors` the number of corrected symbols.

**It fails when:** The word has too much damage or an input is out of range.

### qr_generators

**In plain words:** Gives the two polynomials of a binary quadratic-residue code.

```fortran
code = ffc_qr_generators(n, out [, detail])
```

**Inputs:** `n`, the length of the code, a prime for which 2 is a square.

**Result:** `out%g1` and `out%g2`, polynomials written as bits.

**It fails when:** The length has no such code.

### cyclic_encode

**In plain words:** Turns a message into a codeword of a cyclic code.

```fortran
code = ffc_cyclic_encode(n, g, message, out [, detail])
```

**Inputs:** `n`, the length; `g`, the generator polynomial written as bits; `message`, a number of bits.

**Result:** `out`, the codeword written as bits.

**It fails when:** An input is out of range.

### count_irreducible

**In plain words:** Counts the irreducible polynomials of one degree.

```fortran
code = ffc_count_irreducible(field, m, out [, detail])
```

**Inputs:** `field`, the prime; `m`, the degree.

**Result:** `out`, a 128-bit count; `ffc_u128_string(out)` writes it.

**It fails when:** The degree is out of range or the count is too large.

### count_primitive

**In plain words:** Counts the primitive polynomials of one degree.

```fortran
code = ffc_count_primitive(field, m, out [, detail])
```

**Inputs:** `field`, the prime; `m`, the degree.

**Result:** `out`, a count.

**It fails when:** The degree is out of range or the count is too large.

### rm1_decode_ml

**In plain words:** Repairs a first-order Reed-Muller word by finding the nearest codeword.

```fortran
code = ffc_rm1_decode_ml(m, word, out [, detail])
```

**Inputs:** `m`; `word`, a number of `2^m` bits.

**Result:** `out%codeword`, `out%message` and `out%errors`, the number of bits that differ.

**It fails when:** An input is out of range.

### rm1_decode_soft

**In plain words:** Decodes a first-order Reed-Muller word from signal strengths.

```fortran
code = ffc_rm1_decode_soft(m, soft, soft_len, out [, detail])
```

**Inputs:** `m`; `soft`, `2^m` whole numbers, positive for bit 0 and negative for bit 1; `soft_len`, their count.

**Result:** `out%codeword`, `out%message` and `out%errors`.

**It fails when:** An input is out of range.

Not in this language: `Fp::new`, `Fp::modulus`, `Fp::reduce`, `Fp::add`, `Fp::sub`, `Fp::neg`, `Fp::mul`, `Fp::pow`, `Fp::inv`, `Fp::div`, `Fp::order`, `Fp::primitive_root`, `ExtField::new`, `ExtField::add`, `ExtField::sub`, `ExtField::mul`, `ExtField::inv`, `ExtField::pow`, `ExtField::frobenius`, `ExtField::trace`, `ExtField::norm`, `ExtField::min_poly`, `ExtField::order`

## Number-theoretic transform

### ntt

**In plain words:** Turns a list of numbers into its transform, in place.

```fortran
code = ffc_ntt(field, data, data_len, root, out, out_cap, out_len [, detail])
```

**Inputs:** `field`, the prime `p`; `data`, values below `p` (the length is a power of two that divides `p - 1`); `root`, a primitive root of unity of that order; `out`, room for `len(data)` values.

**Result:** `code` is 0 on success. The answer is in `out`; `out_len` is its length.

**It fails when:** `field`, `root` or a value is out of range, or a buffer is too short.

### intt

**In plain words:** Undoes the forward transform and gives back the original list.

```fortran
code = ffc_intt(field, data, data_len, root, out, out_cap, out_len [, detail])
```

**Inputs:** As for `ntt`: the transformed values and the same `root`.

**Result:** `code` is 0 on success. The answer is in `out`; `out_len` is its length.

**It fails when:** `field`, `root` or a value is out of range, or a buffer is too short.

### convolve_mod

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

```fortran
code = ffc_convolve_mod(field, a, a_len, b, b_len, out, out_cap, scratch, scratch_cap, out_len [, detail])
```

**Inputs:** `field`, the prime `p`; `a` and `b`, coefficients with the lowest first; `out` and `scratch`, each with room for the next power of two at or above the product length (`len(a) + len(b) - 1`). The answer has `len(a) + len(b) - 1` values.

**Result:** `code` is 0 on success. The answer is in `out`; `out_len` is its length.

**It fails when:** `field`, `root` or a value is out of range, or a buffer is too short.

### ntt_root

**In plain words:** Finds a number that you can use as the root for a transform of a given length.

```fortran
code = ffc_ntt_root(field, n, out [, detail])
```

**Inputs:** `field`, the prime `p`; `n`, the transform length, a power of two that divides `p - 1`.

**Result:** `code` is 0 on success. `out` is a number below `p` whose order is `n`.

**It fails when:** `n` is zero, is not a power of two, or does not divide `p - 1`.

### convolve_cyclic_mod

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

```fortran
code = ffc_convolve_cyclic_mod(field, a, a_len, b, b_len, out, out_cap, scratch, scratch_cap, out_len [, detail])
```

**Inputs:** `field`, the prime `p`; `a` and `b`, values below `p`, both of the length `n`, a power of two that divides `p - 1`; `out` and `scratch`, each with room for `n` values.

**Result:** `code` is 0 on success. The answer is in `out`; `out_len` is `n`.

**It fails when:** `field` or a value is out of range, the lengths differ, or a buffer is too short.

### Reed-Solomon over GF(2^m)

The field is given by two arguments: `m` (an `integer(c_size_t)`) and `polynomial` (an `integer(c_int32_t)`). Fortran has no unsigned integer. A symbol is an `integer(c_int16_t)` with the same bits as the `uint16_t` of C (bytes: `integer(c_int8_t)`). A symbol of 32768 or more is a negative number. Use `ffc_from_unsigned16` and `ffc_to_unsigned16` to convert it. A symbol list may be an array; the length goes in a separate `_len` or `_cap` argument. Erasure positions start at 0 and are `integer(c_size_t)`. Every function returns `code`, 0 on success; the optional last argument `detail` holds the diagnostic. Use `ffc_error_kind(code)` to get the kind, for example `FFC_INVALID_INPUT`, `FFC_NO_INVERSE` or `FFC_DECODING_FAILURE`.

```fortran
code = ffc_gf2m_add(m, polynomial, a, b, out [, detail])
code = ffc_gf2m_mul(m, polynomial, a, b, out [, detail])
code = ffc_gf2m_pow(m, polynomial, a, e, out [, detail])
code = ffc_gf2m_inv(m, polynomial, a, out [, detail])
code = ffc_gf2m_fill_tables(m, polynomial, exp, exp_cap, log, log_cap [, detail])
code = ffc_gf2m_mul_tables(m, polynomial, exp, exp_len, log, log_len, a, b, out [, detail])
code = ffc_rs2m_generator(m, polynomial, parity, first_root, out, out_cap, out_len [, detail])
code = ffc_rs2m_encode(m, polynomial, n, k, first_root, message, message_len, out, out_cap, scratch, scratch_cap [, detail])
code = ffc_rs2m_syndromes(m, polynomial, n, k, first_root, word, word_len, out, out_cap [, detail])
code = ffc_rs2m_decode(m, polynomial, n, k, first_root, word, word_len, erasures, erasures_len, out, out_cap, scratch, scratch_cap, out_errors [, detail])
code = ffc_rs2m_encode_bytes(...)       ! as ffc_rs2m_encode, with message and out as bytes (m = 8)
code = ffc_rs2m_syndromes_bytes(...)    ! as ffc_rs2m_syndromes, with word as bytes (m = 8)
code = ffc_rs2m_decode_bytes(...)       ! as ffc_rs2m_decode, with word and out as bytes (m = 8)
```

**In plain words:** The arithmetic of the field with 2^m elements and Reed-Solomon codes over it: a codeword has `n` symbols, parity first, and `k` message symbols.

**Inputs:** `m`, from 2 to 16; `polynomial`, the field polynomial as a bit pattern; symbols below 2^m. `fill_tables` needs `2**m` entries in each table. `scratch` needs `2*(n-k)+1` entries for encoding and `8*(n-k+1)` entries for decoding.

**Result:** `code` is 0 on success. The answer is in `out`; `out_errors` counts the corrected symbols.

**It fails when:** a symbol or an argument is out of range, a buffer is too short, the symbol to invert is 0 (`FFC_NO_INVERSE`), or the word has more errors than the code can correct (`FFC_DECODING_FAILURE`).

The test `fortran/test/gf2m_rs2m.f90` replays `tests/data/rs_gf2m.tsv` and reads the C header: it fails and names a function that the module does not bind.

## Release notes

- 0.1.1: first Fortran module.

## Source

[The source folder](https://github.com/ricemath/ricemath-finite-fields-codes/tree/main/fortran)

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

