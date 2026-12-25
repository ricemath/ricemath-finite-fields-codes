# Finite fields and codes for Java

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic in finite fields and builds codes that repair damaged data.
It supports Hamming, BCH, Reed-Solomon and Reed-Muller codes, polynomials and code bounds.
All mathematical results are integers. There is no rounding tolerance.

## Install

The package is not on Maven Central yet. Until then, build it from the source.

Use a 64-bit JDK 22 or later. There is no third-party Java dependency.
Build the C shared library and compile the Java source from the
[Java directory](https://github.com/ricemath/ricemath-finite-fields-codes/tree/main/java):

```sh
cargo build --offline --locked -j 2 --release -p ricemath-finite-fields-codes-capi
mkdir -p target/java/classes
javac --release 22 -d target/java/classes java/src/main/java/com/ricemath/finitefieldscodes/*.java
jar --create --file target/java/finite-fields-codes.jar -C target/java/classes .
```

Put the jar on your class path. Set `ricemath.finite-fields-codes.lib` to the full path of
`libricemath_finite_fields_codes_capi.so` on Linux,
`libricemath_finite_fields_codes_capi.dylib` on macOS, or
`ricemath_finite_fields_codes_capi.dll` on Windows.
The loader uses that property first, then `RICEMATH_FINITE_FIELDS_CODES_LIB`, then
`/native/<file name>` inside the jar, then `java.library.path` and the system library path.
An explicit property or environment setting must load successfully; it does not silently fall back.
A missing-library error names the property and expected file name.

### Later: Maven Central

When the package is on Maven Central, this command installs it:

Maven:

```xml
<dependency>
  <groupId>com.ricemath</groupId>
  <artifactId>ricemath-finite-fields-codes</artifactId>
  <version>0.1.2</version>
</dependency>
```

Gradle:

```groovy
implementation 'com.ricemath:ricemath-finite-fields-codes:0.1.2'
```

Platforms in the jar: Linux x86_64, Linux aarch64, macOS x86_64, macOS aarch64, Windows x86_64.
The loader reads `native/<os>-<arch>/<file>` from the jar, writes it to a private temporary folder
and removes it at exit. On another platform the error names the platform and the property
`ricemath.finite-fields-codes.lib`; set that property to your own build of the library.
Run Java with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this complete program as `Example.java`:

```java
import com.ricemath.finitefieldscodes.FiniteFieldsCodes;
import com.ricemath.finitefieldscodes.FiniteFieldsCodesException;

/** The complete user-page example. */
public final class Example {
    private Example() { }
    /** Run the example. @param args unused */
    public static void main(String[] args) {
        long word = FiniteFieldsCodes.hammingEncode(3, 5);
        var decoded = FiniteFieldsCodes.hammingDecode(3, word ^ 4);
        System.out.println(word + " " + decoded.message() + " " + decoded.errors());
        try {
            FiniteFieldsCodes.hammingEncode(7, 1);
        } catch (FiniteFieldsCodesException error) {
            System.out.println(error);
        }
    }
}
```

Compile and run it on Linux from the directory containing the source:

```sh
javac --release 22 -cp target/java/finite-fields-codes.jar Example.java
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.finite-fields-codes.lib="$PWD/target/release/libricemath_finite_fields_codes_capi.so" \
  -cp target/java/finite-fields-codes.jar:. Example
```

Output:

```text
45 5 1
com.ricemath.finitefieldscodes.FiniteFieldsCodesException: INVALID_INPUT: r: must be in 2..=6
```

## Errors and values

A rejected input throws `FiniteFieldsCodesException`. Its `kind` enum classifies the error.
`field` names the argument and `reason` explains the problem. The exception also has the C detail
fields `code`, `set`, `expected`, `found`, `index`, `expectedValue` and `foundValue`.
The `set` bits say which numeric fields are present: 1, 2, 4, 8 and 16, in that order.
Status codes are never returned as method results. `code` is available only as diagnostic data.

Every method is static on `FiniteFieldsCodes`. Java `int` holds a C 32-bit integer bit pattern;
use `Integer.toUnsignedLong` to display an unsigned result. Java `long` holds a C 64-bit integer
bit pattern; use `Long.toUnsignedString` to display one. Counts of type `size_t` use `long`.
For an unsigned 128-bit record, the value is `hi * 2^64 + unsigned(lo)`, with `hi` unsigned too.
For a signed 128-bit record, `hi` is signed. These halves can be converted with `BigInteger`.
Polynomial `int[]` values list the constant coefficient first. Polynomial outputs are trimmed; the zero polynomial has an empty coefficient array.
A `field` argument is the prime modulus itself. Boolean tests return integer 0 or 1.
Returned arrays and records belong to Java and remain valid after the call.
Each call uses a confined arena; calls can run on separate threads. Do not mutate input arrays during a call.
There are no floating-point function forms or callbacks in this C API.

## Functions

Unless stated otherwise, inputs, bit masks, counts and results are dimensionless.
The C API exposes the functions below. Prime-field and extension-field object methods are outside this C API.

### isPrime

```java
int isPrime(int n)
```

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**Inputs:** `n`, a whole number from 0 to 4294967295.

**Result:** True when `n` is a prime, and false if not.

**It fails when:** It does not fail.

**Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

### rsGenerator

```java
int[] rsGenerator(int field, long n, long k, int alpha)
```

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**Inputs:** A field; `n`, the length, from 2 to 64; `k`, the number of message symbols, from 1 to `n` - 1; `alpha`, a number of order `n`; `out`, a list of `n - k + 1` places.

**Result:** The generator polynomial, written to `out`.

**It fails when:** `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.

**Method:** It multiplies the factors `x` minus a power of `alpha`.

Java returns the written array; no output buffer or capacity argument is needed.

### rsEncode

```java
int[] rsEncode(int field, long n, long k, int alpha, int[] message)
```

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**Inputs:** A field; `n`; `k`; `alpha`; `message`, `k` symbols below `p`; `out`, a list of `n` places.

**Result:** The codeword, written to `out`.

**It fails when:** The code is not valid, a symbol is not below `p`, or `out` is too short.

**Method:** It divides the shifted message by the generator and subtracts the remainder.

Java returns the written array; no output buffer or capacity argument is needed.

### rsSyndromes

```java
int[] rsSyndromes(int field, long n, long k, int alpha, int[] word)
```

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n - k` places.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word has a wrong length or symbol, or `out` is too short.

**Method:** It puts the powers of `alpha` into the word polynomial.

Java returns the written array; no output buffer or capacity argument is needed.

### rsDecode

```java
DecodedSymbols rsDecode(int field, long n, long k, int alpha, int[] word)
```

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n` places.

**Result:** The number of repaired symbols. The repaired word is in `out`.

**It fails when:** The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).

**Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

Java returns `symbols` and the corrected symbol count `errors`.

### rsDecodeErasures

```java
DecodedSymbols rsDecodeErasures(int field, long n, long k, int alpha, int[] word, long[] erasures)
```

**In plain words:** `rs_decode_erasures`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.

**Inputs:** `field` is the prime modulus. `n` is the code length, `k` the message length and `alpha` an element of order `n`. `word` contains the received symbols. `erasures` contains distinct zero-based symbol indices.

**Result:** A `DecodedSymbols` record with the repaired length-`n` word and the number of corrected symbols. Invalid indices or a word beyond the correction radius raise an exception.

Java returns `symbols` and the corrected symbol count `errors`.

### squarefreeFactorization

```java
Factor[] squarefreeFactorization(int field, int[] f)
```

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial; `out`, a list of factor entries.

**Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

Java returns the written array; no output buffer or capacity argument is needed.

### distinctDegreeFactorization

```java
Factor[] distinctDegreeFactorization(int field, int[] f)
```

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial without a repeated factor; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** `f` has a repeated factor, an input is not valid, or `out` is too short.

**Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

Java returns the written array; no output buffer or capacity argument is needed.

### equalDegreeFactorization

```java
Factor[] equalDegreeFactorization(int field, int[] f, long d)
```

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**Inputs:** A field; `f`, a non-constant polynomial without a repeated factor; `d`, the degree of each factor, which divides the degree of `f`; `out`, a list of factor entries.

**Result:** The number of factors written to `out`.

**It fails when:** `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.

**Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

Java returns the written array; no output buffer or capacity argument is needed.

### factor

```java
Factor[] factor(int field, int[] f)
```

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**Inputs:** A field; `f`, a non-zero polynomial of degree at most 64; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

Java returns the written array; no output buffer or capacity argument is needed.

### weightDistribution

```java
long[] weightDistribution(int field, long n, long k, int[] generator)
```

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**Inputs:** A field; `n`, from 1 to 64; `k`, from 1 to `n`; `generator`, `k` times `n` symbols below `p`; `out`, a list of `n + 1` places.

**Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.

**It fails when:** An input is outside its range, there are too many codewords, or `out` is too short.

**Method:** It makes every codeword from the generator rows and counts its weight.

Java returns the written array; no output buffer or capacity argument is needed.

### krawtchouk

```java
I128 krawtchouk(int q, int n, int j, int x)
```

**In plain words:** Computes a number that you need to move between a code and its dual code.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `j`, from 0 to `n`; `x`, from 0 to `n`.

**Result:** A whole number, which can be negative.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It sums products of binomial numbers with signs.

### macwilliams

```java
long[] macwilliams(int q, long n, int k, long[] a)
```

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `k`, the dimension; `a`, the counts of the code, `n + 1` places; `out`, a list of `n + 1` places.

**Result:** The counts of the dual code, written to `out`.

**It fails when:** An input is outside its range, `a` is not a valid count list, or `out` is too short.

**Method:** It applies the MacWilliams transform with Krawtchouk numbers.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

Java returns the written array; no output buffer or capacity argument is needed.

### polyDegree

```java
Degree polyDegree(int[] a)
```

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

**Inputs:** `a`, a list of coefficients.

**Result:** The degree, or nothing for the zero polynomial.

**It fails when:** It does not fail.

**Method:** It finds the last coefficient that is not zero.

Java returns `value` and `found`; `found` is false for the zero polynomial.

### polyScale

```java
int[] polyScale(int field, int[] a, int c)
```

**In plain words:** Multiplies each coefficient of a polynomial by one number.

**Inputs:** A field; `a`, a list of coefficients below `p`; `c`, a number below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies each coefficient by `c`.

Java returns the written array; no output buffer or capacity argument is needed.

### polyDivRem

```java
DivRem polyDivRem(int field, int[] a, int[] b)
```

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `quotient` and `remainder`, lists to hold the answers.

**Result:** The lengths of the quotient and of the remainder.

**It fails when:** `b` is the zero polynomial, an input is not valid, or an output list is too short.

**Method:** It uses polynomial long division.

Java returns `quotient` and `remainder` coefficient arrays.

### polyEval

```java
int polyEval(int field, int[] a, int x)
```

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

**Inputs:** A field; `a`, a list of coefficients below `p`; `x`, a number below `p`.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Method:** It uses Horner's rule.

### polyMulMod

```java
int[] polyMulMod(int field, int[] a, int[] b, int[] m)
```

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It multiplies and then takes the remainder.

Java returns the written array; no output buffer or capacity argument is needed.

### polyPowMod

```java
int[] polyPowMod(int field, int[] a, long e, int[] m)
```

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

**Inputs:** A field; `a`, a list of coefficients below `p`; `e`, the power, from 0 to 2^64 - 1; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It uses repeated squaring with a remainder at each step.

Java returns the written array; no output buffer or capacity argument is needed.

### bchGenerator

```java
long bchGenerator(int m, int prim, int t)
```

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`, written as bits; `t`, the number of bit errors to repair.

**Result:** The generator polynomial, written as bits.

**It fails when:** `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.

**Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### bchDimension

```java
int bchDimension(int m, int prim, int t)
```

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`; `t`, the number of errors to repair.

**Result:** The number of message bits, `n` minus the degree of the generator.

**It fails when:** The code is not valid, as for the generator.

**Method:** It subtracts the generator degree from `n`.

### bchEncode

```java
long bchEncode(int m, int prim, int t, long message)
```

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `message`, a number below `2^k`, where `k` is the dimension.

**Result:** A codeword of `n` bits.

**It fails when:** The code is not valid, or the message is too large.

**Method:** It shifts the message, divides by the generator and appends the remainder.

### bchSyndromes

```java
int[] bchSyndromes(int m, int prim, int t, long word)
```

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`; `out`, a list for `2t` values.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word is too large, or `out` is too short.

**Method:** It puts the powers of the root into the word polynomial.

Java returns the written array; no output buffer or capacity argument is needed.

### qrGenerators

```java
QrGenerators qrGenerators(int n)
```

**In plain words:** Both generators of the binary quadratic-residue code of length n (bit masks).

**Inputs:** `n` is the binary quadratic-residue code length.

**Result:** A `QrGenerators` record with generator bit masks `g1` and `g2`. Unsupported lengths raise an exception.

### cyclicEncode

```java
long cyclicEncode(int n, long g, long message)
```

**In plain words:** Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).

**Inputs:** `n` is the binary code length. `g` is the generator polynomial as a bit mask. `message` contains the message bits.

**Result:** A systematic codeword bit mask, with parity in the low positions.

### bchDecode

```java
BinaryDecoded bchDecode(int m, int prim, int t, long word)
```

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** The code is not valid, the word is too large, or there are more than `t` wrong bits.

**Method:** It finds the error positions from the syndromes and flips those bits.

### sphereVolume

```java
U128 sphereVolume(int q, int n, int r)
```

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**Inputs:** `q`, at least 2; `n`, a length from 0; `r`, from 0 to `n`.

**Result:** A whole number.

**It fails when:** `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.

**Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### plotkinBound

```java
U128 plotkinBound(int n, int d)
```

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**Inputs:** `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the bound does not hold for these values.

**Method:** It uses the Plotkin formula for `2d > n`.

### griesmerLength

```java
long griesmerLength(int q, int k, long d)
```

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**Inputs:** `q`, at least 2; `k`, at least 1; `d`, at least 1.

**Result:** The least length.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

### hammingEncode

```java
long hammingEncode(int r, long message)
```

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

**Inputs:** `r`, the number of check bits, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r - 1` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Method:** It places the data bits and sets each check bit to the parity of its group.

### hammingSyndrome

```java
int hammingSyndrome(int r, long word)
```

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** A number from 0 to `2^r - 1`.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Method:** It adds, with exclusive or, the positions of all bits that are set.

### hammingDecode

```java
BinaryDecoded hammingDecode(int r, long word)
```

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Method:** It computes the syndrome and flips the bit that it points to.

### extendedHammingEncode

```java
long extendedHammingEncode(int r, long message)
```

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**Inputs:** `r`, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Method:** It encodes with Hamming and adds an overall parity bit.

### extendedHammingDecode

```java
BinaryDecoded extendedHammingDecode(int r, long word)
```

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).

**Method:** It compares the syndrome with the overall parity.

### isIrreducible

```java
int isIrreducible(int field, int[] f)
```

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree from 1 to 64.

**Result:** True or false.

**It fails when:** The degree of `f` is below 1, or a coefficient is not below `p`.

**Method:** It uses the test of Rabin with powers of `x`.

### orderOfX

```java
long orderOfX(int field, int[] f)
```

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

**Inputs:** A field; `f`, a polynomial with a non-zero constant coefficient.

**Result:** A whole number.

**It fails when:** An input is not valid, or `x` has no order modulo `f`.

**Method:** It finds the order from the prime factors of the size of the group.

### isPrimitive

```java
int isPrimitive(int field, int[] f)
```

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree `m` from 1 to 64.

**Result:** True or false.

**It fails when:** An input is not valid.

**Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### firstIrreducible

```java
int[] firstIrreducible(int field, long m)
```

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Method:** It tries monic polynomials in order and tests each one.

Java returns the written array; no output buffer or capacity argument is needed.

### firstPrimitive

```java
int[] firstPrimitive(int field, long m)
```

**In plain words:** Finds the first primitive polynomial of a given degree.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Method:** It tries monic polynomials in order and tests each one.

Java returns the written array; no output buffer or capacity argument is needed.

### countIrreducible

```java
U128 countIrreducible(int field, long m)
```

**In plain words:** Number of monic irreducibles of degree m, as low and high 64-bit halves.

**Inputs:** `field` is a prime modulus and `m` is the positive polynomial degree.

**Result:** A `U128` record counting monic irreducible polynomials of that degree.

### countPrimitive

```java
long countPrimitive(int field, long m)
```

**In plain words:** Number of monic primitive polynomials of degree m.

**Inputs:** `field` is a prime modulus and `m` is the positive polynomial degree.

**Result:** An unsigned 64-bit count of monic primitive polynomials of that degree.

### rmDimension

```java
int rmDimension(int r, int m)
```

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**Inputs:** `r`, from 0 to `m`; `m`, from 1 to 6.

**Result:** The number of message bits.

**It fails when:** `m` is outside 1 to 6, or `r` is above `m`.

**Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### rmGenerator

```java
long[] rmGenerator(int r, int m)
```

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**Inputs:** `r`; `m`; `rows`, a list of places for the rows.

**Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or `rows` is too short.

**Method:** It makes one row for each product of at most `r` variables.

Java returns the written array; no output buffer or capacity argument is needed.

### rmEncode

```java
long rmEncode(int r, int m, long message)
```

**In plain words:** Turns a message into a Reed-Muller codeword.

**Inputs:** `r`; `m`; `message`, a number below `2^k`.

**Result:** A codeword of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or the message is too large.

**Method:** It adds the rows of the generator that the message bits select.

### rmDecode

```java
BinaryDecoded rmDecode(int r, int m, long word)
```

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**Inputs:** `r`; `m`; `word`, a number below `2^(2^m)`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).

**Method:** It uses majority votes, one level after the other.

### rm1DecodeMl

```java
BinaryDecoded rm1DecodeMl(int m, long word)
```

**In plain words:** First-order Reed-Muller maximum-likelihood decoding of a word bit mask.

**Inputs:** `m` gives the length `2^m` of a binary first-order Reed-Muller code. `word` is the received bit mask.

**Result:** A `BinaryDecoded` record chosen by maximum likelihood, with codeword, message and number of differing bits.

### rm1DecodeSoft

```java
BinaryDecoded rm1DecodeSoft(int m, int[] soft)
```

**In plain words:** First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.

**Inputs:** `m` gives the length `2^m`. `soft` contains that many signed integer samples. A positive sample favors bit zero; a negative sample favors bit one.

**Result:** A `BinaryDecoded` record chosen from the first-order Reed-Muller code using the soft samples.

### polyAdd

```java
int[] polyAdd(int field, int[] a, int[] b)
```

**In plain words:** Adds two polynomials.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It adds the coefficients one by one.

Java returns the written array; no output buffer or capacity argument is needed.

### polySub

```java
int[] polySub(int field, int[] a, int[] b)
```

**In plain words:** Subtracts one polynomial from another.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It subtracts the coefficients one by one.

Java returns the written array; no output buffer or capacity argument is needed.

### polyMul

```java
int[] polyMul(int field, int[] a, int[] b)
```

**In plain words:** Multiplies two polynomials.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, the answer has a degree above 64, or `out` is too short.

**Method:** It uses the school method, with a sum for each power.

Java returns the written array; no output buffer or capacity argument is needed.

### polyRem

```java
int[] polyRem(int field, int[] a, int[] b)
```

**In plain words:** Gives the remainder when you divide one polynomial by another.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `out`, a list to hold the answer.

**Result:** The length of the remainder, written to `out`.

**It fails when:** `b` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It does long division and keeps the remainder.

Java returns the written array; no output buffer or capacity argument is needed.

### polyGcd

```java
int[] polyGcd(int field, int[] a, int[] b)
```

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer (a monic polynomial), written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the Euclidean algorithm.

Java returns the written array; no output buffer or capacity argument is needed.

### polyMonic

```java
int[] polyMonic(int field, int[] a)
```

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies by the inverse of the highest coefficient.

Java returns the written array; no output buffer or capacity argument is needed.

### polyDerivative

```java
int[] polyDerivative(int field, int[] a)
```

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies each coefficient by its power and lowers the power by 1.

Java returns the written array; no output buffer or capacity argument is needed.

### singletonBound

```java
U128 singletonBound(int q, int n, int d)
```

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords, `q^(n - d + 1)`.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It computes the power.

### hammingBound

```java
U128 hammingBound(int q, int n, int d)
```

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### gilbertVarshamovBound

```java
U128 gilbertVarshamovBound(int q, int n, int d)
```

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** A whole number.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### errorKind

```java
FiniteFieldsCodesException.Kind errorKind(int code)
```

**In plain words:** Return the low-byte error kind.

**Inputs:** `code` is a C diagnostic status from an exception.

**Result:** The `Kind` enum for the low byte, including `OK` for success and `UNKNOWN_ERROR` for unrecognized kinds.

### errorKindName

```java
String errorKindName(int code)
```

**In plain words:** Return a static null-terminated error kind name.

**Inputs:** `code` is a C diagnostic status from an exception.

**Result:** The stable C error name, such as `invalid_input`, as a Java string.

### version

```java
String version()
```

**In plain words:** Return the static null-terminated library version.

**Inputs:** No inputs.

**Result:** The C library version as a Java string.

Not in this language: Fp::new, Fp::modulus, Fp::reduce, Fp::add, Fp::sub, Fp::neg, Fp::mul, Fp::pow, Fp::inv, Fp::div, Fp::order, Fp::primitive_root, ExtField::new, ExtField::add, ExtField::sub, ExtField::mul, ExtField::inv, ExtField::pow, ExtField::frobenius, ExtField::trace, ExtField::norm, ExtField::min_poly, ExtField::order

All other C header functions have Java methods, including `ntt`, `intt`, `convolveMod`, `nttRoot` and `convolveCyclicMod`.
`errorKind` returns the kind enum; `errorKindName` returns its stable C spelling; `version` returns the library version.

## Release notes

Version 0.1.0 adds the Java 22 FFM binding, exact integer results and structured C diagnostics.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

### ntt

**In plain words:** Turns a list of numbers into its transform, in place.

**Inputs:** `int field`, the prime `p`; `int[] data`, values below `p` (the length is a power of two that divides `p - 1`); `int root`, a primitive root of unity of that order.

**Result:** An `int[]` of the same length as `data`.

**It fails when:** `FiniteFieldsCodesException` with kind `INVALID_INPUT`: the length is not a power of two that divides `p - 1`, a value is not below `p`, or `root` has the wrong order.

### intt

**In plain words:** Undoes the forward transform and gives back the original list.

**Inputs:** `int field`, the prime `p`; `int[] data`, the transformed values; `int root`, the same root that `ntt` used.

**Result:** An `int[]` of the same length as `data`.

**It fails when:** `FiniteFieldsCodesException` with kind `INVALID_INPUT`: the length is not a power of two that divides `p - 1`, a value is not below `p`, or `root` has the wrong order.

### convolveMod

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

**Inputs:** `int field`, the prime `p`; `int[] a` and `int[] b`, coefficients with the lowest first. The binding makes the work buffers.

**Result:** An `int[]` of length `a.length + b.length - 1`.

**It fails when:** `FiniteFieldsCodesException` with kind `INVALID_INPUT`: a value is not below `p`, or the transform length does not divide `p - 1`.

### nttRoot

**In plain words:** Finds a number that you can use as the root for a transform of a given length.

**Inputs:** `int field`, the prime `p`; `long n`, a power of two that divides `p - 1`.

**Result:** An `int`, a primitive root of unity of order `n`.

**It fails when:** `FiniteFieldsCodesException` with kind `INVALID_INPUT`: `n` is not a power of two that divides `p - 1`.

### convolveCyclicMod

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

**Inputs:** `int field`, the prime `p`; `int[] a` and `int[] b`, the same power-of-two length. The binding makes the work buffers.

**Result:** An `int[]` of length `a.length`.

**It fails when:** `FiniteFieldsCodesException` with kind `INVALID_INPUT`: the lengths differ, the length is not a power of two that divides `p - 1`, or a value is not below `p`.

### gf2mAdd

```java
int gf2mAdd(long m, int polynomial, int a, int b)
```

**In plain words:** Adds two symbols of GF(2^m). The sum is the bitwise exclusive or.

**Inputs:** A field (`m`, `polynomial`) and two symbols `a` and `b`, each 0 to 65535.

**Result:** The sum, an `int` symbol.

**It fails when:** The field is not valid or a symbol is not below `2^m`. A symbol outside 0 to 65535 throws `IllegalArgumentException` before the call. The caller gets a `FiniteFieldsCodesException`.

### gf2mMul

```java
int gf2mMul(long m, int polynomial, int a, int b)
```

**In plain words:** Multiplies two symbols of GF(2^m) modulo the field polynomial.

**Inputs:** A field (`m`, `polynomial`) and two symbols `a` and `b`.

**Result:** The product, an `int` symbol.

**It fails when:** The field is not valid or a symbol is not below `2^m`. The caller gets a `FiniteFieldsCodesException`.

### gf2mPow

```java
int gf2mPow(long m, int polynomial, int a, long e)
```

**In plain words:** Raises a symbol of GF(2^m) to a power `e`.

**Inputs:** A field, a symbol `a`, and the exponent `e` (read as unsigned 64-bit).

**Result:** The power, an `int` symbol.

**It fails when:** The field is not valid or `a` is not below `2^m`. The caller gets a `FiniteFieldsCodesException`.

### gf2mInv

```java
int gf2mInv(long m, int polynomial, int a)
```

**In plain words:** Gives the inverse of a non-zero symbol of GF(2^m).

**Inputs:** A field and a symbol `a`.

**Result:** The inverse, an `int` symbol.

**It fails when:** The field is not valid, or `a` is zero or not below `2^m`. The caller gets a `FiniteFieldsCodesException`.

### gf2mFillTables

```java
int[][] gf2mFillTables(long m, int polynomial)
```

**In plain words:** Makes the exponent table and the logarithm table of GF(2^m).

**Inputs:** A field.

**Result:** Two arrays of `2^m` entries: the exponent table, then the logarithm table.

**It fails when:** The field is not valid. The caller gets a `FiniteFieldsCodesException`.

### gf2mMulTables

```java
int gf2mMulTables(long m, int polynomial, int[] exp, int[] log, int a, int b)
```

**In plain words:** Multiplies two symbols with the tables of `gf2mFillTables`.

**Inputs:** A field, the two tables, and two symbols.

**Result:** The product, an `int` symbol.

**It fails when:** The field is not valid or a table is too short. The caller gets a `FiniteFieldsCodesException`.

### rs2mGenerator

```java
int[] rs2mGenerator(long m, int polynomial, long parity, long firstRoot)
```

**In plain words:** Gives the generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first.

**Inputs:** A field, the number of check symbols `parity`, and the exponent `firstRoot` of the first root.

**Result:** The coefficients, `parity + 1` symbols.

**It fails when:** The field or the code is not valid. The caller gets a `FiniteFieldsCodesException`.

### rs2mEncode

```java
int[] rs2mEncode(long m, int polynomial, long n, long k, long firstRoot, int[] message)
```

**In plain words:** Turns a message into a Reed-Solomon codeword over GF(2^m). The check symbols come first.

**Inputs:** A field, `n`, `k`, `firstRoot` and a `message` of `k` symbols.

**Result:** The codeword, `n` symbols.

**It fails when:** The code is not valid or the message has not `k` symbols below `2^m`. The caller gets a `FiniteFieldsCodesException`.

### rs2mSyndromes

```java
int[] rs2mSyndromes(long m, int polynomial, long n, long k, long firstRoot, int[] word)
```

**In plain words:** Gives the `n - k` syndromes of a word over GF(2^m). All zero means a codeword.

**Inputs:** A field, `n`, `k`, `firstRoot` and a `word` of `n` symbols.

**Result:** The `n - k` syndromes.

**It fails when:** The code is not valid or the word has not `n` symbols below `2^m`. The caller gets a `FiniteFieldsCodesException`.

### rs2mDecode

```java
DecodedSymbols rs2mDecode(long m, int polynomial, long n, long k, long firstRoot, int[] word, long[] erasures)
```

**In plain words:** Corrects errors and known erasures of a Reed-Solomon word over GF(2^m).

**Inputs:** A field, `n`, `k`, `firstRoot`, a `word` of `n` symbols and the erasure places.

**Result:** A `DecodedSymbols` record with the corrected word and the count of corrected symbols.

**It fails when:** The code is not valid, an erasure place is not below `n`, or the word has too many errors (decoding failure). The caller gets a `FiniteFieldsCodesException`.

### rs2mEncodeBytes

```java
byte[] rs2mEncodeBytes(long m, int polynomial, long n, long k, long firstRoot, byte[] message)
```

**In plain words:** Reed-Solomon encoding on bytes over GF(2^8). The check symbols come first.

**Inputs:** A field with `m` = 8, `n`, `k`, `firstRoot` and `k` bytes.

**Result:** The codeword, `n` bytes.

**It fails when:** The field is not GF(2^8), the code is not valid, or the message has not `k` bytes. The caller gets a `FiniteFieldsCodesException`.

### rs2mSyndromesBytes

```java
int[] rs2mSyndromesBytes(long m, int polynomial, long n, long k, long firstRoot, byte[] word)
```

**In plain words:** Gives the `n - k` syndromes of a byte word over GF(2^8).

**Inputs:** A field with `m` = 8, `n`, `k`, `firstRoot` and `n` bytes.

**Result:** The `n - k` syndromes.

**It fails when:** The field is not GF(2^8) or the code or word is not valid. The caller gets a `FiniteFieldsCodesException`.

### rs2mDecodeBytes

```java
DecodedBytes rs2mDecodeBytes(long m, int polynomial, long n, long k, long firstRoot, byte[] word, long[] erasures)
```

**In plain words:** Corrects errors and known erasures of a byte word over GF(2^8).

**Inputs:** A field with `m` = 8, `n`, `k`, `firstRoot`, `n` bytes and the erasure places.

**Result:** A `DecodedBytes` record with the corrected bytes and the count of corrected symbols.

**It fails when:** The code is not valid, an erasure place is not below `n`, or the word has too many errors (decoding failure). The caller gets a `FiniteFieldsCodesException`.
