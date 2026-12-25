# @ricemath/finite-fields-codes, for JavaScript and TypeScript

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This package does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. For example, you can encode 4 data bits as 7 bits. If the receiver gets one of the 7 bits wrong, the library finds which bit is wrong and gives back the right 4 bits. Engineers, students and teachers of coding theory use it. So do people who need exact results and not rounded ones.

The package has prime fields, polynomials over GF(p), factoring, Reed-Solomon, BCH, Hamming and Reed-Muller codes, and code bounds. Every number comes from a WebAssembly file in the package. The JavaScript code computes nothing. The package has TypeScript types.

## Install

```sh
npm install @ricemath/finite-fields-codes
```

- Use Node 22 or later, or a browser that runs WebAssembly.
- The package is an ES module only. It has no `require` entry.
- The release on npm is 0.1.1 (2026-12-10).
- Import it like this:

```js
import { load } from "@ricemath/finite-fields-codes";
```

In the examples below, `m` is the loaded module: `const m = await load();`. All functions are members of `m.f64`.

## Quick start

**Node.** This program gets a result:

```js
import { load } from "@ricemath/finite-fields-codes";

const m = await load();
const word = m.f64.hammingEncode(3, 0b1011);
const wrong = word ^ 0b100n; // one bit is damaged
console.log(m.f64.hammingDecode(3, wrong));
```

Printed:

```text
{ codeword: 85n, message: 11n, errors: 1 }
```

**Node.** This program shows an error:

```js
import { load, FiniteFieldsCodesError } from "@ricemath/finite-fields-codes";

const m = await load();
try {
  m.f64.hammingEncode(9, 1);
} catch (e) {
  console.log(e instanceof FiniteFieldsCodesError);
  console.log(e.status, e.code, e.input);
  console.log(e.reason);
}
```

Printed:

```text
true
257 invalid_input r
must be in 2..=6
```

**Browser.** Call `load()` with no argument. It fetches `finite-fields-codes.wasm` from the folder of `finite-fields-codes.js`. The server must send that file. A bundler can move the .wasm file. In that case, pass the bytes or a compiled `WebAssembly.Module` to `load()`.

```js
import { load } from "@ricemath/finite-fields-codes";

const bytes = await (await fetch("/assets/finite-fields-codes.wasm")).arrayBuffer();
const m = await load(bytes);
console.log(m.f64.isPrime(97)); // true
```

## Functions

All functions are members of `m.f64`. Each name below links to its section.

| Function | Use |
| --- | --- |
| [`call`](#call) | Call a function by its C name. |
| [`isPrime`](#isprime) | Tells you if a number is a prime. |
| [`polyDegree`](#polydegree) | Tells you the highest power of `x` in a polynomial. |
| [`polyAdd`](#polyadd) | Adds two polynomials. |
| [`polySub`](#polysub) | Subtracts one polynomial from another. |
| [`polyScale`](#polyscale) | Multiplies each coefficient of a polynomial by one number. |
| [`polyMul`](#polymul) | Multiplies two polynomials. |
| [`polyDivRem`](#polydivrem) | Divides one polynomial by another and gives the quotient and the remainder. |
| [`polyRem`](#polyrem) | Gives the remainder when you divide one polynomial by another. |
| [`polyMonic`](#polymonic) | Scales a polynomial so that its highest coefficient is 1. |
| [`polyGcd`](#polygcd) | Finds the largest polynomial that divides two polynomials. |
| [`polyEval`](#polyeval) | Puts a number into a polynomial and gives the result. |
| [`polyDerivative`](#polyderivative) | Gives the slope polynomial of a polynomial, that is, its formal derivative. |
| [`polyMulMod`](#polymulmod) | Multiplies two polynomials and keeps only the remainder after division by a third one. |
| [`polyPowMod`](#polypowmod) | Raises a polynomial to a large power and keeps only the remainder after division by another polynomial. |
| [`isIrreducible`](#isirreducible) | Tells you if a polynomial can be split into smaller polynomials. |
| [`orderOfX`](#orderofx) | Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1. |
| [`isPrimitive`](#isprimitive) | Tells you if a polynomial is irreducible and if its root makes every non-zero element. |
| [`firstIrreducible`](#firstirreducible) | Finds the first irreducible polynomial of a given degree. |
| [`firstPrimitive`](#firstprimitive) | Finds the first primitive polynomial of a given degree. |
| [`countIrreducible`](#countirreducible) | Counts the monic irreducible polynomials of one degree over GF(p). |
| [`countPrimitive`](#countprimitive) | Counts the monic primitive polynomials of one degree over GF(p). |
| [`squarefreeFactorization`](#squarefreefactorization) | Splits a polynomial into parts that have no repeated factor. |
| [`distinctDegreeFactorization`](#distinctdegreefactorization) | Groups the factors of a polynomial by their degree. |
| [`equalDegreeFactorization`](#equaldegreefactorization) | Splits a polynomial whose factors all have the same degree into those factors. |
| [`factor`](#factor) | Splits a polynomial into its irreducible parts, with the number of times each part occurs. |
| [`hammingEncode`](#hammingencode) | Turns a short message into a longer word with check bits. |
| [`hammingSyndrome`](#hammingsyndrome) | Computes a check number for a received word. |
| [`hammingDecode`](#hammingdecode) | Repairs a received word that has at most one wrong bit, and gives back the message. |
| [`extendedHammingEncode`](#extendedhammingencode) | Like the Hamming encoder, but it adds one more check bit. |
| [`extendedHammingDecode`](#extendedhammingdecode) | Repairs one wrong bit and reports when two bits are wrong, which it cannot repair. |
| [`bchGenerator`](#bchgenerator) | Gives the polynomial that all words of a BCH code share. |
| [`bchDimension`](#bchdimension) | Tells you how many message bits one word of a BCH code holds. |
| [`bchEncode`](#bchencode) | Turns a message into a BCH codeword that can survive a few wrong bits. |
| [`bchSyndromes`](#bchsyndromes) | Computes the check values of a received word. |
| [`bchDecode`](#bchdecode) | Repairs a received word that has up to `t` wrong bits, and gives back the message. |
| [`qrGenerators`](#qrgenerators) | Gives the two generator polynomials of the binary quadratic-residue code of a prime length. |
| [`cyclicEncode`](#cyclicencode) | Encodes a message with the generator polynomial of any binary cyclic code. |
| [`rsGenerator`](#rsgenerator) | Gives the polynomial that all words of a Reed-Solomon code share. |
| [`rsEncode`](#rsencode) | Turns a message into a Reed-Solomon codeword. |
| [`rsSyndromes`](#rssyndromes) | Computes the check values of a received word. |
| [`rsDecode`](#rsdecode) | Repairs a received word that has up to `(n - k) / 2` wrong symbols. |
| [`rsDecodeErasures`](#rsdecodeerasures) | Repairs a received word when you know the places of the lost symbols. |
| [`rmDimension`](#rmdimension) | Tells you how many message bits one word of a Reed-Muller code holds. |
| [`rmGenerator`](#rmgenerator) | Gives the rows that make up the code. |
| [`rmEncode`](#rmencode) | Turns a message into a Reed-Muller codeword. |
| [`rmDecode`](#rmdecode) | Repairs a received word that has some wrong bits, and gives back the message. |
| [`rm1DecodeMl`](#rm1decodeml) | Repairs a received word of a first-order Reed-Muller code with the best possible guess. |
| [`rm1DecodeSoft`](#rm1decodesoft) | Repairs a first-order Reed-Muller word from soft values, that is, from signed numbers that show how sure each bit is. |
| [`ntt`](#ntt) | Computes the number-theoretic transform of a list, which is the exact version of the Fourier transform in GF(p). |
| [`intt`](#intt) | Undoes `ntt` and gives back the original list. |
| [`convolveMod`](#convolvemod) | Multiplies two polynomials exactly by the transform. |
| [`sphereVolume`](#spherevolume) | Counts the words that differ from a given word in at most `r` places. |
| [`singletonBound`](#singletonbound) | Tells you the most codewords that a code of a given length and distance can have, by a simple rule. |
| [`hammingBound`](#hammingbound) | Tells you the most codewords that a code can have if the spheres around the codewords must not overlap. |
| [`gilbertVarshamovBound`](#gilbertvarshamovbound) | Tells you how many codewords a code can surely have. |
| [`plotkinBound`](#plotkinbound) | Tells you the most codewords of a binary code when the distance is large. |
| [`griesmerLength`](#griesmerlength) | Tells you the shortest length that a code with `k` message symbols and distance `d` can have. |
| [`weightDistribution`](#weightdistribution) | Counts how many codewords have each number of non-zero symbols. |
| [`krawtchouk`](#krawtchouk) | Computes a number that you need to move between a code and its dual code. |
| [`macwilliams`](#macwilliams) | Gives the weight counts of the dual code when you know the weight counts of the code. |
| [`gf2mAdd`](#gf2madd) | Adds two symbols of GF(2^m). |
| [`gf2mMul`](#gf2mmul) | Multiplies two symbols of GF(2^m), modulo the field polynomial. |
| [`gf2mPow`](#gf2mpow) | Raises a symbol of GF(2^m) to a power. |
| [`gf2mInv`](#gf2minv) | Finds the inverse of a non-zero symbol of GF(2^m). |
| [`gf2mFillTables`](#gf2mfilltables) | Builds the exponent table and the logarithm table of GF(2^m). |
| [`gf2mMulTables`](#gf2mmultables) | Multiplies two symbols by the tables of `gf2mFillTables`. |
| [`rs2mGenerator`](#rs2mgenerator) | Gives the generator polynomial of a Reed-Solomon code over GF(2^m). |
| [`rs2mEncode`](#rs2mencode) | Encodes a message of `k` symbols into a word of `n` symbols. |
| [`rs2mSyndromes`](#rs2msyndromes) | Computes the `n - k` check values of a word. |
| [`rs2mDecode`](#rs2mdecode) | Repairs a received word that has errors and lost symbols. |
| [`rs2mEncodeBytes`](#rs2mencodebytes) | Encodes bytes like `rs2mEncode`. |
| [`rs2mSyndromesBytes`](#rs2msyndromesbytes) | Computes the check values of a byte word. |
| [`rs2mDecodeBytes`](#rs2mdecodebytes) | Repairs a byte word like `rs2mDecode`. |

Not in this language: Fp::new, Fp::modulus, Fp::reduce, Fp::add, Fp::sub, Fp::neg, Fp::mul, Fp::pow, Fp::inv, Fp::div, Fp::order, Fp::primitive_root, ExtField::new, ExtField::add, ExtField::sub, ExtField::mul, ExtField::inv, ExtField::pow, ExtField::frobenius, ExtField::trace, ExtField::norm, ExtField::min_poly, ExtField::order, ntt_root, convolve_cyclic_mod

Words to know: a polynomial is a list of numbers, lowest power first, so `[1, 0, 1]` means `1 + x^2`. A codeword is a valid word of a code. A syndrome is a check value that is 0 when a word is a codeword. A binary word is a whole number, and bit 0 is the lowest bit.

### `call`

**In plain words:** Calls any function of the module by its C name. Use it when no wrapper function exists.

**Call:** `m.f64.call(name, args)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `name` | `string` | none | The C name of the function. | Must be a known name. |
| `args` | `unknown[]` | none | The arguments, in the order of the C function. | Optional. |

**Result:** `unknown`. The result of the C function, in the shape that the wrapper uses.

**Errors:** An unknown name throws `FiniteFieldsCodesError` with status 100 and code `bad_call`. It makes no call. Correct the name.

**Example:**

```js
try {
  m.f64.call("no_such_function", []);
} catch (e) {
  console.log(e.status, e.code);
}
```

Printed:

```text
100 bad_call
```

**Method:** It looks up the name in the table of the module and calls the function.

### `isPrime`

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**Call:** `m.f64.isPrime(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | none | The number to test. | A whole number from 0 to 4294967295. |

**Result:** `boolean`. `true` when `n` is prime.

**Errors:** None for a number that fits in 32 bits.

**Example:**

```js
console.log(m.f64.isPrime(97));
console.log(m.f64.isPrime(91));
```

Printed:

```text
true
false
```

**Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

### `polyDegree`

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

**Call:** `m.f64.polyDegree(a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Whole numbers. |

**Result:** `{ degree, found }`. The degree.

- `degree` (`number`): the highest power with a non-zero coefficient.
- `found` (`boolean`): `false` when the polynomial is zero.

**Errors:** None.

**Example:**

```js
console.log(m.f64.polyDegree([1, 0, 1]));
```

Printed:

```text
{ degree: 2, found: true }
```

**Method:** It finds the last coefficient that is not zero.

### `ntt`

**In plain words:** Turns a list of numbers into its transform, in place.

**Call:** `m.f64.ntt(field, root, data)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `root` | `number` | element | A primitive root of unity of order `data.length`. | For length 4 and `p` 17, use 4. |
| `data` | `number[]` | values | The list to transform. | Each value below `p`. Length a power of two that divides `p - 1`, at most 128. |

**Result:** `number[]`. The transformed list, of the same length.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the length is not a power of two that divides `p - 1`, when `root` has the wrong order, or when a value is not below `p`. Every value must be a whole number from 0 to 4294967295. A value that is not a whole number, or is 2^32 or more (for example a number at or above 2^53 that a `number` cannot hold exactly), is refused with a `FiniteFieldsCodesError` that names the limit; it is never rounded.

**Example:**

```js
console.log(m.f64.ntt(17, 4, [1, 2, 3, 4]));
```

Printed:

```text
[ 10, 7, 15, 6 ]
```

**Method:** It uses a radix-2 transform with exact modular arithmetic.

### `intt`

**In plain words:** Undoes the forward transform and gives back the original list.

**Call:** `m.f64.intt(field, root, data)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `root` | `number` | element | A primitive root of unity of order `data.length`. | For length 4 and `p` 17, use 4. |
| `data` | `number[]` | values | The list to transform. | Each value below `p`. Length a power of two that divides `p - 1`, at most 128. |

**Result:** `number[]`. The original list, of the same length.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the length is not a power of two that divides `p - 1`, when `root` has the wrong order, or when a value is not below `p`. Every value must be a whole number from 0 to 4294967295. A value that is not a whole number, or is 2^32 or more (for example a number at or above 2^53 that a `number` cannot hold exactly), is refused with a `FiniteFieldsCodesError` that names the limit; it is never rounded.

**Example:**

```js
console.log(m.f64.intt(17, 4, [10, 7, 15, 6]));
```

Printed:

```text
[ 1, 2, 3, 4 ]
```

**Method:** It runs the transform with the inverse root and divides by the length.

### `convolveMod`

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

**Call:** `m.f64.convolveMod(field, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Not empty. Each coefficient is below `p`. |
| `b` | `number[]` | coefficients | A polynomial, lowest power first. | Not empty. Each coefficient is below `p`. |

**Result:** `number[]`. The product `a * b`, lowest power first, with `a.length + b.length - 1` coefficients.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `a` or `b` is empty, when a value is not below `p`, or when the next power of two above the product length does not divide `p - 1` or is over 128. Every value must be a whole number from 0 to 4294967295. A value that is not a whole number, or is 2^32 or more (for example a number at or above 2^53 that a `number` cannot hold exactly), is refused with a `FiniteFieldsCodesError` that names the limit; it is never rounded.

**Example:**

```js
console.log(m.f64.convolveMod(17, [1, 2, 3], [4, 5]));
```

Printed:

```text
[ 4, 13, 5, 15 ]
```

**Method:** It transforms both lists, multiplies them point by point and transforms back.

### `nttRoot`

**In plain words:** Finds a number that you can use as the root for a transform of a given length.

**Call:** `m.f64.nttRoot(field, n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `n` | `number` | count | The order of the root. | A power of two that divides `p - 1`. |

**Result:** `number`. The root, below `p`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `n` is not a power of two that divides `p - 1`.

**Example:**

```js
console.log(m.f64.nttRoot(17, 4));
```

Printed:

```text
13
```

**Method:** It takes the fixed generator of the field and raises it to the power `(p - 1) / n`.

### `convolveCyclicMod`

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

**Call:** `m.f64.convolveCyclicMod(field, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Its length is a power of two that divides `p - 1`. Each coefficient is below `p`. |
| `b` | `number[]` | coefficients | A polynomial, lowest power first. | The same length as `a`. Each coefficient is below `p`. |

**Result:** `number[]`. The cyclic convolution, with the length of `a`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the length is not a power of two that divides `p - 1`, when `a` and `b` differ in length, or when a value is not below `p`.

**Example:**

```js
console.log(m.f64.convolveCyclicMod(17, [1, 2, 3, 4], [1, 1, 0, 0]));
```

Printed:

```text
[ 5, 3, 5, 7 ]
```

**Method:** It transforms both lists, multiplies them point by point and transforms back.

### `gf2mAdd`

**In plain words:** Adds two elements of GF(2^m).

**Call:** `m.f64.gf2mAdd(m, polynomial, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The degree of the field GF(2^m). | From 1 to 16. |
| `polynomial` | `number` | bit mask | The reducing polynomial, with bit `m` set. | A whole number below 2^(m+1). |
| `a` | `number` | field element | The first element. | Below 2^m. |
| `b` | `number` | field element | The second element. | Below 2^m. |

**Result:** `number`. The sum.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` or `polynomial` is not valid, or when an element is 2^m or more.

**Example:**

```js
console.log(m.f64.gf2mAdd(3, 0b1011, 5, 3));
```

Printed:

```text
6
```

**Method:** It is the bit-wise exclusive or of the two values.

### `gf2mMul`

**In plain words:** Multiplies two elements of GF(2^m).

**Call:** `m.f64.gf2mMul(m, polynomial, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The degree of the field GF(2^m). | From 1 to 16. |
| `polynomial` | `number` | bit mask | The reducing polynomial, with bit `m` set. | A whole number below 2^(m+1). |
| `a` | `number` | field element | The first element. | Below 2^m. |
| `b` | `number` | field element | The second element. | Below 2^m. |

**Result:** `number`. The product.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` or `polynomial` is not valid, or when an element is 2^m or more.

**Example:**

```js
console.log(m.f64.gf2mMul(3, 0b1011, 5, 3));
```

Printed:

```text
4
```

**Method:** It multiplies the polynomials and reduces by `polynomial`.

### `gf2mPow`

**In plain words:** Raises an element of GF(2^m) to a power.

**Call:** `m.f64.gf2mPow(m, polynomial, a, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The degree of the field GF(2^m). | From 1 to 16. |
| `polynomial` | `number` | bit mask | The reducing polynomial, with bit `m` set. | A whole number below 2^(m+1). |
| `a` | `number` | field element | The base. | Below 2^m. |
| `e` | `number or bigint` | count | The exponent. | From 0 to 2^64 - 1. |

**Result:** `number`. `a` to the power `e`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` or `polynomial` is not valid, or when `a` is 2^m or more.

**Example:**

```js
console.log(m.f64.gf2mPow(3, 0b1011, 2, 5));
```

Printed:

```text
7
```

**Method:** It squares and multiplies.

### `gf2mInv`

**In plain words:** Gives the inverse of an element of GF(2^m).

**Call:** `m.f64.gf2mInv(m, polynomial, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The degree of the field GF(2^m). | From 1 to 16. |
| `polynomial` | `number` | bit mask | The reducing polynomial, with bit `m` set. | A whole number below 2^(m+1). |
| `a` | `number` | field element | The element. | Below 2^m. |

**Result:** `number`. The element `b` with `a * b = 1`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` or `polynomial` is not valid, or when `a` is zero or 2^m or more.

**Example:**

```js
console.log(m.f64.gf2mInv(3, 0b1011, 5));
```

Printed:

```text
2
```

**Method:** It raises the element to the power 2^m - 2.

### `gf2mFillTables`

**In plain words:** Builds the exponent table and the logarithm table of GF(2^m).

**Call:** `m.f64.gf2mFillTables(m, polynomial)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The degree of the field GF(2^m). | From 1 to 16. |
| `polynomial` | `number` | bit mask | The reducing polynomial, with bit `m` set. | A whole number below 2^(m+1). |

**Result:** An object `{ exp, log }`. `exp` holds the powers of `x` (2^m - 1 values). `log` holds the logarithms (2^m values).

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` or `polynomial` is not valid, or when `polynomial` is not primitive.

**Example:**

```js
console.log(m.f64.gf2mFillTables(3, 0b1011));
```

Printed:

```text
{
  exp: [
    1, 2, 4, 3,
    6, 7, 5
  ],
  log: [
    0, 0, 1, 3,
    2, 6, 4, 5
  ]
}
```

**Method:** It steps through the powers of `x`, which must be primitive.

### `gf2mMulTables`

**In plain words:** Multiplies two elements of GF(2^m) with the tables of `gf2mFillTables`.

**Call:** `m.f64.gf2mMulTables(m, polynomial, a, b, exp, log)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The degree of the field GF(2^m). | From 1 to 16. |
| `polynomial` | `number` | bit mask | The reducing polynomial, with bit `m` set. | A whole number below 2^(m+1). |
| `a` | `number` | field element | The first element. | Below 2^m. |
| `b` | `number` | field element | The second element. | Below 2^m. |
| `exp` | `number[]` | table | The exponent table. | 2^m - 1 values. |
| `log` | `number[]` | table | The logarithm table. | 2^m values. |

**Result:** `number`. The product.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` or `polynomial` is not valid, when a table has the wrong length, or when an element is 2^m or more.

**Example:**

```js
const t = m.f64.gf2mFillTables(3, 0b1011);
console.log(m.f64.gf2mMulTables(3, 0b1011, 5, 3, t.exp, t.log));
```

Printed:

```text
4
```

**Method:** It adds the two logarithms and reads the exponent table.

### `polyAdd`

**In plain words:** Adds two polynomials.

**Call:** `m.f64.polyAdd(field, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |
| `b` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `number[]`. The sum.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime or a coefficient is not below `field`. Correct the input.

**Example:**

```js
console.log(m.f64.polyAdd(5, [1, 0, 1], [1, 1]));
```

Printed:

```text
[ 2, 1, 1 ]
```

**Method:** It adds the coefficients one by one.

### `polySub`

**In plain words:** Subtracts one polynomial from another.

**Call:** `m.f64.polySub(field, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |
| `b` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `number[]`. The difference `a - b`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyAdd`.

**Example:**

```js
console.log(m.f64.polySub(5, [1, 0, 1], [1, 1]));
```

Printed:

```text
[ 0, 4, 1 ]
```

**Method:** It subtracts the coefficients one by one.

### `polyScale`

**In plain words:** Multiplies each coefficient of a polynomial by one number.

**Call:** `m.f64.polyScale(field, c, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `c` | `number` | field element | The factor. | Below `p`. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `number[]`. The product of `c` and `a`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyAdd`.

**Example:**

```js
console.log(m.f64.polyScale(5, 3, [1, 0, 1]));
```

Printed:

```text
[ 3, 0, 3 ]
```

**Method:** It multiplies each coefficient by `c`.

### `polyMul`

**In plain words:** Multiplies two polynomials.

**Call:** `m.f64.polyMul(field, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |
| `b` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `number[]`. The product.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyAdd`, or when the product is too long.

**Example:**

```js
console.log(m.f64.polyMul(5, [1, 0, 1], [1, 1]));
```

Printed:

```text
[ 1, 1, 1, 1 ]
```

**Method:** It uses the school method, with a sum for each power.

### `polyDivRem`

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

**Call:** `m.f64.polyDivRem(field, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |
| `b` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `{ quotient, remainder }`. The quotient and the remainder.

- `quotient` (`number[]`): the quotient, lowest power first.
- `remainder` (`number[]`): the remainder, lowest power first.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyAdd`, or when `b` is zero.

**Example:**

```js
console.log(m.f64.polyDivRem(5, [1, 0, 1], [1, 1]));
```

Printed:

```text
{ quotient: [ 4, 1 ], remainder: [ 2 ] }
```

**Method:** It uses polynomial long division.

### `polyRem`

**In plain words:** Gives the remainder when you divide one polynomial by another.

**Call:** `m.f64.polyRem(field, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |
| `b` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `number[]`. The remainder.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyDivRem`.

**Example:**

```js
console.log(m.f64.polyRem(5, [1, 0, 1], [1, 1]));
```

Printed:

```text
[ 2 ]
```

**Method:** It does long division and keeps the remainder.

### `polyMonic`

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

**Call:** `m.f64.polyMonic(field, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `number[]`. The monic polynomial.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyAdd`, or when `a` is zero.

**Example:**

```js
console.log(m.f64.polyMonic(5, [2, 4]));
```

Printed:

```text
[ 3, 1 ]
```

**Method:** It multiplies by the inverse of the highest coefficient.

### `polyGcd`

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

**Call:** `m.f64.polyGcd(field, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |
| `b` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `number[]`. The monic greatest common divisor.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyAdd`.

**Example:**

```js
console.log(m.f64.polyGcd(5, [4, 0, 1], [1, 1]));
```

Printed:

```text
[ 1, 1 ]
```

**Method:** It uses the Euclidean algorithm.

### `polyEval`

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

**Call:** `m.f64.polyEval(field, x, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `x` | `number` | field element | The point where the function is computed. | Below `p`. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `number`. The value, a number below `field`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyAdd`, or when `x` is not below `field`.

**Example:**

```js
console.log(m.f64.polyEval(5, 2, [1, 0, 1]));
```

Printed:

```text
0
```

**Method:** It uses Horner's rule.

### `polyDerivative`

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

**Call:** `m.f64.polyDerivative(field, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `number[]`. The derivative.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyAdd`.

**Example:**

```js
console.log(m.f64.polyDerivative(5, [1, 0, 1]));
```

Printed:

```text
[ 0, 2 ]
```

**Method:** It multiplies each coefficient by its power and lowers the power by 1.

### `polyMulMod`

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

**Call:** `m.f64.polyMulMod(field, a, b, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |
| `b` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |
| `m` | `number[]` | coefficients | The modulus polynomial. | Not zero. Coefficients below `p`. |

**Result:** `number[]`. The product `a * b` reduced by `m`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyAdd`, or when `m` is zero.

**Example:**

```js
console.log(m.f64.polyMulMod(5, [1, 1], [1, 1], [1, 0, 1]));
```

Printed:

```text
[ 0, 2 ]
```

**Method:** It multiplies and then takes the remainder.

### `polyPowMod`

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

**Call:** `m.f64.polyPowMod(field, e, a, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `e` | `U64` | none | The exponent. | A `bigint` or a number, 0 or more. |
| `a` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |
| `m` | `number[]` | coefficients | The modulus polynomial. | Not zero. Coefficients below `p`. |

**Result:** `number[]`. The power `a^e` reduced by `m`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `polyMulMod`.

**Example:**

```js
console.log(m.f64.polyPowMod(5, 3, [1, 1], [1, 0, 1]));
```

Printed:

```text
[ 3, 2 ]
```

**Method:** It uses repeated squaring with a remainder at each step.

### `isIrreducible`

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**Call:** `m.f64.isIrreducible(field, f)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `f` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `boolean`. `true` when `f` is irreducible.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime or `f` is not valid.

**Example:**

```js
console.log(m.f64.isIrreducible(2, [1, 1, 1]));
console.log(m.f64.isIrreducible(2, [1, 0, 1]));
```

Printed:

```text
true
false
```

**Method:** It uses the test of Rabin with powers of `x`.

### `orderOfX`

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

**Call:** `m.f64.orderOfX(field, f)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `f` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `bigint`. The order of `x`, a `bigint`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `f` is not valid or not irreducible.

**Example:**

```js
console.log(m.f64.orderOfX(2, [1, 1, 1]));
```

Printed:

```text
3n
```

**Method:** It finds the order from the prime factors of the size of the group.

### `isPrimitive`

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

**Call:** `m.f64.isPrimitive(field, f)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `f` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `boolean`. `true` when `f` is primitive.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `f` is not valid.

**Example:**

```js
console.log(m.f64.isPrimitive(2, [1, 1, 1]));
```

Printed:

```text
true
```

**Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### `firstIrreducible`

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**Call:** `m.f64.firstIrreducible(field, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `m` | `number` | none | The degree. | At least 1. |

**Result:** `number[]`. The first monic irreducible polynomial of degree `m`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime or `m` is out of range.

**Example:**

```js
console.log(m.f64.firstIrreducible(2, 3));
```

Printed:

```text
[ 1, 1, 0, 1 ]
```

**Method:** It tries monic polynomials in order and tests each one.

### `firstPrimitive`

**In plain words:** Finds the first primitive polynomial of a given degree.

**Call:** `m.f64.firstPrimitive(field, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `m` | `number` | none | The degree. | At least 1. |

**Result:** `number[]`. The first monic primitive polynomial of degree `m`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime or `m` is out of range.

**Example:**

```js
console.log(m.f64.firstPrimitive(2, 3));
```

Printed:

```text
[ 1, 1, 0, 1 ]
```

**Method:** It tries monic polynomials in order and tests each one.

### `countIrreducible`

**In plain words:** Counts the monic irreducible polynomials of one degree over GF(p).

**Call:** `m.f64.countIrreducible(field, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `m` | `number` | none | The degree. | At least 1. |

**Result:** `bigint`. How many monic irreducible polynomials of degree `m` there are.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime or `m` is out of range.

**Example:**

```js
console.log(m.f64.countIrreducible(2, 4));
```

Printed:

```text
3n
```

**Method:** It counts with the necklace formula.

### `countPrimitive`

**In plain words:** Counts the monic primitive polynomials of one degree over GF(p).

**Call:** `m.f64.countPrimitive(field, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `m` | `number` | none | The degree. | At least 1. |

**Result:** `bigint`. How many monic primitive polynomials of degree `m` there are.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime or `m` is out of range.

**Example:**

```js
console.log(m.f64.countPrimitive(2, 4));
```

Printed:

```text
2n
```

**Method:** It counts the elements of full order and divides by `m`.

### `squarefreeFactorization`

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**Call:** `m.f64.squarefreeFactorization(field, f)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `f` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `{ multiplicity, len, coeffs }[]`. The square-free parts of `f`, each with its multiplicity.

- `multiplicity` (`number`): how many times the factor divides the polynomial.
- `len` (`number`): the number of coefficients of the factor.
- `coeffs` (`number[]`): the coefficients of the factor, lowest power first.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime or `f` is zero or not valid.

**Example:**

```js
console.log(m.f64.squarefreeFactorization(5, [1, 2, 1]));
```

Printed:

```text
[ { multiplicity: 2, len: 2, coeffs: [ 1, 1 ] } ]
```

**Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

### `distinctDegreeFactorization`

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**Call:** `m.f64.distinctDegreeFactorization(field, f)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `f` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `{ multiplicity, len, coeffs }[]`. The parts of `f` that have factors of one degree each.

- `multiplicity` (`number`): how many times the factor divides the polynomial.
- `len` (`number`): the number of coefficients of the factor.
- `coeffs` (`number[]`): the coefficients of the factor, lowest power first.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime or `f` is zero or not valid.

**Example:**

```js
console.log(m.f64.distinctDegreeFactorization(5, [4, 0, 1]));
```

Printed:

```text
[ { multiplicity: 1, len: 3, coeffs: [ 4, 0, 1 ] } ]
```

**Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

### `equalDegreeFactorization`

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**Call:** `m.f64.equalDegreeFactorization(field, d, f)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `d` | `number` | none | The degree of every factor. | At least 1. It divides the degree of `f`. |
| `f` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `{ multiplicity, len, coeffs }[]`. The factors of `f`, which all have degree `d`.

- `multiplicity` (`number`): how many times the factor divides the polynomial.
- `len` (`number`): the number of coefficients of the factor.
- `coeffs` (`number[]`): the coefficients of the factor, lowest power first.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime, `d` is not valid or `f` is not valid.

**Example:**

```js
console.log(m.f64.equalDegreeFactorization(5, 1, [4, 0, 1]));
```

Printed:

```text
[
  { multiplicity: 1, len: 2, coeffs: [ 1, 1 ] },
  { multiplicity: 1, len: 2, coeffs: [ 4, 1 ] }
]
```

**Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

### `factor`

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**Call:** `m.f64.factor(field, f)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `f` | `number[]` | coefficients | A polynomial, lowest power first. | Each coefficient is below `p`. |

**Result:** `{ multiplicity, len, coeffs }[]`. All irreducible factors of `f`, with multiplicities.

- `multiplicity` (`number`): how many times the factor divides the polynomial.
- `len` (`number`): the number of coefficients of the factor.
- `coeffs` (`number[]`): the coefficients of the factor, lowest power first.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `field` is not a prime or `f` is zero or not valid.

**Example:**

```js
console.log(m.f64.factor(5, [4, 0, 1]));
```

Printed:

```text
[
  { multiplicity: 1, len: 2, coeffs: [ 1, 1 ] },
  { multiplicity: 1, len: 2, coeffs: [ 4, 1 ] }
]
```

**Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

### `hammingEncode`

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

**Call:** `m.f64.hammingEncode(r, message)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | bits | The number of check bits. | 2 to 6. |
| `message` | `U64` | bits | The data bits. | A `bigint` or a number below `2^(2^r - r - 1)`. |

**Result:** `bigint`. The codeword, a `bigint` of `2^r - 1` bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `r` is outside 2 to 6 or `message` has too many bits.

**Example:**

```js
console.log(m.f64.hammingEncode(3, 0b1011));
```

Printed:

```text
85n
```

**Method:** It places the data bits and sets each check bit to the parity of its group.

### `hammingSyndrome`

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**Call:** `m.f64.hammingSyndrome(r, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | bits | The number of check bits. | 2 to 6. |
| `word` | `U64` | bits | The received word. | A `bigint` or a number of at most `2^r - 1` bits. |

**Result:** `number`. The syndrome, a number from 0 to `2^r - 1`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `r` is outside 2 to 6 or `word` has too many bits.

**Example:**

```js
const word = m.f64.hammingEncode(3, 0b1011);
console.log(m.f64.hammingSyndrome(3, word));
console.log(m.f64.hammingSyndrome(3, word ^ 0b100n));
```

Printed:

```text
0
3
```

**Method:** It adds, with exclusive or, the positions of all bits that are set.

### `hammingDecode`

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

**Call:** `m.f64.hammingDecode(r, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | bits | The number of check bits. | 2 to 6. |
| `word` | `U64` | bits | The received word. | A `bigint` or a number of at most `2^r - 1` bits. |

**Result:** `{ codeword, message, errors }`. The repaired codeword, the message and the number of repaired bits.

- `codeword` (`bigint`): the repaired codeword, as bits.
- `message` (`bigint`): the message, as bits.
- `errors` (`number`): the number of repaired bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `r` is outside 2 to 6 or `word` has too many bits.

**Example:**

```js
const word = m.f64.hammingEncode(3, 0b1011);
console.log(m.f64.hammingDecode(3, word ^ 0b100n));
```

Printed:

```text
{ codeword: 85n, message: 11n, errors: 1 }
```

**Method:** It computes the syndrome and flips the bit that it points to.

### `extendedHammingEncode`

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**Call:** `m.f64.extendedHammingEncode(r, message)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | bits | The number of check bits. | 2 to 6. |
| `message` | `U64` | bits | The data bits. | A `bigint` or a number below `2^(2^r - r - 1)`. |

**Result:** `bigint`. The codeword, a `bigint` of `2^r` bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `r` is outside 2 to 6 or `message` has too many bits.

**Example:**

```js
console.log(m.f64.extendedHammingEncode(3, 0b1011));
```

Printed:

```text
85n
```

**Method:** It encodes with Hamming and adds an overall parity bit.

### `extendedHammingDecode`

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**Call:** `m.f64.extendedHammingDecode(r, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | bits | The number of check bits. | 2 to 6. |
| `word` | `U64` | bits | The received word. | A `bigint` or a number of at most `2^r` bits. |

**Result:** `{ codeword, message, errors }`. The repaired codeword, the message and the number of repaired bits.

- `codeword` (`bigint`): the repaired codeword, as bits.
- `message` (`bigint`): the message, as bits.
- `errors` (`number`): the number of repaired bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `r` is outside 2 to 6 or `word` has too many bits. It throws it with code `decoding_failure` when two bits are wrong. Ask for the word again.

**Example:**

```js
const word = m.f64.extendedHammingEncode(3, 0b1011);
console.log(m.f64.extendedHammingDecode(3, word ^ 0b100n));
try {
  m.f64.extendedHammingDecode(3, word ^ 0b101n);
} catch (e) {
  console.log(e.code);
}
```

Printed:

```text
{ codeword: 85n, message: 11n, errors: 1 }
decoding_failure
```

**Method:** It compares the syndrome with the overall parity.

### `bchGenerator`

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**Call:** `m.f64.bchGenerator(m, prim, t)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The size parameter. The length is `2^m - 1`. | 2 to 6. |
| `prim` | `number` | bits | A primitive polynomial of degree `m`, written as bits. | Whole number. |
| `t` | `number` | bits | The number of bit errors to repair. | At least 1. |

**Result:** `bigint`. The generator polynomial, a `bigint` of bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` is outside 2 to 6, `prim` is not primitive of degree `m`, or the generator degree is not below `n`.

**Example:**

```js
console.log(m.f64.bchGenerator(4, 0b10011, 2));
```

Printed:

```text
465n
```

**Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### `bchDimension`

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**Call:** `m.f64.bchDimension(m, prim, t)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The size parameter. The length is `2^m - 1`. | 2 to 6. |
| `prim` | `number` | bits | A primitive polynomial of degree `m`, written as bits. | Whole number. |
| `t` | `number` | bits | The number of bit errors to repair. | At least 1. |

**Result:** `number`. The number of message bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `bchGenerator`.

**Example:**

```js
console.log(m.f64.bchDimension(4, 0b10011, 2));
```

Printed:

```text
7
```

**Method:** It subtracts the generator degree from `n`.

### `bchEncode`

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**Call:** `m.f64.bchEncode(m, prim, t, message)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The size parameter. The length is `2^m - 1`. | 2 to 6. |
| `prim` | `number` | bits | A primitive polynomial of degree `m`, written as bits. | Whole number. |
| `t` | `number` | bits | The number of bit errors to repair. | At least 1. |
| `message` | `U64` | bits | The data bits. | A `bigint` or a number below `2^k`. |

**Result:** `bigint`. The codeword, a `bigint` of `n` bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `bchGenerator`, or when `message` is too large.

**Example:**

```js
console.log(m.f64.bchEncode(4, 0b10011, 2, 93));
```

Printed:

```text
24056n
```

**Method:** It shifts the message, divides by the generator and appends the remainder.

### `bchSyndromes`

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**Call:** `m.f64.bchSyndromes(m, prim, t, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The size parameter. The length is `2^m - 1`. | 2 to 6. |
| `prim` | `number` | bits | A primitive polynomial of degree `m`, written as bits. | Whole number. |
| `t` | `number` | bits | The number of bit errors to repair. | At least 1. |
| `word` | `U64` | bits | The received word. | A `bigint` or a number below `2^n`. |

**Result:** `number[]`. The `2t` check values. All are 0 for a codeword.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `bchGenerator`, or when `word` is too large.

**Example:**

```js
const word = m.f64.bchEncode(4, 0b10011, 2, 93);
console.log(m.f64.bchSyndromes(4, 0b10011, 2, word));
console.log(m.f64.bchSyndromes(4, 0b10011, 2, word ^ 1n));
```

Printed:

```text
[ 0, 0, 0, 0 ]
[ 1, 1, 1, 1 ]
```

**Method:** It puts the powers of the root into the word polynomial.

### `bchDecode`

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**Call:** `m.f64.bchDecode(m, prim, t, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The size parameter. The length is `2^m - 1`. | 2 to 6. |
| `prim` | `number` | bits | A primitive polynomial of degree `m`, written as bits. | Whole number. |
| `t` | `number` | bits | The number of bit errors to repair. | At least 1. |
| `word` | `U64` | bits | The received word. | A `bigint` or a number below `2^n`. |

**Result:** `{ codeword, message, errors }`. The repaired codeword, the message and the number of repaired bits.

- `codeword` (`bigint`): the repaired codeword, as bits.
- `message` (`bigint`): the message, as bits.
- `errors` (`number`): the number of repaired bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `bchSyndromes`. It throws it with code `decoding_failure` when more than `t` bits are wrong.

**Example:**

```js
const word = m.f64.bchEncode(4, 0b10011, 2, 93);
console.log(m.f64.bchDecode(4, 0b10011, 2, word ^ 0b100001n));
```

Printed:

```text
{ codeword: 24056n, message: 93n, errors: 2 }
```

**Method:** It finds the error positions from the syndromes and flips those bits.

### `qrGenerators`

**In plain words:** Gives the two generator polynomials of the binary quadratic-residue code of a prime length.

**Call:** `m.f64.qrGenerators(n)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | bits | The code length. | A prime for which a quadratic-residue code exists. |

**Result:** `{ g1, g2 }`. The two generator polynomials, as bits.

- `g1` (`bigint`): the first generator polynomial, as bits.
- `g2` (`bigint`): the second generator polynomial, as bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when no quadratic-residue code exists for `n`.

**Example:**

```js
console.log(m.f64.qrGenerators(7));
```

Printed:

```text
{ g1: 11n, g2: 13n }
```

**Method:** It builds the polynomials from the quadratic residues and the non-residues modulo `n`.

### `cyclicEncode`

**In plain words:** Encodes a message with the generator polynomial of any binary cyclic code.

**Call:** `m.f64.cyclicEncode(n, g, message)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | bits | The code length. | 1 to 64. |
| `g` | `U64` | bits | The generator polynomial of the cyclic code, as bits. | A `bigint` or a number. |
| `message` | `U64` | bits | The data bits. | A `bigint` or a number below `2^k`. |

**Result:** `bigint`. The codeword, a `bigint`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `n` is out of range, `g` is not valid, or `message` is too large.

**Example:**

```js
const { g1 } = m.f64.qrGenerators(7);
console.log(m.f64.cyclicEncode(7, g1, 5));
```

Printed:

```text
44n
```

**Method:** It shifts the message, divides by `g` and appends the remainder.

### `rsGenerator`

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**Call:** `m.f64.rsGenerator(field, n, k, alpha)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `n` | `number` | symbols | The length of a word. | Whole number. |
| `k` | `number` | symbols | The number of message symbols. | Whole number. |
| `alpha` | `number` | field element | An element of the field of order exactly `n`. | 0 is not allowed. |

**Result:** `number[]`. The generator polynomial, `n - k + 1` coefficients.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `n` or `k` is out of range, or `alpha` is 0 or does not have order `n`.

**Example:**

```js
console.log(m.f64.rsGenerator(7, 6, 4, 3));
```

Printed:

```text
[ 6, 2, 1 ]
```

**Method:** It multiplies the factors `x` minus a power of `alpha`.

### `rsEncode`

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**Call:** `m.f64.rsEncode(field, n, k, alpha, message)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `n` | `number` | symbols | The length of a word. | Whole number. |
| `k` | `number` | symbols | The number of message symbols. | Whole number. |
| `alpha` | `number` | field element | An element of the field of order exactly `n`. | 0 is not allowed. |
| `message` | `number[]` | symbols | The data symbols. | `k` symbols, each below `p`. |

**Result:** `number[]`. The codeword, `n` symbols. The check symbols come first.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `rsGenerator`, or when `message` has a wrong length or a symbol that is not below `field`.

**Example:**

```js
console.log(m.f64.rsEncode(7, 6, 4, 3, [1, 2, 3, 4]));
```

Printed:

```text
[ 1, 3, 1, 2, 3, 4 ]
```

**Method:** It divides the shifted message by the generator and subtracts the remainder.

### `rsSyndromes`

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**Call:** `m.f64.rsSyndromes(field, n, k, alpha, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `n` | `number` | symbols | The length of a word. | Whole number. |
| `k` | `number` | symbols | The number of message symbols. | Whole number. |
| `alpha` | `number` | field element | An element of the field of order exactly `n`. | 0 is not allowed. |
| `word` | `number[]` | symbols | The received word. | `n` symbols, each below `p`. |

**Result:** `number[]`. The `n - k` check values. All are 0 for a codeword.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `rsGenerator`, or when `word` has a wrong length or symbol.

**Example:**

```js
const word = [...m.f64.rsEncode(7, 6, 4, 3, [1, 2, 3, 4])];
console.log(m.f64.rsSyndromes(7, 6, 4, 3, word));
word[5] = 0;
console.log(m.f64.rsSyndromes(7, 6, 4, 3, word));
```

Printed:

```text
[ 0, 0 ]
[ 1, 5 ]
```

**Method:** It puts the powers of `alpha` into the word polynomial.

### `rsDecode`

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**Call:** `m.f64.rsDecode(field, n, k, alpha, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `n` | `number` | symbols | The length of a word. | Whole number. |
| `k` | `number` | symbols | The number of message symbols. | Whole number. |
| `alpha` | `number` | field element | An element of the field of order exactly `n`. | 0 is not allowed. |
| `word` | `number[]` | symbols | The received word. | `n` symbols, each below `p`. |

**Result:** `{ errors, codeword }`. The number of repaired symbols and the repaired word.

- `errors` (`number`): the number of repaired symbols.
- `codeword` (`number[]`): the repaired word.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `rsSyndromes`. It throws it with code `decoding_failure` when more than `(n - k) / 2` symbols are wrong.

**Example:**

```js
const word = [...m.f64.rsEncode(7, 6, 4, 3, [1, 2, 3, 4])];
word[5] = 0;
console.log(m.f64.rsDecode(7, 6, 4, 3, word));
```

Printed:

```text
{ errors: 1, codeword: [ 1, 3, 1, 2, 3, 4 ] }
```

**Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

### `rsDecodeErasures`

**In plain words:** Repairs a received word when you know the places of the lost symbols.

**Call:** `m.f64.rsDecodeErasures(field, n, k, alpha, word, erasures)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `n` | `number` | symbols | The length of a word. | Whole number. |
| `k` | `number` | symbols | The number of message symbols. | Whole number. |
| `alpha` | `number` | field element | An element of the field of order exactly `n`. | 0 is not allowed. |
| `word` | `number[]` | symbols | The received word. | `n` symbols, each below `p`. |
| `erasures` | `number[]` | positions | The places of the symbols that are known to be lost. | Each place is below `n`. |

**Result:** `{ errors, codeword }`. The number of repaired symbols and the repaired word.

- `errors` (`number`): the number of repaired symbols.
- `codeword` (`number[]`): the repaired word.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input`, as for `rsSyndromes`, or when a place in `erasures` is not below `n`. It throws it with code `decoding_failure` when the damage is too large.

**Example:**

```js
const word = [...m.f64.rsEncode(7, 6, 4, 3, [1, 2, 3, 4])];
word[0] = 0;
word[5] = 0;
console.log(m.f64.rsDecodeErasures(7, 6, 4, 3, word, [0, 5]));
```

Printed:

```text
{ errors: 2, codeword: [ 1, 3, 1, 2, 3, 4 ] }
```

**Method:** It finds the error values at the known places with the Forney method.

### `rmDimension`

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**Call:** `m.f64.rmDimension(r, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | none | The order of the code. | 0 to `m`. |
| `m` | `number` | none | The size parameter. The length is `2^m`. | 1 to 6. |

**Result:** `number`. The number of message bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` is outside 1 to 6 or `r` is above `m`.

**Example:**

```js
console.log(m.f64.rmDimension(1, 3));
```

Printed:

```text
4
```

**Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### `rmGenerator`

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**Call:** `m.f64.rmGenerator(r, m)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | none | The order of the code. | 0 to `m`. |
| `m` | `number` | none | The size parameter. The length is `2^m`. | 1 to 6. |

**Result:** `bigint[]`. The rows, each a `bigint` of `2^m` bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `r` or `m` is out of range.

**Example:**

```js
console.log(m.f64.rmGenerator(1, 3));
```

Printed:

```text
[ 255n, 170n, 204n, 240n ]
```

**Method:** It makes one row for each product of at most `r` variables.

### `rmEncode`

**In plain words:** Turns a message into a Reed-Muller codeword.

**Call:** `m.f64.rmEncode(r, m, message)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | none | The order of the code. | 0 to `m`. |
| `m` | `number` | none | The size parameter. The length is `2^m`. | 1 to 6. |
| `message` | `U64` | bits | The data bits. | A `bigint` or a number below `2^k`. |

**Result:** `bigint`. The codeword, a `bigint` of `2^m` bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `r` or `m` is out of range, or `message` is too large.

**Example:**

```js
console.log(m.f64.rmEncode(1, 3, 5));
```

Printed:

```text
51n
```

**Method:** It adds the rows of the generator that the message bits select.

### `rmDecode`

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**Call:** `m.f64.rmDecode(r, m, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | `number` | none | The order of the code. | 0 to `m`. |
| `m` | `number` | none | The size parameter. The length is `2^m`. | 1 to 6. |
| `word` | `U64` | bits | The received word. | A `bigint` or a number of at most `2^m` bits. |

**Result:** `{ codeword, message, errors }`. The repaired codeword, the message and the number of repaired bits.

- `codeword` (`bigint`): the repaired codeword, as bits.
- `message` (`bigint`): the message, as bits.
- `errors` (`number`): the number of repaired bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `r` or `m` is out of range or `word` is too large. It throws it with code `decoding_failure` when too many bits are wrong.

**Example:**

```js
const word = m.f64.rmEncode(1, 3, 5);
console.log(m.f64.rmDecode(1, 3, word ^ 0b100n));
```

Printed:

```text
{ codeword: 51n, message: 5n, errors: 1 }
```

**Method:** It uses majority votes, one level after the other.

### `rm1DecodeMl`

**In plain words:** Repairs a received word of a first-order Reed-Muller code with the best possible guess.

**Call:** `m.f64.rm1DecodeMl(m, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The size parameter. The length is `2^m`. | 1 to 6. |
| `word` | `U64` | bits | The received word. | A `bigint` or a number of at most `2^m` bits. |

**Result:** `{ codeword, message, errors }`. The repaired codeword, the message and the number of repaired bits.

- `codeword` (`bigint`): the repaired codeword, as bits.
- `message` (`bigint`): the message, as bits.
- `errors` (`number`): the number of repaired bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` is outside 1 to 6 or `word` is too large.

**Example:**

```js
const word = m.f64.rmEncode(1, 3, 5);
console.log(m.f64.rm1DecodeMl(3, word ^ 0b100n));
```

Printed:

```text
{ codeword: 51n, message: 5n, errors: 1 }
```

**Method:** It picks the codeword that is nearest to the received word.

### `rm1DecodeSoft`

**In plain words:** Repairs a first-order Reed-Muller word from soft values, that is, from signed numbers that show how sure each bit is.

**Call:** `m.f64.rm1DecodeSoft(m, soft)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | none | The size parameter. The length is `2^m`. | 1 to 6. |
| `soft` | `number[]` | sample | One signed whole number for each bit of the word. | `2^m` values. |

**Result:** `{ codeword, message, errors }`. The best codeword, the message and the number of bits that differ from the sign pattern of `soft`.

- `codeword` (`bigint`): the repaired codeword, as bits.
- `message` (`bigint`): the message, as bits.
- `errors` (`number`): the number of repaired bits.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `m` is outside 1 to 6 or `soft` does not have `2^m` values.

**Example:**

```js
console.log(m.f64.rm1DecodeSoft(3, [1, -1, 1, 1, -1, 1, 1, 1]));
```

Printed:

```text
{ codeword: 0n, message: 0n, errors: 2 }
```

**Method:** It picks the codeword with the best match to the soft values.

### `sphereVolume`

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**Call:** `m.f64.sphereVolume(q, n, r)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number` | symbols | The number of symbols. | At least 2. |
| `n` | `number` | symbols | The length. | 0 or more. |
| `r` | `number` | symbols | The radius. | 0 to `n`. |

**Result:** `bigint`. The number of words, a `bigint`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when `q` is below 2, `r` is above `n`, or the result is too large.

**Example:**

```js
console.log(m.f64.sphereVolume(2, 7, 3));
```

Printed:

```text
64n
```

**Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### `singletonBound`

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**Call:** `m.f64.singletonBound(q, n, d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number` | symbols | The number of symbols. | At least 2. |
| `n` | `number` | symbols | The length. | At least 1. |
| `d` | `number` | symbols | The least distance. | 1 to `n`. |

**Result:** `bigint`. The most codewords, a `bigint`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when an input is out of range or the result is too large.

**Example:**

```js
console.log(m.f64.singletonBound(2, 7, 3));
```

Printed:

```text
32n
```

**Method:** It computes the power.

### `hammingBound`

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**Call:** `m.f64.hammingBound(q, n, d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number` | symbols | The number of symbols. | At least 2. |
| `n` | `number` | symbols | The length. | At least 1. |
| `d` | `number` | symbols | The least distance. | 1 to `n`. |

**Result:** `bigint`. The most codewords, a `bigint`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when an input is out of range or the result is too large.

**Example:**

```js
console.log(m.f64.hammingBound(2, 7, 3));
```

Printed:

```text
16n
```

**Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### `gilbertVarshamovBound`

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**Call:** `m.f64.gilbertVarshamovBound(q, n, d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number` | symbols | The number of symbols. | At least 2. |
| `n` | `number` | symbols | The length. | At least 1. |
| `d` | `number` | symbols | The least distance. | 1 to `n`. |

**Result:** `bigint`. The number of codewords that a code surely can have, a `bigint`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when an input is out of range or the result is too large.

**Example:**

```js
console.log(m.f64.gilbertVarshamovBound(2, 7, 3));
```

Printed:

```text
5n
```

**Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### `plotkinBound`

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**Call:** `m.f64.plotkinBound(n, d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | `number` | symbols | The length. | At least 1. |
| `d` | `number` | symbols | The least distance. | 1 to `n`. |

**Result:** `bigint`. The most codewords, a `bigint`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when an input is out of range or the bound does not hold (it needs `2d > n`).

**Example:**

```js
console.log(m.f64.plotkinBound(10, 6));
```

Printed:

```text
6n
```

**Method:** It uses the Plotkin formula for `2d > n`.

### `griesmerLength`

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**Call:** `m.f64.griesmerLength(q, k, d)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number` | symbols | The number of symbols. | At least 2. |
| `k` | `number` | symbols | The number of message symbols. | At least 1. |
| `d` | `U64` | symbols | The least distance. | A `bigint` or a number, at least 1. |

**Result:** `bigint`. The least length, a `bigint`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when an input is out of range or the result is too large.

**Example:**

```js
console.log(m.f64.griesmerLength(2, 4, 3));
```

Printed:

```text
7n
```

**Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

### `weightDistribution`

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**Call:** `m.f64.weightDistribution(field, n, k, generator)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | `number` | prime | The prime `p` of the field GF(p). | A prime from 2 to 4294967295. |
| `n` | `number` | symbols | The length. | 1 to 64. |
| `k` | `number` | rows | The number of rows. | 1 to `n`. |
| `generator` | `number[]` | symbols | The generator rows, `k` times `n` symbols, row by row. | Each symbol is below `p`. |

**Result:** `bigint[]`. The counts. Place `i` holds the number of codewords of weight `i`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when an input is out of range, `generator` has a wrong length, or there are too many codewords.

**Example:**

```js
console.log(m.f64.weightDistribution(2, 7, 4, [1,0,0,0,1,1,0, 0,1,0,0,0,1,1, 0,0,1,0,1,1,1, 0,0,0,1,1,0,1]));
```

Printed:

```text
[
  1n, 0n, 0n, 7n,
  7n, 0n, 0n, 1n
]
```

**Method:** It makes every codeword from the generator rows and counts its weight.

### `krawtchouk`

**In plain words:** Computes a number that you need to move between a code and its dual code.

**Call:** `m.f64.krawtchouk(q, n, j, x)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number` | symbols | The number of symbols. | At least 2. |
| `n` | `number` | symbols | The length. | 0 to 64. |
| `j` | `number` | none | The index of the Krawtchouk number. | 0 to `n`. |
| `x` | `number` | symbols | The weight. | 0 to `n`. |

**Result:** `bigint`. The Krawtchouk number, a `bigint`. It can be negative.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when an input is out of range or the result is too large.

**Example:**

```js
console.log(m.f64.krawtchouk(2, 7, 2, 3));
```

Printed:

```text
-3n
```

**Method:** It sums products of binomial numbers with signs.

### `macwilliams`

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

**Call:** `m.f64.macwilliams(q, n, k, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | `number` | symbols | The number of symbols. | At least 2. |
| `n` | `number` | symbols | The length. | 0 to 64. |
| `k` | `number` | symbols | The dimension of the code. | Whole number. |
| `a` | `U64[]` | counts | The weight counts of the code. | `n + 1` values, `bigint` or number. |

**Result:** `bigint[]`. The weight counts of the dual code, `n + 1` values.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when an input is out of range or `a` is not a valid count list.

**Example:**

```js
const a = m.f64.weightDistribution(2, 7, 4, [1,0,0,0,1,1,0, 0,1,0,0,0,1,1, 0,0,1,0,1,1,1, 0,0,0,1,1,0,1]);
console.log(m.f64.macwilliams(2, 7, 4, a));
```

Printed:

```text
[
  1n, 0n, 0n, 0n,
  7n, 0n, 0n, 0n
]
```

**Method:** It applies the MacWilliams transform with Krawtchouk numbers.

### `gf2mAdd`

**In plain words:** Adds two symbols of GF(2^m). The sum is the bitwise exclusive or.

**Call:** `m.f64.gf2mAdd(m, polynomial, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `a` | `number` | symbol | A symbol of the field. | From 0 to `2^m - 1`. |
| `b` | `number` | symbol | A symbol of the field. | From 0 to `2^m - 1`. |

**Result:** `number`. The sum `a + b`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.gf2mAdd(8, 285, 87, 131));
```

Printed:

```text
212
```

**Method:** It adds with bitwise exclusive or.

### `gf2mMul`

**In plain words:** Multiplies two symbols of GF(2^m), modulo the field polynomial.

**Call:** `m.f64.gf2mMul(m, polynomial, a, b)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `a` | `number` | symbol | A symbol of the field. | From 0 to `2^m - 1`. |
| `b` | `number` | symbol | A symbol of the field. | From 0 to `2^m - 1`. |

**Result:** `number`. The product `a * b`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.gf2mMul(8, 285, 87, 131));
```

Printed:

```text
49
```

**Method:** It multiplies as polynomials over GF(2) and reduces by the field polynomial.

### `gf2mPow`

**In plain words:** Raises a symbol of GF(2^m) to a power.

**Call:** `m.f64.gf2mPow(m, polynomial, a, e)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `a` | `number` | symbol | A symbol of the field. | From 0 to `2^m - 1`. |
| `e` | `number \| bigint` | none | The power. | A whole number from 0 to 2^64 - 1. |

**Result:** `number`. The power `a^e`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.gf2mPow(8, 285, 2, 8n));
```

Printed:

```text
29
```

**Method:** It squares and multiplies.

### `gf2mInv`

**In plain words:** Finds the inverse of a non-zero symbol of GF(2^m).

**Call:** `m.f64.gf2mInv(m, polynomial, a)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `a` | `number` | symbol | A symbol of the field. | From 0 to `2^m - 1`. |

**Result:** `number`. The symbol `b` with `a * b = 1`.

**Errors:** It throws `FiniteFieldsCodesError` with code `no_inverse` when `a` is 0. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.gf2mInv(8, 285, 2));
```

Printed:

```text
142
```

**Method:** It takes `a^(2^m - 2)`.

### `gf2mFillTables`

**In plain words:** Builds the exponent table and the logarithm table of GF(2^m).

**Call:** `m.f64.gf2mFillTables(m, polynomial)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |

**Result:** `{ exp: number[], log: number[] }`. Two lists of `exp` has `2^m - 1` symbols and `log` has `2^m`. `exp[i]` is `x^i`, and `log[s]` is the `i` with `x^i = s`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.gf2mFillTables(2, 7));
```

Printed:

```text
{ exp: [ 1, 2, 3 ], log: [ 0, 0, 1, 2 ] }
```

**Method:** It runs through the powers of `x`.

### `gf2mMulTables`

**In plain words:** Multiplies two symbols by the tables of `gf2mFillTables`.

**Call:** `m.f64.gf2mMulTables(m, polynomial, a, b, exp, log)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `a` | `number` | symbol | A symbol of the field. | From 0 to `2^m - 1`. |
| `b` | `number` | symbol | A symbol of the field. | From 0 to `2^m - 1`. |
| `exp` | `number[]` | symbols | The exponent table of `gf2mFillTables`. | `2^m - 1` symbols. |
| `log` | `number[]` | symbols | The logarithm table of `gf2mFillTables`. | `2^m` symbols. |

**Result:** `number`. The product `a * b`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
const t = m.f64.gf2mFillTables(4, 19);
console.log(m.f64.gf2mMulTables(4, 19, 7, 9, t.exp, t.log));
```

Printed:

```text
10
```

**Method:** It adds the logarithms.

### `rs2mGenerator`

**In plain words:** Gives the generator polynomial of a Reed-Solomon code over GF(2^m).

**Call:** `m.f64.rs2mGenerator(m, polynomial, parity, firstRoot)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `parity` | `number` | symbols | The number of parity symbols, `n - k`. | At least 1 and below `2^m`. |
| `firstRoot` | `number` | none | The power of `x` of the first root of the generator. | A whole number. |

**Result:** `number[]`. `parity + 1` symbols, lowest power first. The polynomial is the product of `x - a^(firstRoot + i)` for `i` below `parity`.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.rs2mGenerator(4, 19, 4, 0));
```

Printed:

```text
[ 12, 1, 3, 15, 1 ]
```

**Method:** It multiplies the factors one by one.

### `rs2mEncode`

**In plain words:** Encodes a message of `k` symbols into a word of `n` symbols. The `n - k` parity symbols come first.

**Call:** `m.f64.rs2mEncode(m, polynomial, n, k, firstRoot, message)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `n` | `number` | symbols | The length of the word. | At most `2^m - 1`. |
| `k` | `number` | symbols | The length of the message. | Below `n`. |
| `firstRoot` | `number` | none | The power of `x` of the first root of the generator. | A whole number. |
| `message` | `number[]` | symbols | The message, lowest power first. | `k` symbols of the field. |

**Result:** `number[]`. The word of `n` symbols.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.rs2mEncode(4, 19, 15, 11, 0, [7, 14, 14, 2, 8, 14, 8, 11, 5, 14, 2]));
```

Printed:

```text
[
   4,  3, 10,  4, 7, 14,
  14,  2,  8, 14, 8, 11,
   5, 14,  2
]
```

**Method:** It divides the shifted message by the generator and keeps the remainder.

### `rs2mSyndromes`

**In plain words:** Computes the `n - k` check values of a word. They are all 0 when the word is a code word.

**Call:** `m.f64.rs2mSyndromes(m, polynomial, n, k, firstRoot, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `n` | `number` | symbols | The length of the word. | At most `2^m - 1`. |
| `k` | `number` | symbols | The length of the message. | Below `n`. |
| `firstRoot` | `number` | none | The power of `x` of the first root of the generator. | A whole number. |
| `word` | `number[]` | symbols | The word, parity first. | `n` symbols of the field. |

**Result:** `number[]`. The `n - k` syndromes.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.rs2mSyndromes(4, 19, 15, 11, 0, [4, 3, 10, 4, 7, 14, 14, 2, 8, 11, 8, 11, 15, 14, 2]));
```

Printed:

```text
[ 15, 8, 6, 7 ]
```

**Method:** It evaluates the word at the roots of the generator.

### `rs2mDecode`

**In plain words:** Repairs a received word that has errors and lost symbols. Pass the places of the lost symbols in `erasures`, or an empty list.

**Call:** `m.f64.rs2mDecode(m, polynomial, n, k, firstRoot, word, erasures)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `n` | `number` | symbols | The length of the word. | At most `2^m - 1`. |
| `k` | `number` | symbols | The length of the message. | Below `n`. |
| `firstRoot` | `number` | none | The power of `x` of the first root of the generator. | A whole number. |
| `word` | `number[]` | symbols | The word, parity first. | `n` symbols of the field. |
| `erasures` | `number[]` | places | The places of the lost symbols, counted from 0. | No place twice; each below `n`. |

**Result:** `{ errors: number, codeword: number[] }`. The number of repaired symbols and the repaired word.

**Errors:** It throws `FiniteFieldsCodesError` with code `decoding_failure` when the word has more errors than the code can repair. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.rs2mDecode(4, 19, 15, 11, 0, [4, 3, 10, 6, 7, 14, 14, 2, 8, 14, 8, 11, 14, 14, 2], [3, 12]));
```

Printed:

```text
{
  errors: 2,
  codeword: [
     4,  3, 10,  4, 7, 14,
    14,  2,  8, 14, 8, 11,
     5, 14,  2
  ]
}
```

**Method:** It finds the error places and values with the Berlekamp-Massey method.

### `rs2mEncodeBytes`

**In plain words:** Encodes bytes like `rs2mEncode`. The field must have `m = 8`.

**Call:** `m.f64.rs2mEncodeBytes(m, polynomial, n, k, firstRoot, message)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `n` | `number` | symbols | The length of the word. | At most `2^m - 1`. |
| `k` | `number` | symbols | The length of the message. | Below `n`. |
| `firstRoot` | `number` | none | The power of `x` of the first root of the generator. | A whole number. |
| `message` | `number[]` | bytes | The message, lowest power first. | `k` values from 0 to 255. |

**Result:** `number[]`. The word of `n` byte values.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.rs2mEncodeBytes(8, 285, 9, 5, 0, [1, 2, 3, 4, 5]));
```

Printed:

```text
[
  237, 140, 1, 97, 1,
    2,   3, 4,  5
]
```

**Method:** It is `rs2mEncode` on byte symbols.

### `rs2mSyndromesBytes`

**In plain words:** Computes the check values of a byte word. The field must have `m = 8`.

**Call:** `m.f64.rs2mSyndromesBytes(m, polynomial, n, k, firstRoot, word)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `n` | `number` | symbols | The length of the word. | At most `2^m - 1`. |
| `k` | `number` | symbols | The length of the message. | Below `n`. |
| `firstRoot` | `number` | none | The power of `x` of the first root of the generator. | A whole number. |
| `word` | `number[]` | bytes | The word, parity first. | `n` values from 0 to 255. |

**Result:** `number[]`. The `n - k` syndromes.

**Errors:** It throws `FiniteFieldsCodesError` with code `invalid_input` when the field, a symbol, a length or an erasure place is not valid. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
console.log(m.f64.rs2mSyndromesBytes(8, 285, 9, 5, 0, [0, 0, 0, 0, 1, 2, 3, 4, 5]));
```

Printed:

```text
[ 1, 195, 146, 182 ]
```

**Method:** It is `rs2mSyndromes` on byte symbols.

### `rs2mDecodeBytes`

**In plain words:** Repairs a byte word like `rs2mDecode`. The field must have `m = 8`.

**Call:** `m.f64.rs2mDecodeBytes(m, polynomial, n, k, firstRoot, word, erasures)`

**Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | `number` | bits | The field has `2^m` symbols. | A whole number from 1 to 16. |
| `polynomial` | `number` | bit mask | The field polynomial; bit `i` is the coefficient of `x^i`. | A primitive polynomial of degree `m`. |
| `n` | `number` | symbols | The length of the word. | At most `2^m - 1`. |
| `k` | `number` | symbols | The length of the message. | Below `n`. |
| `firstRoot` | `number` | none | The power of `x` of the first root of the generator. | A whole number. |
| `word` | `number[]` | bytes | The word, parity first. | `n` values from 0 to 255. |
| `erasures` | `number[]` | places | The places of the lost symbols, counted from 0. | No place twice; each below `n`. |

**Result:** `{ errors: number, codeword: number[] }`. The number of repaired symbols and the repaired word.

**Errors:** It throws `FiniteFieldsCodesError` with code `decoding_failure` when the word has more errors than the code can repair. Every number must be a whole number from 0 to 4294967295. The error names the argument and the limit. Correct the input.

**Example:**

```js
const w = [...m.f64.rs2mEncodeBytes(8, 285, 9, 5, 0, [1, 2, 3, 4, 5])];
w[6] ^= 1;
console.log(m.f64.rs2mDecodeBytes(8, 285, 9, 5, 0, w, []));
```

Printed:

```text
{
  errors: 1,
  codeword: [
    237, 140, 1, 97, 1,
      2,   3, 4,  5
  ]
}
```

**Method:** It is `rs2mDecode` on byte symbols.

## Errors

A core error throws `FiniteFieldsCodesError`. It extends `Error`. It has four members:

- `status`: the full number of the error.
- `code`: the name of the error kind, in lower case, for example `invalid_input` or `decoding_failure`.
- `input`: the name of the bad input.
- `reason`: why the call failed.

`STATUS` has these values: `OK` 0, `INVALID_INPUT` 1, `BUFFER_TOO_SMALL` 2, `NO_INVERSE` 3, `NO_VALUE` 4, `OVERFLOW` 5, `DECODING_FAILURE` 6, `NULL_POINTER` 7, `PANIC` 8, `UNKNOWN_ERROR` 9 and `BAD_CALL` 100. An unknown function name gives status 100 and makes no call.

- `invalid_input`: an input is out of range or not valid. Correct the input.
- `decoding_failure`: a decoder found more damage than the code can repair. Get the word again.
- `overflow`: the result is too large. Use smaller inputs.
- `bad_call`: the function name is not known. Check the name.

## Number types

- Polynomial coefficients, field sizes and other 32-bit values are JavaScript numbers.
- 64-bit arguments take a `BigInt` or a number. The type `U64` in the `.d.ts` file means `bigint | number`.
- 64-bit results are `BigInt` values. Bit patterns of codewords are `BigInt` values.
- Polynomials are arrays of numbers, lowest power first. Any array-like value is accepted as input.
- Every value is an exact integer. There is no float type.

## Accuracy

The module gives the same bits as the native Rust build. The repository replays its test rows through the module and compares each result bit by bit. The rows agree on every case that was compared. They are not a proof for all inputs. The largest error is 0, because all values are exact whole numbers.

## Release notes

- **0.1.1 (2026-12-10):** The npm package `@ricemath/finite-fields-codes` is out. It holds a WebAssembly module and a JavaScript wrapper with 57 functions.

Read the full list in the [CHANGELOG](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-finite-fields-codes/issues).

## Technical notes

- The wrapper is `finite-fields-codes.js`. It loads `finite-fields-codes.wasm`, calls its exports and turns the results into JavaScript values. It does no arithmetic.
- The module has no float type. Arguments and results travel as 64-bit float slots that hold exact values. A 64-bit value travels as its bit pattern.
- Build the package files with `bash wasm/build-npm.sh --offline`. The build puts the .wasm file and the licence files in `wasm/js/`.
- Test with `node --test wasm/tests/`. The tests replay the checked rows through the module, check the type declarations, check the package files, and run each example of this page.
- The full description is in [docs/wasm.md](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/wasm.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
