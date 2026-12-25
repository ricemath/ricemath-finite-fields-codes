# ricemathfinitefieldscodes, for R

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again.

The R package calls the C library of the project. It gives the same results as the other languages.

## Install

You need R 4.0 or later, a C compiler, GNU make and Rust (to build the C library). Steps:

```sh
git clone https://github.com/ricemath/ricemath-finite-fields-codes
cd ricemath-finite-fields-codes
cargo build --release -p ricemath-finite-fields-codes-capi
export RICEMATH_FFC_INCLUDE=$PWD/capi/include
export RICEMATH_FFC_LIBDIR=$PWD/target/release
export LD_LIBRARY_PATH=$RICEMATH_FFC_LIBDIR
R CMD INSTALL r
```

Then use `library(ricemathfinitefieldscodes)` in R. The package is not on CRAN.

## Quick start

This program multiplies two polynomials in the field of 7. It writes `(1 + 2x)(3 + 4x)`.

```r
library(ricemathfinitefieldscodes)
print(poly_mul(7, c(1, 2), c(3, 4)))
```

```text
[1] 3 3 1
```

The result `3 + 3x + x^2` has the coefficients from the lowest power to the highest.

This example encodes a message with a Reed-Solomon code and repairs one wrong symbol.

```r
library(ricemathfinitefieldscodes)
cw <- rs_encode(7, 6, 2, 3, c(1, 2))
print(cw)
bad <- cw
bad[3] <- (bad[3] + 1) %% 7
print(rs_decode(7, 6, 2, 3, bad))
```

```text
[1] 5 0 6 3 1 2
$out
[1] 5 0 6 3 1 2

$errors
[1] 1

```

## How to read an error

A function that rejects its input stops with an R condition of the class `ricemath_error`. Your R session goes on. The condition has `kind`, `field`, `reason` and `status`. Catch it with `tryCatch`.

```r
library(ricemathfinitefieldscodes)
e <- tryCatch(rs_encode(7, 6, 2, 3, c(1, 2, 3)), error = function(e) e)
print(conditionMessage(e))
print(e$kind)
```

```text
[1] "invalid_input (message): wrong number of symbols"
[1] "invalid_input"
```

The message names the kind of the error, the input in brackets and the reason. `error_kind_name(code)` gives the name of a status code. An argument that is not a whole number (for example `-1` or `1.5`) gives an ordinary R error.

## Number types

All values are exact whole numbers. The package uses no rounding and no tolerance.

- A number argument is a whole number, zero or more, up to 2^53 (about 9e15). For a larger value, write it as text of digits, for example `"18446744073709551615"`.
- A polynomial or a word of symbols is a vector of numbers. The coefficients go from the lowest power to the highest. Each one is below the prime `p`.
- A binary word or message (Hamming, BCH, Reed-Muller) is one number, with bit `i` at place `i`.
- A result that can be larger than 2^53 comes back as text of digits.

## Functions

Each section gives the call, the inputs, and the result. The first argument `field` is the prime `p` of the number system. The page of the library for all languages is [functions.md](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/functions.md).

Not in this language: Fp::new, Fp::modulus, Fp::reduce, Fp::add, Fp::sub, Fp::neg, Fp::mul, Fp::pow, Fp::inv, Fp::div, Fp::order, Fp::primitive_root, ExtField::new, ExtField::add, ExtField::sub, ExtField::mul, ExtField::inv, ExtField::pow, ExtField::frobenius, ExtField::trace, ExtField::norm, ExtField::min_poly, ExtField::order, ntt_root, convolve_cyclic_mod

Reed-Solomon over GF(2^m) is in R: see the section "Reed-Solomon codes over GF(2^m)" below. The functions take the field as `m` and `poly`, not as one `field` prime.

The C library has no call for the field types, the extension fields, `ntt_root` and `convolve_cyclic_mod` yet, so the R package has none. For a field, give the prime to the polynomial functions, for example `poly_eval(7, c(1, 1), 5)`.

## Numbers and polynomials

### is_prime

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**Call:** `is_prime(n)`

**Inputs:** `n`, a whole number.

**Result:** TRUE or FALSE.

### poly_degree

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

**Call:** `poly_degree(a)`

**Inputs:** `a`, a polynomial: a number vector of coefficients, lowest power first, each below `p`.

**Result:** the degree (a number); NA for the zero polynomial.

### poly_add

**In plain words:** Adds two polynomials.

**Call:** `poly_add(field, a, b)`

**Inputs:** `field`, the prime `p`; `a` and `b`, polynomials.

**Result:** the sum, a polynomial without trailing zeros.

### poly_sub

**In plain words:** Subtracts one polynomial from another.

**Call:** `poly_sub(field, a, b)`

**Inputs:** `field`, the prime `p`; `a` and `b`, polynomials.

**Result:** the difference, a polynomial.

### poly_scale

**In plain words:** Multiplies each coefficient of a polynomial by one number.

**Call:** `poly_scale(field, a, c)`

**Inputs:** `field`; `a`, a polynomial; `c`, a number below `p`.

**Result:** the polynomial with every coefficient times `c`.

### poly_mul

**In plain words:** Multiplies two polynomials.

**Call:** `poly_mul(field, a, b)`

**Inputs:** `field`; `a` and `b`, polynomials.

**Result:** the product, a polynomial.

### poly_div_rem

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

**Call:** `poly_div_rem(field, a, b)`

**Inputs:** `field`; `a` and `b`, polynomials; `b` is not zero.

**Result:** a list with `q` (the quotient) and `r` (the remainder).

### poly_rem

**In plain words:** Gives the remainder when you divide one polynomial by another.

**Call:** `poly_rem(field, a, b)`

**Inputs:** `field`; `a` and `b`, polynomials; `b` is not zero.

**Result:** the remainder, a polynomial.

### poly_monic

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

**Call:** `poly_monic(field, a)`

**Inputs:** `field`; `a`, a polynomial that is not zero.

**Result:** the polynomial scaled so that its highest coefficient is 1.

### poly_gcd

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

**Call:** `poly_gcd(field, a, b)`

**Inputs:** `field`; `a` and `b`, polynomials.

**Result:** the monic greatest common divisor.

### poly_eval

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

**Call:** `poly_eval(field, a, x)`

**Inputs:** `field`; `a`, a polynomial; `x`, a number below `p`.

**Result:** a number from 0 to `p` - 1.

### poly_derivative

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

**Call:** `poly_derivative(field, a)`

**Inputs:** `field`; `a`, a polynomial.

**Result:** the formal derivative, a polynomial.

### poly_mul_mod

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

**Call:** `poly_mul_mod(field, a, b, m)`

**Inputs:** `field`; `a` and `b`, polynomials; `m`, the modulus polynomial.

**Result:** the remainder of `a * b` divided by `m`.

### poly_pow_mod

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

**Call:** `poly_pow_mod(field, a, e, m)`

**Inputs:** `field`; `a`, a polynomial; `e`, the power (a whole number, zero or more); `m`, the modulus polynomial.

**Result:** the remainder of `a` to the power `e` divided by `m`.

### ntt

**In plain words:** Turns a list of numbers into its transform, in place.

**Call:** `ntt(field, data, root)`

**Inputs:** `field`; `data`, `n` numbers below `p` (`n` is a power of two that divides `p - 1`); `root`, a number of order `n` in the field. Each number is a whole number up to 2^53, or text of digits for a larger value.

**Result:** a vector of `n` numbers.

**It fails when:** the length is not a power of two or does not divide `p - 1`, a value is not below `p`, `root` does not have order `n`, or a number is above 2^53 and not given as text.

**Example:** `ntt(17, c(1, 2, 3, 4), 4)` gives `10 7 15 6`.

### intt

**In plain words:** Undoes the forward transform and gives back the original list.

**Call:** `intt(field, data, root)`

**Inputs:** the same as `ntt`; give the same `root`.

**Result:** a vector of `n` numbers.

**It fails when:** the same cases as `ntt`.

**Example:** `intt(17, c(10, 7, 15, 6), 4)` gives `1 2 3 4`.

### convolve_mod

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

**Call:** `convolve_mod(field, a, b)`

**Inputs:** `field`; `a` and `b`, non-empty vectors of numbers below `p`. The power of two at or above `length(a) + length(b) - 1` must divide `p - 1`.

**Result:** a vector of `length(a) + length(b) - 1` numbers.

**It fails when:** an input is empty, a value is not below `p`, the power of two does not divide `p - 1`, or a number is above 2^53 and not given as text.

**Example:** `convolve_mod(17, c(1, 2), c(3, 4, 5))` gives `3 10 13 10`.

### ntt_root

**In plain words:** Finds a root of unity of order `n` in GF(p). Use it as the `root` of `ntt` and `intt`.

**Call:** `ntt_root(field, n)`

**Inputs:** `field`; `n`, a power of two that divides `p - 1`.

**Result:** one number below `p`.

**It fails when:** `n` is not a power of two, `n` does not divide `p - 1`, or a number is above 2^53 and not given as text.

**Example:** `ntt_root(17, 4)` gives a number `r` with `r^4 = 1 (mod 17)` and `r^2` not equal to 1.

### convolve_cyclic_mod

**In plain words:** Multiplies two polynomials mod a prime and wraps the product at length `n`, so the result has the same length as the inputs.

**Call:** `convolve_cyclic_mod(field, a, b)`

**Inputs:** `field`; `a` and `b`, vectors of numbers below `p` with the same length `n`. `n` must be a power of two that divides `p - 1`.

**Result:** a vector of `n` numbers.

**It fails when:** the lengths differ, `n` is not a power of two that divides `p - 1`, a value is not below `p`, or a number is above 2^53 and not given as text.

**Example:** `convolve_cyclic_mod(17, c(1, 2, 0, 0), c(3, 4, 0, 0))` gives `3 10 8 0`.

### factor

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**Call:** `poly_factor(field, f)`

**Inputs:** `field`; `f`, a polynomial.

**Result:** a list of the irreducible factors; each has `coeffs` and `multiplicity`.

## Irreducible and primitive polynomials

### is_irreducible

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**Call:** `is_irreducible(field, f)`

**Inputs:** `field`; `f`, a polynomial.

**Result:** TRUE or FALSE.

### is_primitive

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

**Call:** `is_primitive(field, f)`

**Inputs:** `field`; `f`, a polynomial.

**Result:** TRUE or FALSE.

### order_of_x

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

**Call:** `order_of_x(field, f)`

**Inputs:** `field`; `f`, a polynomial.

**Result:** the order of `x` modulo `f`, a whole number (text when large).

### first_irreducible

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**Call:** `first_irreducible(field, m)`

**Inputs:** `field`; `m`, the degree.

**Result:** the first monic irreducible polynomial of degree `m`.

### first_primitive

**In plain words:** Finds the first primitive polynomial of a given degree.

**Call:** `first_primitive(field, m)`

**Inputs:** `field`; `m`, the degree.

**Result:** the first monic primitive polynomial of degree `m`.

### count_irreducible

**In plain words:** Counts the monic irreducible polynomials of one degree.

**Call:** `count_irreducible(field, m)`

**Inputs:** `field`; `m`, the degree.

**Result:** how many monic irreducible polynomials of degree `m` exist (text of digits).

### count_primitive

**In plain words:** Counts the monic primitive polynomials of one degree.

**Call:** `count_primitive(field, m)`

**Inputs:** `field`; `m`, the degree.

**Result:** how many monic primitive polynomials of degree `m` exist (text of digits).

## Factoring

### squarefree_factorization

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**Call:** `squarefree_factorization(field, f)`

**Inputs:** `field`; `f`, a polynomial.

**Result:** a list of factors; each has `coeffs` and `multiplicity`.

### distinct_degree_factorization

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**Call:** `distinct_degree_factorization(field, f)`

**Inputs:** `field`; `f`, a squarefree polynomial.

**Result:** a list of factors; each has `coeffs` and `multiplicity`.

### equal_degree_factorization

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**Call:** `equal_degree_factorization(field, f, d)`

**Inputs:** `field`; `f`, a squarefree polynomial; `d`, the common degree of the factors.

**Result:** a list of factors; each has `coeffs` and `multiplicity`.

## Hamming codes

### hamming_encode

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

**Call:** `hamming_encode(r, message)`

**Inputs:** `r`, the number of check bits, 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** the codeword of `2^r - 1` bits, as text of digits.

### hamming_syndrome

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**Call:** `hamming_syndrome(r, word)`

**Inputs:** `r`; `word`, a number with `2^r - 1` bits.

**Result:** the syndrome, a number from 0 to `2^r - 1`.

### hamming_decode

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

**Call:** `hamming_decode(r, word)`

**Inputs:** `r`; `word`, a number with `2^r - 1` bits.

**Result:** a list with `codeword`, `message` and `errors` (0 or 1).

### extended_hamming_encode

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**Call:** `extended_hamming_encode(r, message)`

**Inputs:** `r`, 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** the codeword of `2^r` bits, as text.

### extended_hamming_decode

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**Call:** `extended_hamming_decode(r, word)`

**Inputs:** `r`; `word`, a number with `2^r` bits.

**Result:** a list with `codeword`, `message` and `errors`.

## BCH and cyclic codes

### bch_generator

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**Call:** `bch_generator(m, prim, t)`

**Inputs:** `m`, the field size exponent; `prim`, a primitive polynomial written as bits; `t`, the number of errors to repair.

**Result:** the generator polynomial, as text of bits.

### bch_dimension

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**Call:** `bch_dimension(m, prim, t)`

**Inputs:** `m`; `prim`; `t`.

**Result:** the number of message bits.

### bch_encode

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**Call:** `bch_encode(m, prim, t, message)`

**Inputs:** `m`; `prim`; `t`; `message`, a number of at most `k` bits.

**Result:** the codeword, as text.

### bch_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**Call:** `bch_syndromes(m, prim, t, word)`

**Inputs:** `m`; `prim`; `t`; `word`, a number of `n` bits.

**Result:** the syndromes, a vector (text of digits).

### bch_decode

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**Call:** `bch_decode(m, prim, t, word)`

**Inputs:** `m`; `prim`; `t`; `word`, a number of `n` bits.

**Result:** a list with `codeword`, `message` and `errors`.

### qr_generators

**In plain words:** Gives the two generator polynomials of the binary quadratic-residue code of a prime length.

**Call:** `qr_generators(n)`

**Inputs:** `n`, a prime that gives a quadratic-residue code.

**Result:** a list with `g1` and `g2`, two generator polynomials (text).

### cyclic_encode

**In plain words:** Turns a message into a codeword with a generator polynomial of a binary cyclic code.

**Call:** `cyclic_encode(n, g, message)`

**Inputs:** `n`; `g`, a generator; `message`.

**Result:** the codeword (text).

## Reed-Solomon codes

### rs_generator

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**Call:** `rs_generator(field, n, k, alpha)`

**Inputs:** `field`; `n`, the word length; `k`, the message length; `alpha`, a number below `p` whose order is `n`.

**Result:** the generator polynomial.

### rs_encode

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**Call:** `rs_encode(field, n, k, alpha, message)`

**Inputs:** `field`; `n`; `k`; `alpha`; `message`, a vector of `k` symbols below `p`.

**Result:** the codeword, a vector of `n` symbols.

### rs_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**Call:** `rs_syndromes(field, n, k, alpha, word)`

**Inputs:** `field`; `n`; `k`; `alpha`; `word`, a vector of `n` symbols.

**Result:** the `n - k` syndromes, a vector.

### rs_decode

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**Call:** `rs_decode(field, n, k, alpha, word)`

**Inputs:** `field`; `n`; `k`; `alpha`; `word`, a vector of `n` symbols.

**Result:** a list with `out` (the repaired word) and `errors` (the number of repaired symbols).

### rs_decode_erasures

**In plain words:** Repairs a Reed-Solomon word when you also know which places are wrong.

**Call:** `rs_decode_erasures(field, n, k, alpha, word, erasures)`

**Inputs:** `field`; `n`; `k`; `alpha`; `word`; `erasures`, the places that are known to be wrong (counted from 0).

**Result:** a list with `out` and `errors`.

## Reed-Solomon codes over GF(2^m)

These functions use a field of `2^m` symbols that a number `poly` defines (for example `m = 8`, `poly = 285`). A condition of class `ricemath_error` reports a bad input, as for the other functions.

### gf2m_add

**In plain words:** Adds two symbols of GF(2^m). The sum is the bitwise exclusive or.

**Call:** `gf2m_add(m, poly, a, b)`

**Inputs:** `m`, the field degree (1 to 16); `poly`, the field polynomial as a number; `a` and `b`, symbols below `2^m`.

**Result:** the sum, one number.

**It fails when:** `poly` or a symbol is not valid.

### gf2m_mul

**In plain words:** Multiplies two symbols of GF(2^m) modulo the field polynomial.

**Call:** `gf2m_mul(m, poly, a, b)`

**Inputs:** `m`; `poly`; `a` and `b`, symbols.

**Result:** the product, one number.

**It fails when:** `poly` or a symbol is not valid.

### gf2m_pow

**In plain words:** Raises a symbol of GF(2^m) to a power.

**Call:** `gf2m_pow(m, poly, a, e)`

**Inputs:** `m`; `poly`; `a`, a symbol; `e`, the exponent (a number, or text for more than 2^53).

**Result:** the power, one number.

**It fails when:** `poly` or `a` is not valid.

### gf2m_inv

**In plain words:** Gives the inverse of a non-zero symbol of GF(2^m).

**Call:** `gf2m_inv(m, poly, a)`

**Inputs:** `m`; `poly`; `a`, a symbol.

**Result:** the inverse, one number.

**It fails when:** `a` is zero, or `poly` or `a` is not valid.

### gf2m_fill_tables

**In plain words:** Makes the exponent table and the logarithm table of GF(2^m).

**Call:** `gf2m_fill_tables(m, poly)`

**Inputs:** `m`; `poly`.

**Result:** a list with `exp` and `log`, each of `2^m` numbers.

**It fails when:** `m` or `poly` is not valid.

### gf2m_mul_tables

**In plain words:** Multiplies two symbols with the tables of `gf2m_fill_tables`.

**Call:** `gf2m_mul_tables(m, poly, exp, log, a, b)`

**Inputs:** `m`; `poly`; `exp` and `log`, the tables; `a` and `b`, symbols.

**Result:** the product, one number.

**It fails when:** A table is too short, or a symbol is not valid.

### rs2m_generator

**In plain words:** Gives the generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first.

**Call:** `rs2m_generator(m, poly, parity, first_root)`

**Inputs:** `m`; `poly`; `parity`, the number of check symbols `n - k`; `first_root`, the exponent of the first root.

**Result:** the coefficients, `parity + 1` numbers.

**It fails when:** The field or the code is not valid.

### rs2m_encode

**In plain words:** Turns a message into a Reed-Solomon codeword over GF(2^m). The check symbols come first.

**Call:** `rs2m_encode(m, poly, n, k, first_root, message)`

**Inputs:** `m`; `poly`; `n`; `k`; `first_root`; `message`, a vector of `k` symbols.

**Result:** the codeword, a vector of `n` symbols.

**It fails when:** The code is not valid, or the message has not `k` symbols below `2^m`.

### rs2m_syndromes

**In plain words:** Computes the `n - k` check values of a word over GF(2^m). They are all zero when the word has no damage.

**Call:** `rs2m_syndromes(m, poly, n, k, first_root, word)`

**Inputs:** `m`; `poly`; `n`; `k`; `first_root`; `word`, a vector of `n` symbols.

**Result:** a vector of `n - k` numbers.

**It fails when:** The code or the word is not valid.

### rs2m_decode

**In plain words:** Corrects errors and known erasures of a Reed-Solomon word over GF(2^m).

**Call:** `rs2m_decode(m, poly, n, k, first_root, word, erasures = numeric(0))`

**Inputs:** `m`; `poly`; `n`; `k`; `first_root`; `word`, `n` symbols; `erasures`, the erased places (from 0).

**Result:** a list with `out`, the corrected word, and `errors`, the count of corrected symbols.

**It fails when:** The code is not valid, a place is not below `n`, or the word has too many errors (`decoding_failure`).

### rs2m_encode_bytes

**In plain words:** Reed-Solomon encoding on bytes over GF(2^8). The check symbols come first.

**Call:** `rs2m_encode_bytes(m, poly, n, k, first_root, message)`

**Inputs:** `m` = 8; `poly`; `n`; `k`; `first_root`; `message`, `k` numbers from 0 to 255.

**Result:** the codeword, `n` numbers from 0 to 255.

**It fails when:** The field is not GF(2^8), or the code or message is not valid.

### rs2m_syndromes_bytes

**In plain words:** Computes the `n - k` check values of a byte word over GF(2^8).

**Call:** `rs2m_syndromes_bytes(m, poly, n, k, first_root, word)`

**Inputs:** `m` = 8; `poly`; `n`; `k`; `first_root`; `word`, `n` bytes.

**Result:** a vector of `n - k` numbers.

**It fails when:** The field is not GF(2^8), or the code or word is not valid.

### rs2m_decode_bytes

**In plain words:** Corrects errors and known erasures of a byte word over GF(2^8).

**Call:** `rs2m_decode_bytes(m, poly, n, k, first_root, word, erasures = numeric(0))`

**Inputs:** `m` = 8; `poly`; `n`; `k`; `first_root`; `word`, `n` bytes; `erasures`, the erased places.

**Result:** a list with `out`, the corrected bytes, and `errors`, the count of corrected symbols.

**It fails when:** The code is not valid, a place is not below `n`, or the word has too many errors (`decoding_failure`).

## Reed-Muller codes

### rm_dimension

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**Call:** `rm_dimension(r, m)`

**Inputs:** `r`, the order; `m`, the number of variables.

**Result:** the number of message bits.

### rm_generator

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**Call:** `rm_generator(r, m)`

**Inputs:** `r`; `m`.

**Result:** the rows of the generator, each a number of `2^m` bits (text).

### rm_encode

**In plain words:** Turns a message into a Reed-Muller codeword.

**Call:** `rm_encode(r, m, message)`

**Inputs:** `r`; `m`; `message`.

**Result:** the codeword of `2^m` bits, as text.

### rm_decode

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**Call:** `rm_decode(r, m, word)`

**Inputs:** `r`; `m`; `word`, a number of `2^m` bits.

**Result:** a list with `codeword`, `message` and `errors`.

### rm1_decode_ml

**In plain words:** Repairs a word of the first-order Reed-Muller code by the closest codeword.

**Call:** `rm1_decode_ml(m, word)`

**Inputs:** `m`; `word`.

**Result:** a list with `codeword`, `message` and `errors`.

### rm1_decode_soft

**In plain words:** Repairs a first-order Reed-Muller word from soft values, one signed number for each bit.

**Call:** `rm1_decode_soft(m, soft)`

**Inputs:** `m`; `soft`, one signed whole number per bit (positive for 0).

**Result:** a list with `codeword`, `message` and `errors`.

## Bounds on codes

### sphere_volume

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**Call:** `sphere_volume(q, n, r)`

**Inputs:** `q`, the symbol count; `n`, the length; `r`, the radius.

**Result:** the number of words within distance `r` (text of digits).

### singleton_bound

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**Call:** `singleton_bound(q, n, d)`

**Inputs:** `q`; `n`; `d`, the minimum distance.

**Result:** the largest number of codewords, `q^(n - d + 1)` (text).

### hamming_bound

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**Call:** `hamming_bound(q, n, d)`

**Inputs:** `q`; `n`; `d`.

**Result:** the largest number of codewords (text).

### gilbert_varshamov_bound

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**Call:** `gilbert_varshamov_bound(q, n, d)`

**Inputs:** `q`; `n`; `d`.

**Result:** the number of codewords that a code can reach (text).

### plotkin_bound

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**Call:** `plotkin_bound(n, d)`

**Inputs:** `n`; `d`.

**Result:** the largest number of binary codewords (text).

### griesmer_length

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**Call:** `griesmer_length(q, k, d)`

**Inputs:** `q`; `k`, the message length; `d`.

**Result:** the least word length (text).

## Weights and duals

### weight_distribution

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**Call:** `weight_distribution(field, n, k, generator)`

**Inputs:** `field`; `n`; `k`; `generator`, a vector of `k * n` symbols, row by row.

**Result:** the counts: place `i` holds the number of codewords of weight `i` (text).

### krawtchouk

**In plain words:** Computes a number that you need to move between a code and its dual code.

**Call:** `krawtchouk(q, n, j, x)`

**Inputs:** `q`; `n`; `j`; `x`.

**Result:** the Krawtchouk number, a whole number that can be negative (text).

### macwilliams

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

**Call:** `macwilliams(q, n, k, a)`

**Inputs:** `q`; `n`; `k`; `a`, the weight counts of the code.

**Result:** the weight counts of the dual code (text).

## Version

`library_version()` gives the version of the C library as text, for example `"0.1.2"`.

## Release notes

- **Unreleased:** the R package is new. It has the polynomial, factoring, Hamming, BCH, Reed-Solomon, Reed-Muller, bound and weight functions of the library. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md).

## Help

If something does not work, or a page is unclear, open an issue: https://github.com/ricemath/ricemath-finite-fields-codes/issues

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
