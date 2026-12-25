# finitefieldscodes, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/finite-fields-codes.svg)](https://pkg.go.dev/ricemath.com/finite-fields-codes)

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. For example, you can encode 4 data bits as 7 bits. If the receiver gets one of the 7 bits wrong, the library finds which bit is wrong and gives back the right 4 bits. Engineers, students and teachers of coding theory use it. So do people who need exact results and not rounded ones. All results are whole numbers, so they are always exact.

The Go package is pure Go. It is a port of the Rust crate `ricemath-finite-fields-codes`. It has the same functions and gives the same results.

## Install

Install the package with `go get ricemath.com/finite-fields-codes@v0.1.2`. You can also build it from a checkout of the repository.

Requirements:

- Go 1.24 or later.
- Any platform that Go supports (Linux, macOS, Windows and others). The package needs no cgo, no C compiler and no other module.

Steps (use `go work`, which keeps your own `go.mod` clean):

```sh
git clone https://github.com/ricemath/ricemath-finite-fields-codes
mkdir my-project && cd my-project
go mod init example.com/my-project
go work init . ../ricemath-finite-fields-codes/go
```

Import line: `import finitefieldscodes "ricemath.com/finite-fields-codes"`

`go get ricemath.com/finite-fields-codes@latest` gives the same package.

## Quick start

This program gets a result. It tests if 0 is a prime number.

```go
package main

import (
	"fmt"

	finitefieldscodes "ricemath.com/finite-fields-codes"
)

func main() {
	fmt.Printf("IsPrime(0) = %t\n", finitefieldscodes.IsPrime(0))
}
```

```text
IsPrime(0) = false
```

This program shows an error. 4 is not a prime number, so `NewFp` gives an error. The program tests the error with `errors.Is` and reads its details with `errors.As`.

```go
package main

import (
	"errors"
	"fmt"

	finitefieldscodes "ricemath.com/finite-fields-codes"
)

func main() {
	_, err := finitefieldscodes.NewFp(4)
	fmt.Println(err)
	fmt.Println(errors.Is(err, finitefieldscodes.ErrInvalidInput))
	var bad *finitefieldscodes.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println(bad.Name)
	}
}
```

```text
invalid input p: must be a prime
true
p
```

## Functions

The index below links to the section of each function. The examples in the sections import the package as `fc`: `import fc "ricemath.com/finite-fields-codes"`. An example that starts with `f, _ := fc.NewFp(7)` ignores the error of the field on purpose, because 7 is a prime. Each example prints the error of the call too, so `<nil>` means that there was no error.

Go has no module for polynomials or for the field types, so the heading of a section shows the group, for example `poly.Add` and `Fp.Add`. The **Call** line shows the real Go name. `poly.Add` is called as `finitefieldscodes.Add`, and `Fp.New` is called as `finitefieldscodes.NewFp`.

Not in this language: Fp::new, ExtField::new, ntt_root

Reason: `ntt_root` is not public in Go; pass a root that you know to `Ntt`.

`Fp::new` and `ExtField::new` are `NewFp` and `NewExtField` in Go. They have the sections `Fp.New` and `ExtField.New`.

| Function | What it does |
|---|---|
| [`Fp.New`](#fpnew) | Makes a number system that wraps around at a prime number. |
| [`Fp.Modulus`](#fpmodulus) | Tells you the prime that the field wraps around at. |
| [`Fp.Reduce`](#fpreduce) | Brings any large whole number into the field. |
| [`Fp.Add`](#fpadd) | Adds two numbers of the field. |
| [`Fp.Sub`](#fpsub) | Subtracts one number of the field from another. |
| [`Fp.Neg`](#fpneg) | Gives the number that you add to the input to get zero. |
| [`Fp.Mul`](#fpmul) | Multiplies two numbers of the field. |
| [`Fp.Pow`](#fppow) | Multiplies a number by itself many times, and keeps the answer in the field. |
| [`Fp.Inv`](#fpinv) | Finds the number that you multiply by the input to get 1. |
| [`Fp.Div`](#fpdiv) | Divides one number of the field by another. |
| [`Fp.Order`](#fporder) | Tells you how many times you must multiply a number by itself to get 1. |
| [`Fp.PrimitiveRoot`](#fpprimitiveroot) | Finds a number whose powers make every non-zero number of the field. |
| [`is_prime`](#is_prime) | Tells you if a number is a prime. |
| [`poly.Degree`](#polydegree) | Tells you the highest power of `x` in a polynomial. |
| [`poly.Add`](#polyadd) | Adds two polynomials. |
| [`poly.Sub`](#polysub) | Subtracts one polynomial from another. |
| [`poly.Scale`](#polyscale) | Multiplies each coefficient of a polynomial by one number. |
| [`poly.Mul`](#polymul) | Multiplies two polynomials. |
| [`poly.DivRem`](#polydivrem) | Divides one polynomial by another and gives the quotient and the remainder. |
| [`poly.Rem`](#polyrem) | Gives the remainder when you divide one polynomial by another. |
| [`poly.Monic`](#polymonic) | Scales a polynomial so that its highest coefficient is 1. |
| [`poly.Gcd`](#polygcd) | Finds the largest polynomial that divides two polynomials. |
| [`poly.Eval`](#polyeval) | Puts a number into a polynomial and gives the result. |
| [`poly.Derivative`](#polyderivative) | Gives the slope polynomial of a polynomial, that is, its formal derivative. |
| [`poly.MulMod`](#polymulmod) | Multiplies two polynomials and keeps only the remainder after division by a third one. |
| [`poly.PowMod`](#polypowmod) | Raises a polynomial to a large power and keeps only the remainder after division by another polynomial. |
| [`ExtField.New`](#extfieldnew) | Makes a larger number system from a small field and a polynomial. |
| [`ExtField.Add`](#extfieldadd) | Adds two elements of an extension field. |
| [`ExtField.Sub`](#extfieldsub) | Subtracts one element of an extension field from another. |
| [`ExtField.Mul`](#extfieldmul) | Multiplies two elements of an extension field. |
| [`ExtField.Inv`](#extfieldinv) | Finds the element that you multiply by the input to get 1. |
| [`ExtField.Pow`](#extfieldpow) | Multiplies an element by itself many times. |
| [`ExtField.Frobenius`](#extfieldfrobenius) | Raises an element to the power `p`. |
| [`ExtField.Trace`](#extfieldtrace) | Gives one number of the small field that sums up an element of the large field. |
| [`ExtField.Norm`](#extfieldnorm) | Gives one number of the small field that is the product of an element and its conjugates. |
| [`ExtField.MinPoly`](#extfieldminpoly) | Finds the smallest polynomial over the small field that has the element as a root. |
| [`ExtField.Order`](#extfieldorder) | Tells you how many times you must multiply an element by itself to get 1. |
| [`is_irreducible`](#is_irreducible) | Tells you if a polynomial can be split into smaller polynomials. |
| [`order_of_x`](#order_of_x) | Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1. |
| [`is_primitive`](#is_primitive) | Tells you if a polynomial is irreducible and if its root makes every non-zero element. |
| [`first_irreducible`](#first_irreducible) | Finds the first irreducible polynomial of a given degree. |
| [`first_primitive`](#first_primitive) | Finds the first primitive polynomial of a given degree. |
| [`count_irreducible`](#count_irreducible) | Counts the irreducible monic polynomials of a given degree over a prime field. |
| [`count_primitive`](#count_primitive) | Counts the primitive polynomials of a given degree over a prime field. |
| [`squarefree_factorization`](#squarefree_factorization) | Splits a polynomial into parts that have no repeated factor. |
| [`distinct_degree_factorization`](#distinct_degree_factorization) | Groups the factors of a polynomial by their degree. |
| [`equal_degree_factorization`](#equal_degree_factorization) | Splits a polynomial whose factors all have the same degree into those factors. |
| [`factor`](#factor) | Splits a polynomial into its irreducible parts, with the number of times each part occurs. |
| [`hamming_encode`](#hamming_encode) | Turns a short message into a longer word with check bits. |
| [`hamming_syndrome`](#hamming_syndrome) | Computes a check number for a received word. |
| [`hamming_decode`](#hamming_decode) | Repairs a received word that has at most one wrong bit, and gives back the message. |
| [`extended_hamming_encode`](#extended_hamming_encode) | Like the Hamming encoder, but it adds one more check bit. |
| [`extended_hamming_decode`](#extended_hamming_decode) | Repairs one wrong bit and reports when two bits are wrong, which it cannot repair. |
| [`bch_generator`](#bch_generator) | Gives the polynomial that all words of a BCH code share. |
| [`bch_dimension`](#bch_dimension) | Tells you how many message bits one word of a BCH code holds. |
| [`bch_encode`](#bch_encode) | Turns a message into a BCH codeword that can survive a few wrong bits. |
| [`bch_syndromes`](#bch_syndromes) | Computes the check values of a received word. |
| [`bch_decode`](#bch_decode) | Repairs a received word that has up to `t` wrong bits, and gives back the message. |
| [`qr_generators`](#qr_generators) | Gives the two generator polynomials of the binary quadratic-residue code for a prime length. |
| [`cyclic_encode`](#cyclic_encode) | Encodes a message with a binary cyclic code that you give by its generator polynomial. |
| [`rs_generator`](#rs_generator) | Gives the polynomial that all words of a Reed-Solomon code share. |
| [`rs_encode`](#rs_encode) | Turns a message into a Reed-Solomon codeword. |
| [`rs_syndromes`](#rs_syndromes) | Computes the check values of a received word. |
| [`rs_decode`](#rs_decode) | Repairs a received word that has up to `(n - k) / 2` wrong symbols. |
| [`rs_decode_erasures`](#rs_decode_erasures) | Repairs a Reed-Solomon word when you also know which places are lost. |
| [`rm_dimension`](#rm_dimension) | Tells you how many message bits one word of a Reed-Muller code holds. |
| [`rm_generator`](#rm_generator) | Gives the rows that make up the code. |
| [`rm_encode`](#rm_encode) | Turns a message into a Reed-Muller codeword. |
| [`rm_decode`](#rm_decode) | Repairs a received word that has some wrong bits, and gives back the message. |
| [`rm1_decode_ml`](#rm1_decode_ml) | Repairs a damaged first-order Reed-Muller word by finding the nearest codeword. |
| [`rm1_decode_soft`](#rm1_decode_soft) | Repairs a first-order Reed-Muller word from soft values. |
| [`sphere_volume`](#sphere_volume) | Counts the words that differ from a given word in at most `r` places. |
| [`singleton_bound`](#singleton_bound) | Tells you the most codewords that a code of a given length and distance can have, by a simple rule. |
| [`hamming_bound`](#hamming_bound) | Tells you the most codewords that a code can have if the spheres around the codewords must not overlap. |
| [`gilbert_varshamov_bound`](#gilbert_varshamov_bound) | Tells you how many codewords a code can surely have. |
| [`plotkin_bound`](#plotkin_bound) | Tells you the most codewords of a binary code when the distance is large. |
| [`griesmer_length`](#griesmer_length) | Tells you the shortest length that a code with `k` message symbols and distance `d` can have. |
| [`weight_distribution`](#weight_distribution) | Counts how many codewords have each number of non-zero symbols. |
| [`krawtchouk`](#krawtchouk) | Computes a number that you need to move between a code and its dual code. |
| [`macwilliams`](#macwilliams) | Gives the weight counts of the dual code when you know the weight counts of the code. |
| [`Ntt`](#ntt) | Turns a list of numbers into its transform, in place. |
| [`Intt`](#intt) | Undoes the forward transform and gives back the original list. |
| [`ConvolveMod`](#convolvemod) | Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists. |
| [`ConvolveCyclicMod`](#convolvecyclicmod) | Multiplies two lists of the same length, where the powers that pass the end wrap round to the start. |

### `Fp.New`

- **In plain words:** Makes a number system that wraps around at a prime number. You need it first, before you do any other field work.

- **Call:** `func NewFp(p uint32) (Fp, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `p` | `uint32` | none (a plain number) | A prime number from 2 to 4294967295 (it must fit in 32 bits) |

- **Result:** Go type `(Fp, error)`. A field value for arithmetic modulo `p`.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `p` is not a prime. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, err := fc.NewFp(7)
fmt.Println(f.Modulus(), err)
```

```text
7 <nil>
```

- **Method:** It tests `p` with a primality test and stores it.

### `Fp.Modulus`

- **In plain words:** Tells you the prime that the field wraps around at. You need it when you must loop over all numbers of the field.

- **Call:** `func (f Fp) Modulus() uint32`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |

- **Result:** Go type `uint32`. The prime `p`.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
f, _ := fc.NewFp(7)
fmt.Println(f.Modulus())
```

```text
7
```

- **Method:** It returns the stored value.

### `Fp.Reduce`

- **In plain words:** Brings any large whole number into the field. The answer is the remainder after you divide by the prime.

- **Call:** `func (f Fp) Reduce(a uint64) uint32`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |
| `a` | `uint64` | none (a plain number) | A whole number from 0 to 2^64 - 1 |

- **Result:** Go type `uint32`. A number from 0 to `p` - 1.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
f, _ := fc.NewFp(7)
fmt.Println(f.Reduce(100))
```

```text
2
```

- **Method:** It takes the remainder of `a` divided by `p`.

### `Fp.Add`

- **In plain words:** Adds two numbers of the field. The answer wraps around at the prime.

- **Call:** `func (f Fp) Add(a, b uint32) uint32`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |
| `a` | `uint32` | none (a plain number) | Each from 0 to `p` - 1 |
| `b` | `uint32` | none (a plain number) | Each from 0 to `p` - 1 |

- **Result:** Go type `uint32`. A number from 0 to `p` - 1.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
f, _ := fc.NewFp(7)
fmt.Println(f.Add(5, 4))
```

```text
2
```

- **Method:** It adds with a wide integer and reduces the sum.

### `Fp.Sub`

- **In plain words:** Subtracts one number of the field from another. The answer wraps around at the prime, so it is never negative.

- **Call:** `func (f Fp) Sub(a, b uint32) uint32`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |
| `a` | `uint32` | none (a plain number) | Each from 0 to `p` - 1 |
| `b` | `uint32` | none (a plain number) | Each from 0 to `p` - 1 |

- **Result:** Go type `uint32`. A number from 0 to `p` - 1.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
f, _ := fc.NewFp(7)
fmt.Println(f.Sub(2, 5))
```

```text
4
```

- **Method:** It adds `p` to `a`, subtracts `b` and reduces the result.

### `Fp.Neg`

- **In plain words:** Gives the number that you add to the input to get zero.

- **Call:** `func (f Fp) Neg(a uint32) uint32`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |
| `a` | `uint32` | none (a plain number) | From 0 to `p` - 1 |

- **Result:** Go type `uint32`. A number from 0 to `p` - 1.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
f, _ := fc.NewFp(7)
fmt.Println(f.Neg(3))
```

```text
4
```

- **Method:** It returns `p` - `a`, or 0 when `a` is 0.

### `Fp.Mul`

- **In plain words:** Multiplies two numbers of the field. The answer wraps around at the prime.

- **Call:** `func (f Fp) Mul(a, b uint32) uint32`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |
| `a` | `uint32` | none (a plain number) | Each from 0 to `p` - 1 |
| `b` | `uint32` | none (a plain number) | Each from 0 to `p` - 1 |

- **Result:** Go type `uint32`. A number from 0 to `p` - 1.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
f, _ := fc.NewFp(7)
fmt.Println(f.Mul(4, 5))
```

```text
6
```

- **Method:** It multiplies with a wide integer and reduces the product.

### `Fp.Pow`

- **In plain words:** Multiplies a number by itself many times, and keeps the answer in the field. You need it for large powers that you cannot do by hand.

- **Call:** `func (f Fp) Pow(a uint32, e uint64) uint32`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |
| `a` | `uint32` | none (a plain number) | From 0 to `p` - 1 |
| `e` | `uint64` | none (a plain number) | The power, a whole number from 0 to 2^64 - 1 |

- **Result:** Go type `uint32`. A number from 0 to `p` - 1. Any number to the power 0 gives 1.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
f, _ := fc.NewFp(7)
fmt.Println(f.Pow(3, 5))
```

```text
5
```

- **Method:** It uses repeated squaring.

### `Fp.Inv`

- **In plain words:** Finds the number that you multiply by the input to get 1. You need it when you want to divide.

- **Call:** `func (f Fp) Inv(a uint32) (uint32, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |
| `a` | `uint32` | none (a plain number) | From 0 to `p` - 1 |

- **Result:** Go type `(uint32, error)`. A number from 1 to `p` - 1.

- **Errors:**

  - `ErrNoInverse` (type `*NoInverseError`): Cause: `a` is 0, because zero has no inverse. Test with `errors.Is(err, fc.ErrNoInverse)`. To correct it: Use a value that is not zero.

- **Example:**

```go
f, _ := fc.NewFp(7)
v, err := f.Inv(3)
fmt.Println(v, err)
```

```text
5 <nil>
```

- **Method:** It uses the extended Euclidean algorithm.

### `Fp.Div`

- **In plain words:** Divides one number of the field by another. The answer is exact and it stays in the field.

- **Call:** `func (f Fp) Div(a, b uint32) (uint32, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |
| `a` | `uint32` | none (a plain number) | Each from 0 to `p` - 1 |
| `b` | `uint32` | none (a plain number) | Each from 0 to `p` - 1 |

- **Result:** Go type `(uint32, error)`. A number from 0 to `p` - 1.

- **Errors:**

  - `ErrNoInverse` (type `*NoInverseError`): Cause: `b` is 0. Test with `errors.Is(err, fc.ErrNoInverse)`. To correct it: Use a value that is not zero.

- **Example:**

```go
f, _ := fc.NewFp(7)
v, err := f.Div(1, 3)
fmt.Println(v, err)
```

```text
5 <nil>
```

- **Method:** It multiplies `a` by the inverse of `b`.

### `Fp.Order`

- **In plain words:** Tells you how many times you must multiply a number by itself to get 1. It helps you to find numbers that make good codes.

- **Call:** `func (f Fp) Order(a uint32) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |
| `a` | `uint32` | none (a plain number) | From 1 to `p` - 1 |

- **Result:** Go type `(uint64, error)`. A whole number from 1 to `p` - 1 that divides `p` - 1.

- **Errors:**

  - `ErrNoInverse` (type `*NoInverseError`): Cause: `a` is 0. Test with `errors.Is(err, fc.ErrNoInverse)`. To correct it: Use a value that is not zero.

- **Example:**

```go
f, _ := fc.NewFp(7)
v, err := f.Order(2)
fmt.Println(v, err)
```

```text
3 <nil>
```

- **Method:** It starts from `p` - 1 and removes each prime factor that it can.

### `Fp.PrimitiveRoot`

- **In plain words:** Finds a number whose powers make every non-zero number of the field. You need it to build codes that use all the field.

- **Call:** `func (f Fp) PrimitiveRoot() uint32`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The prime field value that you call the method on |

- **Result:** Go type `uint32`. The smallest primitive root, a number from 1 to `p` - 1.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
f, _ := fc.NewFp(7)
fmt.Println(f.PrimitiveRoot())
```

```text
3
```

- **Method:** It tests the candidates in order with the prime factors of `p` - 1.

### `is_prime`

- **In plain words:** Tells you if a number is a prime. You need it before you make a field.

- **Call:** `func IsPrime(n uint32) bool`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | `uint32` | none (a plain number) | A whole number from 0 to 4294967295 |

- **Result:** Go type `bool`. True when `n` is a prime, and false if not.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
fmt.Println(fc.IsPrime(97), fc.IsPrime(91))
```

```text
true false
```

- **Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

### `poly.Degree`

- **In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

- **Call:** `func Degree(a []uint32) int`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `a` | `[]uint32` | field elements | A list of coefficients |

- **Result:** Go type `int`. The degree, or nothing for the zero polynomial.

- **Errors:**

  - This function gives no error.

- **Example:**

```go
fmt.Println(fc.Degree([]uint32{1, 2, 3}), fc.Degree([]uint32{0, 0}))
```

```text
2 -1
```

- **Method:** It finds the last coefficient that is not zero.

### `poly.Add`

- **In plain words:** Adds two polynomials.

- **Call:** `func Add(f Fp, a, b, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `b` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the answer, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.Add(f, []uint32{1, 2, 3}, []uint32{6, 5}, out)
fmt.Println(out[:n], err)
```

```text
[0 0 3] <nil>
```

- **Method:** It adds the coefficients one by one.

### `poly.Sub`

- **In plain words:** Subtracts one polynomial from another.

- **Call:** `func Sub(f Fp, a, b, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `b` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the answer, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.Sub(f, []uint32{1, 2, 3}, []uint32{6, 5}, out)
fmt.Println(out[:n], err)
```

```text
[2 4 3] <nil>
```

- **Method:** It subtracts the coefficients one by one.

### `poly.Scale`

- **In plain words:** Multiplies each coefficient of a polynomial by one number.

- **Call:** `func Scale(f Fp, a []uint32, c uint32, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | A list of coefficients below `p` |
| `c` | `uint32` | none (a plain number) | A number below `p` |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the answer, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.Scale(f, []uint32{1, 2, 3}, 4, out)
fmt.Println(out[:n], err)
```

```text
[4 1 5] <nil>
```

- **Method:** It multiplies each coefficient by `c`.

### `poly.Mul`

- **In plain words:** Multiplies two polynomials.

- **Call:** `func Mul(f Fp, a, b, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `b` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the answer, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, the answer has a degree above 64, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrOverflow` (type `*OverflowError`): Cause: see above. Test with `errors.Is(err, fc.ErrOverflow)`. To correct it: Use smaller inputs, so that the exact result fits in the result type.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.Mul(f, []uint32{1, 1}, []uint32{1, 1}, out)
fmt.Println(out[:n], err)
```

```text
[1 2 1] <nil>
```

- **Method:** It uses the school method, with a sum for each power.

### `poly.DivRem`

- **In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

- **Call:** `func DivRem(f Fp, a, b, q, r []uint32) (quotientLen, remainderLen int, err error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | The polynomial to divide |
| `b` | `[]uint32` | field elements | The divisor, not zero |
| `q` | `[]uint32` | list for the result | See the plain words. |
| `r` | `[]uint32` | list for the result | See the plain words. |

- **Result:** Go type `(quotientLen, remainderLen int, err error)`. The lengths of the quotient and of the remainder.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `b` is the zero polynomial, an input is not valid, or an output list is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
q := make([]uint32, fc.MaxLen)
r := make([]uint32, fc.MaxLen)
qn, rn, err := fc.DivRem(f, []uint32{1, 0, 1}, []uint32{1, 1}, q, r)
fmt.Println(q[:qn], r[:rn], err)
```

```text
[6 1] [2] <nil>
```

- **Method:** It uses polynomial long division.

### `poly.Rem`

- **In plain words:** Gives the remainder when you divide one polynomial by another.

- **Call:** `func Rem(f Fp, a, b, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | The polynomial to divide |
| `b` | `[]uint32` | field elements | The divisor, not zero |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the remainder, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `b` is the zero polynomial, an input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.Rem(f, []uint32{1, 0, 1}, []uint32{1, 1}, out)
fmt.Println(out[:n], err)
```

```text
[2] <nil>
```

- **Method:** It does long division and keeps the remainder.

### `poly.Monic`

- **In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

- **Call:** `func Monic(f Fp, a, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | A list of coefficients below `p` |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the answer, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.Monic(f, []uint32{2, 4}, out)
fmt.Println(out[:n], err)
```

```text
[4 1] <nil>
```

- **Method:** It multiplies by the inverse of the highest coefficient.

### `poly.Gcd`

- **In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

- **Call:** `func Gcd(f Fp, a, b, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `b` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the answer (a monic polynomial), written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.Gcd(f, []uint32{6, 0, 1}, []uint32{1, 1}, out)
fmt.Println(out[:n], err)
```

```text
[1 1] <nil>
```

- **Method:** It uses the Euclidean algorithm.

### `poly.Eval`

- **In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

- **Call:** `func Eval(f Fp, a []uint32, x uint32) (uint32, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | A list of coefficients below `p` |
| `x` | `uint32` | none (a plain number) | A number below `p` |

- **Result:** Go type `(uint32, error)`. A number from 0 to `p` - 1.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: An input is not valid. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
v, err := fc.Eval(f, []uint32{1, 2, 3}, 2)
fmt.Println(v, err)
```

```text
3 <nil>
```

- **Method:** It uses Horner's rule.

### `poly.Derivative`

- **In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

- **Call:** `func Derivative(f Fp, a, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | A list of coefficients below `p` |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the answer, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.Derivative(f, []uint32{1, 2, 3}, out)
fmt.Println(out[:n], err)
```

```text
[2 6] <nil>
```

- **Method:** It multiplies each coefficient by its power and lowers the power by 1.

### `poly.MulMod`

- **In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

- **Call:** `func MulMod(f Fp, a, b, m, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `b` | `[]uint32` | field elements | Lists of coefficients below `p` |
| `m` | `[]uint32` | field elements | The modulus polynomial, not zero |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the answer, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `m` is the zero polynomial, an input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.MulMod(f, []uint32{1, 1}, []uint32{1, 1}, []uint32{1, 0, 1}, out)
fmt.Println(out[:n], err)
```

```text
[0 2] <nil>
```

- **Method:** It multiplies and then takes the remainder.

### `poly.PowMod`

- **In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

- **Call:** `func PowMod(f Fp, a []uint32, e uint64, m, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `Fp` | none | The field |
| `a` | `[]uint32` | field elements | A list of coefficients below `p` |
| `e` | `uint64` | none (a plain number) | The power, from 0 to 2^64 - 1 |
| `m` | `[]uint32` | field elements | The modulus polynomial, not zero |
| `out` | `[]uint32` | list for the result | A list to hold the answer |

- **Result:** Go type `(int, error)`. The length of the answer, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `m` is the zero polynomial, an input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, fc.MaxLen)
n, err := fc.PowMod(f, []uint32{1, 1}, 5, []uint32{1, 0, 1}, out)
fmt.Println(out[:n], err)
```

```text
[3 3] <nil>
```

- **Method:** It uses repeated squaring with a remainder at each step.

### `ExtField.New`

- **In plain words:** Makes a larger number system from a small field and a polynomial. You need it when a prime field is too small.

- **Call:** `func NewExtField(field Fp, modulus []uint32) (ExtField, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `modulus` | `[]uint32` | field elements | A monic polynomial (highest coefficient 1) of degree 1 to 32 with coefficients below `p` |

- **Result:** Go type `(ExtField, error)`. An extension field value.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: The modulus is not monic, its degree is outside 1 to 32, a coefficient is not below `p`, or the polynomial is not irreducible. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, err := fc.NewExtField(f, []uint32{1, 1, 0, 1})
fmt.Println(e.Degree(), err)
```

```text
3 <nil>
```

- **Method:** It checks the polynomial and stores it.

### `ExtField.Add`

- **In plain words:** Adds two elements of an extension field.

- **Call:** `func (f ExtField) Add(a, b, out []uint32) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | Elements of the field |
| `b` | `[]uint32` | field elements | Elements of the field |
| `out` | `[]uint32` | list for the result | A list of `m` places |

- **Result:** Go type `error`. The sum, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input has a wrong length or a coefficient that is not below `p`, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
out := make([]uint32, 3)
err := e.Add([]uint32{1, 1, 0}, []uint32{1, 0, 1}, out)
fmt.Println(out, err)
```

```text
[0 1 1] <nil>
```

- **Method:** It adds the coefficients one by one.

### `ExtField.Sub`

- **In plain words:** Subtracts one element of an extension field from another.

- **Call:** `func (f ExtField) Sub(a, b, out []uint32) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | Elements of the field |
| `b` | `[]uint32` | field elements | Elements of the field |
| `out` | `[]uint32` | list for the result | A list of `m` places |

- **Result:** Go type `error`. The difference, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input has a wrong length or a coefficient that is not below `p`, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
out := make([]uint32, 3)
err := e.Sub([]uint32{1, 1, 0}, []uint32{1, 0, 1}, out)
fmt.Println(out, err)
```

```text
[0 1 1] <nil>
```

- **Method:** It subtracts the coefficients one by one.

### `ExtField.Mul`

- **In plain words:** Multiplies two elements of an extension field.

- **Call:** `func (f ExtField) Mul(a, b, out []uint32) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | Elements of the field |
| `b` | `[]uint32` | field elements | Elements of the field |
| `out` | `[]uint32` | list for the result | A list of `m` places |

- **Result:** Go type `error`. The product, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input has a wrong length or a coefficient that is not below `p`, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
out := make([]uint32, 3)
err := e.Mul([]uint32{0, 1, 0}, []uint32{0, 0, 1}, out)
fmt.Println(out, err)
```

```text
[1 1 0] <nil>
```

- **Method:** It multiplies the polynomials and takes the remainder by the modulus.

### `ExtField.Inv`

- **In plain words:** Finds the element that you multiply by the input to get 1. You need it to divide.

- **Call:** `func (f ExtField) Inv(a, out []uint32) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | An element of the field |
| `out` | `[]uint32` | list for the result | A list of `m` places |

- **Result:** Go type `error`. The inverse, written to `out`.

- **Errors:**

  - `ErrNoInverse` (type `*NoInverseError`): Cause: `a` is zero, or an input is not valid. Test with `errors.Is(err, fc.ErrNoInverse)`. To correct it: Use a value that is not zero.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
out := make([]uint32, 3)
err := e.Inv([]uint32{0, 1, 0}, out)
fmt.Println(out, err)
```

```text
[1 0 1] <nil>
```

- **Method:** It uses the extended Euclidean algorithm for polynomials.

### `ExtField.Pow`

- **In plain words:** Multiplies an element by itself many times.

- **Call:** `func (f ExtField) Pow(a []uint32, e uint64, out []uint32) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | An element of the field |
| `e` | `uint64` | none (a plain number) | The power, from 0 to 2^64 - 1 |
| `out` | `[]uint32` | list for the result | A list of `m` places |

- **Result:** Go type `error`. The power, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
out := make([]uint32, 3)
err := e.Pow([]uint32{0, 1, 0}, 5, out)
fmt.Println(out, err)
```

```text
[1 1 1] <nil>
```

- **Method:** It uses repeated squaring.

### `ExtField.Frobenius`

- **In plain words:** Raises an element to the power `p`. This map keeps sums and products, and you need it to study roots of polynomials.

- **Call:** `func (f ExtField) Frobenius(a, out []uint32) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | An element of the field |
| `out` | `[]uint32` | list for the result | A list of `m` places |

- **Result:** Go type `error`. The element to the power `p`, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
out := make([]uint32, 3)
err := e.Frobenius([]uint32{0, 1, 0}, out)
fmt.Println(out, err)
```

```text
[0 0 1] <nil>
```

- **Method:** It uses the power function with the exponent `p`.

### `ExtField.Trace`

- **In plain words:** Gives one number of the small field that sums up an element of the large field.

- **Call:** `func (f ExtField) Trace(a []uint32) (uint32, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | An element of the field |

- **Result:** Go type `(uint32, error)`. A number from 0 to `p` - 1.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: An input is not valid. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
v, err := e.Trace([]uint32{0, 1, 0})
fmt.Println(v, err)
```

```text
0 <nil>
```

- **Method:** It adds the element and its images under the Frobenius map.

### `ExtField.Norm`

- **In plain words:** Gives one number of the small field that is the product of an element and its conjugates.

- **Call:** `func (f ExtField) Norm(a []uint32) (uint32, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | An element of the field |

- **Result:** Go type `(uint32, error)`. A number from 0 to `p` - 1.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: An input is not valid. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
v, err := e.Norm([]uint32{0, 1, 0})
fmt.Println(v, err)
```

```text
1 <nil>
```

- **Method:** It multiplies the element by its images under the Frobenius map.

### `ExtField.MinPoly`

- **In plain words:** Finds the smallest polynomial over the small field that has the element as a root. You need it to build BCH codes.

- **Call:** `func (f ExtField) MinPoly(a, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | An element of the field |
| `out` | `[]uint32` | list for the result | A list that holds the polynomial |

- **Result:** Go type `(int, error)`. The length of the polynomial, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
mp := make([]uint32, 4)
n, err := e.MinPoly([]uint32{0, 1, 0}, mp)
fmt.Println(mp[:n], err)
```

```text
[1 1 0 1] <nil>
```

- **Method:** It multiplies the factors `x` minus each conjugate of the element.

### `ExtField.Order`

- **In plain words:** Tells you how many times you must multiply an element by itself to get 1.

- **Call:** `func (f ExtField) Order(a []uint32) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `f` | `ExtField` | none | The extension field value that you call the method on |
| `a` | `[]uint32` | field elements | A non-zero element of the field |

- **Result:** Go type `(uint64, error)`. A whole number.

- **Errors:**

  - `ErrNoInverse` (type `*NoInverseError`): Cause: `a` is zero, or an input is not valid. Test with `errors.Is(err, fc.ErrNoInverse)`. To correct it: Use a value that is not zero.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
e, _ := fc.NewExtField(f, []uint32{1, 1, 0, 1})
v, err := e.Order([]uint32{0, 1, 0})
fmt.Println(v, err)
```

```text
7 <nil>
```

- **Method:** It starts from the size of the group and removes each prime factor that it can.

### `is_irreducible`

- **In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

- **Call:** `func IsIrreducible(field Fp, f []uint32) (bool, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `f` | `[]uint32` | field elements | A list of coefficients below `p`, with degree from 1 to 64 |

- **Result:** Go type `(bool, error)`. True or false.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: The degree of `f` is below 1, or a coefficient is not below `p`. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
v, err := fc.IsIrreducible(f, []uint32{1, 1, 0, 1})
fmt.Println(v, err)
```

```text
true <nil>
```

- **Method:** It uses the test of Rabin with powers of `x`.

### `order_of_x`

- **In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

- **Call:** `func OrderOfX(field Fp, f []uint32) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `f` | `[]uint32` | field elements | A polynomial with a non-zero constant coefficient |

- **Result:** Go type `(uint64, error)`. A whole number.

- **Errors:**

  - `ErrNoValue` (type `*NoValueError`): Cause: An input is not valid, or `x` has no order modulo `f`. Test with `errors.Is(err, fc.ErrNoValue)`. To correct it: Use inputs for which the result exists.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
v, err := fc.OrderOfX(f, []uint32{1, 1, 0, 1})
fmt.Println(v, err)
```

```text
7 <nil>
```

- **Method:** It finds the order from the prime factors of the size of the group.

### `is_primitive`

- **In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

- **Call:** `func IsPrimitive(field Fp, f []uint32) (bool, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `f` | `[]uint32` | field elements | A list of coefficients below `p`, with degree `m` from 1 to 64 |

- **Result:** Go type `(bool, error)`. True or false.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: An input is not valid. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
v, err := fc.IsPrimitive(f, []uint32{1, 1, 0, 1})
fmt.Println(v, err)
```

```text
true <nil>
```

- **Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### `first_irreducible`

- **In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

- **Call:** `func FirstIrreducible(field Fp, m int, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `m` | `int` | none (a plain number) | The degree, from 1 to 64 |
| `out` | `[]uint32` | list for the result | A list of at least `m` + 1 places |

- **Result:** Go type `(int, error)`. The length of the polynomial, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `m` is outside 1 to 64, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
out := make([]uint32, 4)
n, err := fc.FirstIrreducible(f, 3, out)
fmt.Println(out[:n], err)
```

```text
[1 1 0 1] <nil>
```

- **Method:** It tries monic polynomials in order and tests each one.

### `first_primitive`

- **In plain words:** Finds the first primitive polynomial of a given degree.

- **Call:** `func FirstPrimitive(field Fp, m int, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `m` | `int` | none (a plain number) | The degree, from 1 to 64 |
| `out` | `[]uint32` | list for the result | A list of at least `m` + 1 places |

- **Result:** Go type `(int, error)`. The length of the polynomial, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `m` is outside 1 to 64, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
out := make([]uint32, 4)
n, err := fc.FirstPrimitive(f, 3, out)
fmt.Println(out[:n], err)
```

```text
[1 1 0 1] <nil>
```

- **Method:** It tries monic polynomials in order and tests each one.

### `count_irreducible`

- **In plain words:** Counts the irreducible monic polynomials of a given degree over a prime field.

- **Call:** `func CountIrreducible(field Fp, m int) (*big.Int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `m` | `int` | none (a plain number) | The degree, from 1 to 64 |

- **Result:** Go type `(*big.Int, error)`. The count, as a `*big.Int`.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `m` is outside 1 to 64, or an input is not valid. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
v, err := fc.CountIrreducible(f, 4)
fmt.Println(v, err)
```

```text
3 <nil>
```

- **Method:** It sums the Moebius function times a power of `p` over the divisors of `m`, and divides by `m`.

### `count_primitive`

- **In plain words:** Counts the primitive polynomials of a given degree over a prime field.

- **Call:** `func CountPrimitive(field Fp, m int) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `m` | `int` | none (a plain number) | The degree, from 1 to 64 |

- **Result:** Go type `(uint64, error)`. The count, as a `uint64`.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `m` is outside 1 to 64, or the count is too large for 64 bits. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
v, err := fc.CountPrimitive(f, 4)
fmt.Println(v, err)
```

```text
2 <nil>
```

- **Method:** It divides Euler's totient of `p^m - 1` by `m`.

### `squarefree_factorization`

- **In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

- **Call:** `func SquarefreeFactorization(field Fp, f []uint32, out []Factor) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `f` | `[]uint32` | field elements | A non-zero polynomial |
| `out` | `[]Factor` | list for the result | A list of factor entries |

- **Result:** Go type `(int, error)`. The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.

  - Each `Factor` has `Poly()` (the coefficients, lowest power first), `Len` (how many) and `Multiplicity` (the power, or the common degree of the factors).

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
out := make([]fc.Factor, 8)
n, err := fc.SquarefreeFactorization(f, []uint32{1, 0, 1}, out)
for _, x := range out[:n] {
	fmt.Println(x.Poly(), x.Multiplicity)
}
fmt.Println(err)
```

```text
[1 1] 2
<nil>
```

- **Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

### `distinct_degree_factorization`

- **In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

- **Call:** `func DistinctDegreeFactorization(field Fp, f []uint32, out []Factor) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `f` | `[]uint32` | field elements | A non-zero polynomial without a repeated factor |
| `out` | `[]Factor` | list for the result | A list of factor entries |

- **Result:** Go type `(int, error)`. The number of entries written to `out`.

  - Each `Factor` has `Poly()` (the coefficients, lowest power first), `Len` (how many) and `Multiplicity` (the power, or the common degree of the factors).

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `f` has a repeated factor, an input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
out := make([]fc.Factor, 8)
n, err := fc.DistinctDegreeFactorization(f, []uint32{1, 0, 0, 1}, out)
for _, x := range out[:n] {
	fmt.Println(x.Poly(), x.Multiplicity)
}
fmt.Println(err)
```

```text
[1 1] 1
[1 1 1] 2
<nil>
```

- **Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

### `equal_degree_factorization`

- **In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

- **Call:** `func EqualDegreeFactorization(field Fp, f []uint32, d int, out []Factor) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `f` | `[]uint32` | field elements | A non-constant polynomial without a repeated factor |
| `d` | `int` | none (a plain number) | The degree of each factor, which divides the degree of `f` |
| `out` | `[]Factor` | list for the result | A list of factor entries |

- **Result:** Go type `(int, error)`. The number of factors written to `out`.

  - Each `Factor` has `Poly()` (the coefficients, lowest power first), `Len` (how many) and `Multiplicity` (the power, or the common degree of the factors).

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(3)
out := make([]fc.Factor, 8)
n, err := fc.EqualDegreeFactorization(f, []uint32{2, 0, 1}, 1, out)
for _, x := range out[:n] {
	fmt.Println(x.Poly(), x.Multiplicity)
}
fmt.Println(err)
```

```text
[1 1] 1
[2 1] 1
<nil>
```

- **Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

### `factor`

- **In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

- **Call:** `func NewFactor(field Fp, f []uint32, out []Factor) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `f` | `[]uint32` | field elements | A non-zero polynomial of degree at most 64 |
| `out` | `[]Factor` | list for the result | A list of factor entries |

- **Result:** Go type `(int, error)`. The number of entries written to `out`.

  - Each `Factor` has `Poly()` (the coefficients, lowest power first), `Len` (how many) and `Multiplicity` (the power, or the common degree of the factors).

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
out := make([]fc.Factor, 8)
n, err := fc.NewFactor(f, []uint32{1, 0, 0, 1}, out)
for _, x := range out[:n] {
	fmt.Println(x.Poly(), x.Multiplicity)
}
fmt.Println(err)
```

```text
[1 1] 1
[1 1 1] 1
<nil>
```

- **Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

### `hamming_encode`

- **In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

- **Call:** `func HammingEncode(r uint32, message uint64) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `uint32` | none (a plain number) | The number of check bits, from 2 to 6 |
| `message` | `uint64` | none (a plain number) | A number with `2^r - r - 1` bits |

- **Result:** Go type `(uint64, error)`. A codeword of `2^r - 1` bits.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `r` is outside 2 to 6, or `message` has too many bits. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, err := fc.HammingEncode(3, 5)
fmt.Println(w, err)
```

```text
45 <nil>
```

- **Method:** It places the data bits and sets each check bit to the parity of its group.

### `hamming_syndrome`

- **In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

- **Call:** `func HammingSyndrome(r uint32, word uint64) (uint32, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `uint32` | none (a plain number) | From 2 to 6 |
| `word` | `uint64` | none (a plain number) | A number with `2^r - 1` bits |

- **Result:** Go type `(uint32, error)`. A number from 0 to `2^r - 1`.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `r` is outside 2 to 6, or `word` has too many bits. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, _ := fc.HammingEncode(3, 5)
s, err := fc.HammingSyndrome(3, w^4)
fmt.Println(s, err)
```

```text
3 <nil>
```

- **Method:** It adds, with exclusive or, the positions of all bits that are set.

### `hamming_decode`

- **In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

- **Call:** `func HammingDecode(r uint32, word uint64) (BinaryDecoded, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `uint32` | none (a plain number) | From 2 to 6 |
| `word` | `uint64` | none (a plain number) | A number with `2^r - 1` bits |

- **Result:** Go type `(BinaryDecoded, error)`. The message, the repaired codeword and the number of repaired bits.

  - `Codeword`: the corrected codeword, as bits in a `uint64`.
  - `Message`: the message in that codeword, as bits in a `uint64`.
  - `Errors`: the number of bits that were wrong, a `uint32`.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `r` is outside 2 to 6, or `word` has too many bits. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, _ := fc.HammingEncode(3, 5)
d, err := fc.HammingDecode(3, w^4)
fmt.Printf("%+v %v\n", d, err)
```

```text
{Codeword:45 Message:5 Errors:1} <nil>
```

- **Method:** It computes the syndrome and flips the bit that it points to.

### `extended_hamming_encode`

- **In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

- **Call:** `func ExtendedHammingEncode(r uint32, message uint64) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `uint32` | none (a plain number) | From 2 to 6 |
| `message` | `uint64` | none (a plain number) | A number with `2^r - r - 1` bits |

- **Result:** Go type `(uint64, error)`. A codeword of `2^r` bits.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `r` is outside 2 to 6, or `message` has too many bits. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, err := fc.ExtendedHammingEncode(3, 5)
fmt.Println(w, err)
```

```text
45 <nil>
```

- **Method:** It encodes with Hamming and adds an overall parity bit.

### `extended_hamming_decode`

- **In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

- **Call:** `func ExtendedHammingDecode(r uint32, word uint64) (BinaryDecoded, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `uint32` | none (a plain number) | From 2 to 6 |
| `word` | `uint64` | none (a plain number) | A number with `2^r` bits |

- **Result:** Go type `(BinaryDecoded, error)`. The message, the repaired codeword and the number of repaired bits.

  - `Codeword`: the corrected codeword, as bits in a `uint64`.
  - `Message`: the message in that codeword, as bits in a `uint64`.
  - `Errors`: the number of bits that were wrong, a `uint32`.

- **Errors:**

  - `ErrDecodingFailure` (type `*DecodingFailureError`): Cause: `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure). Test with `errors.Is(err, fc.ErrDecodingFailure)`. To correct it: The word has more damage than the code can repair. Read or send the word again.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, _ := fc.ExtendedHammingEncode(3, 5)
d, err := fc.ExtendedHammingDecode(3, w^4)
fmt.Printf("%+v %v\n", d, err)
```

```text
{Codeword:45 Message:5 Errors:1} <nil>
```

- **Method:** It compares the syndrome with the overall parity.

### `bch_generator`

- **In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

- **Call:** `func BchGenerator(m, prim, t uint32) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `uint32` | none (a plain number) | From 2 to 6 |
| `prim` | `uint32` | none (a plain number) | A primitive polynomial of degree `m`, written as bits |
| `t` | `uint32` | none (a plain number) | The number of bit errors to repair |

- **Result:** Go type `(uint64, error)`. The generator polynomial, written as bits.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
g, err := fc.BchGenerator(3, 11, 1)
fmt.Println(g, err)
```

```text
11 <nil>
```

- **Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### `bch_dimension`

- **In plain words:** Tells you how many message bits one word of a BCH code holds.

- **Call:** `func BchDimension(m, prim, t uint32) (uint32, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `uint32` | none (a plain number) | From 2 to 6 |
| `prim` | `uint32` | none (a plain number) | A primitive polynomial of degree `m` |
| `t` | `uint32` | none (a plain number) | The number of errors to repair |

- **Result:** Go type `(uint32, error)`. The number of message bits, `n` minus the degree of the generator.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: The code is not valid, as for the generator. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
k, err := fc.BchDimension(3, 11, 1)
fmt.Println(k, err)
```

```text
4 <nil>
```

- **Method:** It subtracts the generator degree from `n`.

### `bch_encode`

- **In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

- **Call:** `func BchEncode(m, prim, t uint32, message uint64) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `uint32` | none (a plain number) | From 2 to 6 |
| `prim` | `uint32` | none (a plain number) | See the plain words. |
| `t` | `uint32` | none (a plain number) | See the plain words. |
| `message` | `uint64` | none (a plain number) | A number below `2^k`, where `k` is the dimension |

- **Result:** Go type `(uint64, error)`. A codeword of `n` bits.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: The code is not valid, or the message is too large. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, err := fc.BchEncode(3, 11, 1, 5)
fmt.Println(w, err)
```

```text
44 <nil>
```

- **Method:** It shifts the message, divides by the generator and appends the remainder.

### `bch_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

- **Call:** `func BchSyndromes(m, prim, t uint32, word uint64, out []uint32) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `uint32` | none (a plain number) | From 2 to 6 |
| `prim` | `uint32` | none (a plain number) | See the plain words. |
| `t` | `uint32` | none (a plain number) | See the plain words. |
| `word` | `uint64` | none (a plain number) | A number below `2^n` |
| `out` | `[]uint32` | list for the result | A list for `2t` values |

- **Result:** Go type `error`. The values, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: The code is not valid, the word is too large, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, _ := fc.BchEncode(3, 11, 1, 5)
out := make([]uint32, 2)
err := fc.BchSyndromes(3, 11, 1, w^2, out)
fmt.Println(out, err)
```

```text
[2 4] <nil>
```

- **Method:** It puts the powers of the root into the word polynomial.

### `bch_decode`

- **In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

- **Call:** `func BchDecode(m, prim, t uint32, word uint64) (BinaryDecoded, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `uint32` | none (a plain number) | From 2 to 6 |
| `prim` | `uint32` | none (a plain number) | See the plain words. |
| `t` | `uint32` | none (a plain number) | See the plain words. |
| `word` | `uint64` | none (a plain number) | A number below `2^n` |

- **Result:** Go type `(BinaryDecoded, error)`. The message, the repaired codeword and the number of repaired bits.

  - `Codeword`: the corrected codeword, as bits in a `uint64`.
  - `Message`: the message in that codeword, as bits in a `uint64`.
  - `Errors`: the number of bits that were wrong, a `uint32`.

- **Errors:**

  - `ErrDecodingFailure` (type `*DecodingFailureError`): Cause: The code is not valid, the word is too large, or there are more than `t` wrong bits. Test with `errors.Is(err, fc.ErrDecodingFailure)`. To correct it: The word has more damage than the code can repair. Read or send the word again.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, _ := fc.BchEncode(3, 11, 1, 5)
d, err := fc.BchDecode(3, 11, 1, w^2)
fmt.Printf("%+v %v\n", d, err)
```

```text
{Codeword:44 Message:5 Errors:1} <nil>
```

- **Method:** It finds the error positions from the syndromes and flips those bits.

### `qr_generators`

- **In plain words:** Gives the two generator polynomials of the binary quadratic-residue code for a prime length.

- **Call:** `func QrGenerators(n uint32) (first, second uint64, err error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | `uint32` | none (a plain number) | A prime from 7 to 63 that leaves 1 or 7 when you divide it by 8 |

- **Result:** Go type `(first, second uint64, err error)`. Two `uint64` numbers: the two generator polynomials of degree `(n-1)/2`, written as bits, the smaller first.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `n` is not valid, or the two generators do not exist. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
a, b, err := fc.QrGenerators(7)
fmt.Println(a, b, err)
```

```text
11 13 <nil>
```

- **Method:** It takes the greatest common divisor of `x^n + 1` and the polynomials of the residues and of the non-residues.

### `cyclic_encode`

- **In plain words:** Encodes a message with a binary cyclic code that you give by its generator polynomial.

- **Call:** `func CyclicEncode(n uint32, g, message uint64) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | `uint32` | none (a plain number) | The length, from 2 to 63 |
| `g` | `uint64` | none (a plain number) | The generator polynomial, written as bits |
| `message` | `uint64` | none (a plain number) | A number below `2^k`, where `k` is `n` minus the degree of `g` |

- **Result:** Go type `(uint64, error)`. The codeword as a `uint64`.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `n` is outside its range, `g` is not valid, or the message is too large. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
a, _, _ := fc.QrGenerators(7)
w, err := fc.CyclicEncode(7, a, 5)
fmt.Println(w, err)
```

```text
44 <nil>
```

- **Method:** It shifts the message up by the degree of `g` and adds the remainder after division by `g`.

### `rs_generator`

- **In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

- **Call:** `func RsGenerator(field Fp, n, k int, alpha uint32, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `n` | `int` | none (a plain number) | The length, from 2 to 64 |
| `k` | `int` | none (a plain number) | The number of message symbols, from 1 to `n` - 1 |
| `alpha` | `uint32` | none (a plain number) | A number of order `n` |
| `out` | `[]uint32` | list for the result | A list of `n - k + 1` places |

- **Result:** Go type `(int, error)`. The generator polynomial, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, 3)
n, err := fc.RsGenerator(f, 6, 4, 3, out)
fmt.Println(out[:n], err)
```

```text
[6 2 1] <nil>
```

- **Method:** It multiplies the factors `x` minus a power of `alpha`.

### `rs_encode`

- **In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

- **Call:** `func RsEncode(field Fp, n, k int, alpha uint32, message, out []uint32) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `n` | `int` | none (a plain number) | See the plain words. |
| `k` | `int` | none (a plain number) | Symbols below `p` |
| `alpha` | `uint32` | none (a plain number) | See the plain words. |
| `message` | `[]uint32` | field elements | Symbols below `p` |
| `out` | `[]uint32` | list for the result | A list of `n` places |

- **Result:** Go type `error`. The codeword, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: The code is not valid, a symbol is not below `p`, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
out := make([]uint32, 6)
err := fc.RsEncode(f, 6, 4, 3, []uint32{1, 2, 3, 4}, out)
fmt.Println(out, err)
```

```text
[1 3 1 2 3 4] <nil>
```

- **Method:** It divides the shifted message by the generator and subtracts the remainder.

### `rs_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

- **Call:** `func RsSyndromes(field Fp, n, k int, alpha uint32, word, out []uint32) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `n` | `int` | none (a plain number) | Symbols below `p` |
| `k` | `int` | none (a plain number) | See the plain words. |
| `alpha` | `uint32` | none (a plain number) | See the plain words. |
| `word` | `[]uint32` | field elements | Symbols below `p` |
| `out` | `[]uint32` | list for the result | A list of `n - k` places |

- **Result:** Go type `error`. The values, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: The code is not valid, the word has a wrong length or symbol, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
word := make([]uint32, 6)
_ = fc.RsEncode(f, 6, 4, 3, []uint32{1, 2, 3, 4}, word)
word[2] = f.Add(word[2], 1)
out := make([]uint32, 2)
err := fc.RsSyndromes(f, 6, 4, 3, word, out)
fmt.Println(out, err)
```

```text
[2 4] <nil>
```

- **Method:** It puts the powers of `alpha` into the word polynomial.

### `rs_decode`

- **In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

- **Call:** `func RsDecode(field Fp, n, k int, alpha uint32, word, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `n` | `int` | none (a plain number) | Symbols below `p` |
| `k` | `int` | none (a plain number) | See the plain words. |
| `alpha` | `uint32` | none (a plain number) | See the plain words. |
| `word` | `[]uint32` | field elements | Symbols below `p` |
| `out` | `[]uint32` | list for the result | A list of `n` places |

- **Result:** Go type `(int, error)`. The number of repaired symbols. The repaired word is in `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure). Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrDecodingFailure` (type `*DecodingFailureError`): Cause: see above. Test with `errors.Is(err, fc.ErrDecodingFailure)`. To correct it: The word has more damage than the code can repair. Read or send the word again.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
word := make([]uint32, 6)
_ = fc.RsEncode(f, 6, 4, 3, []uint32{1, 2, 3, 4}, word)
word[2] = f.Add(word[2], 1)
out := make([]uint32, 6)
n, err := fc.RsDecode(f, 6, 4, 3, word, out)
fmt.Println(out, n, err)
```

```text
[1 3 1 2 3 4] 1 <nil>
```

- **Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

### `rs_decode_erasures`

- **In plain words:** Repairs a Reed-Solomon word when you also know which places are lost. A lost place is easier to repair than an unknown error, so the code repairs more damage.

- **Call:** `func RsDecodeErasures(field Fp, n, k int, alpha uint32, word []uint32, erasures []int, out []uint32) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `n` | `int` | none (a plain number) | Symbols below `p` |
| `k` | `int` | none (a plain number) | See the plain words. |
| `alpha` | `uint32` | none (a plain number) | See the plain words. |
| `word` | `[]uint32` | field elements | Symbols below `p` |
| `erasures` | `[]int` | positions | The places that are lost |
| `out` | `[]uint32` | list for the result | A list of `n` places |

- **Result:** Go type `(int, error)`. The number of symbols that the decoder changed. The corrected codeword is in `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is not valid, a place in `erasures` is repeated or out of range, there are too many erasures, `out` is too short, or there is too much damage (a decoding failure). Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrDecodingFailure` (type `*DecodingFailureError`): Cause: see above. Test with `errors.Is(err, fc.ErrDecodingFailure)`. To correct it: The word has more damage than the code can repair. Read or send the word again.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(7)
word := make([]uint32, 6)
_ = fc.RsEncode(f, 6, 4, 3, []uint32{1, 2, 3, 4}, word)
word[1], word[2] = 0, f.Add(word[2], 1)
out := make([]uint32, 6)
n, err := fc.RsDecodeErasures(f, 6, 4, 3, word, []int{1}, out)
fmt.Println(out, n, err)
```

```text
[0 0 0 0 0 0] 0 no codeword within the correction radius
```

- **Method:** Berlekamp-Massey with a locator that starts from the erasures, then a Chien search and the Forney formula.

### `rm_dimension`

- **In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

- **Call:** `func RmDimension(r, m uint32) (uint32, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `uint32` | none (a plain number) | From 0 to `m` |
| `m` | `uint32` | none (a plain number) | From 1 to 6 |

- **Result:** Go type `(uint32, error)`. The number of message bits.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `m` is outside 1 to 6, or `r` is above `m`. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
k, err := fc.RmDimension(1, 3)
fmt.Println(k, err)
```

```text
4 <nil>
```

- **Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### `rm_generator`

- **In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

- **Call:** `func RmGenerator(r, m uint32, rows []uint64) (int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `uint32` | none (a plain number) | See the plain words. |
| `m` | `uint32` | none (a plain number) | See the plain words. |
| `rows` | `[]uint64` | list for the result | A list of places for the rows |

- **Result:** Go type `(int, error)`. The number of rows, written to `rows`. Each row is a number of `2^m` bits.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: `r` or `m` is outside its range, or `rows` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
rows := make([]uint64, 4)
n, err := fc.RmGenerator(1, 3, rows)
fmt.Println(rows[:n], err)
```

```text
[255 170 204 240] <nil>
```

- **Method:** It makes one row for each product of at most `r` variables.

### `rm_encode`

- **In plain words:** Turns a message into a Reed-Muller codeword.

- **Call:** `func RmEncode(r, m uint32, message uint64) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `uint32` | none (a plain number) | See the plain words. |
| `m` | `uint32` | none (a plain number) | See the plain words. |
| `message` | `uint64` | none (a plain number) | A number below `2^k` |

- **Result:** Go type `(uint64, error)`. A codeword of `2^m` bits.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `r` or `m` is outside its range, or the message is too large. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, err := fc.RmEncode(1, 3, 5)
fmt.Println(w, err)
```

```text
51 <nil>
```

- **Method:** It adds the rows of the generator that the message bits select.

### `rm_decode`

- **In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

- **Call:** `func RmDecode(r, m uint32, word uint64) (BinaryDecoded, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `r` | `uint32` | none (a plain number) | See the plain words. |
| `m` | `uint32` | none (a plain number) | See the plain words. |
| `word` | `uint64` | none (a plain number) | A number below `2^(2^m)` |

- **Result:** Go type `(BinaryDecoded, error)`. The message, the repaired codeword and the number of repaired bits.

  - `Codeword`: the corrected codeword, as bits in a `uint64`.
  - `Message`: the message in that codeword, as bits in a `uint64`.
  - `Errors`: the number of bits that were wrong, a `uint32`.

- **Errors:**

  - `ErrDecodingFailure` (type `*DecodingFailureError`): Cause: `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure). Test with `errors.Is(err, fc.ErrDecodingFailure)`. To correct it: The word has more damage than the code can repair. Read or send the word again.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, _ := fc.RmEncode(1, 3, 5)
d, err := fc.RmDecode(1, 3, w^1)
fmt.Printf("%+v %v\n", d, err)
```

```text
{Codeword:51 Message:5 Errors:1} <nil>
```

- **Method:** It uses majority votes, one level after the other.

### `rm1_decode_ml`

- **In plain words:** Repairs a damaged first-order Reed-Muller word by finding the nearest codeword. It is the best decoder for this code.

- **Call:** `func Rm1DecodeMl(m uint32, word uint64) (BinaryDecoded, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `uint32` | none (a plain number) | From 1 to 6 |
| `word` | `uint64` | none (a plain number) | A number with `2^m` bits |

- **Result:** Go type `(BinaryDecoded, error)`. A `BinaryDecoded` value: the nearest codeword, its message and the number of wrong bits.

  - `Codeword`: the corrected codeword, as bits in a `uint64`.
  - `Message`: the message in that codeword, as bits in a `uint64`.
  - `Errors`: the number of bits that were wrong, a `uint32`.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `m` is outside its range, or `word` has too many bits. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
w, _ := fc.RmEncode(1, 3, 5)
d, err := fc.Rm1DecodeMl(3, w^1)
fmt.Printf("%+v %v\n", d, err)
```

```text
{Codeword:51 Message:5 Errors:1} <nil>
```

- **Method:** It turns the bits into soft values and calls the soft decoder.

### `rm1_decode_soft`

- **In plain words:** Repairs a first-order Reed-Muller word from soft values. A soft value is a signed number for each bit: its sign is the guess for the bit, and its size tells how sure the guess is.

- **Call:** `func Rm1DecodeSoft(m uint32, soft []int32) (BinaryDecoded, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `m` | `uint32` | none (a plain number) | From 1 to 6 |
| `soft` | `[]int32` | reliability | A list of `2^m` signed numbers, each from -1048576 to 1048576 |

- **Result:** Go type `(BinaryDecoded, error)`. A `BinaryDecoded` value: the best codeword, its message and the number of bits that differ from the signs of `soft`.

  - `Codeword`: the corrected codeword, as bits in a `uint64`.
  - `Message`: the message in that codeword, as bits in a `uint64`.
  - `Errors`: the number of bits that were wrong, a `uint32`.

- **Errors:**

  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: `m` is outside its range, `soft` has the wrong length, or a value is too large. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
d, err := fc.Rm1DecodeSoft(3, []int32{7, -5, 6, -4, 5, 6, -3, 4})
fmt.Printf("%+v %v\n", d, err)
```

```text
{Codeword:90 Message:10 Errors:1} <nil>
```

- **Method:** It finds the codeword with the largest sum of `soft[j]` times (-1) to the power of the codeword bit.

### `sphere_volume`

- **In plain words:** Counts the words that differ from a given word in at most `r` places.

- **Call:** `func SphereVolume(q, n, r uint32) (*big.Int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `q` | `uint32` | none (a plain number) | At least 2 |
| `n` | `uint32` | none (a plain number) | A length from 0 |
| `r` | `uint32` | none (a plain number) | From 0 to `n` |

- **Result:** Go type `(*big.Int, error)`. A whole number.

- **Errors:**

  - `ErrOverflow` (type `*OverflowError`): Cause: `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number. Test with `errors.Is(err, fc.ErrOverflow)`. To correct it: Use smaller inputs, so that the exact result fits in the result type.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
v, err := fc.SphereVolume(2, 7, 1)
fmt.Println(v, err)
```

```text
8 <nil>
```

- **Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### `singleton_bound`

- **In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

- **Call:** `func SingletonBound(q, n, d uint32) (*big.Int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `q` | `uint32` | none (a plain number) | At least 2 |
| `n` | `uint32` | none (a plain number) | At least 1 |
| `d` | `uint32` | none (a plain number) | From 1 to `n` |

- **Result:** Go type `(*big.Int, error)`. The largest number of codewords, `q^(n - d + 1)`.

- **Errors:**

  - `ErrOverflow` (type `*OverflowError`): Cause: An input is outside its range, or the result is too large. Test with `errors.Is(err, fc.ErrOverflow)`. To correct it: Use smaller inputs, so that the exact result fits in the result type.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
v, err := fc.SingletonBound(2, 7, 3)
fmt.Println(v, err)
```

```text
32 <nil>
```

- **Method:** It computes the power.

### `hamming_bound`

- **In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

- **Call:** `func HammingBound(q, n, d uint32) (*big.Int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `q` | `uint32` | none (a plain number) | At least 2 |
| `n` | `uint32` | none (a plain number) | At least 1 |
| `d` | `uint32` | none (a plain number) | From 1 to `n` |

- **Result:** Go type `(*big.Int, error)`. The largest number of codewords.

- **Errors:**

  - `ErrOverflow` (type `*OverflowError`): Cause: An input is outside its range, or the result is too large. Test with `errors.Is(err, fc.ErrOverflow)`. To correct it: Use smaller inputs, so that the exact result fits in the result type.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
v, err := fc.HammingBound(2, 7, 3)
fmt.Println(v, err)
```

```text
16 <nil>
```

- **Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### `gilbert_varshamov_bound`

- **In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

- **Call:** `func GilbertVarshamovBound(q, n, d uint32) (*big.Int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `q` | `uint32` | none (a plain number) | At least 2 |
| `n` | `uint32` | none (a plain number) | At least 1 |
| `d` | `uint32` | none (a plain number) | From 1 to `n` |

- **Result:** Go type `(*big.Int, error)`. A whole number.

- **Errors:**

  - `ErrOverflow` (type `*OverflowError`): Cause: An input is outside its range, or the result is too large. Test with `errors.Is(err, fc.ErrOverflow)`. To correct it: Use smaller inputs, so that the exact result fits in the result type.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
v, err := fc.GilbertVarshamovBound(2, 7, 3)
fmt.Println(v, err)
```

```text
5 <nil>
```

- **Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### `plotkin_bound`

- **In plain words:** Tells you the most codewords of a binary code when the distance is large.

- **Call:** `func PlotkinBound(n, d uint32) (*big.Int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `n` | `uint32` | none (a plain number) | At least 1 |
| `d` | `uint32` | none (a plain number) | From 1 to `n` |

- **Result:** Go type `(*big.Int, error)`. The largest number of codewords.

- **Errors:**

  - `ErrNoValue` (type `*NoValueError`): Cause: An input is outside its range, or the bound does not hold for these values. Test with `errors.Is(err, fc.ErrNoValue)`. To correct it: Use inputs for which the result exists.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
v, err := fc.PlotkinBound(7, 4)
fmt.Println(v, err)
```

```text
8 <nil>
```

- **Method:** It uses the Plotkin formula for `2d > n`.

### `griesmer_length`

- **In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

- **Call:** `func GriesmerLength(q, k uint32, d uint64) (uint64, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `q` | `uint32` | none (a plain number) | At least 2 |
| `k` | `uint32` | none (a plain number) | At least 1 |
| `d` | `uint64` | none (a plain number) | At least 1 |

- **Result:** Go type `(uint64, error)`. The least length.

- **Errors:**

  - `ErrOverflow` (type `*OverflowError`): Cause: An input is outside its range, or the result is too large. Test with `errors.Is(err, fc.ErrOverflow)`. To correct it: Use smaller inputs, so that the exact result fits in the result type.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
v, err := fc.GriesmerLength(2, 4, 3)
fmt.Println(v, err)
```

```text
7 <nil>
```

- **Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

### `weight_distribution`

- **In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

- **Call:** `func WeightDistribution(field Fp, n, k int, generator []uint32, out []uint64) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `field` | `Fp` | none | The field |
| `n` | `int` | none (a plain number) | From 1 to 64 |
| `k` | `int` | none (a plain number) | Times `n` symbols below `p` |
| `generator` | `[]uint32` | field elements | Times `n` symbols below `p` |
| `out` | `[]uint64` | list for the result | A list of `n + 1` places |

- **Result:** Go type `error`. The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is outside its range, there are too many codewords, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrOverflow` (type `*OverflowError`): Cause: see above. Test with `errors.Is(err, fc.ErrOverflow)`. To correct it: Use smaller inputs, so that the exact result fits in the result type.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
f, _ := fc.NewFp(2)
out := make([]uint64, 8)
gen := []uint32{1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1, 0, 0, 0, 0, 1, 1, 0, 1}
err := fc.WeightDistribution(f, 7, 4, gen, out)
fmt.Println(out, err)
```

```text
[1 0 0 7 7 0 0 1] <nil>
```

- **Method:** It makes every codeword from the generator rows and counts its weight.

### `krawtchouk`

- **In plain words:** Computes a number that you need to move between a code and its dual code.

- **Call:** `func Krawtchouk(q, n, j, x uint32) (*big.Int, error)`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `q` | `uint32` | none (a plain number) | At least 2 |
| `n` | `uint32` | none (a plain number) | From 0 to 64 |
| `j` | `uint32` | none (a plain number) | From 0 to `n` |
| `x` | `uint32` | none (a plain number) | From 0 to `n` |

- **Result:** Go type `(*big.Int, error)`. A whole number, which can be negative.

- **Errors:**

  - `ErrOverflow` (type `*OverflowError`): Cause: An input is outside its range, or the result is too large. Test with `errors.Is(err, fc.ErrOverflow)`. To correct it: Use smaller inputs, so that the exact result fits in the result type.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
v, err := fc.Krawtchouk(2, 7, 2, 3)
fmt.Println(v, err)
```

```text
-3 <nil>
```

- **Method:** It sums products of binomial numbers with signs.

### `macwilliams`

- **In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

- **Call:** `func Macwilliams(q uint32, n int, k uint32, a, out []uint64) error`

- **Inputs:**

| Name | Type | Unit | Meaning and limits |
|---|---|---|---|
| `q` | `uint32` | none (a plain number) | At least 2 |
| `n` | `int` | none (a plain number) | From 0 to 64 |
| `k` | `uint32` | none (a plain number) | The dimension |
| `a` | `[]uint64` | word counts | The counts of the code, `n + 1` places |
| `out` | `[]uint64` | list for the result | A list of `n + 1` places |

- **Result:** Go type `error`. The counts of the dual code, written to `out`.

- **Errors:**

  - `ErrBufferTooSmall` (type `*BufferTooSmallError`): Cause: An input is outside its range, `a` is not a valid count list, or `out` is too short. Test with `errors.Is(err, fc.ErrBufferTooSmall)`. To correct it: Give a longer output list. The error names the list and the size that it needs.
  - `ErrInvalidInput` (type `*InvalidInputError`): Cause: see above. Test with `errors.Is(err, fc.ErrInvalidInput)`. To correct it: Change the input that the error names (its `Name` field) to a value inside the limits of the Inputs table.

- **Example:**

```go
out := make([]uint64, 8)
err := fc.Macwilliams(2, 7, 4, []uint64{1, 0, 0, 7, 7, 0, 0, 1}, out)
fmt.Println(out, err)
```

```text
[1 0 0 0 7 0 0 0] <nil>
```

- **Method:** It applies the MacWilliams transform with Krawtchouk numbers.


### `Ntt`

- **In plain words:** Turns a list of numbers into its transform, in place.

- **Call:** `func Ntt(f Fp, data []uint32, root uint32) error`

- **Inputs:** `f`, a field; `data`, `n` values below `p`, `n` a power of two that divides `p - 1` (a plain number, no unit); `root`, a primitive `n`-th root of unity.

- **Result:** `data` holds the transform. Every value is exact: the products use 64-bit integers and a `uint32` input cannot be rounded.

- **Errors:** The length is not a power of two or does not divide `p - 1`, a value is not below `p`, or `root` does not have order `n`. The error is `*InvalidInputError` with the name `data` or `root`.

- **Example:**

```go
f, _ := fc.NewFp(17)
data := []uint32{1, 2, 3, 4}
err := fc.Ntt(f, data, 4)
fmt.Println(data, err)
```

```text
[10 7 15 6] <nil>
```

- **Method:** It uses the radix-2 transform.

### `Intt`

- **In plain words:** Undoes the forward transform and gives back the original list.

- **Call:** `func Intt(f Fp, data []uint32, root uint32) error`

- **Inputs:** `f`, a field; `data`, `n` values below `p`; `root`, the same root as for the forward transform.

- **Result:** `data` holds the inverse transform. Every value is exact.

- **Errors:** As for `Ntt`: `*InvalidInputError` with the name `data` or `root`.

- **Example:**

```go
f, _ := fc.NewFp(17)
data := []uint32{10, 7, 15, 6}
err := fc.Intt(f, data, 4)
fmt.Println(data, err)
```

```text
[1 2 3 4] <nil>
```

- **Method:** It uses the radix-2 transform.

### `ConvolveMod`

- **In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

- **Call:** `func ConvolveMod(f Fp, a, b, out, scratch []uint32) (int, error)`

- **Inputs:** `f`, a field; `a` and `b`, non-empty lists of values below `p`; `out` and `scratch`, slices with room for `n` values, `n` the power of two at or above `len(a) + len(b) - 1`.

- **Result:** The length `len(a) + len(b) - 1`. The product is at the start of `out`. Every value is exact.

- **Errors:** `*InvalidInputError` with the name `a`, `b` or `n` (`n` does not divide `p - 1`); `*BufferTooSmallError` with the name `out` or `scratch`.

- **Example:**

```go
f, _ := fc.NewFp(17)
out := make([]uint32, 4)
scratch := make([]uint32, 4)
n, err := fc.ConvolveMod(f, []uint32{1, 6}, []uint32{16, 4, 9}, out, scratch)
fmt.Println(out[:n], err)
```

```text
[16 15 16 3] <nil>
```

- **Method:** It uses the transform, a product of entries, and the inverse transform.

### `ConvolveCyclicMod`

- **In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start. Entry `k` of the result is the sum of `a[i] * b[j]` for `i + j = k` mod `n`.

- **Call:** `func ConvolveCyclicMod(f Fp, a, b, out, scratch []uint32) error`

- **Inputs:** `f`, a field; `a` and `b`, lists of the same length `n`, a power of two that divides `p - 1`, with values below `p`; `out` and `scratch`, slices with room for `n` values.

- **Result:** The result is in the first `n` values of `out`. The function finds the root itself. Every value is exact.

- **Errors:** `*InvalidInputError` with the name `a` or `b`; `*BufferTooSmallError` with the name `out` or `scratch`.

- **Example:**

```go
f, _ := fc.NewFp(17)
out := make([]uint32, 2)
scratch := make([]uint32, 2)
err := fc.ConvolveCyclicMod(f, []uint32{1, 2}, []uint32{3, 4}, out, scratch)
fmt.Println(out, err)
```

```text
[11 10] <nil>
```

- **Method:** It uses the transform, a product of entries, and the inverse transform.

## Errors

A function that rejects its input, has an output list that is too short, has no result, overflows or cannot decode gives an error. The error is a typed value. Test it in one of two ways:

- `errors.Is(err, finitefieldscodes.ErrInvalidInput)` tests the kind of the error. The six kinds are `ErrInvalidInput`, `ErrBufferTooSmall`, `ErrNoInverse`, `ErrNoValue`, `ErrOverflow` and `ErrDecodingFailure`.
- `errors.As(err, &target)` reads the details. Let `target` be a pointer to one of the six types.

| Kind | Type | Details | When |
|---|---|---|---|
| `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | An argument is outside its limits. `Name` is the argument. |
| `ErrBufferTooSmall` | `*BufferTooSmallError` | `Name`, `Needed` | An output list is too short. `Needed` is the least length. |
| `ErrNoInverse` | `*NoInverseError` | none | The value has no inverse, for example zero. |
| `ErrNoValue` | `*NoValueError` | `Reason` | The result is not defined for valid inputs. |
| `ErrOverflow` | `*OverflowError` | `Reason` | The exact result does not fit in its type. |
| `ErrDecodingFailure` | `*DecodingFailureError` | none | The word has more damage than the code can repair. |

When a function gives an error, ignore its other results.

## Number types

All values are whole numbers. The package has no floating point type.

- `uint32`: field elements, moduli, small parameters (`p`, `m`, `r`, `t`) and counts that are small.
- `uint64`: binary words and messages (bit `i` is place `i`), exponents and large counts.
- `int`: lengths and counts of list places.
- `*big.Int` (from `math/big`): bounds, sphere volumes, Krawtchouk values and counts that can be larger than 64 bits. The result must fit in 128 bits, or the function gives `ErrOverflow`.
- `[]uint32`: a polynomial or an extension field element. The coefficients go from the lowest power to the highest. Each coefficient must be below `p`. Trailing zeros are accepted.
- `Fp` and `ExtField`: field values. Make them with `NewFp` and `NewExtField`.
- `Factor`: a polynomial with its `Multiplicity`. `Poly()` gives its coefficients.
- `BinaryDecoded`: the result of a binary decoder (`Codeword`, `Message`, `Errors`).
- `MaxDegree` is 64 and `MaxLen` is 65: the largest degree and the largest number of coefficients of a polynomial.

A function with an output list writes its result in the list and clears the unused places. It returns the number of places that it wrote.

## Accuracy

All values are exact whole numbers. The package uses no floats, no rounding and no tolerance.

What was compared: the tests give the same inputs to the Go package as to the Rust crate, and compare the result text with the expected text, character by character. The expected values come from an independent program that does not use this library.

The largest error is 0. No result differs, even in the last digit.


## Release notes

The Go package is released as v0.1.2 on the Go module proxy. It ports the Rust crate, so the notes of the library are below, newest first. They are the notes that matter for Go. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md).

- **v0.1.2:** the Go package is on the Go module proxy.
- **0.1.1 (2026-12-08):** a small fix release of the Rust crate.
- **0.1.0 (2026-12-08):** the first release of the library. It has exact finite-field and coding-theory functions that use whole numbers only: prime and extension fields, polynomials, factoring, irreducible and primitive polynomials, Hamming, BCH, Reed-Solomon and Reed-Muller codes, bounds and weight distributions. It has no dependency.

## Help

If something does not work, or a page is unclear, open an issue: https://github.com/ricemath/ricemath-finite-fields-codes/issues

## Technical notes

- Module `ricemath.com/finite-fields-codes`, package `finitefieldscodes`. Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [the Go changelog](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/CHANGELOG.md).
- The tests replay the same fixture rows as the Rust crate. They compare the result text exactly.
- The examples on this page are tested: `go/docs_test.go` runs each example block and compares its output with the text block after it.
- More documents: https://pkg.go.dev/ricemath.com/finite-fields-codes and https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/go.md

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
