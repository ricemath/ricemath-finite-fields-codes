# pyrmathfinitefieldscodes

This package calculates with finite fields GF(p) and GF(p^m), factors polynomials and handles error-correcting codes.
The codes are Reed-Solomon, BCH, Hamming and Reed-Muller codes, and the package also gives code bounds.
It is for Python users who study or use algebra and coding theory.
All calculations use exact integers and the standard methods, for example Rabin's irreducibility test and Cantor-Zassenhaus factorization.

## Install

```sh
pip install pyrmathfinitefieldscodes
```

The package needs Python 3.11 or later.
One wheel for each platform serves all these CPython versions.
The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux_2_28 and musllinux_1_2)
- macOS x86_64 and arm64 (11.0 or later)
- Windows x64

A wheel has no runtime dependency.

Read the [install guide](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/python-install.md), the [wheel notes](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/python-wheels.md) and the [Python notes](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/python-notes.md).

## Example

This example corrects one wrong bit in a Hamming code word. Then it factors x^2 + 4 over GF(5).

```python
import pyrmathfinitefieldscodes as ff

word = ff.hamming_encode(3, 5)
decoded = ff.hamming_decode(3, word ^ 4)
print(word, decoded.message, decoded.errors)

out = [0] * 2
count = ff.factor(5, [4, 0, 1], out)
for item in out[:count]:
    print(item.coeffs[: item.len], item.multiplicity)

try:
    ff.hamming_encode(7, 1)
except ff.InvalidInputError as error:
    print(error)
```

Output:

```text
45 5 1
(1, 1) 1
(4, 1) 1
invalid_input: r: must be in 2..=6
```

A polynomial is a list of coefficients. The constant term is first.
Some functions write into a list that you supply (`out`, `q`, `r`, `rows`).

## What you can calculate

The [Python document](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/python.md) gives the result type of each function.

- Primes: `is_prime`.
- Polynomial arithmetic over GF(p): `poly_degree`, `poly_add`, `poly_sub`, `poly_mul`, `poly_rem`, `poly_div_rem`, `poly_gcd`, `poly_monic`, `poly_derivative`, `poly_scale`, `poly_eval`.
- Arithmetic modulo a polynomial, as in GF(p^m): `poly_mul_mod`, `poly_pow_mod`.
- Irreducible and primitive polynomials: `is_irreducible`, `order_of_x`, `is_primitive`, `first_irreducible`, `first_primitive`, `count_irreducible`, `count_primitive`.
- Factorization: `squarefree_factorization`, `distinct_degree_factorization`, `equal_degree_factorization`, `factor`.
- Hamming codes: `hamming_encode`, `hamming_syndrome`, `hamming_decode`, `extended_hamming_encode`, `extended_hamming_decode`.
- BCH and cyclic codes: `bch_generator`, `bch_dimension`, `bch_encode`, `bch_syndromes`, `bch_decode`, `qr_generators`, `cyclic_encode`.
- Reed-Solomon codes: `rs_generator`, `rs_encode`, `rs_syndromes`, `rs_decode`, `rs_decode_erasures`.
- Reed-Muller codes: `rm_dimension`, `rm_generator`, `rm_encode`, `rm_decode`, `rm1_decode_ml`, `rm1_decode_soft`.
- Weight distributions: `weight_distribution`, `krawtchouk`, `macwilliams`.
- Code bounds: `sphere_volume`, `singleton_bound`, `hamming_bound`, `gilbert_varshamov_bound`, `plotkin_bound`, `griesmer_length`.

## Errors and number types

The functions accept Python `int` values and lists of `int` values. They do not accept `float` values.
An integer that does not fit the parameter type raises `ValueError`. It does not wrap.
Results are exact. A 128-bit result is one Python `int`.

A failed calculation raises a subclass of `FiniteFieldsCodesError`. Each subclass also has a built-in base class.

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

## Accuracy

The [validation report](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/validation-report.json) covers 69 functions of the Rust core.
It has 3755 fixture rows: 3359 value rows and 396 error rows. It records 0 failed rows.
A test compares each value by equality, so there is no tolerance.
The expected values come from definitions in Python integers, from second methods and from sympy 1.14.0.
These fixtures show agreement on these cases. They are not a proof for all inputs.

## Rust core

The package calls the Rust crate [ricemath-finite-fields-codes](https://crates.io/crates/ricemath-finite-fields-codes).
A wheel holds this code in a compiled extension module.

## Licence

`MIT OR Apache-2.0`
