# Finite fields and codes for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic in finite fields and builds codes that repair damaged data.
It supports Hamming, BCH, Reed-Solomon and Reed-Muller codes, polynomials and code bounds.
All mathematical results are integers. There is no rounding tolerance.

This page is for VB.NET on .NET 10 or newer. A Visual Basic program calls the C# assembly
`RiceMath.FiniteFieldsCodes`; there is no second wrapper. VBA in Office is not covered: use the
[Excel page](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md).

## Install

Install the package with this command:

```sh
dotnet add package RiceMath.FiniteFieldsCodes
```

If the registry does not have this version, build it from the source. These steps need the Rust toolchain and the .NET SDK 10 or newer.

1. Build the C library from the root of a copy of this repository:

   ```sh
   cargo build --release -p ricemath-finite-fields-codes-capi
   ```

2. Add a project reference to the C# project in your Visual Basic project file:

   ```xml
   <ProjectReference Include="csharp/src/RiceMath.FiniteFieldsCodes.csproj" />
   ```

3. Set the environment variable `RICEMATH_FINITE_FIELDS_CODES_LIB` to the full path of the C library that step 1 built (`target/release/libricemath_finite_fields_codes_capi.so` on Linux).

When the library is not found, the error names the variable and the expected file name.

## Example

This complete program encodes a number with a Hamming code, repairs one damaged bit and shows an error.

```vb
Imports RiceMath.FiniteFieldsCodes

Module Example
    Sub Main()
        Dim word As ULong = FieldsAndCodes.HammingEncode(3UI, 5UL)
        Dim decoded As BinaryDecoded = FieldsAndCodes.HammingDecode(3UI, word Xor 4UL)
        Console.WriteLine("{0} {1} {2}", word, decoded.Message, decoded.Errors)
        Try
            FieldsAndCodes.HammingEncode(7UI, 1UL)
        Catch failure As FiniteFieldsCodesException
            Console.WriteLine("{0} {1} {2}", failure.Kind, failure.Field, failure.Reason)
        End Try
    End Sub
End Module
```

Output:

```text
45 5 1
InvalidInput r must be in 2..=6
```

The program `vb/tests` checks this page: each function name below must exist in the assembly.

## Errors and values

A rejected input throws `FiniteFieldsCodesException`. Its `Kind` is an `ErrorKind` value.
`Field` names the argument and `Reason` explains the problem. The exception also has the C detail
fields `Code`, `Set`, `Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue`.
Catch it with `Try` and `Catch failure As FiniteFieldsCodesException`.
The process does not stop after an error; you can call the next method.

Every method is shared on `FieldsAndCodes`. Unsigned C integers map to `UInteger`, `ULong` and `UIntPtr`;
write literals with a suffix, for example `3UI` and `5UL`. A 128-bit result has `Lo` and `Hi`; the value is `Hi * 2^64 + Lo`.
Polynomials are `UInteger()` arrays with the constant coefficient first.
A `field` argument is the prime modulus itself. Boolean tests return `Boolean`.
There are no calls that return a measured number with a standard deviation, so this library has no such note to read.
There are no floating-point function forms in this C API.

## Function table

| Function | What it does |
| --- | --- |
| `IsPrime` | Tells you if a number is a prime. You need it before you make a field. |
| `RsGenerator` | Gives the polynomial that all words of a Reed-Solomon code share. |
| `RsEncode` | Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message. |
| `RsSyndromes` | Computes the check values of a received word. They are all zero when the word has no damage. |
| `RsDecode` | Repairs a received word that has up to `(n - k) / 2` wrong symbols. |
| `RsDecodeErasures` | `rs_decode_erasures`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols. |
| `SquarefreeFactorization` | Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring. |
| `DistinctDegreeFactorization` | Groups the factors of a polynomial by their degree. You need it as the second step of factoring. |
| `EqualDegreeFactorization` | Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring. |
| `Factor` | Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of? |
| `WeightDistribution` | Counts how many codewords have each number of non-zero symbols. It shows how good a code is. |
| `Krawtchouk` | Computes a number that you need to move between a code and its dual code. |
| `Macwilliams` | Gives the weight counts of the dual code when you know the weight counts of the code. |
| `PolyDegree` | Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree. |
| `PolyScale` | Multiplies each coefficient of a polynomial by one number. |
| `PolyDivRem` | Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers. |
| `PolyEval` | Puts a number into a polynomial and gives the result. You need it to check if a number is a root. |
| `PolyMulMod` | Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small. |
| `PolyPowMod` | Raises a polynomial to a large power and keeps only the remainder after division by another polynomial. |
| `BchGenerator` | Gives the polynomial that all words of a BCH code share. You need it to build the code. |
| `BchDimension` | Tells you how many message bits one word of a BCH code holds. |
| `BchEncode` | Turns a message into a BCH codeword that can survive a few wrong bits. |
| `BchSyndromes` | Computes the check values of a received word. They are all zero when the word is a codeword. |
| `QrGenerators` | Both generators of the binary quadratic-residue code of length n (bit masks). |
| `CyclicEncode` | Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless). |
| `BchDecode` | Repairs a received word that has up to `t` wrong bits, and gives back the message. |
| `SphereVolume` | Counts the words that differ from a given word in at most `r` places. |
| `PlotkinBound` | Tells you the most codewords of a binary code when the distance is large. |
| `GriesmerLength` | Tells you the shortest length that a code with `k` message symbols and distance `d` can have. |
| `HammingEncode` | Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit. |
| `HammingSyndrome` | Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit. |
| `HammingDecode` | Repairs a received word that has at most one wrong bit, and gives back the message. |
| `ExtendedHammingEncode` | Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong. |
| `ExtendedHammingDecode` | Repairs one wrong bit and reports when two bits are wrong, which it cannot repair. |
| `IsIrreducible` | Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field. |
| `OrderOfX` | Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1. |
| `IsPrimitive` | Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes. |
| `FirstIrreducible` | Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which. |
| `FirstPrimitive` | Finds the first primitive polynomial of a given degree. |
| `CountIrreducible` | Number of monic irreducibles of degree m, as low and high 64-bit halves. |
| `CountPrimitive` | Number of monic primitive polynomials of degree m. |
| `RmDimension` | Tells you how many message bits one word of a Reed-Muller code holds. |
| `RmGenerator` | Gives the rows that make up the code. Any sum of rows is a codeword. |
| `RmEncode` | Turns a message into a Reed-Muller codeword. |
| `RmDecode` | Repairs a received word that has some wrong bits, and gives back the message. |
| `Rm1DecodeMl` | First-order Reed-Muller maximum-likelihood decoding of a word bit mask. |
| `Rm1DecodeSoft` | First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero. |
| `PolyAdd` | Adds two polynomials. |
| `PolySub` | Subtracts one polynomial from another. |
| `PolyMul` | Multiplies two polynomials. |
| `PolyRem` | Gives the remainder when you divide one polynomial by another. |
| `PolyGcd` | Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor. |
| `PolyMonic` | Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form. |
| `PolyDerivative` | Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors. |
| `SingletonBound` | Tells you the most codewords that a code of a given length and distance can have, by a simple rule. |
| `HammingBound` | Tells you the most codewords that a code can have if the spheres around the codewords must not overlap. |
| `GilbertVarshamovBound` | Tells you how many codewords a code can surely have. A code of this size always exists. |
| `Version` | Return the static null-terminated library version. |
| `Ntt` | Turns a list of numbers into its transform, in place. |
| `Intt` | Undoes the forward transform and gives back the original list. |
| `ConvolveMod` | Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists. |
| `NttRoot` | Finds a number that you can use as the root for a transform of a given length. |
| `ConvolveCyclicMod` | Multiplies two lists of the same length, where the powers that pass the end wrap round to the start. |

## Functions

The signatures below are in C# form. Visual Basic calls the same methods.

Unless stated otherwise, inputs, bit masks, counts and results are dimensionless.

### IsPrime

```csharp
bool IsPrime(uint n)
```

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**Inputs:** `n`, a whole number from 0 to 4294967295.

**Result:** True when `n` is a prime, and false if not.

**It fails when:** It does not fail.

**Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

### RsGenerator

```csharp
uint[] RsGenerator(uint field, ulong n, ulong k, uint alpha)
```

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**Inputs:** A field; `n`, the length, from 2 to 64; `k`, the number of message symbols, from 1 to `n` - 1; `alpha`, a number of order `n`; `out`, a list of `n - k + 1` places.

**Result:** The generator polynomial, written to `out`.

**It fails when:** `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.

**Method:** It multiplies the factors `x` minus a power of `alpha`.

C# returns the result; no output buffer or capacity argument is needed.

### RsEncode

```csharp
uint[] RsEncode(uint field, ulong n, ulong k, uint alpha, ReadOnlySpan<uint> message)
```

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**Inputs:** A field; `n`; `k`; `alpha`; `message`, `k` symbols below `p`; `out`, a list of `n` places.

**Result:** The codeword, written to `out`.

**It fails when:** The code is not valid, a symbol is not below `p`, or `out` is too short.

**Method:** It divides the shifted message by the generator and subtracts the remainder.

C# returns the result; no output buffer or capacity argument is needed.

### RsSyndromes

```csharp
uint[] RsSyndromes(uint field, ulong n, ulong k, uint alpha, ReadOnlySpan<uint> word)
```

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n - k` places.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word has a wrong length or symbol, or `out` is too short.

**Method:** It puts the powers of `alpha` into the word polynomial.

C# returns the result; no output buffer or capacity argument is needed.

### RsDecode

```csharp
DecodedSymbols RsDecode(uint field, ulong n, ulong k, uint alpha, ReadOnlySpan<uint> word)
```

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n` places.

**Result:** The number of repaired symbols. The repaired word is in `out`.

**It fails when:** The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).

**Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

C# returns the result; no output buffer or capacity argument is needed.

### RsDecodeErasures

```csharp
DecodedSymbols RsDecodeErasures(uint field, ulong n, ulong k, uint alpha, ReadOnlySpan<uint> word, ReadOnlySpan<nuint> erasures)
```

**In plain words:** `rs_decode_erasures`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.

**Inputs:** `field` is the prime modulus. `n` is the code length, `k` the message length and `alpha` an element of order `n`. `word` contains the received symbols. `erasures` contains distinct zero-based symbol indices.

**Result:** A `DecodedSymbols` record with the repaired length-`n` word and the number of corrected symbols. Invalid indices or a word beyond the correction radius raise an exception.

C# returns the result; no output buffer or capacity argument is needed.

### SquarefreeFactorization

```csharp
Factor[] SquarefreeFactorization(uint field, ReadOnlySpan<uint> f)
```

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial; `out`, a list of factor entries.

**Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

C# returns the result; no output buffer or capacity argument is needed.

### DistinctDegreeFactorization

```csharp
Factor[] DistinctDegreeFactorization(uint field, ReadOnlySpan<uint> f)
```

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial without a repeated factor; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** `f` has a repeated factor, an input is not valid, or `out` is too short.

**Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

C# returns the result; no output buffer or capacity argument is needed.

### EqualDegreeFactorization

```csharp
Factor[] EqualDegreeFactorization(uint field, ReadOnlySpan<uint> f, ulong d)
```

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**Inputs:** A field; `f`, a non-constant polynomial without a repeated factor; `d`, the degree of each factor, which divides the degree of `f`; `out`, a list of factor entries.

**Result:** The number of factors written to `out`.

**It fails when:** `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.

**Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

C# returns the result; no output buffer or capacity argument is needed.

### Factor

```csharp
Factor[] Factor(uint field, ReadOnlySpan<uint> f)
```

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**Inputs:** A field; `f`, a non-zero polynomial of degree at most 64; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

C# returns the result; no output buffer or capacity argument is needed.

### WeightDistribution

```csharp
ulong[] WeightDistribution(uint field, ulong n, ulong k, ReadOnlySpan<uint> generator)
```

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**Inputs:** A field; `n`, from 1 to 64; `k`, from 1 to `n`; `generator`, `k` times `n` symbols below `p`; `out`, a list of `n + 1` places.

**Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.

**It fails when:** An input is outside its range, there are too many codewords, or `out` is too short.

**Method:** It makes every codeword from the generator rows and counts its weight.

C# returns the result; no output buffer or capacity argument is needed.

### Krawtchouk

```csharp
I128 Krawtchouk(uint q, uint n, uint j, uint x)
```

**In plain words:** Computes a number that you need to move between a code and its dual code.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `j`, from 0 to `n`; `x`, from 0 to `n`.

**Result:** A whole number, which can be negative.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It sums products of binomial numbers with signs.

### Macwilliams

```csharp
ulong[] Macwilliams(uint q, ulong n, uint k, ReadOnlySpan<ulong> a)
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

C# returns the result; no output buffer or capacity argument is needed.

### PolyDegree

```csharp
Degree PolyDegree(ReadOnlySpan<uint> a)
```

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

**Inputs:** `a`, a list of coefficients.

**Result:** The degree, or nothing for the zero polynomial.

**It fails when:** It does not fail.

**Method:** It finds the last coefficient that is not zero.

C# returns the result; no output buffer or capacity argument is needed.

### PolyScale

```csharp
uint[] PolyScale(uint field, ReadOnlySpan<uint> a, uint c)
```

**In plain words:** Multiplies each coefficient of a polynomial by one number.

**Inputs:** A field; `a`, a list of coefficients below `p`; `c`, a number below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies each coefficient by `c`.

C# returns the result; no output buffer or capacity argument is needed.

### PolyDivRem

```csharp
DivRem PolyDivRem(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
```

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `quotient` and `remainder`, lists to hold the answers.

**Result:** The lengths of the quotient and of the remainder.

**It fails when:** `b` is the zero polynomial, an input is not valid, or an output list is too short.

**Method:** It uses polynomial long division.

C# returns the result; no output buffer or capacity argument is needed.

### PolyEval

```csharp
uint PolyEval(uint field, ReadOnlySpan<uint> a, uint x)
```

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

**Inputs:** A field; `a`, a list of coefficients below `p`; `x`, a number below `p`.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Method:** It uses Horner's rule.

### PolyMulMod

```csharp
uint[] PolyMulMod(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b, ReadOnlySpan<uint> m)
```

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It multiplies and then takes the remainder.

C# returns the result; no output buffer or capacity argument is needed.

### PolyPowMod

```csharp
uint[] PolyPowMod(uint field, ReadOnlySpan<uint> a, ulong e, ReadOnlySpan<uint> m)
```

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

**Inputs:** A field; `a`, a list of coefficients below `p`; `e`, the power, from 0 to 2^64 - 1; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It uses repeated squaring with a remainder at each step.

C# returns the result; no output buffer or capacity argument is needed.

### BchGenerator

```csharp
ulong BchGenerator(uint m, uint prim, uint t)
```

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`, written as bits; `t`, the number of bit errors to repair.

**Result:** The generator polynomial, written as bits.

**It fails when:** `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.

**Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### BchDimension

```csharp
uint BchDimension(uint m, uint prim, uint t)
```

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`; `t`, the number of errors to repair.

**Result:** The number of message bits, `n` minus the degree of the generator.

**It fails when:** The code is not valid, as for the generator.

**Method:** It subtracts the generator degree from `n`.

### BchEncode

```csharp
ulong BchEncode(uint m, uint prim, uint t, ulong message)
```

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `message`, a number below `2^k`, where `k` is the dimension.

**Result:** A codeword of `n` bits.

**It fails when:** The code is not valid, or the message is too large.

**Method:** It shifts the message, divides by the generator and appends the remainder.

### BchSyndromes

```csharp
uint[] BchSyndromes(uint m, uint prim, uint t, ulong word)
```

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`; `out`, a list for `2t` values.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word is too large, or `out` is too short.

**Method:** It puts the powers of the root into the word polynomial.

C# returns the result; no output buffer or capacity argument is needed.

### QrGenerators

```csharp
QrGenerators QrGenerators(uint n)
```

**In plain words:** Both generators of the binary quadratic-residue code of length n (bit masks).

**Inputs:** `n` is the binary quadratic-residue code length.

**Result:** A `QrGenerators` record with generator bit masks `g1` and `g2`. Unsupported lengths raise an exception.

### CyclicEncode

```csharp
ulong CyclicEncode(uint n, ulong g, ulong message)
```

**In plain words:** Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).

**Inputs:** `n` is the binary code length. `g` is the generator polynomial as a bit mask. `message` contains the message bits.

**Result:** A systematic codeword bit mask, with parity in the low positions.

### BchDecode

```csharp
BinaryDecoded BchDecode(uint m, uint prim, uint t, ulong word)
```

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** The code is not valid, the word is too large, or there are more than `t` wrong bits.

**Method:** It finds the error positions from the syndromes and flips those bits.

### SphereVolume

```csharp
U128 SphereVolume(uint q, uint n, uint r)
```

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**Inputs:** `q`, at least 2; `n`, a length from 0; `r`, from 0 to `n`.

**Result:** A whole number.

**It fails when:** `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.

**Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### PlotkinBound

```csharp
U128 PlotkinBound(uint n, uint d)
```

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**Inputs:** `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the bound does not hold for these values.

**Method:** It uses the Plotkin formula for `2d > n`.

### GriesmerLength

```csharp
ulong GriesmerLength(uint q, uint k, ulong d)
```

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**Inputs:** `q`, at least 2; `k`, at least 1; `d`, at least 1.

**Result:** The least length.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

### HammingEncode

```csharp
ulong HammingEncode(uint r, ulong message)
```

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

**Inputs:** `r`, the number of check bits, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r - 1` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Method:** It places the data bits and sets each check bit to the parity of its group.

### HammingSyndrome

```csharp
uint HammingSyndrome(uint r, ulong word)
```

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** A number from 0 to `2^r - 1`.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Method:** It adds, with exclusive or, the positions of all bits that are set.

### HammingDecode

```csharp
BinaryDecoded HammingDecode(uint r, ulong word)
```

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Method:** It computes the syndrome and flips the bit that it points to.

### ExtendedHammingEncode

```csharp
ulong ExtendedHammingEncode(uint r, ulong message)
```

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**Inputs:** `r`, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Method:** It encodes with Hamming and adds an overall parity bit.

### ExtendedHammingDecode

```csharp
BinaryDecoded ExtendedHammingDecode(uint r, ulong word)
```

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).

**Method:** It compares the syndrome with the overall parity.

### IsIrreducible

```csharp
bool IsIrreducible(uint field, ReadOnlySpan<uint> f)
```

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree from 1 to 64.

**Result:** True or false.

**It fails when:** The degree of `f` is below 1, or a coefficient is not below `p`.

**Method:** It uses the test of Rabin with powers of `x`.

### OrderOfX

```csharp
ulong OrderOfX(uint field, ReadOnlySpan<uint> f)
```

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

**Inputs:** A field; `f`, a polynomial with a non-zero constant coefficient.

**Result:** A whole number.

**It fails when:** An input is not valid, or `x` has no order modulo `f`.

**Method:** It finds the order from the prime factors of the size of the group.

### IsPrimitive

```csharp
bool IsPrimitive(uint field, ReadOnlySpan<uint> f)
```

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree `m` from 1 to 64.

**Result:** True or false.

**It fails when:** An input is not valid.

**Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### FirstIrreducible

```csharp
uint[] FirstIrreducible(uint field, ulong m)
```

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Method:** It tries monic polynomials in order and tests each one.

C# returns the result; no output buffer or capacity argument is needed.

### FirstPrimitive

```csharp
uint[] FirstPrimitive(uint field, ulong m)
```

**In plain words:** Finds the first primitive polynomial of a given degree.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Method:** It tries monic polynomials in order and tests each one.

C# returns the result; no output buffer or capacity argument is needed.

### CountIrreducible

```csharp
U128 CountIrreducible(uint field, ulong m)
```

**In plain words:** Number of monic irreducibles of degree m, as low and high 64-bit halves.

**Inputs:** `field` is a prime modulus and `m` is the positive polynomial degree.

**Result:** A `U128` record counting monic irreducible polynomials of that degree.

### CountPrimitive

```csharp
ulong CountPrimitive(uint field, ulong m)
```

**In plain words:** Number of monic primitive polynomials of degree m.

**Inputs:** `field` is a prime modulus and `m` is the positive polynomial degree.

**Result:** An unsigned 64-bit count of monic primitive polynomials of that degree.

### RmDimension

```csharp
uint RmDimension(uint r, uint m)
```

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**Inputs:** `r`, from 0 to `m`; `m`, from 1 to 6.

**Result:** The number of message bits.

**It fails when:** `m` is outside 1 to 6, or `r` is above `m`.

**Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### RmGenerator

```csharp
ulong[] RmGenerator(uint r, uint m)
```

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**Inputs:** `r`; `m`; `rows`, a list of places for the rows.

**Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or `rows` is too short.

**Method:** It makes one row for each product of at most `r` variables.

C# returns the result; no output buffer or capacity argument is needed.

### RmEncode

```csharp
ulong RmEncode(uint r, uint m, ulong message)
```

**In plain words:** Turns a message into a Reed-Muller codeword.

**Inputs:** `r`; `m`; `message`, a number below `2^k`.

**Result:** A codeword of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or the message is too large.

**Method:** It adds the rows of the generator that the message bits select.

### RmDecode

```csharp
BinaryDecoded RmDecode(uint r, uint m, ulong word)
```

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**Inputs:** `r`; `m`; `word`, a number below `2^(2^m)`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).

**Method:** It uses majority votes, one level after the other.

### Rm1DecodeMl

```csharp
BinaryDecoded Rm1DecodeMl(uint m, ulong word)
```

**In plain words:** First-order Reed-Muller maximum-likelihood decoding of a word bit mask.

**Inputs:** `m` gives the length `2^m` of a binary first-order Reed-Muller code. `word` is the received bit mask.

**Result:** A `BinaryDecoded` record chosen by maximum likelihood, with codeword, message and number of differing bits.

### Rm1DecodeSoft

```csharp
BinaryDecoded Rm1DecodeSoft(uint m, ReadOnlySpan<int> soft)
```

**In plain words:** First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.

**Inputs:** `m` gives the length `2^m`. `soft` contains that many signed integer samples. A positive sample favors bit zero; a negative sample favors bit one.

**Result:** A `BinaryDecoded` record chosen from the first-order Reed-Muller code using the soft samples.

### PolyAdd

```csharp
uint[] PolyAdd(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
```

**In plain words:** Adds two polynomials.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It adds the coefficients one by one.

C# returns the result; no output buffer or capacity argument is needed.

### PolySub

```csharp
uint[] PolySub(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
```

**In plain words:** Subtracts one polynomial from another.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It subtracts the coefficients one by one.

C# returns the result; no output buffer or capacity argument is needed.

### PolyMul

```csharp
uint[] PolyMul(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
```

**In plain words:** Multiplies two polynomials.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, the answer has a degree above 64, or `out` is too short.

**Method:** It uses the school method, with a sum for each power.

C# returns the result; no output buffer or capacity argument is needed.

### PolyRem

```csharp
uint[] PolyRem(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
```

**In plain words:** Gives the remainder when you divide one polynomial by another.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `out`, a list to hold the answer.

**Result:** The length of the remainder, written to `out`.

**It fails when:** `b` is the zero polynomial, an input is not valid, or `out` is too short.

**Method:** It does long division and keeps the remainder.

C# returns the result; no output buffer or capacity argument is needed.

### PolyGcd

```csharp
uint[] PolyGcd(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
```

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer (a monic polynomial), written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It uses the Euclidean algorithm.

C# returns the result; no output buffer or capacity argument is needed.

### PolyMonic

```csharp
uint[] PolyMonic(uint field, ReadOnlySpan<uint> a)
```

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies by the inverse of the highest coefficient.

C# returns the result; no output buffer or capacity argument is needed.

### PolyDerivative

```csharp
uint[] PolyDerivative(uint field, ReadOnlySpan<uint> a)
```

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Method:** It multiplies each coefficient by its power and lowers the power by 1.

C# returns the result; no output buffer or capacity argument is needed.

### SingletonBound

```csharp
U128 SingletonBound(uint q, uint n, uint d)
```

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords, `q^(n - d + 1)`.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It computes the power.

### HammingBound

```csharp
U128 HammingBound(uint q, uint n, uint d)
```

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### GilbertVarshamovBound

```csharp
U128 GilbertVarshamovBound(uint q, uint n, uint d)
```

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** A whole number.

**It fails when:** An input is outside its range, or the result is too large.

**Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### Version

```csharp
string Version()
```

**In plain words:** Return the static null-terminated library version.

**Inputs:** No inputs.

**Result:** The C library version as a string.

### Ntt

```csharp
uint[] Ntt(uint field, ReadOnlySpan<uint> data, uint root)
```

**In plain words:** Turns a list of numbers into its transform, in place.

**Inputs:** `field`, the prime `p`; `data`, values below `p`, with a length that is a power of two; `root`, a root of unity whose order equals that length (see `NttRoot`).

**Result:** The transformed values, with the same length as `data`.

**It fails when:** `field` is not a prime, a value is not below `p`, the length is not a power of two, or `root` does not have an order equal to the length. The exception has the kind `ErrorKind.InvalidInput`.

**Method:** The fast transform with exact integer arithmetic.

C# returns the result; no output buffer or capacity argument is needed.

### Intt

```csharp
uint[] Intt(uint field, ReadOnlySpan<uint> data, uint root)
```

**In plain words:** Undoes the forward transform and gives back the original list.

**Inputs:** As for `Ntt`: the transformed values and the same `root`.

**Result:** The original values, with the same length as `data`.

**It fails when:** As for `Ntt`.

**Method:** The transform with the inverse root, then a division by the length.

### ConvolveMod

```csharp
uint[] ConvolveMod(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
```

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

**Inputs:** `field`, the prime `p`; `a` and `b`, coefficients with the lowest power first, each below `p`.

**Result:** The `a.Length + b.Length - 1` coefficients of the product.

**It fails when:** `field` is not a prime, a value is not below `p`, or the product is longer than the field allows. The exception has the kind `ErrorKind.InvalidInput`.

**Method:** The transform, a product of the values one by one, and the inverse transform.

### NttRoot

```csharp
uint NttRoot(uint field, ulong n)
```

**In plain words:** Finds a number that you can use as the root for a transform of a given length.

**Inputs:** `field`, the prime `p`; `n`, a power of two that divides `p - 1`.

**Result:** An element of the field whose order is `n`.

**It fails when:** `field` is not a prime or `n` is not a power of two that divides `p - 1`.

**Method:** A power of a generator of the multiplicative group.

### ConvolveCyclicMod

```csharp
uint[] ConvolveCyclicMod(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)
```

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

**Inputs:** `field`, the prime `p`; `a` and `b`, values below `p`, both of the length `n`, a power of two that divides `p - 1`.

**Result:** `n` values.

**It fails when:** `field` or a value is out of range, or the lengths differ or are not allowed.

**Method:** The transform, a product of the values one by one, and the inverse transform.

**GF(2^m), Reed-Solomon over GF(2^m) and the transform.** These 18 methods of `FieldsAndCodes` call the functions of the same name in the C library. The field of 2^m elements is given by `m` and `polynomial`. A symbol is a `ushort` (a byte for the byte versions). Each method returns its result and needs no buffer or capacity argument. A bad input throws `FiniteFieldsCodesException`; its `Kind` is `ErrorKind.InvalidInput`, `ErrorKind.NoInverse` or `ErrorKind.DecodingFailure`, and its `Field` names the argument. Erasure positions start at 0.

| C function | C# method | Result |
|---|---|---|
| `gf2m_add` | `ushort Gf2mAdd(ulong m, uint polynomial, ushort a, ushort b)` | the sum |
| `gf2m_mul` | `ushort Gf2mMul(ulong m, uint polynomial, ushort a, ushort b)` | the product |
| `gf2m_pow` | `ushort Gf2mPow(ulong m, uint polynomial, ushort a, ulong e)` | `a` to the power `e` |
| `gf2m_inv` | `ushort Gf2mInv(ulong m, uint polynomial, ushort a)` | the inverse; fails for 0 |
| `gf2m_fill_tables` | `Gf2mTables Gf2mFillTables(ulong m, uint polynomial)` | `Exp` and `Log`, each with 2^m entries |
| `gf2m_mul_tables` | `ushort Gf2mMulTables(ulong m, uint polynomial, ReadOnlySpan<ushort> exp, ReadOnlySpan<ushort> log, ushort a, ushort b)` | the product by the tables |
| `rs2m_generator` | `ushort[] Rs2mGenerator(ulong m, uint polynomial, ulong parity, ulong firstRoot)` | the generator, lowest power first |
| `rs2m_encode` | `ushort[] Rs2mEncode(ulong m, uint polynomial, ulong n, ulong k, ulong firstRoot, ReadOnlySpan<ushort> message)` | the codeword, parity first |
| `rs2m_syndromes` | `ushort[] Rs2mSyndromes(ulong m, uint polynomial, ulong n, ulong k, ulong firstRoot, ReadOnlySpan<ushort> word)` | the `n - k` syndromes |
| `rs2m_decode` | `DecodedSymbols16 Rs2mDecode(ulong m, uint polynomial, ulong n, ulong k, ulong firstRoot, ReadOnlySpan<ushort> word, ReadOnlySpan<nuint> erasures)` | `Symbols` and `Errors` |
| `rs2m_encode_bytes` | `byte[] Rs2mEncodeBytes(..., ReadOnlySpan<byte> message)` | the codeword as bytes (`m` = 8) |
| `rs2m_syndromes_bytes` | `ushort[] Rs2mSyndromesBytes(..., ReadOnlySpan<byte> word)` | the syndromes (`m` = 8) |
| `rs2m_decode_bytes` | `DecodedBytes Rs2mDecodeBytes(..., ReadOnlySpan<byte> word, ReadOnlySpan<nuint> erasures)` | `Bytes` and `Errors` (`m` = 8) |
| `ntt` | `uint[] Ntt(uint field, ReadOnlySpan<uint> data, uint root)` | the transform; the length is a power of two |
| `intt` | `uint[] Intt(uint field, ReadOnlySpan<uint> data, uint root)` | the inverse transform |
| `convolve_mod` | `uint[] ConvolveMod(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)` | the exact product of two polynomials mod `field` |
| `ntt_root` | `uint NttRoot(uint field, ulong n)` | a root of unity of order `n` |
| `convolve_cyclic_mod` | `uint[] ConvolveCyclicMod(uint field, ReadOnlySpan<uint> a, ReadOnlySpan<uint> b)` | the cyclic convolution |

The program `vb/tests` calls one function of each form from Visual Basic and compares it with the data of the C# tests. The C# program checks all the C functions.

Not in this language: Fp::new, Fp::modulus, Fp::reduce, Fp::add, Fp::sub, Fp::neg, Fp::mul, Fp::pow, Fp::inv, Fp::div, Fp::order, Fp::primitive_root, ExtField::new, ExtField::add, ExtField::sub, ExtField::mul, ExtField::inv, ExtField::pow, ExtField::frobenius, ExtField::trace, ExtField::norm, ExtField::min_poly, ExtField::order

Not called from C#: `error_kind`, `error_kind_name`. The kind of an error is the `ErrorKind` enum of the exception, so a status code never reaches your code.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
