# Finite fields and codes for Swift

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This Swift 6 package on Linux does exact arithmetic in finite fields and builds codes that repair damaged data.
It supports polynomials, Hamming, BCH, Reed-Solomon and Reed-Muller codes and code bounds.
The parts for iPhone and Mac are not in this release. There is no package dependency.

## Install

Build the C library from the repository root. You need Rust with Cargo and Swift 6 on Linux.

```sh
cargo build --release --offline --locked -j 2 -p ricemath-finite-fields-codes-capi
```

In your application's `Package.swift`, add a path dependency on the `swift/` folder:

```swift
.package(path: "/path/to/ricemath-finite-fields-codes/swift")
```

Add `.product(name: "RiceMathFiniteFieldsCodes", package: "swift")` to your target's dependencies.
Give the linker the directory of the C library when you build or run your program:

```sh
swift run -Xlinker -L -Xlinker /path/to/ricemath-finite-fields-codes/target/release \
  -Xlinker -rpath -Xlinker /path/to/ricemath-finite-fields-codes/target/release
```

The package uses a relative path to the C header in this repository. Keep the source tree together.
The example below is also the package program. From the repository root, run it with:

```sh
swift run --package-path swift --scratch-path "$PWD/target/swift" \
  -Xlinker -L -Xlinker "$PWD/target/release" \
  -Xlinker -rpath -Xlinker "$PWD/target/release" RiceMathFiniteFieldsCodesExample
```

## Example

```swift
import RiceMathFiniteFieldsCodes

let encoded = try FiniteFieldsCodes.run(.hammingEncode(r: 3, message: 5))
guard case let .unsigned(word) = encoded,
      case let .binary(decoded) = try FiniteFieldsCodes.run(.hammingDecode(r: 3, word: word ^ 4)) else {
    fatalError("Unexpected result type")
}
print("\(word) \(decoded.message) \(decoded.errors)")
do {
    _ = try FiniteFieldsCodes.run(.hammingEncode(r: 7, message: 1))
} catch let error as RiceMathError {
    print(error)
}
```

Output:

```text
45 5 1
invalidInput: r: must be in 2..=6
```

## Errors and values

Call `try FiniteFieldsCodes.run(request)`. Each `Request` case has labelled inputs.
Match the returned `Result` case to read its value. A scalar is `.unsigned`.
A coefficient list is `.words`, a GF(2^m) symbol list is `.symbols`, and byte encoding returns `.bytes`.
Weight counts and Reed-Muller generator rows are `.counts`. Binary decoders return `.binary`.
Bounds return `.wide`, Krawtchouk values return `.signedWide`, and factor lists return `.factors`.
Quadratic-residue generators return `.generators`. Arrays and result records belong to Swift.
They are `Sendable`. Separate threads can call the library at the same time.

Catch `RiceMathError` to read `kind`, `code`, `parameter`, `field` and `reason`.
The parameter is the one-based C argument position, or zero when no position applies.
`expected`, `found` and `index` are optional integers; nil means that the diagnostic has no such value.
A successful call has no error. Errors are local to a call.

All mathematical inputs and outputs are dimensionless exact integers. There is no standard deviation or uncertainty note.
`UInt64` holds a full bit mask. For `Unsigned128`, the value is `hi * 2^64 + lo`.
For `Signed128`, `hi` is signed and `lo` is unsigned. Do not convert these halves to floating point.
Polynomial arrays start with the constant coefficient. The zero polynomial returns an empty array.
A `field` input is the prime modulus. Tests of a property return the integer 0 or 1.

`FiniteFieldsCodes.isPrime(Double)` and `FiniteFieldsCodes.isPrime(Float)` also accept an exactly represented
whole number in the UInt32 range. They return Bool and throw for a fraction, infinity, NaN or a value outside that range.
Other requests use integer types to keep all bits. This C API has no floating-point result forms.
Sizes must be in 0...1048576; the C library checks each operation's smaller limits.

## Functions

For each row, use `try FiniteFieldsCodes.run(.name(label: value, ...))`.
Inputs and outputs have no physical unit. Bit counts and symbol counts are counts, not lengths in metres.

| Request or function | Inputs (dimensionless) | Result (dimensionless) |
|---|---|---|
| `isPrime` | `n: UInt32` | .unsigned: 0 or 1 |
| `rsGenerator` | `field: UInt32, n: Int, k: Int, alpha: UInt32` | UInt32 value or list |
| `rsEncode` | `field: UInt32, n: Int, k: Int, alpha: UInt32, message: [UInt32]` | UInt32 value or list |
| `rsSyndromes` | `field: UInt32, n: Int, k: Int, alpha: UInt32, word: [UInt32]` | UInt32 value or list |
| `rsDecode` | `field: UInt32, n: Int, k: Int, alpha: UInt32, word: [UInt32]` | .decodedWords: symbols and error count |
| `rsDecodeErasures` | `field: UInt32, n: Int, k: Int, alpha: UInt32, word: [UInt32], erasures: [Int]` | .decodedWords: symbols and error count |
| `squarefreeFactorization` | `field: UInt32, f: [UInt32]` | factor coefficient lists and multiplicities |
| `distinctDegreeFactorization` | `field: UInt32, f: [UInt32]` | factor coefficient lists and multiplicities |
| `equalDegreeFactorization` | `field: UInt32, f: [UInt32], d: Int` | factor coefficient lists and multiplicities |
| `factor` | `field: UInt32, f: [UInt32]` | factor coefficient lists and multiplicities |
| `weightDistribution` | `field: UInt32, n: Int, k: Int, generator: [UInt32]` | UInt64 value or list |
| `krawtchouk` | `q: UInt32, n: UInt32, j: UInt32, x: UInt32` | Signed128 integer |
| `macwilliams` | `q: UInt32, n: Int, k: UInt32, a: [UInt64]` | UInt64 value or list |
| `polyDegree` | `a: [UInt32]` | .degree: degree count and found flag |
| `polyScale` | `field: UInt32, a: [UInt32], c: UInt32` | UInt32 value or list |
| `polyDivRem` | `field: UInt32, a: [UInt32], b: [UInt32]` | .division: quotient and remainder coefficients |
| `polyEval` | `field: UInt32, a: [UInt32], x: UInt32` | UInt32 value or list |
| `polyMulMod` | `field: UInt32, a: [UInt32], b: [UInt32], m: [UInt32]` | UInt32 value or list |
| `polyPowMod` | `field: UInt32, a: [UInt32], e: UInt64, m: [UInt32]` | UInt32 value or list |
| `bchGenerator` | `m: UInt32, prim: UInt32, t: UInt32` | UInt64 value or list |
| `bchDimension` | `m: UInt32, prim: UInt32, t: UInt32` | UInt32 value or list |
| `bchEncode` | `m: UInt32, prim: UInt32, t: UInt32, message: UInt64` | UInt64 value or list |
| `bchSyndromes` | `m: UInt32, prim: UInt32, t: UInt32, word: UInt64` | UInt32 value or list |
| `qrGenerators` | `n: UInt32` | two generator bit masks |
| `cyclicEncode` | `n: UInt32, g: UInt64, message: UInt64` | UInt64 value or list |
| `bchDecode` | `m: UInt32, prim: UInt32, t: UInt32, word: UInt64` | codeword, message and corrected bit count |
| `sphereVolume` | `q: UInt32, n: UInt32, r: UInt32` | Unsigned128 count |
| `plotkinBound` | `n: UInt32, d: UInt32` | Unsigned128 count |
| `griesmerLength` | `q: UInt32, k: UInt32, d: UInt64` | UInt64 value or list |
| `hammingEncode` | `r: UInt32, message: UInt64` | UInt64 value or list |
| `hammingSyndrome` | `r: UInt32, word: UInt64` | UInt32 value or list |
| `hammingDecode` | `r: UInt32, word: UInt64` | codeword, message and corrected bit count |
| `extendedHammingEncode` | `r: UInt32, message: UInt64` | UInt64 value or list |
| `extendedHammingDecode` | `r: UInt32, word: UInt64` | codeword, message and corrected bit count |
| `isIrreducible` | `field: UInt32, f: [UInt32]` | Int32 value or list |
| `orderOfX` | `field: UInt32, f: [UInt32]` | UInt64 value or list |
| `isPrimitive` | `field: UInt32, f: [UInt32]` | Int32 value or list |
| `firstIrreducible` | `field: UInt32, m: Int` | UInt32 value or list |
| `firstPrimitive` | `field: UInt32, m: Int` | UInt32 value or list |
| `countIrreducible` | `field: UInt32, m: Int` | Unsigned128 count |
| `countPrimitive` | `field: UInt32, m: Int` | UInt64 value or list |
| `rmDimension` | `r: UInt32, m: UInt32` | UInt32 value or list |
| `rmGenerator` | `r: UInt32, m: UInt32` | UInt64 value or list |
| `rmEncode` | `r: UInt32, m: UInt32, message: UInt64` | UInt64 value or list |
| `rmDecode` | `r: UInt32, m: UInt32, word: UInt64` | codeword, message and corrected bit count |
| `rm1DecodeMl` | `m: UInt32, word: UInt64` | codeword, message and corrected bit count |
| `rm1DecodeSoft` | `m: UInt32, soft: [Int32]` | codeword, message and corrected bit count |
| `ntt` | `field: UInt32, data: [UInt32], root: UInt32` | UInt32 value or list |
| `intt` | `field: UInt32, data: [UInt32], root: UInt32` | UInt32 value or list |
| `convolveMod` | `field: UInt32, a: [UInt32], b: [UInt32]` | UInt32 value or list |
| `nttRoot` | `field: UInt32, n: Int` | UInt32 value or list |
| `convolveCyclicMod` | `field: UInt32, a: [UInt32], b: [UInt32]` | UInt32 value or list |
| `gf2mAdd` | `m: Int, polynomial: UInt32, a: UInt16, b: UInt16` | UInt16 value or list |
| `gf2mMul` | `m: Int, polynomial: UInt32, a: UInt16, b: UInt16` | UInt16 value or list |
| `gf2mPow` | `m: Int, polynomial: UInt32, a: UInt16, e: UInt64` | UInt16 value or list |
| `gf2mInv` | `m: Int, polynomial: UInt32, a: UInt16` | UInt16 value or list |
| `gf2mFillTables` | `m: Int, polynomial: UInt32` | .tables: exp and log arrays |
| `gf2mMulTables` | `m: Int, polynomial: UInt32, exp: [UInt16], log: [UInt16], a: UInt16, b: UInt16` | UInt16 value or list |
| `rs2mGenerator` | `m: Int, polynomial: UInt32, parity: Int, firstRoot: Int` | UInt16 value or list |
| `rs2mEncode` | `m: Int, polynomial: UInt32, n: Int, k: Int, firstRoot: Int, message: [UInt16]` | UInt16 value or list |
| `rs2mSyndromes` | `m: Int, polynomial: UInt32, n: Int, k: Int, firstRoot: Int, word: [UInt16]` | UInt16 value or list |
| `rs2mDecode` | `m: Int, polynomial: UInt32, n: Int, k: Int, firstRoot: Int, word: [UInt16], erasures: [Int]` | .decoded: symbols and error count |
| `rs2mEncodeBytes` | `m: Int, polynomial: UInt32, n: Int, k: Int, firstRoot: Int, message: [UInt8]` | UInt8 value or list |
| `rs2mSyndromesBytes` | `m: Int, polynomial: UInt32, n: Int, k: Int, firstRoot: Int, word: [UInt8]` | UInt16 value or list |
| `rs2mDecodeBytes` | `m: Int, polynomial: UInt32, n: Int, k: Int, firstRoot: Int, word: [UInt8], erasures: [Int]` | .decodedBytes: bytes and error count |
| `polyAdd` | `field: UInt32, a: [UInt32], b: [UInt32]` | UInt32 value or list |
| `polySub` | `field: UInt32, a: [UInt32], b: [UInt32]` | UInt32 value or list |
| `polyMul` | `field: UInt32, a: [UInt32], b: [UInt32]` | UInt32 value or list |
| `polyRem` | `field: UInt32, a: [UInt32], b: [UInt32]` | UInt32 value or list |
| `polyGcd` | `field: UInt32, a: [UInt32], b: [UInt32]` | UInt32 value or list |
| `polyMonic` | `field: UInt32, a: [UInt32]` | UInt32 value or list |
| `polyDerivative` | `field: UInt32, a: [UInt32]` | UInt32 value or list |
| `singletonBound` | `q: UInt32, n: UInt32, d: UInt32` | Unsigned128 count |
| `hammingBound` | `q: UInt32, n: UInt32, d: UInt32` | Unsigned128 count |
| `gilbertVarshamovBound` | `q: UInt32, n: UInt32, d: UInt32` | Unsigned128 count |
| `version` | none | version text |
| `errorKind` | Int32 code | ErrorKind |
| `errorKindName` | Int32 code | kind text |

### isPrime

```swift
Request.isPrime(n: UInt32)
```

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**Inputs:** `n`, a whole number from 0 to 4294967295.

**Result:** True when `n` is a prime, and false if not.

**It fails when:** It does not fail.

### rsGenerator

```swift
Request.rsGenerator(field: UInt32, n: Int, k: Int, alpha: UInt32)
```

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**Inputs:** A field; `n`, the length, from 2 to 64; `k`, the number of message symbols, from 1 to `n` - 1; `alpha`, a number of order `n`; `out`, a list of `n - k + 1` places.

**Result:** The generator polynomial, written to `out`.

**It fails when:** `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.

### rsEncode

```swift
Request.rsEncode(field: UInt32, n: Int, k: Int, alpha: UInt32, message: [UInt32])
```

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**Inputs:** A field; `n`; `k`; `alpha`; `message`, `k` symbols below `p`; `out`, a list of `n` places.

**Result:** The codeword, written to `out`.

**It fails when:** The code is not valid, a symbol is not below `p`, or `out` is too short.

### rsSyndromes

```swift
Request.rsSyndromes(field: UInt32, n: Int, k: Int, alpha: UInt32, word: [UInt32])
```

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n - k` places.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word has a wrong length or symbol, or `out` is too short.

### rsDecode

```swift
Request.rsDecode(field: UInt32, n: Int, k: Int, alpha: UInt32, word: [UInt32])
```

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n` places.

**Result:** The number of repaired symbols. The repaired word is in `out`.

**It fails when:** The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).

### squarefreeFactorization

```swift
Request.squarefreeFactorization(field: UInt32, f: [UInt32])
```

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial; `out`, a list of factor entries.

**Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.

**It fails when:** An input is not valid, or `out` is too short.

### distinctDegreeFactorization

```swift
Request.distinctDegreeFactorization(field: UInt32, f: [UInt32])
```

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial without a repeated factor; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** `f` has a repeated factor, an input is not valid, or `out` is too short.

### equalDegreeFactorization

```swift
Request.equalDegreeFactorization(field: UInt32, f: [UInt32], d: Int)
```

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**Inputs:** A field; `f`, a non-constant polynomial without a repeated factor; `d`, the degree of each factor, which divides the degree of `f`; `out`, a list of factor entries.

**Result:** The number of factors written to `out`.

**It fails when:** `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.

### factor

```swift
Request.factor(field: UInt32, f: [UInt32])
```

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**Inputs:** A field; `f`, a non-zero polynomial of degree at most 64; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

### weightDistribution

```swift
Request.weightDistribution(field: UInt32, n: Int, k: Int, generator: [UInt32])
```

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**Inputs:** A field; `n`, from 1 to 64; `k`, from 1 to `n`; `generator`, `k` times `n` symbols below `p`; `out`, a list of `n + 1` places.

**Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.

**It fails when:** An input is outside its range, there are too many codewords, or `out` is too short.

### krawtchouk

```swift
Request.krawtchouk(q: UInt32, n: UInt32, j: UInt32, x: UInt32)
```

**In plain words:** Computes a number that you need to move between a code and its dual code.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `j`, from 0 to `n`; `x`, from 0 to `n`.

**Result:** A whole number, which can be negative.

**It fails when:** An input is outside its range, or the result is too large.

### macwilliams

```swift
Request.macwilliams(q: UInt32, n: Int, k: UInt32, a: [UInt64])
```

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `k`, the dimension; `a`, the counts of the code, `n + 1` places; `out`, a list of `n + 1` places.

**Result:** The counts of the dual code, written to `out`.

**It fails when:** An input is outside its range, `a` is not a valid count list, or `out` is too short.

### bchGenerator

```swift
Request.bchGenerator(m: UInt32, prim: UInt32, t: UInt32)
```

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`, written as bits; `t`, the number of bit errors to repair.

**Result:** The generator polynomial, written as bits.

**It fails when:** `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.

### bchDimension

```swift
Request.bchDimension(m: UInt32, prim: UInt32, t: UInt32)
```

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`; `t`, the number of errors to repair.

**Result:** The number of message bits, `n` minus the degree of the generator.

**It fails when:** The code is not valid, as for the generator.

### bchEncode

```swift
Request.bchEncode(m: UInt32, prim: UInt32, t: UInt32, message: UInt64)
```

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `message`, a number below `2^k`, where `k` is the dimension.

**Result:** A codeword of `n` bits.

**It fails when:** The code is not valid, or the message is too large.

### bchSyndromes

```swift
Request.bchSyndromes(m: UInt32, prim: UInt32, t: UInt32, word: UInt64)
```

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`; `out`, a list for `2t` values.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word is too large, or `out` is too short.

### bchDecode

```swift
Request.bchDecode(m: UInt32, prim: UInt32, t: UInt32, word: UInt64)
```

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** The code is not valid, the word is too large, or there are more than `t` wrong bits.

### sphereVolume

```swift
Request.sphereVolume(q: UInt32, n: UInt32, r: UInt32)
```

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**Inputs:** `q`, at least 2; `n`, a length from 0; `r`, from 0 to `n`.

**Result:** A whole number.

**It fails when:** `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.

### plotkinBound

```swift
Request.plotkinBound(n: UInt32, d: UInt32)
```

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**Inputs:** `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the bound does not hold for these values.

### griesmerLength

```swift
Request.griesmerLength(q: UInt32, k: UInt32, d: UInt64)
```

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**Inputs:** `q`, at least 2; `k`, at least 1; `d`, at least 1.

**Result:** The least length.

**It fails when:** An input is outside its range, or the result is too large.

### hammingEncode

```swift
Request.hammingEncode(r: UInt32, message: UInt64)
```

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

**Inputs:** `r`, the number of check bits, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r - 1` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

### hammingSyndrome

```swift
Request.hammingSyndrome(r: UInt32, word: UInt64)
```

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** A number from 0 to `2^r - 1`.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

### hammingDecode

```swift
Request.hammingDecode(r: UInt32, word: UInt64)
```

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

### extendedHammingEncode

```swift
Request.extendedHammingEncode(r: UInt32, message: UInt64)
```

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**Inputs:** `r`, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

### extendedHammingDecode

```swift
Request.extendedHammingDecode(r: UInt32, word: UInt64)
```

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).

### isIrreducible

```swift
Request.isIrreducible(field: UInt32, f: [UInt32])
```

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree from 1 to 64.

**Result:** True or false.

**It fails when:** The degree of `f` is below 1, or a coefficient is not below `p`.

### orderOfX

```swift
Request.orderOfX(field: UInt32, f: [UInt32])
```

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

**Inputs:** A field; `f`, a polynomial with a non-zero constant coefficient.

**Result:** A whole number.

**It fails when:** An input is not valid, or `x` has no order modulo `f`.

### isPrimitive

```swift
Request.isPrimitive(field: UInt32, f: [UInt32])
```

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree `m` from 1 to 64.

**Result:** True or false.

**It fails when:** An input is not valid.

### firstIrreducible

```swift
Request.firstIrreducible(field: UInt32, m: Int)
```

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

### firstPrimitive

```swift
Request.firstPrimitive(field: UInt32, m: Int)
```

**In plain words:** Finds the first primitive polynomial of a given degree.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

### rmDimension

```swift
Request.rmDimension(r: UInt32, m: UInt32)
```

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**Inputs:** `r`, from 0 to `m`; `m`, from 1 to 6.

**Result:** The number of message bits.

**It fails when:** `m` is outside 1 to 6, or `r` is above `m`.

### rmGenerator

```swift
Request.rmGenerator(r: UInt32, m: UInt32)
```

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**Inputs:** `r`; `m`; `rows`, a list of places for the rows.

**Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or `rows` is too short.

### rmEncode

```swift
Request.rmEncode(r: UInt32, m: UInt32, message: UInt64)
```

**In plain words:** Turns a message into a Reed-Muller codeword.

**Inputs:** `r`; `m`; `message`, a number below `2^k`.

**Result:** A codeword of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or the message is too large.

### rmDecode

```swift
Request.rmDecode(r: UInt32, m: UInt32, word: UInt64)
```

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**Inputs:** `r`; `m`; `word`, a number below `2^(2^m)`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).

### ntt

```swift
Request.ntt(field: UInt32, data: [UInt32], root: UInt32)
```

**In plain words:** Turns a list of numbers into its transform, in place.

**Inputs:** A field; `data`, `n` values below `p`; `root`, a primitive `n`-th root of unity.

**Result:** `data` holds the transform.

**It fails when:** The length is not a power of two or does not divide `p - 1`, a value is not below `p`, or `root` does not have order `n`.

### intt

```swift
Request.intt(field: UInt32, data: [UInt32], root: UInt32)
```

**In plain words:** Undoes the forward transform and gives back the original list.

**Inputs:** A field; `data`, `n` values below `p`; `root`, the same root as for the forward transform.

**Result:** `data` holds the inverse transform.

**It fails when:** The length is not a power of two or does not divide `p - 1`, a value is not below `p`, or `root` does not have order `n`.

### convolveMod

```swift
Request.convolveMod(field: UInt32, a: [UInt32], b: [UInt32])
```

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

**Inputs:** A field; `a` and `b`, non-empty lists of values below `p`; `out` and `scratch`, buffers with room for `n` values, where `n` is the power of two at or above `len(a) + len(b) - 1`.

**Result:** The length `len(a) + len(b) - 1`. The product is at the start of `out`.

**It fails when:** An input is empty or has a value not below `p`, `n` does not divide `p - 1`, or `out` or `scratch` is too short.

### nttRoot

```swift
Request.nttRoot(field: UInt32, n: Int)
```

**In plain words:** Finds a number that you can use as the root for a transform of a given length.

**Inputs:** A field; `n`, the transform length.

**Result:** A number below `p` whose order is `n`.

**It fails when:** `n` is zero, is not a power of two, or does not divide `p - 1`.

### convolveCyclicMod

```swift
Request.convolveCyclicMod(field: UInt32, a: [UInt32], b: [UInt32])
```

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

**Inputs:** A field; `a` and `b`, lists of `n` values below `p`; `out` and `scratch`, buffers with room for `n` values.

**Result:** `out` holds the `n` entries of the cyclic convolution.

**It fails when:** The length is not a power of two that divides `p - 1`, `b` has another length than `a`, a value is not below `p`, or a buffer is too short.

### singletonBound

```swift
Request.singletonBound(q: UInt32, n: UInt32, d: UInt32)
```

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords, `q^(n - d + 1)`.

**It fails when:** An input is outside its range, or the result is too large.

### hammingBound

```swift
Request.hammingBound(q: UInt32, n: UInt32, d: UInt32)
```

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the result is too large.

### gilbertVarshamovBound

```swift
Request.gilbertVarshamovBound(q: UInt32, n: UInt32, d: UInt32)
```

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** A whole number.

**It fails when:** An input is outside its range, or the result is too large.

Not in this language: `ExtField::add`, `ExtField::frobenius`, `ExtField::inv`, `ExtField::min_poly`, `ExtField::mul`, `ExtField::new`, `ExtField::norm`, `ExtField::order`, `ExtField::pow`, `ExtField::sub`, `ExtField::trace`, `Fp::add`, `Fp::div`, `Fp::inv`, `Fp::modulus`, `Fp::mul`, `Fp::neg`, `Fp::new`, `Fp::order`, `Fp::pow`, `Fp::primitive_root`, `Fp::reduce`, `Fp::sub`, `poly::add`, `poly::degree`, `poly::derivative`, `poly::div_rem`, `poly::eval`, `poly::gcd`, `poly::monic`, `poly::mul`, `poly::mul_mod`, `poly::pow_mod`, `poly::rem`, `poly::scale`, `poly::sub`

The functions in this list need object methods that the C API does not expose.
Every function in the C header is available through this package, including any bulk or batch function listed above.

## Release notes

0.1.2: Swift 6 on Linux, exact integer requests, result records and caller-owned error diagnostics.
The package includes an example and tests for concurrent calls.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
