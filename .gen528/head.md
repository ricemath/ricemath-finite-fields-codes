# finitefieldscodes, for Go

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/finite-fields-codes.svg)](https://pkg.go.dev/ricemath.com/finite-fields-codes)

@@LANGS@@

@@PLAIN@@

The Go package is pure Go. It is a port of the Rust crate `ricemath-finite-fields-codes`. It has the same functions and gives the same results.

## Install

The Go package has no release yet, so `go get` does not work yet. Build it from a checkout of the repository.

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

After a release, `go get ricemath.com/finite-fields-codes@latest` will give the same package.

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
@@QS2CODE@@
```

```text
@@QS2OUT@@
```

## Functions

The index below links to the section of each function. The examples in the sections import the package as `fc`: `import fc "ricemath.com/finite-fields-codes"`. An example that starts with `f, _ := fc.NewFp(7)` ignores the error of the field on purpose, because 7 is a prime. Each example prints the error of the call too, so `<nil>` means that there was no error.

Go has no module for polynomials or for the field types, so the heading of a section shows the group, for example `poly.Add` and `Fp.Add`. The **Call** line shows the real Go name. `poly.Add` is called as `finitefieldscodes.Add`, and `Fp.New` is called as `finitefieldscodes.NewFp`.

Not in this language: Fp::new, ExtField::new

`Fp::new` and `ExtField::new` are `NewFp` and `NewExtField` in Go. They have the sections `Fp.New` and `ExtField.New`.

@@INDEX@@

@@SECTIONS@@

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

