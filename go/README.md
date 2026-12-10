# finitefieldscodes

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/finite-fields-codes.svg)](https://pkg.go.dev/ricemath.com/finite-fields-codes)

This package calculates in finite fields and with error-correcting codes. It is a port of the Rust crate of this repository.

## Install

```sh
go get ricemath.com/finite-fields-codes@latest
```

Use Go 1.24 or later. The package needs no cgo and no other module.

## Example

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

## Functions

| Name | What it does |
|---|---|
| `Fp`, `NewFp` | Prime field GF(p) and its constructor |
| `ExtField`, `NewExtField` | Extension field as a quotient of polynomials |
| `Factor`, `NewFactor` | A polynomial factor with its multiplicity, and the factoring function |
| `BinaryDecoded` | Result of a binary decoder: codeword, message, error count |
| `IsPrime` | Tests if a number is prime |
| `Add`, `Sub`, `Scale`, `Mul`, `DivRem`, `Rem`, `Monic`, `Gcd`, `Derivative`, `MulMod`, `PowMod`, `Eval`, `Degree` | Polynomial arithmetic over GF(p) |
| `IsIrreducible`, `OrderOfX`, `IsPrimitive`, `FirstIrreducible`, `FirstPrimitive`, `CountIrreducible`, `CountPrimitive` | Irreducible and primitive polynomials |
| `SquarefreeFactorization`, `DistinctDegreeFactorization`, `EqualDegreeFactorization` | Polynomial factoring steps |
| `HammingEncode`, `HammingSyndrome`, `HammingDecode`, `ExtendedHammingEncode`, `ExtendedHammingDecode` | Hamming codes |
| `RmDimension`, `RmGenerator`, `RmEncode`, `RmDecode`, `Rm1DecodeMl`, `Rm1DecodeSoft` | Reed-Muller codes |
| `RsGenerator`, `RsEncode`, `RsSyndromes`, `RsDecode`, `RsDecodeErasures` | Reed-Solomon codes |
| `BchGenerator`, `BchDimension`, `BchEncode`, `BchSyndromes`, `BchDecode`, `QrGenerators`, `CyclicEncode` | Binary BCH and cyclic codes |
| `WeightDistribution`, `Krawtchouk`, `Macwilliams` | Weights and the MacWilliams identity |
| `SphereVolume`, `SingletonBound`, `HammingBound`, `GilbertVarshamovBound`, `PlotkinBound`, `GriesmerLength` | Code bounds |

## Errors

Rejected arguments, short buffers, undefined results, overflow and decoding failure return errors.
Use `errors.Is` with a sentinel: `ErrInvalidInput`, `ErrBufferTooSmall`, `ErrNoInverse`, `ErrNoValue`, `ErrOverflow` or `ErrDecodingFailure`.
Use `errors.As` with a pointer to a typed error, for example `*InvalidInputError`, to read `Name`, `Reason` and `Needed`.

## Accuracy

All values are exact integers. The package uses no floats, no rounding and no tolerance.
The tests replay the same fixture rows as the Rust crate. They compare the result text exactly.

## Versions

Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate.
Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/finite-fields-codes
- https://github.com/ricemath/ricemath-finite-fields-codes/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
