# Finite fields and codes for Kotlin

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This package does exact arithmetic in finite fields and builds codes that repair damaged data.
It supports Hamming, BCH, Reed-Solomon and Reed-Muller codes, polynomials and code bounds.
It is a thin layer over the Java package. Kotlin makes no native calls of its own.

Use this package on the desktop and server JVM with Java 22 or later. It is not for Android.
All mathematical results are exact integers. There are no float or uncertain forms,
standard deviations or uncertainty notes in this API.

## Install

Build from the source folder with `javac` and `kotlinc`. Use a 64-bit JDK 22 or later,
a Kotlin compiler that supports JVM target 22, Cargo and the Rust toolchain.
No package index is needed. From the repository root:

```sh
cargo build --release --offline --locked -j 2 -p ricemath-finite-fields-codes-capi
mkdir -p target/kotlin/java target/kotlin/classes
javac --release 22 -d target/kotlin/java java/src/main/java/com/ricemath/finitefieldscodes/*.java
kotlinc -Werror -jvm-target 22 -classpath target/kotlin/java \
  kotlin/src/main/kotlin/com/ricemath/finitefieldscodes/kotlin/*.kt -d target/kotlin/classes
KOTLIN_COMPILER=$(readlink -f "$(command -v kotlinc)")
KOTLIN_STDLIB="${KOTLIN_COMPILER%/*}/../lib/kotlin-stdlib.jar"
```

Keep the Java classes, Kotlin classes and `kotlin-stdlib.jar` on the class path.
On Linux, set `ricemath.finite-fields-codes.lib` to the full path of
`libricemath_finite_fields_codes_capi.so`. On macOS use
`libricemath_finite_fields_codes_capi.dylib`; on Windows use
`ricemath_finite_fields_codes_capi.dll`.
Run Java with `--enable-native-access=ALL-UNNAMED`.

## Example

Save this complete program as `target/kotlin/Example.kt`:

```kotlin
import com.ricemath.finitefieldscodes.kotlin.FiniteFieldsCodes
import com.ricemath.finitefieldscodes.FiniteFieldsCodesException

fun main() {
    val word = FiniteFieldsCodes.hammingEncode(r = 3, message = 5)
    val decoded = FiniteFieldsCodes.hammingDecode(r = 3, word = word xor 4L)
    println("$word ${decoded.message} ${decoded.errors}")
    try {
        FiniteFieldsCodes.hammingEncode(r = 7, message = 1)
    } catch (error: FiniteFieldsCodesException) {
        println("${error.kind}: ${error.field}: ${error.reason}")
    }
}
```

Compile and run it from the repository root on Linux after the install commands:

```sh
kotlinc -Werror -jvm-target 22 -classpath target/kotlin/java:target/kotlin/classes \
  target/kotlin/Example.kt -d target/kotlin/example
java --enable-native-access=ALL-UNNAMED \
  -Dricemath.finite-fields-codes.lib="$PWD/target/release/libricemath_finite_fields_codes_capi.so" \
  -cp "target/kotlin/example:target/kotlin/classes:target/kotlin/java:$KOTLIN_STDLIB" ExampleKt
```

Output:

```text
45 5 1
INVALID_INPUT: r: must be in 2..=6
```

## Errors and values

A rejected input throws the Java `FiniteFieldsCodesException`. Its `kind` says what failed.
Read `field` for the argument name and `reason` for the explanation.
`code` is diagnostic data, never a mathematical result. The `set` bits say which detail
values are present: 1 for `expected`, 2 for `found`, 4 for `index`, 8 for `expectedValue`
and 16 for `foundValue`. A value without its bit is not an error detail.
Arguments that cannot fit the Java input type can raise `IllegalArgumentException`.
A missing native library raises the Java loader error; check the library path and platform.

Call functions on `FiniteFieldsCodes`. Kotlin calls support named arguments.
`firstRoot` defaults to zero and `erasures` defaults to an empty array.
Each result has named properties. For example, `BinaryDecoded` has `codeword`, `message`
and `errors`; `DivRem` has `quotient` and `remainder`; `Tables` has `exp` and `log`.
`DecodedSymbols` has `symbols` and `errors`; `DecodedBytes` has `bytes` and `errors`.
`Factor` has `multiplicity` and `coeffs`; `Degree` has `value` and `found`.
`QrGenerators` has `g1` and `g2`.

`Int` retains the C unsigned 32-bit pattern. Use `Integer.toUnsignedLong` to display it.
`Long` retains the C unsigned 64-bit pattern. Use `java.lang.Long.toUnsignedString` to display it.
`ByteArray` retains unsigned byte patterns; use `byte.toInt() and 255` to display a symbol.
For `U128`, both `hi` and `lo` are unsigned halves of `hi * 2^64 + lo`.
For `I128`, `hi` is signed and `lo` is unsigned. Use `java.math.BigInteger` to combine them.
Arrays and result properties belong to the JVM and remain valid after the call.
Do not change input arrays during a call. Calls can run on separate threads.
Polynomial arrays put the constant coefficient first. Zero polynomial outputs are empty arrays.
A `field` input is the prime modulus. Tests of a condition return integer 0 or 1.
All inputs and outputs are dimensionless; lengths count symbols or bits as specified.

## Functions

The table lists every C function exposed by Java. The sections below give the same plain words
as the function reference. Each function forwards to the Java method of the same name.
There are no bulk or batch exports in the current C header.
Prime-field and general extension-field object methods are outside this C API.

| Function | Inputs (dimensionless; counts name their items) | Result (dimensionless) |
|---|---|---|
| `isPrime` | `n: Int` | `Int` |
| `rsGenerator` | `field: Int, n: Long, k: Long, alpha: Int` | `IntArray` |
| `rsEncode` | `field: Int, n: Long, k: Long, alpha: Int, message: IntArray` | `IntArray` |
| `rsSyndromes` | `field: Int, n: Long, k: Long, alpha: Int, word: IntArray` | `IntArray` |
| `rsDecode` | `field: Int, n: Long, k: Long, alpha: Int, word: IntArray` | `DecodedSymbols` |
| `rsDecodeErasures` | `field: Int, n: Long, k: Long, alpha: Int, word: IntArray, erasures: LongArray = longArrayOf()` | `DecodedSymbols` |
| `squarefreeFactorization` | `field: Int, f: IntArray` | `Array<Factor>` |
| `distinctDegreeFactorization` | `field: Int, f: IntArray` | `Array<Factor>` |
| `equalDegreeFactorization` | `field: Int, f: IntArray, d: Long` | `Array<Factor>` |
| `factor` | `field: Int, f: IntArray` | `Array<Factor>` |
| `weightDistribution` | `field: Int, n: Long, k: Long, generator: IntArray` | `LongArray` |
| `krawtchouk` | `q: Int, n: Int, j: Int, x: Int` | `I128` |
| `macwilliams` | `q: Int, n: Long, k: Int, a: LongArray` | `LongArray` |
| `polyDegree` | `a: IntArray` | `Degree` |
| `polyScale` | `field: Int, a: IntArray, c: Int` | `IntArray` |
| `polyDivRem` | `field: Int, a: IntArray, b: IntArray` | `DivRem` |
| `polyEval` | `field: Int, a: IntArray, x: Int` | `Int` |
| `polyMulMod` | `field: Int, a: IntArray, b: IntArray, m: IntArray` | `IntArray` |
| `polyPowMod` | `field: Int, a: IntArray, e: Long, m: IntArray` | `IntArray` |
| `bchGenerator` | `m: Int, prim: Int, t: Int` | `Long` |
| `bchDimension` | `m: Int, prim: Int, t: Int` | `Int` |
| `bchEncode` | `m: Int, prim: Int, t: Int, message: Long` | `Long` |
| `bchSyndromes` | `m: Int, prim: Int, t: Int, word: Long` | `IntArray` |
| `qrGenerators` | `n: Int` | `QrGenerators` |
| `cyclicEncode` | `n: Int, g: Long, message: Long` | `Long` |
| `bchDecode` | `m: Int, prim: Int, t: Int, word: Long` | `BinaryDecoded` |
| `sphereVolume` | `q: Int, n: Int, r: Int` | `U128` |
| `plotkinBound` | `n: Int, d: Int` | `U128` |
| `griesmerLength` | `q: Int, k: Int, d: Long` | `Long` |
| `hammingEncode` | `r: Int, message: Long` | `Long` |
| `hammingSyndrome` | `r: Int, word: Long` | `Int` |
| `hammingDecode` | `r: Int, word: Long` | `BinaryDecoded` |
| `extendedHammingEncode` | `r: Int, message: Long` | `Long` |
| `extendedHammingDecode` | `r: Int, word: Long` | `BinaryDecoded` |
| `isIrreducible` | `field: Int, f: IntArray` | `Int` |
| `orderOfX` | `field: Int, f: IntArray` | `Long` |
| `isPrimitive` | `field: Int, f: IntArray` | `Int` |
| `firstIrreducible` | `field: Int, m: Long` | `IntArray` |
| `firstPrimitive` | `field: Int, m: Long` | `IntArray` |
| `countIrreducible` | `field: Int, m: Long` | `U128` |
| `countPrimitive` | `field: Int, m: Long` | `Long` |
| `rmDimension` | `r: Int, m: Int` | `Int` |
| `rmGenerator` | `r: Int, m: Int` | `LongArray` |
| `rmEncode` | `r: Int, m: Int, message: Long` | `Long` |
| `rmDecode` | `r: Int, m: Int, word: Long` | `BinaryDecoded` |
| `rm1DecodeMl` | `m: Int, word: Long` | `BinaryDecoded` |
| `rm1DecodeSoft` | `m: Int, soft: IntArray` | `BinaryDecoded` |
| `polyAdd` | `field: Int, a: IntArray, b: IntArray` | `IntArray` |
| `polySub` | `field: Int, a: IntArray, b: IntArray` | `IntArray` |
| `polyMul` | `field: Int, a: IntArray, b: IntArray` | `IntArray` |
| `polyRem` | `field: Int, a: IntArray, b: IntArray` | `IntArray` |
| `polyGcd` | `field: Int, a: IntArray, b: IntArray` | `IntArray` |
| `polyMonic` | `field: Int, a: IntArray` | `IntArray` |
| `polyDerivative` | `field: Int, a: IntArray` | `IntArray` |
| `singletonBound` | `q: Int, n: Int, d: Int` | `U128` |
| `hammingBound` | `q: Int, n: Int, d: Int` | `U128` |
| `gilbertVarshamovBound` | `q: Int, n: Int, d: Int` | `U128` |
| `errorKind` | `code: Int` | `FiniteFieldsCodesException.Kind` |
| `errorKindName` | `code: Int` | `String` |
| `version` | `none` | `String` |
| `ntt` | `field: Int, data: IntArray, root: Int` | `IntArray` |
| `intt` | `field: Int, data: IntArray, root: Int` | `IntArray` |
| `convolveMod` | `field: Int, a: IntArray, b: IntArray` | `IntArray` |
| `nttRoot` | `field: Int, n: Long` | `Int` |
| `convolveCyclicMod` | `field: Int, a: IntArray, b: IntArray` | `IntArray` |
| `gf2mAdd` | `m: Long, polynomial: Int, a: Int, b: Int` | `Int` |
| `gf2mMul` | `m: Long, polynomial: Int, a: Int, b: Int` | `Int` |
| `gf2mPow` | `m: Long, polynomial: Int, a: Int, e: Long` | `Int` |
| `gf2mInv` | `m: Long, polynomial: Int, a: Int` | `Int` |
| `gf2mFillTables` | `m: Long, polynomial: Int` | `Tables` |
| `gf2mMulTables` | `m: Long, polynomial: Int, exp: IntArray, log: IntArray, a: Int, b: Int` | `Int` |
| `rs2mGenerator` | `m: Long, polynomial: Int, parity: Long, firstRoot: Long = 0L` | `IntArray` |
| `rs2mEncode` | `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, message: IntArray` | `IntArray` |
| `rs2mSyndromes` | `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: IntArray` | `IntArray` |
| `rs2mDecode` | `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: IntArray, erasures: LongArray = longArrayOf()` | `DecodedSymbols` |
| `rs2mEncodeBytes` | `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, message: ByteArray` | `ByteArray` |
| `rs2mSyndromesBytes` | `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: ByteArray` | `IntArray` |
| `rs2mDecodeBytes` | `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: ByteArray, erasures: LongArray = longArrayOf()` | `DecodedBytes` |
### isPrime

```kotlin
fun isPrime(n: Int): Int
```

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**Inputs:** `n: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rsGenerator

```kotlin
fun rsGenerator(field: Int, n: Long, k: Long, alpha: Int): IntArray
```

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**Inputs:** `field: Int, n: Long, k: Long, alpha: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rsEncode

```kotlin
fun rsEncode(field: Int, n: Long, k: Long, alpha: Int, message: IntArray): IntArray
```

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**Inputs:** `field: Int, n: Long, k: Long, alpha: Int, message: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rsSyndromes

```kotlin
fun rsSyndromes(field: Int, n: Long, k: Long, alpha: Int, word: IntArray): IntArray
```

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**Inputs:** `field: Int, n: Long, k: Long, alpha: Int, word: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rsDecode

```kotlin
fun rsDecode(field: Int, n: Long, k: Long, alpha: Int, word: IntArray): DecodedSymbols
```

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**Inputs:** `field: Int, n: Long, k: Long, alpha: Int, word: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `DecodedSymbols`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rsDecodeErasures

```kotlin
fun rsDecodeErasures(field: Int, n: Long, k: Long, alpha: Int, word: IntArray, erasures: LongArray = longArrayOf()): DecodedSymbols
```

**In plain words:** `rs_decode_erasures`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.

**Inputs:** `field: Int, n: Long, k: Long, alpha: Int, word: IntArray, erasures: LongArray = longArrayOf()`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `DecodedSymbols`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### squarefreeFactorization

```kotlin
fun squarefreeFactorization(field: Int, f: IntArray): Array<Factor>
```

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**Inputs:** `field: Int, f: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Array<Factor>`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### distinctDegreeFactorization

```kotlin
fun distinctDegreeFactorization(field: Int, f: IntArray): Array<Factor>
```

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**Inputs:** `field: Int, f: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Array<Factor>`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### equalDegreeFactorization

```kotlin
fun equalDegreeFactorization(field: Int, f: IntArray, d: Long): Array<Factor>
```

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**Inputs:** `field: Int, f: IntArray, d: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Array<Factor>`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### factor

```kotlin
fun factor(field: Int, f: IntArray): Array<Factor>
```

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**Inputs:** `field: Int, f: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Array<Factor>`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### weightDistribution

```kotlin
fun weightDistribution(field: Int, n: Long, k: Long, generator: IntArray): LongArray
```

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**Inputs:** `field: Int, n: Long, k: Long, generator: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `LongArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### krawtchouk

```kotlin
fun krawtchouk(q: Int, n: Int, j: Int, x: Int): I128
```

**In plain words:** Computes a number that you need to move between a code and its dual code.

**Inputs:** `q: Int, n: Int, j: Int, x: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `I128`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### macwilliams

```kotlin
fun macwilliams(q: Int, n: Long, k: Int, a: LongArray): LongArray
```

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

**Inputs:** `q: Int, n: Long, k: Int, a: LongArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `LongArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyDegree

```kotlin
fun polyDegree(a: IntArray): Degree
```

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

**Inputs:** `a: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Degree`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyScale

```kotlin
fun polyScale(field: Int, a: IntArray, c: Int): IntArray
```

**In plain words:** Multiplies each coefficient of a polynomial by one number.

**Inputs:** `field: Int, a: IntArray, c: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyDivRem

```kotlin
fun polyDivRem(field: Int, a: IntArray, b: IntArray): DivRem
```

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

**Inputs:** `field: Int, a: IntArray, b: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `DivRem`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyEval

```kotlin
fun polyEval(field: Int, a: IntArray, x: Int): Int
```

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

**Inputs:** `field: Int, a: IntArray, x: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyMulMod

```kotlin
fun polyMulMod(field: Int, a: IntArray, b: IntArray, m: IntArray): IntArray
```

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

**Inputs:** `field: Int, a: IntArray, b: IntArray, m: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyPowMod

```kotlin
fun polyPowMod(field: Int, a: IntArray, e: Long, m: IntArray): IntArray
```

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

**Inputs:** `field: Int, a: IntArray, e: Long, m: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### bchGenerator

```kotlin
fun bchGenerator(m: Int, prim: Int, t: Int): Long
```

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**Inputs:** `m: Int, prim: Int, t: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Long`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### bchDimension

```kotlin
fun bchDimension(m: Int, prim: Int, t: Int): Int
```

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**Inputs:** `m: Int, prim: Int, t: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### bchEncode

```kotlin
fun bchEncode(m: Int, prim: Int, t: Int, message: Long): Long
```

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**Inputs:** `m: Int, prim: Int, t: Int, message: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Long`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### bchSyndromes

```kotlin
fun bchSyndromes(m: Int, prim: Int, t: Int, word: Long): IntArray
```

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**Inputs:** `m: Int, prim: Int, t: Int, word: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### qrGenerators

```kotlin
fun qrGenerators(n: Int): QrGenerators
```

**In plain words:** Both generators of the binary quadratic-residue code of length n (bit masks).

**Inputs:** `n: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `QrGenerators`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### cyclicEncode

```kotlin
fun cyclicEncode(n: Int, g: Long, message: Long): Long
```

**In plain words:** Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).

**Inputs:** `n: Int, g: Long, message: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Long`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### bchDecode

```kotlin
fun bchDecode(m: Int, prim: Int, t: Int, word: Long): BinaryDecoded
```

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**Inputs:** `m: Int, prim: Int, t: Int, word: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `BinaryDecoded`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### sphereVolume

```kotlin
fun sphereVolume(q: Int, n: Int, r: Int): U128
```

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**Inputs:** `q: Int, n: Int, r: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `U128`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### plotkinBound

```kotlin
fun plotkinBound(n: Int, d: Int): U128
```

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**Inputs:** `n: Int, d: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `U128`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### griesmerLength

```kotlin
fun griesmerLength(q: Int, k: Int, d: Long): Long
```

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**Inputs:** `q: Int, k: Int, d: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Long`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### hammingEncode

```kotlin
fun hammingEncode(r: Int, message: Long): Long
```

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

**Inputs:** `r: Int, message: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Long`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### hammingSyndrome

```kotlin
fun hammingSyndrome(r: Int, word: Long): Int
```

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**Inputs:** `r: Int, word: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### hammingDecode

```kotlin
fun hammingDecode(r: Int, word: Long): BinaryDecoded
```

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

**Inputs:** `r: Int, word: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `BinaryDecoded`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### extendedHammingEncode

```kotlin
fun extendedHammingEncode(r: Int, message: Long): Long
```

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**Inputs:** `r: Int, message: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Long`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### extendedHammingDecode

```kotlin
fun extendedHammingDecode(r: Int, word: Long): BinaryDecoded
```

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**Inputs:** `r: Int, word: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `BinaryDecoded`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### isIrreducible

```kotlin
fun isIrreducible(field: Int, f: IntArray): Int
```

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**Inputs:** `field: Int, f: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### orderOfX

```kotlin
fun orderOfX(field: Int, f: IntArray): Long
```

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

**Inputs:** `field: Int, f: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Long`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### isPrimitive

```kotlin
fun isPrimitive(field: Int, f: IntArray): Int
```

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

**Inputs:** `field: Int, f: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### firstIrreducible

```kotlin
fun firstIrreducible(field: Int, m: Long): IntArray
```

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**Inputs:** `field: Int, m: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### firstPrimitive

```kotlin
fun firstPrimitive(field: Int, m: Long): IntArray
```

**In plain words:** Finds the first primitive polynomial of a given degree.

**Inputs:** `field: Int, m: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### countIrreducible

```kotlin
fun countIrreducible(field: Int, m: Long): U128
```

**In plain words:** Number of monic irreducibles of degree m, as low and high 64-bit halves.

**Inputs:** `field: Int, m: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `U128`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### countPrimitive

```kotlin
fun countPrimitive(field: Int, m: Long): Long
```

**In plain words:** Number of monic primitive polynomials of degree m.

**Inputs:** `field: Int, m: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Long`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rmDimension

```kotlin
fun rmDimension(r: Int, m: Int): Int
```

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**Inputs:** `r: Int, m: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rmGenerator

```kotlin
fun rmGenerator(r: Int, m: Int): LongArray
```

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**Inputs:** `r: Int, m: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `LongArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rmEncode

```kotlin
fun rmEncode(r: Int, m: Int, message: Long): Long
```

**In plain words:** Turns a message into a Reed-Muller codeword.

**Inputs:** `r: Int, m: Int, message: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Long`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rmDecode

```kotlin
fun rmDecode(r: Int, m: Int, word: Long): BinaryDecoded
```

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**Inputs:** `r: Int, m: Int, word: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `BinaryDecoded`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rm1DecodeMl

```kotlin
fun rm1DecodeMl(m: Int, word: Long): BinaryDecoded
```

**In plain words:** First-order Reed-Muller maximum-likelihood decoding of a word bit mask.

**Inputs:** `m: Int, word: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `BinaryDecoded`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rm1DecodeSoft

```kotlin
fun rm1DecodeSoft(m: Int, soft: IntArray): BinaryDecoded
```

**In plain words:** First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.

**Inputs:** `m: Int, soft: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `BinaryDecoded`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyAdd

```kotlin
fun polyAdd(field: Int, a: IntArray, b: IntArray): IntArray
```

**In plain words:** Adds two polynomials.

**Inputs:** `field: Int, a: IntArray, b: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polySub

```kotlin
fun polySub(field: Int, a: IntArray, b: IntArray): IntArray
```

**In plain words:** Subtracts one polynomial from another.

**Inputs:** `field: Int, a: IntArray, b: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyMul

```kotlin
fun polyMul(field: Int, a: IntArray, b: IntArray): IntArray
```

**In plain words:** Multiplies two polynomials.

**Inputs:** `field: Int, a: IntArray, b: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyRem

```kotlin
fun polyRem(field: Int, a: IntArray, b: IntArray): IntArray
```

**In plain words:** Gives the remainder when you divide one polynomial by another.

**Inputs:** `field: Int, a: IntArray, b: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyGcd

```kotlin
fun polyGcd(field: Int, a: IntArray, b: IntArray): IntArray
```

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

**Inputs:** `field: Int, a: IntArray, b: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyMonic

```kotlin
fun polyMonic(field: Int, a: IntArray): IntArray
```

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

**Inputs:** `field: Int, a: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### polyDerivative

```kotlin
fun polyDerivative(field: Int, a: IntArray): IntArray
```

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

**Inputs:** `field: Int, a: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### singletonBound

```kotlin
fun singletonBound(q: Int, n: Int, d: Int): U128
```

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**Inputs:** `q: Int, n: Int, d: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `U128`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### hammingBound

```kotlin
fun hammingBound(q: Int, n: Int, d: Int): U128
```

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**Inputs:** `q: Int, n: Int, d: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `U128`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### gilbertVarshamovBound

```kotlin
fun gilbertVarshamovBound(q: Int, n: Int, d: Int): U128
```

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**Inputs:** `q: Int, n: Int, d: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `U128`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### errorKind

```kotlin
fun errorKind(code: Int): FiniteFieldsCodesException.Kind
```

**In plain words:** Return the low-byte error kind.

**Inputs:** `code: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `FiniteFieldsCodesException.Kind`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### errorKindName

```kotlin
fun errorKindName(code: Int): String
```

**In plain words:** Return a static null-terminated error kind name.

**Inputs:** `code: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `String`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### version

```kotlin
fun version(): String
```

**In plain words:** Return the static null-terminated library version.

**Inputs:** `none`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `String`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### ntt

```kotlin
fun ntt(field: Int, data: IntArray, root: Int): IntArray
```

**In plain words:** Turns a list of numbers into its transform, in place.

**Inputs:** `field: Int, data: IntArray, root: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### intt

```kotlin
fun intt(field: Int, data: IntArray, root: Int): IntArray
```

**In plain words:** Undoes the forward transform and gives back the original list.

**Inputs:** `field: Int, data: IntArray, root: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### convolveMod

```kotlin
fun convolveMod(field: Int, a: IntArray, b: IntArray): IntArray
```

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

**Inputs:** `field: Int, a: IntArray, b: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### nttRoot

```kotlin
fun nttRoot(field: Int, n: Long): Int
```

**In plain words:** Finds a number that you can use as the root for a transform of a given length.

**Inputs:** `field: Int, n: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### convolveCyclicMod

```kotlin
fun convolveCyclicMod(field: Int, a: IntArray, b: IntArray): IntArray
```

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

**Inputs:** `field: Int, a: IntArray, b: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### gf2mAdd

```kotlin
fun gf2mAdd(m: Long, polynomial: Int, a: Int, b: Int): Int
```

**In plain words:** Adds two symbols of GF(2^m). The sum is the bitwise exclusive or.

**Inputs:** `m: Long, polynomial: Int, a: Int, b: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### gf2mMul

```kotlin
fun gf2mMul(m: Long, polynomial: Int, a: Int, b: Int): Int
```

**In plain words:** Multiplies two symbols of GF(2^m) modulo the field polynomial.

**Inputs:** `m: Long, polynomial: Int, a: Int, b: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### gf2mPow

```kotlin
fun gf2mPow(m: Long, polynomial: Int, a: Int, e: Long): Int
```

**In plain words:** Raises a symbol of GF(2^m) to a power `e`.

**Inputs:** `m: Long, polynomial: Int, a: Int, e: Long`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### gf2mInv

```kotlin
fun gf2mInv(m: Long, polynomial: Int, a: Int): Int
```

**In plain words:** Gives the inverse of a non-zero symbol of GF(2^m).

**Inputs:** `m: Long, polynomial: Int, a: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### gf2mFillTables

```kotlin
fun gf2mFillTables(m: Long, polynomial: Int): Tables
```

**In plain words:** Makes the exponent table and the logarithm table of GF(2^m).

**Inputs:** `m: Long, polynomial: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Tables`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### gf2mMulTables

```kotlin
fun gf2mMulTables(m: Long, polynomial: Int, exp: IntArray, log: IntArray, a: Int, b: Int): Int
```

**In plain words:** Multiplies two symbols with the tables of `gf2mFillTables`.

**Inputs:** `m: Long, polynomial: Int, exp: IntArray, log: IntArray, a: Int, b: Int`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `Int`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rs2mGenerator

```kotlin
fun rs2mGenerator(m: Long, polynomial: Int, parity: Long, firstRoot: Long = 0L): IntArray
```

**In plain words:** Gives the generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first.

**Inputs:** `m: Long, polynomial: Int, parity: Long, firstRoot: Long = 0L`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rs2mEncode

```kotlin
fun rs2mEncode(m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, message: IntArray): IntArray
```

**In plain words:** Turns a message into a Reed-Solomon codeword over GF(2^m). The check symbols come first.

**Inputs:** `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, message: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rs2mSyndromes

```kotlin
fun rs2mSyndromes(m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: IntArray): IntArray
```

**In plain words:** Gives the `n - k` syndromes of a word over GF(2^m). All zero means a codeword.

**Inputs:** `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: IntArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rs2mDecode

```kotlin
fun rs2mDecode(m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: IntArray, erasures: LongArray = longArrayOf()): DecodedSymbols
```

**In plain words:** Corrects errors and known erasures of a Reed-Solomon word over GF(2^m).

**Inputs:** `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: IntArray, erasures: LongArray = longArrayOf()`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `DecodedSymbols`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rs2mEncodeBytes

```kotlin
fun rs2mEncodeBytes(m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, message: ByteArray): ByteArray
```

**In plain words:** Reed-Solomon encoding on bytes over GF(2^8). The check symbols come first.

**Inputs:** `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, message: ByteArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `ByteArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rs2mSyndromesBytes

```kotlin
fun rs2mSyndromesBytes(m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: ByteArray): IntArray
```

**In plain words:** Gives the `n - k` syndromes of a byte word over GF(2^8).

**Inputs:** `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: ByteArray`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `IntArray`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

### rs2mDecodeBytes

```kotlin
fun rs2mDecodeBytes(m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: ByteArray, erasures: LongArray = longArrayOf()): DecodedBytes
```

**In plain words:** Corrects errors and known erasures of a byte word over GF(2^8).

**Inputs:** `m: Long, polynomial: Int, n: Long, k: Long, firstRoot: Long = 0L, word: ByteArray, erasures: LongArray = longArrayOf()`. All values are dimensionless. Counts are in symbols or bits.

**Result:** `DecodedBytes`, dimensionless. Arrays contain symbols or coefficients; records have the named properties described above.

Not in this language: Fp::new, Fp::modulus, Fp::reduce, Fp::add, Fp::sub, Fp::neg, Fp::mul, Fp::pow, Fp::inv, Fp::div, Fp::order, Fp::primitive_root, ExtField::new, ExtField::add, ExtField::sub, ExtField::mul, ExtField::inv, ExtField::pow, ExtField::frobenius, ExtField::trace, ExtField::norm, ExtField::min_poly, ExtField::order

## Release notes

Version 0.1.0 adds the Kotlin layer over Java 22, named and default arguments,
named result properties and exact integer operations.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
