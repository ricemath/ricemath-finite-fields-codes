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

Module `ricemath.com/finite-fields-codes`, package `finitefieldscodes`: Go 1.24 or newer, standard library only.
Install from the module proxy. See [go/README.md](../go/README.md) for more:

```sh
go get ricemath.com/finite-fields-codes@latest
```

```go
import "ricemath.com/finite-fields-codes"
```

Construct initialized fields with `NewFp` or `NewExtField`; extension moduli may be reducible, so some elements have no inverse.

## API

Quantities are unitless exact integers. Polynomial coefficients are lowest degree first, below p; trailing zeros are accepted. Scalar field arguments are reduced modulo p.
Binary bit i is coordinate i; Reed-Solomon symbol i is the coefficient of x^i. Polynomial writers return coefficient counts and clear unused output entries.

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
| `bounds::sphere_volume`<br>`bounds::singleton_bound`<br>`bounds::hamming_bound`<br>`bounds::gilbert_varshamov_bound`<br>`bounds::plotkin_bound` | `SphereVolume`<br>`SingletonBound`<br>`HammingBound`<br>`GilbertVarshamovBound`<br>`PlotkinBound` | word count |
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
| `poly::add`<br>`poly::sub`<br>`poly::scale`<br>`poly::mul`<br>`poly::div_rem`<br>`poly::rem`<br>`poly::monic`<br>`poly::gcd`<br>`poly::derivative`<br>`poly::mul_mod`<br>`poly::pow_mod` | `Add`<br>`Sub`<br>`Scale`<br>`Mul`<br>`DivRem`<br>`Rem`<br>`Monic`<br>`Gcd`<br>`Derivative`<br>`MulMod`<br>`PowMod` | GF(p) coefficients; coefficient count(s) |
| `poly::eval` | `Eval` | GF(p) element |
| `field::is_prime` | `IsPrime` | truth value |
| `Fp::new` (field) | `NewFp` | field |
| `Fp::modulus` (field) | `Fp.Modulus` | prime modulus |
| `Fp::reduce` (field)<br>`Fp::add` (field)<br>`Fp::sub` (field)<br>`Fp::neg` (field)<br>`Fp::mul` (field)<br>`Fp::pow` (field)<br>`Fp::inv` (field)<br>`Fp::div` (field)<br>`Fp::primitive_root` (field) | `Fp.Reduce`<br>`Fp.Add`<br>`Fp.Sub`<br>`Fp.Neg`<br>`Fp.Mul`<br>`Fp.Pow`<br>`Fp.Inv`<br>`Fp.Div`<br>`Fp.PrimitiveRoot` | GF(p) element |
| `Fp::order` (field) | `Fp.Order` | power |
| `ExtField::new` (ext) | `NewExtField` | quotient field |
| `ExtField::degree` (ext) | `ExtField.Degree` | degree |
| `ExtField::add` (ext)<br>`ExtField::sub` (ext)<br>`ExtField::mul` (ext)<br>`ExtField::inv` (ext)<br>`ExtField::pow` (ext)<br>`ExtField::frobenius` (ext) | `ExtField.Add`<br>`ExtField.Sub`<br>`ExtField.Mul`<br>`ExtField.Inv`<br>`ExtField.Pow`<br>`ExtField.Frobenius` | m GF(p) coefficients |
| `ExtField::trace` (ext) | `ExtField.Trace` | GF(p) element |
| `ExtField::norm` (ext) | `ExtField.Norm` | GF(p) element |
| `ExtField::min_poly` (ext) | `ExtField.MinPoly` | GF(p) coefficients; coefficient count |
| `ExtField::order` (ext) | `ExtField.Order` | power |

The tables cover all 57 free functions in the parity test plus field constructors and methods. `NewFactor` avoids the `Factor` type name.
BCH and Reed-Solomon parity occupies low positions; Hamming parity uses power-of-two positions; Reed-Muller uses monomial evaluation order.

## Errors

Rejected arguments, insufficient buffers, undefined results, overflow and decoding failure return errors. Use `errors.Is(err, sentinel)` for categories, including wrapped errors, and `errors.As(err, &target)` for typed details.
Each typed error implements `Is`; detail fields are `Name`, `Reason` and `Needed`, as applicable. These are the exact Rust `Display` templates and Go `Error()` texts:

| Rust error variant | Go sentinel | Go type (pointer) | Text |
|---|---|---|---|
| `InvalidInput { name, reason }` | `ErrInvalidInput` | `InvalidInputError` | `invalid input {name}: {reason}` |
| `BufferTooSmall { name, needed }` | `ErrBufferTooSmall` | `BufferTooSmallError` | `output {name} is too short: {needed} entries needed` |
| `NoInverse` | `ErrNoInverse` | `NoInverseError` | `no inverse` |
| `NoValue { reason }` | `ErrNoValue` | `NoValueError` | `no value: {reason}` |
| `Overflow { reason }` | `ErrOverflow` | `OverflowError` | `overflow: {reason}` |
| `DecodingFailure` | `ErrDecodingFailure` | `DecodingFailureError` | `no codeword within the correction radius` |

Decode results require a nil error. Bounded-distance decoders can report failure beyond their correction radius.

## Results

Go follows the mathematical steps of Rust with exact integer ranges; neither uses floats, rounding or ten-significant-digit formatting.
Rust `u32`, `u64`, `i32` map to Go `uint32`, `uint64`, `int32`; slice sizes use `int` for `usize`. Rust `u128`/`i128` results use standard-library `*big.Int` with Rust range checks.
Go may allocate; Rust uses fixed buffers. `Degree` returns -1 for the zero polynomial (Rust `None`).
Go tests replay the same generated fixture rows as Rust, comparing exact result text and error categories, plus algebraic and correction properties. See [PLAN.md](../PLAN.md) and [PROVENANCE.md](../PROVENANCE.md).

## Tests

Replays use `tests/fixtures/values.tsv`, checked with generator hashes in `tests/fixtures/MANIFEST`; there is no floating-point fixture file.
The examples use each function's first valid fixture row; `Example_errors` uses rejected modulus p = 0.
Run `nice -n 10 tools/gate.sh` from the root. Its Go steps are below (optional tools run when installed):

```sh
# From the root; formatter checks must print nothing:
gofumpt -l go
goimports -l go
# From go/ (golangci-lint reads go/.golangci.yml):
go build ./...
go vet ./...
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

Without a C compiler, the gate runs tests and benchmarks with `CGO_ENABLED=0`. Cross builds check compilation, including big-endian s390x; they do not execute target tests. The gate also rejects library `require` lines and `go.sum`.
Run `go test -race -run 'Example|Docs' -v ./...` from `go/` for the examples and document checks.
`TestDocsGoHoldsTheExample` checks snippets, output (reporting changed document lines), required sections and unfinished text. `TestDocsGoNamesEveryFunction` reads the existing parity map.

## Reed-Solomon over GF(2^m)

These functions are in `go/rs_gf2m.go`. The field is the value `Gf2m` from `NewGf2m(m, polynomial)`. Symbols are `uint16` (`byte` for the byte versions, which need `m = 8`). Go allocates the work memory, so the functions have no `scratch` argument. Errors are the usual error types; `errors.Is(err, ErrDecodingFailure)` tests a failed decoding. The plain call comes first: encode, then decode.

```text
f, _ := NewGf2m(8, 0x11D)
Rs2mEncodeBytes(f, 255, 239, 0, message, word)
changed, err := Rs2mDecodeBytes(f, 255, 239, 0, word, nil, fixed)
```

The example `ExampleRs2mEncode` in `go/rs_gf2m_test.go` runs this call under `go test` and checks its output `2 <nil> true` (two damaged symbols repaired). `TestRs2mReplaysTheReferenceRows` replays `tests/data/rs_gf2m.tsv` exactly, and `TestRs2mInvalidInput` tests invalid input.

| Rust (`rs_gf2m::`) | Go | Result |
|---|---|---|
| `Gf2m::new` | `NewGf2m` | field; error for `m` or a polynomial where `x` is not primitive |
| `Gf2m::{m, polynomial, order}` | `M`, `Polynomial`, `Order` | numbers |
| `Gf2m::add`, `mul`, `pow`, `inv` | `Add`, `Mul`, `Pow`, `Inv` | symbol; `NoInverseError` for 0 |
| `Gf2m::fill_tables`, `mul_tables` | `FillTables`, `MulTables` | tables; symbol |
| `rs2m_generator` | `Rs2mGenerator` | coefficient count |
| `rs2m_encode`, `rs2m_encode_bytes` | `Rs2mEncode`, `Rs2mEncodeBytes` | word, parity first |
| `rs2m_syndromes`, `rs2m_syndromes_bytes` | `Rs2mSyndromes`, `Rs2mSyndromesBytes` | `n - k` syndromes |
| `rs2m_decode`, `rs2m_decode_bytes` | `Rs2mDecode`, `Rs2mDecodeBytes` | changed symbol count; `DecodingFailureError` |

## Example

These are function bodies from `go/example_test.go`; import the package above, `fmt`, and (for the error example) `errors`. The file also checks degree, BCH decode and Hamming encode examples.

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
