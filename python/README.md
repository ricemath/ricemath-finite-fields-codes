# pyrmathfinitefieldscodes

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. For example, you can encode 4 data bits as 7 bits. If the receiver gets one of the 7 bits wrong, the library finds which bit is wrong and gives back the right 4 bits. Engineers, students and teachers of coding theory use it. So do people who need exact results and not rounded ones. All results are whole numbers, so they are always exact.

This page is for people who write Python. You do not need to know Rust. The package works with whole numbers and lists of whole numbers.

## Install

```sh
pip install pyrmathfinitefieldscodes
```

Then import the package in your program:

```python
import pyrmathfinitefieldscodes as ff
```

The package needs Python 3.11 or later. One wheel for each platform serves all these CPython versions.
The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux_2_28 and musllinux_1_2)
- macOS x86_64 and arm64 (11.0 or later)
- Windows x64

A wheel has no runtime dependency. Read the [install guide](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/python-install.md) and the [wheel notes](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/python-notes.md) for more. The [Python document](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/python.md) gives the technical details of the package.

**Where it installs**

| Platform | Package | State |
| --- | --- | --- |
| Linux, macOS and Windows (CPython 3.11 and later) | Wheels (abi3) | On PyPI |
| Other platforms with Rust (for example FreeBSD, riscv64 or ppc64le) | Source package | Not on PyPI yet |
| Free-threaded Python 3.14t | Wheels for 3.14t | Built on release tags, not on PyPI yet |

## Quick start

This program encodes the message 5 with a Hamming code. The word has 7 bits. Then it flips one bit, as a noisy channel can do. The decoder finds the wrong bit and repairs it.

```python
import pyrmathfinitefieldscodes as ff

word = ff.hamming_encode(3, 5)
decoded = ff.hamming_decode(3, word ^ 4)
print(word, decoded.message, decoded.errors)
```

```text
45 5 1
```

This program splits the polynomial x^2 + 4 into smaller polynomials over GF(5). A polynomial is a list of coefficients, and the constant term is first. The function writes its answer into a list that you supply (`out`) and returns how many places it filled.

```python
import pyrmathfinitefieldscodes as ff

out = [None] * 2
count = ff.factor(5, [4, 0, 1], out)
for item in out[:count]:
    print(item.coeffs[: item.len], item.multiplicity)
```

```text
(1, 1) 1
(4, 1) 1
```

This program gives a wrong input. The function raises an error, and the program prints it.

```python
import pyrmathfinitefieldscodes as ff

try:
    ff.hamming_encode(7, 1)
except ff.InvalidInputError as error:
    print(error)
```

```text
invalid_input: r: must be in 2..=6
```

## Functions

Words to know:

- **Prime:** a whole number above 1 that only 1 and itself divide, such as 2, 3, 5 and 7.
- **Finite field:** a set of numbers with a fixed size in which you can add, subtract, multiply and divide, and the results stay in the set.
- **Modulus:** the prime `p` where the numbers wrap around, so that in the field of 7 the number 7 is the same as 0.
- **Extension field:** a larger finite field that you build from a small field and a polynomial.
- **Polynomial:** a sum of powers of `x` with a number in front of each power, for example `1 + 2x + 3x^2`. Here you write it as a list of numbers, lowest power first.
- **Coefficient:** one number in front of a power of `x`.
- **Degree:** the highest power of `x` that has a coefficient that is not zero.
- **Irreducible polynomial:** a polynomial that you cannot write as a product of two smaller polynomials, like a prime number.
- **Primitive polynomial:** an irreducible polynomial whose root makes all non-zero elements of the extension field by repeated multiplication.
- **Factor:** to split a polynomial into a product of smaller polynomials.
- **Code:** a rule that adds extra symbols to data, so that damage can be found and repaired.
- **Codeword:** one valid word of a code, that is, the data together with its extra symbols.
- **Message:** the data before you encode it.
- **Syndrome:** a short check value that is zero when a word is a valid codeword, and that points to the damage when it is not.
- **Decode:** to find the original message in a word that may have damage.
- **Hamming code, BCH code, Reed-Solomon code, Reed-Muller code:** four common families of codes.
- **Bound:** a limit that says how good a code can be at best.
- **Weight:** the number of symbols in a word that are not zero.
- **Weight distribution:** how many codewords have each weight.

All functions are in the package. This index lists them by task. Each name links to its section. In each example, `ff` is the package imported as in Install.

- Primes: [`is_prime`](#is_prime).
- Polynomial arithmetic over GF(p): [`poly_degree`](#poly_degree), [`poly_add`](#poly_add), [`poly_sub`](#poly_sub), [`poly_scale`](#poly_scale), [`poly_mul`](#poly_mul), [`poly_div_rem`](#poly_div_rem), [`poly_rem`](#poly_rem), [`poly_monic`](#poly_monic), [`poly_gcd`](#poly_gcd), [`poly_eval`](#poly_eval), [`poly_derivative`](#poly_derivative).
- Arithmetic modulo a polynomial, as in GF(p^m): [`poly_mul_mod`](#poly_mul_mod), [`poly_pow_mod`](#poly_pow_mod).
- Irreducible and primitive polynomials: [`is_irreducible`](#is_irreducible), [`order_of_x`](#order_of_x), [`is_primitive`](#is_primitive), [`first_irreducible`](#first_irreducible), [`first_primitive`](#first_primitive), [`count_irreducible`](#count_irreducible), [`count_primitive`](#count_primitive).
- Factorization: [`squarefree_factorization`](#squarefree_factorization), [`distinct_degree_factorization`](#distinct_degree_factorization), [`equal_degree_factorization`](#equal_degree_factorization), [`factor`](#factor).
- Hamming codes: [`hamming_encode`](#hamming_encode), [`hamming_syndrome`](#hamming_syndrome), [`hamming_decode`](#hamming_decode), [`extended_hamming_encode`](#extended_hamming_encode), [`extended_hamming_decode`](#extended_hamming_decode).
- BCH and cyclic codes: [`bch_generator`](#bch_generator), [`bch_dimension`](#bch_dimension), [`bch_encode`](#bch_encode), [`bch_syndromes`](#bch_syndromes), [`bch_decode`](#bch_decode), [`qr_generators`](#qr_generators), [`cyclic_encode`](#cyclic_encode).
- Reed-Solomon codes: [`rs_generator`](#rs_generator), [`rs_encode`](#rs_encode), [`rs_syndromes`](#rs_syndromes), [`rs_decode`](#rs_decode), [`rs_decode_erasures`](#rs_decode_erasures).
- Reed-Muller codes: [`rm_dimension`](#rm_dimension), [`rm_generator`](#rm_generator), [`rm_encode`](#rm_encode), [`rm_decode`](#rm_decode), [`rm1_decode_ml`](#rm1_decode_ml), [`rm1_decode_soft`](#rm1_decode_soft).
- Weight distributions: [`weight_distribution`](#weight_distribution), [`krawtchouk`](#krawtchouk), [`macwilliams`](#macwilliams).
- Code bounds: [`sphere_volume`](#sphere_volume), [`singleton_bound`](#singleton_bound), [`hamming_bound`](#hamming_bound), [`gilbert_varshamov_bound`](#gilbert_varshamov_bound), [`plotkin_bound`](#plotkin_bound), [`griesmer_length`](#griesmer_length).

Some functions write their answer into a list that you supply. The name of that list is `out`, `q`, `r` or `rows`. The function returns how many places it filled. The list must have enough places.

The package has no `_f32` form of any function: all results are exact integers.

Not in this language: `Fp::new`, `Fp::modulus`, `Fp::reduce`, `Fp::add`, `Fp::sub`, `Fp::neg`, `Fp::mul`, `Fp::pow`, `Fp::inv`, `Fp::div`, `Fp::order`, `Fp::primitive_root`, `ExtField::new`, `ExtField::add`, `ExtField::sub`, `ExtField::mul`, `ExtField::inv`, `ExtField::pow`, `ExtField::frobenius`, `ExtField::trace`, `ExtField::norm`, `ExtField::min_poly`, `ExtField::order`.

Reed-Solomon over GF(2^m) is in Python: [`gf2m_add`](#gf2m_add), [`gf2m_mul`](#gf2m_mul), [`gf2m_pow`](#gf2m_pow), [`gf2m_inv`](#gf2m_inv), [`gf2m_fill_tables`](#gf2m_fill_tables), [`gf2m_mul_tables`](#gf2m_mul_tables), [`rs2m_generator`](#rs2m_generator), [`rs2m_encode`](#rs2m_encode), [`rs2m_syndromes`](#rs2m_syndromes), [`rs2m_decode`](#rs2m_decode), [`rs2m_encode_bytes`](#rs2m_encode_bytes), [`rs2m_syndromes_bytes`](#rs2m_syndromes_bytes) and [`rs2m_decode_bytes`](#rs2m_decode_bytes).

### `is_prime`

- **In plain words:** Tells you if a number is a prime. You need it before you make a field.

- **Call:** `is_prime(n: int) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | none | The number to test. | 0 to 2^64 - 1. |

- **Result:** `bool`. True when `n` is a prime, and false if not.
- **Errors:**
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.is_prime(97))
print(ff.is_prime(91))
```

```text
True
False
```

- **Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

### `poly_degree`

- **In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

- **Call:** `poly_degree(a: Sequence[int]) -> int | None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Any whole numbers. |

- **Result:** `int | None`. The degree, or nothing for the zero polynomial.
- **Errors:**
  - None.
- **Example:**

```python
print(ff.poly_degree([1, 2, 3]))
print(ff.poly_degree([0, 0]))
```

```text
2
None
```

- **Method:** It finds the last coefficient that is not zero.

### `poly_add`

- **In plain words:** Adds two polynomials.

- **Call:** `poly_add(field: int, a: Sequence[int], b: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `b` | `Sequence[int]` | coefficients | The second polynomial, as for `a`. | Each below `p`; at most 65 coefficients. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the answer, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_add(5, [1, 2, 3], [4, 4], out)
print(out[:length])
```

```text
[0, 1, 3]
```

- **Method:** It adds the coefficients one by one.

### `poly_sub`

- **In plain words:** Subtracts one polynomial from another.

- **Call:** `poly_sub(field: int, a: Sequence[int], b: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `b` | `Sequence[int]` | coefficients | The second polynomial, as for `a`. | Each below `p`; at most 65 coefficients. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the answer, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_sub(5, [1, 2, 3], [4, 4], out)
print(out[:length])
```

```text
[2, 3, 3]
```

- **Method:** It subtracts the coefficients one by one.

### `poly_scale`

- **In plain words:** Multiplies each coefficient of a polynomial by one number.

- **Call:** `poly_scale(field: int, a: Sequence[int], c: int, out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `c` | `int` | none | The number that multiplies each coefficient. | Below `p`. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the answer, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_scale(5, [1, 2, 3], 2, out)
print(out[:length])
```

```text
[2, 4, 1]
```

- **Method:** It multiplies each coefficient by `c`.

### `poly_mul`

- **In plain words:** Multiplies two polynomials.

- **Call:** `poly_mul(field: int, a: Sequence[int], b: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `b` | `Sequence[int]` | coefficients | The second polynomial, as for `a`. | Each below `p`; at most 65 coefficients. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the answer, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid, the answer has a degree above 64. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_mul(5, [1, 1], [4, 1], out)
print(out[:length])
```

```text
[4, 0, 1]
```

- **Method:** It uses the school method, with a sum for each power.

### `poly_div_rem`

- **In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

- **Call:** `poly_div_rem(field: int, a: Sequence[int], b: Sequence[int], q: MutableSequence[int], r: MutableSequence[int]) -> tuple[int, int]`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `b` | `Sequence[int]` | coefficients | The divisor, as for `a`. | Not the zero polynomial. |
| `q` | `MutableSequence[int]` | places | A list that you supply for the quotient. | Long enough for the quotient. |
| `r` | `MutableSequence[int]` | places | A list that you supply for the remainder. | Long enough for the remainder. |

- **Result:** `tuple[int, int]`, the two lengths. The lengths of the quotient and of the remainder.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `b` is the zero polynomial, an input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `r` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
q = [0] * 4
r = [0] * 4
q_len, r_len = ff.poly_div_rem(5, [4, 0, 1], [1, 1], q, r)
print(q[:q_len], r[:r_len])
```

```text
[4, 1] []
```

- **Method:** It uses polynomial long division.

### `poly_rem`

- **In plain words:** Gives the remainder when you divide one polynomial by another.

- **Call:** `poly_rem(field: int, a: Sequence[int], b: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `b` | `Sequence[int]` | coefficients | The divisor, as for `a`. | Not the zero polynomial. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the remainder, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `b` is the zero polynomial, an input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_rem(5, [1, 2, 3, 4], [1, 1], out)
print(out[:length])
```

```text
[3]
```

- **Method:** It does long division and keeps the remainder.

### `poly_monic`

- **In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

- **Call:** `poly_monic(field: int, a: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the answer, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_monic(5, [1, 2, 3], out)
print(out[:length])
```

```text
[2, 4, 1]
```

- **Method:** It multiplies by the inverse of the highest coefficient.

### `poly_gcd`

- **In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

- **Call:** `poly_gcd(field: int, a: Sequence[int], b: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `b` | `Sequence[int]` | coefficients | The second polynomial, as for `a`. | Each below `p`; at most 65 coefficients. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the answer (a monic polynomial), written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_gcd(5, [4, 0, 1], [1, 1], out)
print(out[:length])
```

```text
[1, 1]
```

- **Method:** It uses the Euclidean algorithm.

### `poly_eval`

- **In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

- **Call:** `poly_eval(field: int, a: Sequence[int], x: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `x` | `int` | none | The number to put into the polynomial. | Below `p`. |

- **Result:** `int`. A number from 0 to `p` - 1.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.poly_eval(5, [1, 2, 3], 2))
```

```text
2
```

- **Method:** It uses Horner's rule.

### `poly_derivative`

- **In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

- **Call:** `poly_derivative(field: int, a: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the answer, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_derivative(5, [1, 2, 3], out)
print(out[:length])
```

```text
[2, 1]
```

- **Method:** It multiplies each coefficient by its power and lowers the power by 1.

### `poly_mul_mod`

- **In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

- **Call:** `poly_mul_mod(field: int, a: Sequence[int], b: Sequence[int], m: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `b` | `Sequence[int]` | coefficients | The second polynomial, as for `a`. | Each below `p`; at most 65 coefficients. |
| `m` | `Sequence[int]` | coefficients | The modulus polynomial. | Not the zero polynomial; each coefficient below `p`. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the answer, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is the zero polynomial, an input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_mul_mod(5, [1, 1], [1, 1], [2, 0, 1], out)
print(out[:length])
```

```text
[4, 2]
```

- **Method:** It multiplies and then takes the remainder.

### `poly_pow_mod`

- **In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

- **Call:** `poly_pow_mod(field: int, a: Sequence[int], e: int, m: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `a` | `Sequence[int]` | coefficients | A polynomial: a list of coefficients, lowest power first. | Each below `p`; at most 65 coefficients. |
| `e` | `int` | none | The power. | 0 to 2^64 - 1. |
| `m` | `Sequence[int]` | coefficients | The modulus polynomial. | Not the zero polynomial; each coefficient below `p`. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the answer, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is the zero polynomial, an input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.poly_pow_mod(5, [0, 1], 10, [2, 0, 1], out)
print(out[:length])
```

```text
[3]
```

- **Method:** It uses repeated squaring with a remainder at each step.

### `is_irreducible`

- **In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

- **Call:** `is_irreducible(field: int, f: Sequence[int]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `f` | `Sequence[int]` | coefficients | The polynomial to test. | Degree 1 to 64; each coefficient below `p`. |

- **Result:** `bool`. True or false.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): The degree of `f` is below 1, or a coefficient is not below `p`. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.is_irreducible(5, [2, 0, 1]))
print(ff.is_irreducible(5, [4, 0, 1]))
```

```text
True
False
```

- **Method:** It uses the test of Rabin with powers of `x`.

### `order_of_x`

- **In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

- **Call:** `order_of_x(field: int, f: Sequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `f` | `Sequence[int]` | coefficients | The modulus polynomial. | Irreducible, with a non-zero constant coefficient. |

- **Result:** `int`. A whole number.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid, or `x` has no order modulo `f`. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.order_of_x(2, [1, 1, 1]))
```

```text
3
```

- **Method:** It finds the order from the prime factors of the size of the group.

### `is_primitive`

- **In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

- **Call:** `is_primitive(field: int, f: Sequence[int]) -> bool`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `f` | `Sequence[int]` | coefficients | The polynomial to test. | Degree 1 to 64; each coefficient below `p`. |

- **Result:** `bool`. True or false.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.is_primitive(2, [1, 1, 0, 1]))
```

```text
True
```

- **Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### `first_irreducible`

- **In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

- **Call:** `first_irreducible(field: int, m: int, out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `m` | `int` | none | The degree of the polynomial. | 1 to 64. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the polynomial, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is outside 1 to 64. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 4
length = ff.first_irreducible(2, 3, out)
print(out[:length])
```

```text
[1, 1, 0, 1]
```

- **Method:** It tries monic polynomials in order and tests each one.

### `first_primitive`

- **In plain words:** Finds the first primitive polynomial of a given degree.

- **Call:** `first_primitive(field: int, m: int, out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `m` | `int` | none | The degree of the polynomial. | 1 to 64. |
| `out` | `MutableSequence[int]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The length of the polynomial, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is outside 1 to 64. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 5
length = ff.first_primitive(2, 4, out)
print(out[:length])
```

```text
[1, 1, 0, 0, 1]
```

- **Method:** It tries monic polynomials in order and tests each one.

### `count_irreducible`

- **In plain words:** Counts the irreducible polynomials of a given degree.

- **Call:** `count_irreducible(field: int, m: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `m` | `int` | none | The degree of the polynomials to count. | 1 to 64. |

- **Result:** `int`. The number of polynomials.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `field` is not a prime, or `m` is outside 1 to 64, or the count is too large for a 128-bit number. Correct the inputs; keep them inside the limits of the Inputs table.
  - `NumericOverflowError` (also an `ArithmeticError`): the result does not fit in 128 bits. Use smaller inputs.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.count_irreducible(2, 4))
```

```text
3
```

- **Method:** It counts with the necklace formula of Gauss, which sums Moebius numbers.

### `count_primitive`

- **In plain words:** Counts the primitive polynomials of a given degree.

- **Call:** `count_primitive(field: int, m: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `m` | `int` | none | The degree of the polynomials to count. | 1 to 64. |

- **Result:** `int`. The number of polynomials.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `field` is not a prime, or `m` is outside 1 to 64. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.count_primitive(2, 4))
```

```text
2
```

- **Method:** It computes Euler's number of `p^m - 1` and divides by `m`.

### `squarefree_factorization`

- **In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

- **Call:** `squarefree_factorization(field: int, f: Sequence[int], out: MutableSequence[Factor | None]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `f` | `Sequence[int]` | coefficients | The polynomial to split. | Not the zero polynomial. |
| `out` | `MutableSequence[Factor | None]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The number of entries written to `out`. Each entry holds a polynomial and a multiplicity. The answer is the first places of the list that you passed. Each place of `out` gets one `Factor`. `Factor` has three fields: `coeffs` (a tuple of coefficients, lowest power first, with padding), `len` (how many of them are used: read `coeffs[:len]`) and `multiplicity` (how many times the factor occurs; for `distinct_degree_factorization` it is the degree of the factors in the group).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [None] * 4
count = ff.squarefree_factorization(5, [1, 0, 3, 0, 3, 0, 1], out)
for item in out[:count]:
    print(item.coeffs[: item.len], item.multiplicity)
```

```text
(1, 0, 1) 3
```

- **Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

### `distinct_degree_factorization`

- **In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

- **Call:** `distinct_degree_factorization(field: int, f: Sequence[int], out: MutableSequence[Factor | None]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `f` | `Sequence[int]` | coefficients | The polynomial, as a list of coefficients, lowest power first. | Each below `p`; degree at most 64. |
| `out` | `MutableSequence[Factor | None]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The number of entries written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `f` has a repeated factor, an input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [None] * 4
count = ff.distinct_degree_factorization(5, [4, 0, 1], out)
for item in out[:count]:
    print(item.coeffs[: item.len], item.multiplicity)
```

```text
(4, 0, 1) 1
```

- **Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

### `equal_degree_factorization`

- **In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

- **Call:** `equal_degree_factorization(field: int, f: Sequence[int], d: int, out: MutableSequence[Factor | None]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `f` | `Sequence[int]` | coefficients | A polynomial without a repeated factor. | Not constant. |
| `d` | `int` | none | The degree of each factor. | Divides the degree of `f`. |
| `out` | `MutableSequence[Factor | None]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The number of factors written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [None] * 4
count = ff.equal_degree_factorization(5, [4, 0, 1], 1, out)
for item in out[:count]:
    print(item.coeffs[: item.len], item.multiplicity)
```

```text
(1, 1) 1
(4, 1) 1
```

- **Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

### `factor`

- **In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

- **Call:** `factor(field: int, f: Sequence[int], out: MutableSequence[Factor | None]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `f` | `Sequence[int]` | coefficients | The polynomial to split. | Not the zero polynomial; degree at most 64. |
| `out` | `MutableSequence[Factor | None]` | places | A list that you supply. The function writes the answer to its first places. | Long enough for the answer. |

- **Result:** `int`, a count of places. The number of entries written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [None] * 4
count = ff.factor(5, [4, 0, 1], out)
for item in out[:count]:
    print(item.coeffs[: item.len], item.multiplicity)
```

```text
(1, 1) 1
(4, 1) 1
```

- **Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

### `hamming_encode`

- **In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

- **Call:** `hamming_encode(r: int, message: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `int` | bits | The number of check bits. | 2 to 6. |
| `message` | `int` | bits | The message, as bits. | At most `2^r - r - 1` bits. |

- **Result:** `int`. A codeword of `2^r - 1` bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `r` is outside 2 to 6, or `message` has too many bits. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.hamming_encode(3, 5))
```

```text
45
```

- **Method:** It places the data bits and sets each check bit to the parity of its group.

### `hamming_syndrome`

- **In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

- **Call:** `hamming_syndrome(r: int, word: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `int` | bits | The number of check bits. | 2 to 6. |
| `word` | `int` | bits | The received word, as bits. | At most `2^r - 1` bits. |

- **Result:** `int`. A number from 0 to `2^r - 1`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `r` is outside 2 to 6, or `word` has too many bits. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.hamming_syndrome(3, 45 ^ 4))
```

```text
3
```

- **Method:** It adds, with exclusive or, the positions of all bits that are set.

### `hamming_decode`

- **In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

- **Call:** `hamming_decode(r: int, word: int) -> BinaryDecoded`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `int` | bits | The number of check bits. | 2 to 6. |
| `word` | `int` | bits | The received word, as bits. | At most `2^r - 1` bits. |

- **Result:** `BinaryDecoded`. The message, the repaired codeword and the number of repaired bits. `BinaryDecoded` has three fields: `codeword` (the repaired word, as bits), `message` (the decoded message, as bits) and `errors` (the number of repaired bits).
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `r` is outside 2 to 6, or `word` has too many bits. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
result = ff.hamming_decode(3, 45 ^ 4)
print(result)
```

```text
BinaryDecoded(codeword=45, message=5, errors=1)
```

- **Method:** It computes the syndrome and flips the bit that it points to.

### `extended_hamming_encode`

- **In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

- **Call:** `extended_hamming_encode(r: int, message: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `int` | bits | The number of check bits. | 2 to 6. |
| `message` | `int` | bits | The message, as bits. | At most `2^r - r - 1` bits. |

- **Result:** `int`. A codeword of `2^r` bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `r` is outside 2 to 6, or `message` has too many bits. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.extended_hamming_encode(3, 5))
```

```text
45
```

- **Method:** It encodes with Hamming and adds an overall parity bit.

### `extended_hamming_decode`

- **In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

- **Call:** `extended_hamming_decode(r: int, word: int) -> BinaryDecoded`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `int` | bits | The number of check bits. | 2 to 6. |
| `word` | `int` | bits | The received word, as bits. | At most `2^r` bits. |

- **Result:** `BinaryDecoded`. The message, the repaired codeword and the number of repaired bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `r` is outside 2 to 6, `word` has too many bits. Correct the inputs; keep them inside the limits of the Inputs table.
  - `DecodingFailureError` (also an `ArithmeticError`): the word has more wrong symbols than the code can repair. The word cannot be decoded; ask for a new copy of the data.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
word = ff.extended_hamming_encode(3, 5)
print(ff.extended_hamming_decode(3, word ^ 2))
```

```text
BinaryDecoded(codeword=45, message=5, errors=1)
```

- **Method:** It compares the syndrome with the overall parity.

### `bch_generator`

- **In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

- **Call:** `bch_generator(m: int, prim: int, t: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `int` | none | The size: the code length is `n = 2^m - 1`. | 2 to 6. |
| `prim` | `int` | bits | A primitive polynomial of degree `m`, written as bits. | Must be primitive; for example 0b10011 for `m` = 4. |
| `t` | `int` | bits | The number of wrong bits that the code repairs. | At least 1. |

- **Result:** `int`. The generator polynomial, written as bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.bch_generator(4, 0b10011, 2))
```

```text
465
```

- **Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### `bch_dimension`

- **In plain words:** Tells you how many message bits one word of a BCH code holds.

- **Call:** `bch_dimension(m: int, prim: int, t: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `int` | none | The size: the code length is `n = 2^m - 1`. | 2 to 6. |
| `prim` | `int` | bits | A primitive polynomial of degree `m`, written as bits. | Must be primitive; for example 0b10011 for `m` = 4. |
| `t` | `int` | bits | The number of wrong bits that the code repairs. | At least 1. |

- **Result:** `int`. The number of message bits, `n` minus the degree of the generator.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): The code is not valid, as for the generator. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.bch_dimension(4, 0b10011, 2))
```

```text
7
```

- **Method:** It subtracts the generator degree from `n`.

### `bch_encode`

- **In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

- **Call:** `bch_encode(m: int, prim: int, t: int, message: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `int` | none | The size: the code length is `n = 2^m - 1`. | 2 to 6. |
| `prim` | `int` | bits | A primitive polynomial of degree `m`, written as bits. | Must be primitive; for example 0b10011 for `m` = 4. |
| `t` | `int` | bits | The number of wrong bits that the code repairs. | At least 1. |
| `message` | `int` | bits | The message, as bits. | Below `2^k`, with `k` from `bch_dimension`. |

- **Result:** `int`. A codeword of `n` bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): The code is not valid, or the message is too large. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.bch_encode(4, 0b10011, 2, 5))
```

```text
1335
```

- **Method:** It shifts the message, divides by the generator and appends the remainder.

### `bch_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

- **Call:** `bch_syndromes(m: int, prim: int, t: int, word: int, out: MutableSequence[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `int` | none | The size: the code length is `n = 2^m - 1`. | 2 to 6. |
| `prim` | `int` | bits | A primitive polynomial of degree `m`, written as bits. | Must be primitive; for example 0b10011 for `m` = 4. |
| `t` | `int` | bits | The number of wrong bits that the code repairs. | At least 1. |
| `word` | `int` | bits | The received word, as bits. | Below `2^n`, with `n = 2^m - 1`. |
| `out` | `MutableSequence[int]` | places | A list that you supply for the check values. | At least `2t` places. |

- **Result:** `None`. The values, written to `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): The code is not valid, the word is too large. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
word = ff.bch_encode(4, 0b10011, 2, 5)
out = [0] * 4
ff.bch_syndromes(4, 0b10011, 2, word, out)
print(out)
ff.bch_syndromes(4, 0b10011, 2, word ^ 1, out)
print(out)
```

```text
[0, 0, 0, 0]
[1, 1, 1, 1]
```

- **Method:** It puts the powers of the root into the word polynomial.

### `bch_decode`

- **In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

- **Call:** `bch_decode(m: int, prim: int, t: int, word: int) -> BinaryDecoded`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `int` | none | The size: the code length is `n = 2^m - 1`. | 2 to 6. |
| `prim` | `int` | bits | A primitive polynomial of degree `m`, written as bits. | Must be primitive; for example 0b10011 for `m` = 4. |
| `t` | `int` | bits | The number of wrong bits that the code repairs. | At least 1. |
| `word` | `int` | bits | The received word, as bits. | Below `2^n`, with `n = 2^m - 1`. |

- **Result:** `BinaryDecoded`. The message, the repaired codeword and the number of repaired bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): The code is not valid, the word is too large, or there are more than `t` wrong bits. Correct the inputs; keep them inside the limits of the Inputs table.
  - `DecodingFailureError` (also an `ArithmeticError`): the word has more wrong symbols than the code can repair. The word cannot be decoded; ask for a new copy of the data.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
word = ff.bch_encode(4, 0b10011, 2, 5)
print(ff.bch_decode(4, 0b10011, 2, word ^ 0b101))
```

```text
BinaryDecoded(codeword=1335, message=5, errors=2)
```

- **Method:** It finds the error positions from the syndromes and flips those bits.

### `qr_generators`

- **In plain words:** Gives the two generator polynomials of a binary quadratic-residue code.

- **Call:** `qr_generators(n: int) -> QrGenerators`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | bits | The length of the code. | A valid length for a quadratic-residue code, for example 7. |

- **Result:** `QrGenerators`. The two generator polynomials, written as bits. `QrGenerators` has two fields: `g1` and `g2`, the two generator polynomials, each written as bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is not a valid length for a quadratic-residue code. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.qr_generators(7))
```

```text
QrGenerators(g1=11, g2=13)
```

- **Method:** It builds the generator polynomials from the quadratic residues modulo `n`.

### `cyclic_encode`

- **In plain words:** Turns a message into a codeword of a binary cyclic code that has a given generator polynomial.

- **Call:** `cyclic_encode(n: int, g: int, message: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | bits | The length of the code. | 1 to 64. |
| `g` | `int` | bits | The generator polynomial, written as bits. | Must divide `x^n - 1`. |
| `message` | `int` | bits | The message, as bits. | Fewer bits than `n` minus the degree of `g`. |

- **Result:** `int`. A codeword of `n` bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` or `g` is not valid, or the message is too large. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
g = ff.qr_generators(7).g1
print(ff.cyclic_encode(7, g, 1))
```

```text
11
```

- **Method:** It shifts the message, divides by `g` and appends the remainder.

### `rs_generator`

- **In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

- **Call:** `rs_generator(field: int, n: int, k: int, alpha: int, out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `n` | `int` | symbols | The length of a word. | 2 to 64. |
| `k` | `int` | symbols | The number of message symbols. | 1 to `n` - 1. |
| `alpha` | `int` | none | A number whose order is exactly `n`. | Below `p`; order `n`. |
| `out` | `MutableSequence[int]` | places | A list that you supply for the generator. | At least `n - k + 1` places. |

- **Result:** `int`, a count of places. The generator polynomial, written to `out`. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 3
length = ff.rs_generator(7, 6, 4, 3, out)
print(out[:length])
```

```text
[6, 2, 1]
```

- **Method:** It multiplies the factors `x` minus a power of `alpha`.

### `rs_encode`

- **In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

- **Call:** `rs_encode(field: int, n: int, k: int, alpha: int, message: Sequence[int], out: MutableSequence[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `n` | `int` | symbols | The length of a word. | 2 to 64. |
| `k` | `int` | symbols | The number of message symbols. | 1 to `n` - 1. |
| `alpha` | `int` | none | A number whose order is exactly `n`. | Below `p`; order `n`. |
| `message` | `Sequence[int]` | symbols | The message: `k` symbols. | Each below `p`. |
| `out` | `MutableSequence[int]` | places | A list that you supply for the codeword. | At least `n` places. |

- **Result:** `None`. The codeword, written to `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): The code is not valid, a symbol is not below `p`. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 6
ff.rs_encode(7, 6, 4, 3, [1, 2, 3, 4], out)
print(out)
```

```text
[1, 3, 1, 2, 3, 4]
```

- **Method:** It divides the shifted message by the generator and subtracts the remainder.

### `rs_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

- **Call:** `rs_syndromes(field: int, n: int, k: int, alpha: int, word: Sequence[int], out: MutableSequence[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `n` | `int` | symbols | The length of a word. | 2 to 64. |
| `k` | `int` | symbols | The number of message symbols. | 1 to `n` - 1. |
| `alpha` | `int` | none | A number whose order is exactly `n`. | Below `p`; order `n`. |
| `word` | `Sequence[int]` | symbols | The received word: `n` symbols. | Each below `p`. |
| `out` | `MutableSequence[int]` | places | A list that you supply for the check values. | At least `n - k` places. |

- **Result:** `None`. The values, written to `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): The code is not valid, the word has a wrong length or symbol. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
word = [0] * 6
ff.rs_encode(7, 6, 4, 3, [1, 2, 3, 4], word)
out = [0] * 2
ff.rs_syndromes(7, 6, 4, 3, word, out)
print(out)
word[0] = (word[0] + 1) % 7
ff.rs_syndromes(7, 6, 4, 3, word, out)
print(out)
```

```text
[0, 0]
[1, 1]
```

- **Method:** It puts the powers of `alpha` into the word polynomial.

### `rs_decode`

- **In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

- **Call:** `rs_decode(field: int, n: int, k: int, alpha: int, word: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `n` | `int` | symbols | The length of a word. | 2 to 64. |
| `k` | `int` | symbols | The number of message symbols. | 1 to `n` - 1. |
| `alpha` | `int` | none | A number whose order is exactly `n`. | Below `p`; order `n`. |
| `word` | `Sequence[int]` | symbols | The received word: `n` symbols. | Each below `p`. |
| `out` | `MutableSequence[int]` | places | A list that you supply for the repaired word. | At least `n` places. |

- **Result:** `int`. The number of repaired symbols. The repaired word is in `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): The code is not valid, the word is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `DecodingFailureError` (also an `ArithmeticError`): the word has more wrong symbols than the code can repair. The word cannot be decoded; ask for a new copy of the data.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
word = [0] * 6
ff.rs_encode(7, 6, 4, 3, [1, 2, 3, 4], word)
sent = list(word)
word[2] = (word[2] + 3) % 7
out = [0] * 6
count = ff.rs_decode(7, 6, 4, 3, word, out)
print(count, out == sent)
```

```text
1 True
```

- **Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

### `rs_decode_erasures`

- **In plain words:** Repairs a received Reed-Solomon word when you know the places of some lost symbols. It repairs more lost symbols than wrong ones.

- **Call:** `rs_decode_erasures(field: int, n: int, k: int, alpha: int, word: Sequence[int], erasures: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `n` | `int` | symbols | The length of a word. | 2 to 64. |
| `k` | `int` | symbols | The number of message symbols. | 1 to `n` - 1. |
| `alpha` | `int` | none | A number whose order is exactly `n`. | Below `p`; order `n`. |
| `word` | `Sequence[int]` | symbols | The received word: `n` symbols. | Each below `p`. |
| `erasures` | `Sequence[int]` | positions | The places of the symbols that you know are lost. | Each below `n`. |
| `out` | `MutableSequence[int]` | places | A list that you supply for the repaired word. | At least `n` places. |

- **Result:** `int`. The number of repaired symbols. The repaired word is in `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): The code is not valid, the word or an erasure place is not valid. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `DecodingFailureError` (also an `ArithmeticError`): the word has more wrong symbols than the code can repair. The word cannot be decoded; ask for a new copy of the data.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
word = [0] * 6
ff.rs_encode(7, 6, 4, 3, [1, 2, 3, 4], word)
sent = list(word)
word[1] = 0
word[4] = 0
out = [0] * 6
count = ff.rs_decode_erasures(7, 6, 4, 3, word, [1, 4], out)
print(count, out == sent)
```

```text
2 True
```

- **Method:** It uses the Berlekamp-Massey method with the known erasure places, and the Forney method for the values.

### `rm_dimension`

- **In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

- **Call:** `rm_dimension(r: int, m: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `int` | none | The order of the code. | 0 to `m`. |
| `m` | `int` | none | The number of variables. | 1 to 6. |

- **Result:** `int`. The number of message bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is outside 1 to 6, or `r` is above `m`. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.rm_dimension(1, 3))
```

```text
4
```

- **Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### `rm_generator`

- **In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

- **Call:** `rm_generator(r: int, m: int, rows: MutableSequence[int]) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `int` | none | The order of the code. | 0 to `m`. |
| `m` | `int` | none | The number of variables. | 1 to 6. |
| `rows` | `MutableSequence[int]` | places | A list that you supply for the rows. Each row is a number of `2^m` bits. | Long enough for all rows. |

- **Result:** `int`, a count of places. The number of rows, written to `rows`. Each row is a number of `2^m` bits. The answer is the first places of the list that you passed.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `r` or `m` is outside its range. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `rows` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
rows = [0] * 8
count = ff.rm_generator(1, 3, rows)
print([format(row, "08b") for row in rows[:count]])
```

```text
['11111111', '10101010', '11001100', '11110000']
```

- **Method:** It makes one row for each product of at most `r` variables.

### `rm_encode`

- **In plain words:** Turns a message into a Reed-Muller codeword.

- **Call:** `rm_encode(r: int, m: int, message: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `int` | none | The order of the code. | 0 to `m`. |
| `m` | `int` | none | The number of variables. | 1 to 6. |
| `message` | `int` | bits | The message, as bits. | Below `2^k`, with `k` from `rm_dimension`. |

- **Result:** `int`. A codeword of `2^m` bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `r` or `m` is outside its range, or the message is too large. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(format(ff.rm_encode(1, 3, 5), "08b"))
```

```text
00110011
```

- **Method:** It adds the rows of the generator that the message bits select.

### `rm_decode`

- **In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

- **Call:** `rm_decode(r: int, m: int, word: int) -> BinaryDecoded`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `int` | none | The order of the code. | 0 to `m`. |
| `m` | `int` | none | The number of variables. | 1 to 6. |
| `word` | `int` | bits | The received word, as bits. | At most `2^m` bits. |

- **Result:** `BinaryDecoded`. The message, the repaired codeword and the number of repaired bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `r` or `m` is outside its range, the word is too large. Correct the inputs; keep them inside the limits of the Inputs table.
  - `DecodingFailureError` (also an `ArithmeticError`): the word has more wrong symbols than the code can repair. The word cannot be decoded; ask for a new copy of the data.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
word = ff.rm_encode(1, 3, 5)
print(ff.rm_decode(1, 3, word ^ 1))
```

```text
BinaryDecoded(codeword=51, message=5, errors=1)
```

- **Method:** It uses majority votes, one level after the other.

### `rm1_decode_ml`

- **In plain words:** Repairs a received word of a first-order Reed-Muller code. It picks the codeword that is nearest to the word.

- **Call:** `rm1_decode_ml(m: int, word: int) -> BinaryDecoded`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `int` | none | The number of variables. | 1 to 6. |
| `word` | `int` | bits | The received word, as bits. | At most `2^m` bits. |

- **Result:** `BinaryDecoded`. The message, the repaired codeword and the number of repaired bits.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is outside 1 to 6, or the word is too large. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
word = ff.rm_encode(1, 3, 5)
print(ff.rm1_decode_ml(3, word ^ 0b100))
```

```text
BinaryDecoded(codeword=51, message=5, errors=1)
```

- **Method:** It compares the word with every codeword of the first-order code and keeps the nearest one.

### `rm1_decode_soft`

- **In plain words:** Repairs a word of a first-order Reed-Muller code from soft values, that is, from numbers that tell how sure each bit is.

- **Call:** `rm1_decode_soft(m: int, soft: Sequence[int]) -> BinaryDecoded`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `m` | `int` | none | The number of variables. | 1 to 6. |
| `soft` | `Sequence[int]` | none | One whole number for each bit of the word. A positive number votes for bit 0, a negative number votes for bit 1, and a larger size means more trust. | Exactly `2^m` values. |

- **Result:** `BinaryDecoded`. The message, the repaired codeword and the number of bits that differ from the hard decision.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is outside 1 to 6, or `soft` does not have `2^m` values. Correct the inputs; keep them inside the limits of the Inputs table.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
soft = [5, -4, 6, -7, -5, 3, -6, 4]
print(ff.rm1_decode_soft(3, soft))
```

```text
BinaryDecoded(codeword=90, message=10, errors=0)
```

- **Method:** It correlates the soft values with every codeword of the first-order code and keeps the best one.

### `weight_distribution`

- **In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

- **Call:** `weight_distribution(field: int, n: int, k: int, generator: Sequence[int], out: MutableSequence[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `field` | `int` | none | The prime `p`. All arithmetic is modulo `p`. | A prime that fits in 64 bits. |
| `n` | `int` | symbols | The length of a word. | 1 to 64. |
| `k` | `int` | symbols | The number of rows. | 1 to `n`. |
| `generator` | `Sequence[int]` | symbols | The generator rows, `k` rows of `n` symbols, in one list. | Each below `p`; `k * n` values. |
| `out` | `MutableSequence[int]` | places | A list that you supply for the counts. | At least `n + 1` places. |

- **Result:** `None`. The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is outside its range, there are too many codewords. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `NumericOverflowError` (also an `ArithmeticError`): the result does not fit in 128 bits. Use smaller inputs.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
generator = [1, 0, 0, 0, 1, 1, 0, 0, 1, 0, 0, 1, 0, 1, 0, 0, 1, 0, 0, 1, 1, 0, 0, 0, 1, 1, 1, 1]
out = [0] * 8
ff.weight_distribution(2, 7, 4, generator, out)
print(out)
```

```text
[1, 0, 0, 7, 7, 0, 0, 1]
```

- **Method:** It makes every codeword from the generator rows and counts its weight.

### `krawtchouk`

- **In plain words:** Computes a number that you need to move between a code and its dual code.

- **Call:** `krawtchouk(q: int, n: int, j: int, x: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `int` | symbols | The number of symbols in the alphabet. | At least 2. |
| `n` | `int` | none | The length. | 0 to 64. |
| `j` | `int` | none | The degree. | 0 to `n`. |
| `x` | `int` | none | The point. | 0 to `n`. |

- **Result:** `int`. A whole number, which can be negative.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is outside its range. Correct the inputs; keep them inside the limits of the Inputs table.
  - `NumericOverflowError` (also an `ArithmeticError`): the result does not fit in 128 bits. Use smaller inputs.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.krawtchouk(2, 7, 2, 3))
```

```text
-3
```

- **Method:** It sums products of binomial numbers with signs.

### `macwilliams`

- **In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

- **Call:** `macwilliams(q: int, n: int, k: int, a: Sequence[int], out: MutableSequence[int]) -> None`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `int` | symbols | The number of symbols in the alphabet. | At least 2. |
| `n` | `int` | symbols | The length. | 0 to 64. |
| `k` | `int` | none | The dimension of the code. | From 1. |
| `a` | `Sequence[int]` | none | The weight counts of the code: `n + 1` values. | A valid count list. |
| `out` | `MutableSequence[int]` | places | A list that you supply for the counts. | At least `n + 1` places. |

- **Result:** `None`. The counts of the dual code, written to `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is outside its range, `a` is not a valid count list. Correct the inputs; keep them inside the limits of the Inputs table.
  - `BufferTooSmallError` (also a `ValueError`): the list `out` has too few places. Pass a longer list.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
out = [0] * 8
ff.macwilliams(2, 7, 4, [1, 0, 0, 7, 7, 0, 0, 1], out)
print(out)
```

```text
[1, 0, 0, 0, 7, 0, 0, 0]
```

- **Method:** It applies the MacWilliams transform with Krawtchouk numbers.

### `sphere_volume`

- **In plain words:** Counts the words that differ from a given word in at most `r` places.

- **Call:** `sphere_volume(q: int, n: int, r: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `int` | symbols | The number of symbols in the alphabet. | At least 2. |
| `n` | `int` | symbols | The length of a word. | From 0. |
| `r` | `int` | symbols | The radius. | 0 to `n`. |

- **Result:** `int`. A whole number.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `q` is below 2, `r` is above `n`. Correct the inputs; keep them inside the limits of the Inputs table.
  - `NumericOverflowError` (also an `ArithmeticError`): the result does not fit in 128 bits. Use smaller inputs.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.sphere_volume(2, 7, 1))
```

```text
8
```

- **Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### `singleton_bound`

- **In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

- **Call:** `singleton_bound(q: int, n: int, d: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `int` | symbols | The number of symbols in the alphabet. | At least 2. |
| `n` | `int` | symbols | The length of a word. | At least 1. |
| `d` | `int` | symbols | The least distance between two codewords. | 1 to `n`. |

- **Result:** `int`. The largest number of codewords, `q^(n - d + 1)`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is outside its range. Correct the inputs; keep them inside the limits of the Inputs table.
  - `NumericOverflowError` (also an `ArithmeticError`): the result does not fit in 128 bits. Use smaller inputs.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.singleton_bound(2, 7, 3))
```

```text
32
```

- **Method:** It computes the power.

### `hamming_bound`

- **In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

- **Call:** `hamming_bound(q: int, n: int, d: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `int` | symbols | The number of symbols in the alphabet. | At least 2. |
| `n` | `int` | symbols | The length of a word. | At least 1. |
| `d` | `int` | symbols | The least distance between two codewords. | 1 to `n`. |

- **Result:** `int`. The largest number of codewords.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is outside its range. Correct the inputs; keep them inside the limits of the Inputs table.
  - `NumericOverflowError` (also an `ArithmeticError`): the result does not fit in 128 bits. Use smaller inputs.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.hamming_bound(2, 7, 3))
```

```text
16
```

- **Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### `gilbert_varshamov_bound`

- **In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

- **Call:** `gilbert_varshamov_bound(q: int, n: int, d: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `int` | symbols | The number of symbols in the alphabet. | At least 2. |
| `n` | `int` | symbols | The length of a word. | At least 1. |
| `d` | `int` | symbols | The least distance between two codewords. | 1 to `n`. |

- **Result:** `int`. A whole number.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is outside its range. Correct the inputs; keep them inside the limits of the Inputs table.
  - `NumericOverflowError` (also an `ArithmeticError`): the result does not fit in 128 bits. Use smaller inputs.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.gilbert_varshamov_bound(2, 7, 3))
```

```text
5
```

- **Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### `plotkin_bound`

- **In plain words:** Tells you the most codewords of a binary code when the distance is large.

- **Call:** `plotkin_bound(n: int, d: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `n` | `int` | symbols | The length of a word. | At least 1. |
| `d` | `int` | symbols | The least distance between two codewords. | 1 to `n`. |

- **Result:** `int`. The largest number of codewords.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is outside its range, or the bound does not hold for these values. Correct the inputs; keep them inside the limits of the Inputs table.
  - `NoValueError` (also an `ArithmeticError`): the Plotkin condition does not hold for `n` and `d`. Use `2d > n`.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.plotkin_bound(8, 5))
```

```text
4
```

- **Method:** It uses the Plotkin formula for `2d > n`.

### `griesmer_length`

- **In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

- **Call:** `griesmer_length(q: int, k: int, d: int) -> int`
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `int` | symbols | The number of symbols in the alphabet. | At least 2. |
| `k` | `int` | symbols | The number of message symbols. | At least 1. |
| `d` | `int` | symbols | The least distance. | At least 1. |

- **Result:** `int`. The least length.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): An input is outside its range. Correct the inputs; keep them inside the limits of the Inputs table.
  - `NumericOverflowError` (also an `ArithmeticError`): the result does not fit in 128 bits. Use smaller inputs.
  - `ValueError`: a whole number does not fit the type of its parameter. See [Number types](#number-types).
- **Example:**

```python
print(ff.griesmer_length(2, 4, 3))
```

```text
7
```

- **Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

### `ntt`

- **In plain words:** Turns a list of numbers into its transform, in place.

- **Call:** `ntt(field: int, data: Sequence[int], root: int, out: MutableSequence[int]) -> int`
- **Inputs:** `field`, the prime `p`; `data`, values below `p` (the length is a power of two that divides `p - 1`); `root`, a primitive root of unity of that order; `out`, a list with room for `len(data)` values.
- **Result:** `int`, a count: the length of the answer, written to the first places of `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a value is not below `field`, the length does not divide `field - 1`, or `root` has the wrong order.
  - `BufferTooSmallError` (also a `ValueError`): `out` or `scratch` is too short.
- **Example:**

```python
out = [0] * 4
length = ff.ntt(17, [1, 2, 3, 4], 4, out)
print(out[:length])
```

```text
[10, 7, 15, 6]
```

- **Method:** It runs the number-theoretic transform: a fast Fourier transform with whole numbers mod `p`.

### `intt`

- **In plain words:** Undoes the forward transform and gives back the original list.

- **Call:** `intt(field: int, data: Sequence[int], root: int, out: MutableSequence[int]) -> int`
- **Inputs:** As for `ntt`: the transformed values and the same `root`.
- **Result:** `int`, a count: the length of the answer, written to the first places of `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a value is not below `field`, the length does not divide `field - 1`, or `root` has the wrong order.
  - `BufferTooSmallError` (also a `ValueError`): `out` or `scratch` is too short.
- **Example:**

```python
out = [0] * 4
length = ff.intt(17, [10, 7, 15, 6], 4, out)
print(out[:length])
```

```text
[1, 2, 3, 4]
```

- **Method:** It runs the transform with the inverse root, then divides by the length.

### `convolve_mod`

- **In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

- **Call:** `convolve_mod(field: int, a: Sequence[int], b: Sequence[int], out: MutableSequence[int], scratch: MutableSequence[int]) -> int`
- **Inputs:** `field`, the prime `p`; `a` and `b`, coefficients with the lowest first; `out` and `scratch`, lists that each hold the next power of two at or above `len(a) + len(b) - 1` values.
- **Result:** `int`, a count: the length of the answer, written to the first places of `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a value is not below `field`, the length does not divide `field - 1`, or `root` has the wrong order.
  - `BufferTooSmallError` (also a `ValueError`): `out` or `scratch` is too short.
- **Example:**

```python
out = [0] * 4
scratch = [0] * 4
length = ff.convolve_mod(17, [1, 2], [3, 4], out, scratch)
print(out[:length])
```

```text
[3, 10, 8]
```

- **Method:** It transforms both lists, multiplies them place by place and transforms back.

### `ntt_root`

- **In plain words:** Finds a number that you can use as the root for a transform of a given length.

- **Call:** `ntt_root(field: int, n: int) -> int`
- **Inputs:** `field`, the prime `p`; `n`, the transform length, a power of two that divides `p - 1`.
- **Result:** `int`, a number below `p` whose order is `n`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `n` is zero, is not a power of two, or does not divide `field - 1`.
- **Example:**

```python
print(ff.ntt_root(17, 4))
```

```text
13
```

- **Method:** It raises the smallest primitive root to the power `(p - 1) / n`.

### `convolve_cyclic_mod`

- **In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

- **Call:** `convolve_cyclic_mod(field: int, a: Sequence[int], b: Sequence[int], out: MutableSequence[int], scratch: MutableSequence[int]) -> int`
- **Inputs:** `field`, the prime `p`; `a` and `b`, lists of the same length `n`, a power of two that divides `p - 1`; `out` and `scratch`, lists that each hold at least `n` values.
- **Result:** `int`, a count: the length `n`, written to the first places of `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): a value is not below `field`, the lengths differ, or the length does not divide `field - 1`.
  - `BufferTooSmallError` (also a `ValueError`): `out` or `scratch` is too short.
- **Example:**

```python
out = [0] * 2
scratch = [0] * 2
length = ff.convolve_cyclic_mod(17, [1, 2], [3, 4], out, scratch)
print(out[:length])
```

```text
[11, 10]
```

- **Method:** It transforms both lists, multiplies them place by place and transforms back.

### `gf2m_add`

- **In plain words:** Adds two symbols of the field GF(2^m).

- **Call:** `gf2m_add(m: int, polynomial: int, a: int, b: int) -> int`
- **Inputs:** `m`, the size of a symbol in bits, from 2 to 16; `polynomial`, the field polynomial as a bit mask (for example 19 for x^4 + x + 1); `a` and `b`, symbols below 2^m.
- **Result:** `int`, the sum of `a` and `b`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is out of range, the polynomial does not fit `m`, or a symbol is not below 2^m.
- **Example:**

```python
print(ff.gf2m_add(4, 19, 7, 9))
```

```text
14
```

- **Method:** The sum is the bitwise exclusive or of the two symbols.

### `gf2m_mul`

- **In plain words:** Multiplies two symbols of the field GF(2^m).

- **Call:** `gf2m_mul(m: int, polynomial: int, a: int, b: int) -> int`
- **Inputs:** `m`, `polynomial`, `a` and `b` as for `gf2m_add`.
- **Result:** `int`, the product of `a` and `b` modulo the field polynomial.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): as for `gf2m_add`.
- **Example:**

```python
print(ff.gf2m_mul(4, 19, 7, 9))
```

```text
10
```

- **Method:** It multiplies the two bit polynomials and reduces the result by the field polynomial.

### `gf2m_pow`

- **In plain words:** Raises a symbol of GF(2^m) to a power.

- **Call:** `gf2m_pow(m: int, polynomial: int, a: int, e: int) -> int`
- **Inputs:** `m`, `polynomial` and `a` as for `gf2m_add`; `e`, a whole number from 0.
- **Result:** `int`, `a` to the power `e`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): as for `gf2m_add`.
  - `ValueError`: `e` is negative or does not fit 64 bits.
- **Example:**

```python
print(ff.gf2m_pow(4, 19, 2, 5))
```

```text
6
```

- **Method:** It squares and multiplies.

### `gf2m_inv`

- **In plain words:** Gives the inverse of a symbol of GF(2^m).

- **Call:** `gf2m_inv(m: int, polynomial: int, a: int) -> int`
- **Inputs:** `m`, `polynomial` and `a` as for `gf2m_add`; `a` is not 0.
- **Result:** `int`, the symbol `x` with `a * x = 1`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): as for `gf2m_add`.
  - `NoInverseError` (also an `ArithmeticError`): `a` is 0.
- **Example:**

```python
print(ff.gf2m_inv(4, 19, 7))
```

```text
6
```

- **Method:** It raises the symbol to the power 2^m - 2.

### `gf2m_fill_tables`

- **In plain words:** Fills the exponent table and the logarithm table of GF(2^m).

- **Call:** `gf2m_fill_tables(m: int, polynomial: int, exp: MutableSequence[int], log: MutableSequence[int]) -> None`
- **Inputs:** `m` and `polynomial` as for `gf2m_add`; `exp` and `log`, lists of 2^m places each.
- **Result:** `None`. The lists hold the tables: `exp[i]` is the primitive element to the power `i`, and `log[a]` is the power that gives `a`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): as for `gf2m_add`, or the polynomial is not primitive.
  - `BufferTooSmallError` (also a `ValueError`): a list is shorter than 2^m.
- **Example:**

```python
exp = [0] * 16
log = [0] * 16
ff.gf2m_fill_tables(4, 19, exp, log)
print(exp[:6], log[:6])
```

```text
[1, 2, 4, 8, 3, 6] [0, 0, 1, 4, 2, 8]
```

- **Method:** It multiplies by x again and again and reduces by the field polynomial.

### `gf2m_mul_tables`

- **In plain words:** Multiplies two symbols of GF(2^m) with the tables.

- **Call:** `gf2m_mul_tables(m: int, polynomial: int, exp: Sequence[int], log: Sequence[int], a: int, b: int) -> int`
- **Inputs:** `m` and `polynomial` as for `gf2m_add`; `exp` and `log`, the tables of `gf2m_fill_tables`; `a` and `b`, two symbols.
- **Result:** `int`, the product of `a` and `b`. It is the same as the result of `gf2m_mul`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): as for `gf2m_add`, or a table is too short.
- **Example:**

```python
exp = [0] * 16
log = [0] * 16
ff.gf2m_fill_tables(4, 19, exp, log)
print(ff.gf2m_mul_tables(4, 19, exp, log, 7, 9))
```

```text
10
```

- **Method:** It adds the two logarithms and looks the sum up in the exponent table.

### `rs2m_generator`

- **In plain words:** Gives the generator polynomial of a Reed-Solomon code over GF(2^m).

- **Call:** `rs2m_generator(m: int, polynomial: int, parity: int, first_root: int, out: MutableSequence[int]) -> int`
- **Inputs:** `m` and `polynomial` as for `gf2m_add`; `parity`, the number of parity symbols (n - k); `first_root`, the first power of the primitive element that is a root; `out`, a list of at least `parity + 1` places.
- **Result:** `int`, a count: the coefficients, lowest power first, are in the first places of `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the field or the code is not valid.
  - `BufferTooSmallError` (also a `ValueError`): `out` is too short.
- **Example:**

```python
out = [0] * 5
count = ff.rs2m_generator(4, 19, 4, 0, out)
print(out[:count])
```

```text
[12, 1, 3, 15, 1]
```

- **Method:** It multiplies the factors (x - root) one by one.

### `rs2m_encode`

- **In plain words:** Encodes a message with a Reed-Solomon code over GF(2^m).

- **Call:** `rs2m_encode(m: int, polynomial: int, n: int, k: int, first_root: int, message: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:** `m` and `polynomial` as for `gf2m_add`; `n`, the length of a word; `k`, the length of a message; `first_root` as for `rs2m_generator`; `message`, `k` symbols; `out`, a list of at least `n` places.
- **Result:** `int`, a count: `n`. The word is in `out`, the `n - k` parity symbols first and then the message.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the field or the code is not valid, or `message` does not have `k` symbols.
  - `BufferTooSmallError` (also a `ValueError`): `out` is too short.
- **Example:**

```python
word = [0] * 15
ff.rs2m_encode(4, 19, 15, 11, 0, list(range(11)), word)
print(word)
```

```text
[4, 13, 15, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
```

- **Method:** It divides the shifted message by the generator polynomial and keeps the remainder as parity.

### `rs2m_syndromes`

- **In plain words:** Computes the syndromes of a word of a Reed-Solomon code over GF(2^m). They are all 0 when the word has no error.

- **Call:** `rs2m_syndromes(m: int, polynomial: int, n: int, k: int, first_root: int, word: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:** `m`, `polynomial`, `n`, `k` and `first_root` as for `rs2m_encode`; `word`, `n` symbols; `out`, a list of at least `n - k` places.
- **Result:** `int`, a count: `n - k`. The syndromes are in `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the field or the code is not valid, or `word` does not have `n` symbols.
  - `BufferTooSmallError` (also a `ValueError`): `out` is too short.
- **Example:**

```python
word = [4, 13, 15, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
word[3] ^= 6
out = [0] * 4
count = ff.rs2m_syndromes(4, 19, 15, 11, 0, word, out)
print(out[:count])
```

```text
[6, 5, 14, 9]
```

- **Method:** It evaluates the word at each root of the generator polynomial.

### `rs2m_decode`

- **In plain words:** Corrects a word of a Reed-Solomon code over GF(2^m), with the positions of known erasures if you have them.

- **Call:** `rs2m_decode(m: int, polynomial: int, n: int, k: int, first_root: int, word: Sequence[int], erasures: Sequence[int], out: MutableSequence[int]) -> int`
- **Inputs:** `m`, `polynomial`, `n`, `k` and `first_root` as for `rs2m_encode`; `word`, `n` symbols; `erasures`, a list of positions below `n` (it can be empty); `out`, a list of at least `n` places.
- **Result:** `int`, the number of corrected symbols. The corrected word is in `out`.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): the field or the code is not valid, or a position is not below `n`.
  - `BufferTooSmallError` (also a `ValueError`): `out` is too short.
  - `DecodingFailureError` (also an `ArithmeticError`): the word has more errors than the code can correct.
- **Example:**

```python
word = [4, 13, 15, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
word[3] ^= 6
out = [0] * 15
print(ff.rs2m_decode(4, 19, 15, 11, 0, word, [], out))
print(out)
```

```text
1
[4, 13, 15, 13, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
```

- **Method:** It finds the error locator from the syndromes and corrects the symbols.

### `rs2m_encode_bytes`

- **In plain words:** Encodes a `bytes` message with a Reed-Solomon code over GF(2^8) and gives `bytes`.

- **Call:** `rs2m_encode_bytes(m: int, polynomial: int, n: int, k: int, first_root: int, message: bytes) -> bytes`
- **Inputs:** `m` is 8; `polynomial`, `n`, `k` and `first_root` as for `rs2m_encode`; `message`, `k` bytes.
- **Result:** `bytes`, the word of `n` bytes, the parity first.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is not 8, or the code is not valid, or `message` does not have `k` bytes.
  - `TypeError`: `message` is not `bytes`.
- **Example:**

```python
print(ff.rs2m_encode_bytes(8, 285, 7, 3, 0, b"abc"))
```

```text
b'D\xaeu\xffabc'
```

- **Method:** It is `rs2m_encode` on symbols that are bytes.

### `rs2m_syndromes_bytes`

- **In plain words:** Computes the syndromes of a `bytes` word of a Reed-Solomon code over GF(2^8).

- **Call:** `rs2m_syndromes_bytes(m: int, polynomial: int, n: int, k: int, first_root: int, word: bytes) -> list[int]`
- **Inputs:** `m` is 8; `polynomial`, `n`, `k` and `first_root` as for `rs2m_encode`; `word`, `n` bytes.
- **Result:** `list[int]`, the `n - k` syndromes.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is not 8, or the code is not valid, or `word` does not have `n` bytes.
  - `TypeError`: `word` is not `bytes`.
- **Example:**

```python
print(ff.rs2m_syndromes_bytes(8, 285, 7, 3, 0, b"D\xaeu\xffabc"))
```

```text
[0, 0, 0, 0]
```

- **Method:** It is `rs2m_syndromes` on symbols that are bytes.

### `rs2m_decode_bytes`

- **In plain words:** Corrects a `bytes` word of a Reed-Solomon code over GF(2^8).

- **Call:** `rs2m_decode_bytes(m: int, polynomial: int, n: int, k: int, first_root: int, word: bytes, erasures: Sequence[int]) -> tuple[bytes, int]`
- **Inputs:** `m` is 8; `polynomial`, `n`, `k` and `first_root` as for `rs2m_encode`; `word`, `n` bytes; `erasures` as for `rs2m_decode`.
- **Result:** `tuple[bytes, int]`: the corrected word of `n` bytes, and the number of corrected symbols.
- **Errors:**
  - `InvalidInputError` (also a `ValueError`): `m` is not 8, or the code is not valid, or a position is not below `n`.
  - `DecodingFailureError` (also an `ArithmeticError`): the word has more errors than the code can correct.
  - `TypeError`: `word` is not `bytes`.
- **Example:**

```python
word = bytearray(b"D\xaeu\xffabc")
word[5] ^= 1
print(ff.rs2m_decode_bytes(8, 285, 7, 3, 0, bytes(word), []))
```

```text
(b'D\xaeu\xffabc', 1)
```

- **Method:** It is `rs2m_decode` on symbols that are bytes.

## Errors

A failed call raises a subclass of `FiniteFieldsCodesError`. Each subclass also has a built-in base class, so `except ValueError` and `except ArithmeticError` work.

| Class | Kind | Also a |
|---|---:|---|
| `InvalidInputError` | 1 | `ValueError` |
| `BufferTooSmallError` | 2 | `ValueError` |
| `NoInverseError` | 3 | `ArithmeticError` |
| `NoValueError` | 4 | `ArithmeticError` |
| `NumericOverflowError` | 5 | `ArithmeticError` |
| `DecodingFailureError` | 6 | `ArithmeticError` |
| `NullPointerError` | 7 | `ValueError` |
| `PanicError` | 8 | `RuntimeError` |
| `UnknownError` | 9 | `RuntimeError` |

An error has these attributes:

- `status`: the full status code.
- `kind` and `kind_name`: the kind of the error.
- `name`: the name of the argument that is wrong.
- `reason`: a short text that says why.
- `position`: the place in a list, counted from 0, or `None`.
- `expected`, `found`, `index`, `expected_value` and `found_value`: extra detail, only when the library sets it.

```python
import pyrmathfinitefieldscodes as ff

try:
    ff.poly_div_rem(5, [1, 2], [0], [0] * 3, [0] * 3)
except ValueError as error:
    print(type(error).__name__, error.kind_name, error.name, error.reason, error.position)
```

```text
InvalidInputError invalid_input b is the zero polynomial 3
```

`LibraryNotFoundError` is an `OSError`. It means that the package cannot find its native part. A normal wheel never raises it. The [Python document](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/python.md) tells more.

## Number types

- The functions accept Python `int` values and lists of `int` values. They do not accept `float` values.
- `Sequence[int]` means any list or tuple of `int`. `MutableSequence[int]` means a list that the function changes.
- An integer that does not fit the type of its parameter raises `ValueError`. It does not wrap around.
- Results are exact. A 128-bit result is one Python `int`.
- A bit pattern is a Python `int`. Bit 0 is the lowest bit.

```python
import pyrmathfinitefieldscodes as ff

try:
    ff.is_prime(2**70)
except ValueError as error:
    print(error)
```

```text
value must fit C type u
```

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/validation-report.json) covers 81 functions of the Rust core.
It has 5675 test cases: 4761 value cases and 914 error cases. It records 0 failed cases.
The largest error is 0. A test compares each value by equality, and there is no tolerance, because every result is an exact integer.
The expected values come from definitions in Python integers, from second methods and from sympy 1.14.0.
These tests show agreement on these cases. They are not a proof for all inputs.

## Release notes

Newest first. The [full change log](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md) has all releases.

### Unreleased

Nothing yet.

### Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Python 0.1.1 (2026-12-11)

- The Python package `pyrmathfinitefieldscodes` is on PyPI.
- It wraps the C library with `ctypes`. It has the same functions as the Rust crate.

## Help

Ask a question or report a fault on the [issues page](https://github.com/ricemath/ricemath-finite-fields-codes/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
