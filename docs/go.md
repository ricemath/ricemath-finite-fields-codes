# Go package finitefieldscodes

## Status

The pure Go port is complete. Nothing is published.

| Part | Contents | Status |
|---|---|---|
| 1 | Module, shared types, errors, prime fields and polynomials | done |
| 2 | Extension fields | done |
| 3 | Irreducibility, primitive polynomials and counts | done |
| 4 | Hamming codes | done |
| 5 | Reed-Muller and BCH codes | done |
| 6 | Code bounds and Reed-Solomon codes | done |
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
| `bounds::sphere_volume` | `SphereVolume` | words (Griesmer: symbols) |
| `bounds::singleton_bound` | `SingletonBound` | words (Griesmer: symbols) |
| `bounds::hamming_bound` | `HammingBound` | words (Griesmer: symbols) |
| `bounds::gilbert_varshamov_bound` | `GilbertVarshamovBound` | words (Griesmer: symbols) |
| `bounds::plotkin_bound` | `PlotkinBound` | words (Griesmer: symbols) |
| `bounds::griesmer_length` | `GriesmerLength` | words (Griesmer: symbols) |
| `weights::weight_distribution` | `WeightDistribution` | word counts (Krawtchouk: signed integer) |
| `weights::krawtchouk` | `Krawtchouk` | word counts (Krawtchouk: signed integer) |
| `weights::macwilliams` | `Macwilliams` | word counts (Krawtchouk: signed integer) |
| `hamming::hamming_encode` | `HammingEncode` | coordinate bits / differing bit count |
| `hamming::hamming_syndrome` | `HammingSyndrome` | coordinate bits / differing bit count |
| `hamming::hamming_decode` | `HammingDecode` | coordinate bits / differing bit count |
| `hamming::extended_hamming_encode` | `ExtendedHammingEncode` | coordinate bits / differing bit count |
| `hamming::extended_hamming_decode` | `ExtendedHammingDecode` | coordinate bits / differing bit count |
| `reed_muller::rm_dimension` | `RmDimension` | bits / row count / differing bit count |
| `reed_muller::rm_generator` | `RmGenerator` | bits / row count / differing bit count |
| `reed_muller::rm_encode` | `RmEncode` | bits / row count / differing bit count |
| `reed_muller::rm_decode` | `RmDecode` | bits / row count / differing bit count |
| `reed_muller::rm1_decode_ml` | `Rm1DecodeMl` | bits / row count / differing bit count |
| `reed_muller::rm1_decode_soft` | `Rm1DecodeSoft` | bits / row count / differing bit count |
| `bch::bch_generator` | `BchGenerator` | coefficient bits / message bits / field syndromes |
| `bch::bch_dimension` | `BchDimension` | coefficient bits / message bits / field syndromes |
| `bch::bch_encode` | `BchEncode` | coefficient bits / message bits / field syndromes |
| `bch::bch_syndromes` | `BchSyndromes` | coefficient bits / message bits / field syndromes |
| `bch::qr_generators` | `QrGenerators` | coefficient bits / message bits / field syndromes |
| `bch::cyclic_encode` | `CyclicEncode` | coefficient bits / message bits / field syndromes |
| `bch_decode::bch_decode` | `BchDecode` | coordinate bits / differing bit count |
| `reed_solomon::rs_generator` | `RsGenerator` | GF(p) symbols / coefficient count |
| `reed_solomon::rs_encode` | `RsEncode` | GF(p) symbols / coefficient count |
| `reed_solomon::rs_syndromes` | `RsSyndromes` | GF(p) symbols / coefficient count |
| `rs_decode::rs_decode` | `RsDecode` | changed symbol count |
| `rs_decode::rs_decode_erasures` | `RsDecodeErasures` | changed symbol count |
| `sqfree::squarefree_factorization` | `SquarefreeFactorization` | factor count; multiplicity or irreducible degree |
| `sqfree::distinct_degree_factorization` | `DistinctDegreeFactorization` | factor count; multiplicity or irreducible degree |
| `factor::equal_degree_factorization` | `EqualDegreeFactorization` | factor count and multiplicities |
| `factor::factor` | `NewFactor` | factor count and multiplicities |
| `irreducible::is_irreducible` | `IsIrreducible` | truth value / power / coefficients / polynomial count |
| `irreducible::order_of_x` | `OrderOfX` | truth value / power / coefficients / polynomial count |
| `irreducible::is_primitive` | `IsPrimitive` | truth value / power / coefficients / polynomial count |
| `irreducible::first_irreducible` | `FirstIrreducible` | truth value / power / coefficients / polynomial count |
| `irreducible::first_primitive` | `FirstPrimitive` | truth value / power / coefficients / polynomial count |
| `irreducible::count_irreducible` | `CountIrreducible` | truth value / power / coefficients / polynomial count |
| `irreducible::count_primitive` | `CountPrimitive` | truth value / power / coefficients / polynomial count |
| `poly::degree` | `Degree` | GF(p) coefficients / coefficient count / degree |
| `poly::add` | `Add` | GF(p) coefficients / coefficient count / degree |
| `poly::sub` | `Sub` | GF(p) coefficients / coefficient count / degree |
| `poly::scale` | `Scale` | GF(p) coefficients / coefficient count / degree |
| `poly::mul` | `Mul` | GF(p) coefficients / coefficient count / degree |
| `poly::div_rem` | `DivRem` | GF(p) coefficients / coefficient count / degree |
| `poly::rem` | `Rem` | GF(p) coefficients / coefficient count / degree |
| `poly::monic` | `Monic` | GF(p) coefficients / coefficient count / degree |
| `poly::gcd` | `Gcd` | GF(p) coefficients / coefficient count / degree |
| `poly::eval` | `Eval` | GF(p) coefficients / coefficient count / degree |
| `poly::derivative` | `Derivative` | GF(p) coefficients / coefficient count / degree |
| `poly::mul_mod` | `MulMod` | GF(p) coefficients / coefficient count / degree |
| `poly::pow_mod` | `PowMod` | GF(p) coefficients / coefficient count / degree |
| `field::is_prime` | `IsPrime` | truth value |
| `Fp::new` (field) | `NewFp` | field / modulus / GF(p) element / power |
| `Fp::modulus` (field) | `Fp.Modulus` | field / modulus / GF(p) element / power |
| `Fp::reduce` (field) | `Fp.Reduce` | field / modulus / GF(p) element / power |
| `Fp::add` (field) | `Fp.Add` | field / modulus / GF(p) element / power |
| `Fp::sub` (field) | `Fp.Sub` | field / modulus / GF(p) element / power |
| `Fp::neg` (field) | `Fp.Neg` | field / modulus / GF(p) element / power |
| `Fp::mul` (field) | `Fp.Mul` | field / modulus / GF(p) element / power |
| `Fp::pow` (field) | `Fp.Pow` | field / modulus / GF(p) element / power |
| `Fp::inv` (field) | `Fp.Inv` | field / modulus / GF(p) element / power |
| `Fp::div` (field) | `Fp.Div` | field / modulus / GF(p) element / power |
| `Fp::order` (field) | `Fp.Order` | field / modulus / GF(p) element / power |
| `Fp::primitive_root` (field) | `Fp.PrimitiveRoot` | field / modulus / GF(p) element / power |
| `ExtField::new` (ext) | `NewExtField` | field / degree / GF(p) coefficients / power |
| `ExtField::degree` (ext) | `ExtField.Degree` | field / degree / GF(p) coefficients / power |
| `ExtField::add` (ext) | `ExtField.Add` | field / degree / GF(p) coefficients / power |
| `ExtField::sub` (ext) | `ExtField.Sub` | field / degree / GF(p) coefficients / power |
| `ExtField::mul` (ext) | `ExtField.Mul` | field / degree / GF(p) coefficients / power |
| `ExtField::inv` (ext) | `ExtField.Inv` | field / degree / GF(p) coefficients / power |
| `ExtField::pow` (ext) | `ExtField.Pow` | field / degree / GF(p) coefficients / power |
| `ExtField::frobenius` (ext) | `ExtField.Frobenius` | field / degree / GF(p) coefficients / power |
| `ExtField::trace` (ext) | `ExtField.Trace` | field / degree / GF(p) coefficients / power |
| `ExtField::norm` (ext) | `ExtField.Norm` | field / degree / GF(p) coefficients / power |
| `ExtField::min_poly` (ext) | `ExtField.MinPoly` | field / degree / GF(p) coefficients / power |
| `ExtField::order` (ext) | `ExtField.Order` | field / degree / GF(p) coefficients / power |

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
