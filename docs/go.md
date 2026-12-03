# Go package finitefieldscodes

## Status

The pure Go port is complete. Nothing is published.

| Part | Contents | Status |
|---|---|---|
| 1 | Module, errors, fixture reader and gate | done |
| 2 | Replay helper, types and prime fields | done |
| 3 | Polynomials and BCH codes | done |
| 4 | BCH decode, bounds and extension fields | done |
| 5 | Hamming codes and irreducibility | done |
| 6 | Reed-Muller, Reed-Solomon and RS decode | done |
| 7 | Square-free factorization, factoring and weights | done |
| 8 | Document, checked examples and README link | done |

## Use

Module: `github.com/ricemath/ricemath-finite-fields-codes-rust/go`.
Package: `finitefieldscodes`. Requires Go 1.24 or newer and the standard library
only; there are no third-party module requirements.

The module is not published. Clone this repository and use a local replacement
in your application's `go.mod` (adjust the relative directory to your clone):

```gomod
require github.com/ricemath/ricemath-finite-fields-codes-rust/go v0.0.0

replace github.com/ricemath/ricemath-finite-fields-codes-rust/go => ../ricemath-finite-fields-codes-rust/go
```

Import it with:

```go
import "github.com/ricemath/ricemath-finite-fields-codes-rust/go"
```

Construct prime fields with `NewFp` and quotient fields with `NewExtField`.
Use initialized field values. Extension moduli may be reducible; in that case
some elements have no inverse. See [the mathematical scope](../PLAN.md).

## API

All mathematical quantities are unitless exact integers. Coefficients are
lowest degree first and must be below the field modulus; trailing zeros are
accepted. Field methods reduce their scalar arguments modulo p. Binary word
bit i is coordinate i. Reed-Solomon symbol i is the coefficient of x^i.
Polynomial writers return the coefficient count and clear unused output entries;
`Degree` returns -1 for the zero polynomial (Rust returns `None`).

| Rust type or constant | Go name | Representation / units |
|---|---|---|
| `field::Fp` | `Fp` | Prime modulus; coefficients are `uint32` |
| `ext::ExtField` | `ExtField` | Quotient elements have m `uint32` coefficients |
| `types::Factor` | `Factor` | `Coeffs`, `Len`, `Multiplicity`; polynomial and exponent |
| `Factor::poly` | `Factor.Poly` | Coefficient slice |
| `types::BinaryDecoded` | `BinaryDecoded` | `Codeword`, `Message` (`uint64` bits), `Errors` (`uint32` differing bits) |
| `MAX_DEGREE` | `MaxDegree` | 64, polynomial degree |
| `MAX_LEN` | `MaxLen` | 65, coefficient count |
| Crate version | `Version` | Module version string |
| `Error` | `error` | Six typed categories below |

| Rust function | Go name | Result units |
|---|---|---|
| `bounds::sphere_volume` | `SphereVolume` | word count |
| `bounds::singleton_bound` | `SingletonBound` | word count |
| `bounds::hamming_bound` | `HammingBound` | word count |
| `bounds::gilbert_varshamov_bound` | `GilbertVarshamovBound` | word count |
| `bounds::plotkin_bound` | `PlotkinBound` | word count |
| `bounds::griesmer_length` | `GriesmerLength` | symbol count |
| `weights::weight_distribution` | `WeightDistribution` | word counts by Hamming weight |
| `weights::krawtchouk` | `Krawtchouk` | signed integer |
| `weights::macwilliams` | `Macwilliams` | dual word counts by Hamming weight |
| `hamming::hamming_encode` | `HammingEncode` | coordinate bits |
| `hamming::hamming_syndrome` | `HammingSyndrome` | parity-check position |
| `hamming::hamming_decode` | `HammingDecode` | codeword and message bits; differing bit count |
| `hamming::extended_hamming_encode` | `ExtendedHammingEncode` | coordinate bits |
| `hamming::extended_hamming_decode` | `ExtendedHammingDecode` | codeword and message bits; differing bit count |
| `reed_muller::rm_dimension` | `RmDimension` | message bit count |
| `reed_muller::rm_generator` | `RmGenerator` | binary generator rows; row count |
| `reed_muller::rm_encode` | `RmEncode` | coordinate bits |
| `reed_muller::rm_decode` | `RmDecode` | codeword and message bits; differing bit count |
| `reed_muller::rm1_decode_ml` | `Rm1DecodeMl` | codeword and message bits; differing bit count |
| `reed_muller::rm1_decode_soft` | `Rm1DecodeSoft` | codeword and message bits; differing bit count (input: integer reliabilities) |
| `bch::bch_generator` | `BchGenerator` | binary polynomial coefficient bits |
| `bch::bch_dimension` | `BchDimension` | message bit count |
| `bch::bch_encode` | `BchEncode` | coordinate bits |
| `bch::bch_syndromes` | `BchSyndromes` | GF(2^m) elements |
| `bch::qr_generators` | `QrGenerators` | two binary generator polynomial masks |
| `bch::cyclic_encode` | `CyclicEncode` | coordinate bits |
| `bch_decode::bch_decode` | `BchDecode` | codeword and message bits; differing bit count |
| `reed_solomon::rs_generator` | `RsGenerator` | GF(p) coefficients; coefficient count |
| `reed_solomon::rs_encode` | `RsEncode` | GF(p) symbols |
| `reed_solomon::rs_syndromes` | `RsSyndromes` | GF(p) elements |
| `rs_decode::rs_decode` | `RsDecode` | changed symbol count |
| `rs_decode::rs_decode_erasures` | `RsDecodeErasures` | changed symbol count |
| `sqfree::squarefree_factorization` | `SquarefreeFactorization` | factor count; labels are multiplicities |
| `sqfree::distinct_degree_factorization` | `DistinctDegreeFactorization` | factor count; labels are irreducible degrees |
| `factor::equal_degree_factorization` | `EqualDegreeFactorization` | factor count and multiplicities |
| `factor::factor` | `NewFactor` | factor count and multiplicities |
| `irreducible::is_irreducible` | `IsIrreducible` | truth value |
| `irreducible::order_of_x` | `OrderOfX` | power of x |
| `irreducible::is_primitive` | `IsPrimitive` | truth value |
| `irreducible::first_irreducible` | `FirstIrreducible` | GF(p) coefficients; coefficient count |
| `irreducible::first_primitive` | `FirstPrimitive` | GF(p) coefficients; coefficient count |
| `irreducible::count_irreducible` | `CountIrreducible` | polynomial count |
| `irreducible::count_primitive` | `CountPrimitive` | polynomial count |
| `poly::degree` | `Degree` | degree (-1 for zero) |
| `poly::add` | `Add` | GF(p) coefficients; coefficient count(s) |
| `poly::sub` | `Sub` | GF(p) coefficients; coefficient count(s) |
| `poly::scale` | `Scale` | GF(p) coefficients; coefficient count(s) |
| `poly::mul` | `Mul` | GF(p) coefficients; coefficient count(s) |
| `poly::div_rem` | `DivRem` | GF(p) coefficients; coefficient count(s) |
| `poly::rem` | `Rem` | GF(p) coefficients; coefficient count(s) |
| `poly::monic` | `Monic` | GF(p) coefficients; coefficient count(s) |
| `poly::gcd` | `Gcd` | GF(p) coefficients; coefficient count(s) |
| `poly::eval` | `Eval` | GF(p) element |
| `poly::derivative` | `Derivative` | GF(p) coefficients; coefficient count(s) |
| `poly::mul_mod` | `MulMod` | GF(p) coefficients; coefficient count(s) |
| `poly::pow_mod` | `PowMod` | GF(p) coefficients; coefficient count(s) |
| `field::is_prime` | `IsPrime` | truth value |
| `Fp::new` (field) | `NewFp` | field |
| `Fp::modulus` (field) | `Fp.Modulus` | prime modulus |
| `Fp::reduce` (field) | `Fp.Reduce` | GF(p) element |
| `Fp::add` (field) | `Fp.Add` | GF(p) element |
| `Fp::sub` (field) | `Fp.Sub` | GF(p) element |
| `Fp::neg` (field) | `Fp.Neg` | GF(p) element |
| `Fp::mul` (field) | `Fp.Mul` | GF(p) element |
| `Fp::pow` (field) | `Fp.Pow` | GF(p) element |
| `Fp::inv` (field) | `Fp.Inv` | GF(p) element |
| `Fp::div` (field) | `Fp.Div` | GF(p) element |
| `Fp::order` (field) | `Fp.Order` | power |
| `Fp::primitive_root` (field) | `Fp.PrimitiveRoot` | GF(p) element |
| `ExtField::new` (ext) | `NewExtField` | quotient field |
| `ExtField::degree` (ext) | `ExtField.Degree` | degree |
| `ExtField::add` (ext) | `ExtField.Add` | m GF(p) coefficients |
| `ExtField::sub` (ext) | `ExtField.Sub` | m GF(p) coefficients |
| `ExtField::mul` (ext) | `ExtField.Mul` | m GF(p) coefficients |
| `ExtField::inv` (ext) | `ExtField.Inv` | m GF(p) coefficients |
| `ExtField::pow` (ext) | `ExtField.Pow` | m GF(p) coefficients |
| `ExtField::frobenius` (ext) | `ExtField.Frobenius` | m GF(p) coefficients |
| `ExtField::trace` (ext) | `ExtField.Trace` | GF(p) element |
| `ExtField::norm` (ext) | `ExtField.Norm` | GF(p) element |
| `ExtField::min_poly` (ext) | `ExtField.MinPoly` | GF(p) coefficients; coefficient count |
| `ExtField::order` (ext) | `ExtField.Order` | power |

The tables include all 57 free functions in the Rust-to-Go parity test, plus
field constructors and methods. Go uses `NewFactor` for Rust `factor` because
`Factor` names the public result type. Encoders use the Rust coordinate order:
parity in the low positions for BCH and Reed-Solomon, power-of-two positions
for Hamming, and monomial evaluation order for Reed-Muller.

## Errors

Functions return errors rather than panic for rejected arguments, insufficient
output space, undefined results, overflow or decoding failure. Check categories
with `errors.Is(err, sentinel)`, including wrapped errors. Read details with
`errors.As(err, &target)`, where target is a pointer to the matching concrete
error type. Each typed error implements `Is` for its sentinel.

The following are the exact Rust `Display` templates and Go `Error()` texts;
braces stand for the corresponding fields.

| Rust error variant | Go sentinel | Go type (pointer) | Text |
|---|---|---|---|
| `InvalidInput { name, reason }` | `ErrInvalidInput` | `InvalidInputError` | `invalid input {name}: {reason}` |
| `BufferTooSmall { name, needed }` | `ErrBufferTooSmall` | `BufferTooSmallError` | `output {name} is too short: {needed} entries needed` |
| `NoInverse` | `ErrNoInverse` | `NoInverseError` | `no inverse` |
| `NoValue { reason }` | `ErrNoValue` | `NoValueError` | `no value: {reason}` |
| `Overflow { reason }` | `ErrOverflow` | `OverflowError` | `overflow: {reason}` |
| `DecodingFailure` | `ErrDecodingFailure` | `DecodingFailureError` | `no codeword within the correction radius` |

Go detail fields are `Name`, `Reason` and `Needed`, as applicable.
Decode results are meaningful only when the error is nil. Bounded-distance
BCH and Reed-Solomon decoders can return decoding failure beyond their radius.

## Results

The Go functions follow the mathematical steps of the Rust implementations,
using the same exact integer ranges. Neither implementation uses floating
point for mathematical results, so there is no rounding or ten-significant-digit
formatting. Rust `u32`, `u64` and `i32` correspond to Go `uint32`, `uint64` and
`int32`; slice sizes use Go `int` in place of Rust `usize`. Rust `u128` and `i128`
results use standard-library `*big.Int`, with the Rust 128-bit range checks.
Go may allocate slices and big integers; the Rust crate uses fixed buffers.

The Go tests replay the same generated fixture rows as the Rust tests, comparing
exact result text and error categories. They also check field laws, code
correction, factor reconstruction and related properties. Fixture generation
and provenance are described in [PLAN.md](../PLAN.md) and
[PROVENANCE.md](../PROVENANCE.md).

## Tests

The shared replay file is `tests/fixtures/values.tsv`; its generator sources and
hashes are checked through `tests/fixtures/MANIFEST`. There is no floating-point
fixture file. Examples below use the first valid row for each function;
`Example_errors` uses the rejected modulus p = 0. Empty-polynomial degree is
printed as -1, the Go representation of Rust `None`.

Run the project gate from the repository root:

```sh
nice -n 10 tools/gate.sh
```

The Go steps below run from `go/`, except the formatter checks, which run from
the root. Optional tools run when installed; the gate reports skipped tools.

```sh
# From the root; both commands must print nothing:
gofumpt -l go
goimports -l go

# From go/:
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./... # reads go/.golangci.yml from this directory
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The race detector needs a C compiler; without one the gate runs tests and
benchmarks with `CGO_ENABLED=0`. The s390x build and vet check big-endian
compilation; cross builds do not execute tests on those targets.
The module check also rejects `go.sum` and `require` lines in the library's
`go.mod`.

To check only the examples and document from `go/`:

```sh
go test -race -run 'Example|Docs' -v ./...
```

`TestDocsGoHoldsTheExample` checks both marked snippets and their combined
output, diagnoses changed output by document line, and checks required sections.
`TestDocsGoNamesEveryFunction` reads the existing parity map so newly ported
functions must also appear here.

## Example

These snippets are function bodies from `go/example_test.go`. Use the import
above; the error example also imports `errors` and `fmt`, and the prime example
imports `fmt`. The test file also contains checked degree, BCH decode and
Hamming encode examples.

```go
fmt.Printf("IsPrime(0) = %t\n", finitefieldscodes.IsPrime(0))
```

```go
_, err := finitefieldscodes.NewFp(0)
fmt.Printf("invalid input: %t\n", errors.Is(err, finitefieldscodes.ErrInvalidInput))
var input *finitefieldscodes.InvalidInputError
if errors.As(err, &input) {
	fmt.Printf("argument=%s reason=%s\n", input.Name, input.Reason)
}
fmt.Printf("error: %v\n", err)
```

The combined output of the two snippets, in source order:

<!-- expected output of go/example_test.go -->
```text
IsPrime(0) = false
invalid input: true
argument=p reason=must be a prime
error: invalid input p: must be a prime
```
