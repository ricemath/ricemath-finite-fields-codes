# Perl finite fields and codes

## Status

`Math::RiceMath::FiniteFieldsCodes` version 0.1.0 is not on CPAN. Nothing is
published. The local distribution is in `perl/`, licensed MIT OR Apache-2.0.

## Why this route

This is a pure-Perl port: no compiler, Rust library, C binding or non-core runtime
module is required. Core `Math::BigInt` keeps large integer calculations exact.
The port provides polynomials, quotient algebras, factoring, code construction,
decoding, weight distributions and bounds. `Fp` currently supplies a checked prime
and its reader; it does not expose the Rust field arithmetic methods.

## Setup

Use Perl 5.20 or newer. From the repository root, run the example directly:

```sh
perl -Iperl/lib perl/examples/example.pl
```

For a local installation, use the standard distribution commands (the test suite
requires the existing development dependency `Test2::V0`):

```sh
cd perl
perl Makefile.PL
make
make test
make install
```

Use `perl Makefile.PL INSTALL_BASE=/chosen/path` for a private installation and
add its `lib/perl5` directory to `PERL5LIB`. No CPAN upload is part of these steps.

## API

Import only the functions you use with `use Math::RiceMath::FiniteFieldsCodes
qw(is_prime hamming_encode);`. All functions below are also available from their
module under `Math::RiceMath::FiniteFieldsCodes::`. Use qualified calls for the
polynomial names `sub` and `eval` to avoid Perl keyword ambiguity.

`field` is an `Fp` object. Polynomial and symbol arguments are array references;
polynomial coefficients run from constant term upward, are below p, and have
degree at most 64 (trailing zeros are allowed). `out`, `rows`, `qout` and `rout`
are preallocated array references: reserve enough entries before calling. Output
tails are cleared. Do not alias input and output buffers. A returned polynomial
length counts coefficients, with zero length for the zero polynomial.

Binary words are integers with coordinate i at bit i. Hamming parity occupies
power-of-two positions; BCH and cyclic encoders put parity in low bits. Reed-Solomon
symbols are lowest coefficient first, with parity before the message. Keep integer
inputs within the documented unsigned ranges; use decimal strings for large exact
counts and exponents, without converting results through floating point.

| Module | Function and arguments | Result |
|---|---|---|
| Field | `is_prime(n)` | 1 for prime, 0 otherwise; n in u32 |
| Poly | `degree(a)` | Degree, or undef for zero |
| Poly | `add(field,a,b,out)` | Sum length |
| Poly | `sub(field,a,b,out)` | Difference length |
| Poly | `scale(field,a,c,out)` | Scaled polynomial length |
| Poly | `mul(field,a,b,out)` | Product length (up to 129 entries) |
| Poly | `div_rem(field,a,b,qout,rout)` | List of quotient and remainder lengths; b nonzero |
| Poly | `rem(field,a,b,out)` | Remainder length; b nonzero |
| Poly | `monic(field,a,out)` | Monic polynomial length; a nonzero |
| Poly | `gcd(field,a,b,out)` | Monic gcd length |
| Poly | `eval(field,a,x)` | Value at x |
| Poly | `derivative(field,a,out)` | Derivative length |
| Poly | `mul_mod(field,a,b,m,out)` | Product modulo nonzero m, length |
| Poly | `pow_mod(field,a,e,m,out)` | Power modulo nonzero m, length; e in u64 |
| Irreducible | `is_irreducible(field,f)` | Boolean; f degree 1..64 |
| Irreducible | `order_of_x(field,f)` | Order; f irreducible with nonzero constant |
| Irreducible | `is_primitive(field,f)` | Boolean for maximal order |
| Irreducible | `first_irreducible(field,m,out)` | m+1 coefficients and length; m=1..64 |
| Irreducible | `first_primitive(field,m,out)` | m+1 coefficients and length; m=1..64 |
| Irreducible | `count_irreducible(field,m)` | Exact decimal count, u128 checked |
| Irreducible | `count_primitive(field,m)` | Exact decimal count; p^m-1 fits u64 |
| Sqfree | `squarefree_factorization(field,f,out)` | Count of square-free groups; f nonzero |
| Sqfree | `distinct_degree_factorization(field,f,out)` | Count of degree groups; f nonzero and square-free |
| Factor | `equal_degree_factorization(field,f,d,out)` | Count of monic irreducibles of degree d; f nonconstant, square-free, all factors degree d |
| Factor | `factor(field,f,out)` | Count of monic irreducibles with multiplicities; f nonzero |
| Hamming | `hamming_encode(r,message)` | Word; r=2..6, n=2^r-1, message fits n-r bits |
| Hamming | `hamming_syndrome(r,word)` | XOR of occupied positions; word fits n bits |
| Hamming | `hamming_decode(r,word)` | BinaryDecoded after one-bit correction |
| Hamming | `extended_hamming_encode(r,message)` | Word with high even parity bit |
| Hamming | `extended_hamming_decode(r,word)` | BinaryDecoded; corrects one error, detects two; word fits n+1 bits |
| ReedMuller | `rm_dimension(r,m)` | Dimension k; m=1..6, r=0..m |
| ReedMuller | `rm_generator(r,m,rows)` | Writes k packed binary rows; returns k |
| ReedMuller | `rm_encode(r,m,message)` | Word of 2^m bits; message fits k bits |
| ReedMuller | `rm_decode(r,m,word)` | BinaryDecoded by majority votes; ties fail |
| ReedMuller | `rm1_decode_ml(m,word)` | BinaryDecoded by maximum likelihood; ties choose least codeword |
| ReedMuller | `rm1_decode_soft(m,soft)` | BinaryDecoded from 2^m signed samples, absolute value at most 2^20; positive favors zero |
| ReedSolomon | `rs_generator(field,n,k,alpha,out)` | Generator length n-k+1 |
| ReedSolomon | `rs_encode(field,n,k,alpha,message,out)` | Writes n symbols; returns undef |
| ReedSolomon | `rs_syndromes(field,n,k,alpha,word,out)` | Writes n-k syndromes; returns undef |
| RsDecode | `rs_decode(field,n,k,alpha,word,out)` | Changed symbol count; writes corrected word |
| RsDecode | `rs_decode_erasures(field,n,k,alpha,word,erasures,out)` | Changed count; distinct zero-based erasures, 2e+f <= n-k |
| Bch | `bch_generator(m,prim,t)` | Packed binary generator |
| Bch | `bch_dimension(m,prim,t)` | Dimension k |
| Bch | `bch_encode(m,prim,t,message)` | Systematic word; message fits k bits |
| Bch | `bch_syndromes(m,prim,t,word,out)` | Writes 2t syndromes; returns undef |
| BchDecode | `bch_decode(m,prim,t,word)` | BinaryDecoded within t errors |
| Bch | `qr_generators(n)` | List of two ascending packed generators; n prime in 7..63, n mod 8 = 1 or 7 |
| Bch | `cyclic_encode(n,g,message)` | Word; n=2..63, nonconstant g divides x^n+1, degree less than n |
| Weights | `weight_distribution(field,n,k,generator,out)` | Writes n+1 counts; returns undef; flat row-major k*n generator, n=1..64, k=1..n, p^k <= 2^24 |
| Weights | `krawtchouk(q,n,j,x)` | Signed Math::BigInt, i128 checked; q>=2, n<=64, j,x<=n |
| Weights | `macwilliams(q,n,k,a,out)` | Writes n+1 dual counts; returns undef; a totals q^k, n<=64 |
| Bounds | `sphere_volume(q,n,r)` | Math::BigInt, u128 checked; q>=2, 0<=r<=n |
| Bounds | `singleton_bound(q,n,d)` | Code size upper bound, Math::BigInt |
| Bounds | `hamming_bound(q,n,d)` | Packing upper bound, Math::BigInt |
| Bounds | `gilbert_varshamov_bound(q,n,d)` | Code size lower bound, Math::BigInt |
| Bounds | `plotkin_bound(n,d)` | Binary upper bound, Math::BigInt; n<=2d for even d, n<=2d+1 for odd d |
| Bounds | `griesmer_length(q,k,d)` | Minimum length, Math::BigInt, u64 checked; q>=2, k,d>=1 |

The three q-ary size bounds require q>=2, n>=1 and 1<=d<=n; their results
fit u128. Reed-Solomon requires n=2..64, k=1..n-1, alpha of order n, message
length k and word length n, with symbols below p. Its error-only decoder corrects
up to floor((n-k)/2) errors. BCH requires m=2..6, a primitive binary `prim` of
degree m, t>=1, generator degree below n=2^m-1 and words fitting n bits.
Polynomial searches use height then lower-coefficient integer order; order and
primitive calculations require p^degree-1 to fit u64.

Factor outputs are hash references `{ poly => [...], multiplicity => count }`.
Square-free groups use multiplicity as the repetition count; distinct-degree
groups use it as the irreducible degree. Full and equal-degree factors are sorted
by degree, then lower-coefficient integer. Allocate up to 64 output slots for
factoring. These hashes differ from the standalone `Factor` value class.

Classes below have the same `Math::RiceMath::FiniteFieldsCodes::` prefix. The main
module loads them; they are not exported functions. `ExtField` permits reducible
moduli, so it represents a quotient algebra, which may have zero divisors.

| Class | Method and arguments (after invocant) | Result |
|---|---|---|
| Fp | `new(p)` | Checked prime field, p prime below 2^32 |
| Fp | `modulus()` | p |
| ExtField | `new(field,modulus)` | Quotient algebra; monic modulus degree m=1..32 |
| ExtField | `degree()` | m |
| ExtField | `add(a,b,out)` | Writes m coefficients; returns undef |
| ExtField | `sub(a,b,out)` | Writes m coefficients; returns undef |
| ExtField | `mul(a,b,out)` | Writes m coefficients; returns undef |
| ExtField | `inv(a,out)` | Writes inverse; returns undef; zero divisors fail |
| ExtField | `pow(a,e,out)` | Writes power; returns undef; e in u64 |
| ExtField | `frobenius(a,out)` | Writes p-th power; returns undef |
| ExtField | `trace(a)` | Scalar matrix trace in GF(p) |
| ExtField | `norm(a)` | Scalar matrix determinant in GF(p) |
| ExtField | `min_poly(a,out)` | Writes least monic annihilator, returns length; reserve m+1 entries |
| ExtField | `order(a)` | Math::BigInt order dividing p^m-1, u64 checked; undefined order fails |
| Factor | `new(multiplicity=>v,len=>n,coeffs=>a)` | Value object; defaults are zero, coeffs has 65 zeros |
| Factor | `multiplicity()`, `len()`, `coeffs()` | Stored fields; coeffs is an array reference |
| Factor | `poly()` | First len coefficients as array reference (empty if len>65) |
| BinaryDecoded | `new(codeword=>v,message=>v,errors=>n)` | Value object; fields default to zero |
| BinaryDecoded | `codeword()`, `message()`, `errors()` | Corrected word, message and changed bit count |
| Error and subclasses | `new(named fields)`, `throw(named fields)` | Build exception, or throw it |
| Error and subclasses | `kind()`, `message()` | Variant name and diagnostic text |
| Error::InvalidInput | `name()`, `reason()` | Argument and explanation |
| Error::BufferTooSmall | `name()`, `needed()` | Buffer and required entries |
| Error::NoValue, Error::Overflow | `reason()` | Explanation |

Extension elements have exactly m coefficients below p. The fully qualified
`Math::RiceMath::FiniteFieldsCodes::Types::MAX_DEGREE()` and `MAX_LEN()` return
64 and 65. Decoders return a nearby codeword; beyond their correction radius they
can fail or return another codeword. Soft decoding counts disagreements with the
hard decisions, and breaks maximum-likelihood ties by least codeword.

## Errors

Calls throw objects derived from `Math::RiceMath::FiniteFieldsCodes::Error`:
`InvalidInput`, `BufferTooSmall`, `NoInverse`, `NoValue`, `Overflow` and
`DecodingFailure`. Objects stringify to their diagnostic text. Catch with `eval`,
save `$@` immediately and test `ref` and `->isa`, as the example does. Do not parse
the message to identify the error. Only use output buffers after a successful call.

## Lint and tests

From the repository root, `bash tools/gate.sh` runs syntax checks with
`perl -Iperl/lib -c`, POD checks with `podchecker -warnings -warnings`, the lint
exception format check, `perlcritic --profile perl/.perlcriticrc perl` when
installed, and a perltidy comparison using `perl/.perltidyrc` when installed.
A necessary lint exception uses `## no critic (Policy::Name) -- reason` on the
smallest applicable scope. The gate runs `prove -I perl/lib -r perl/t` when
`Test2::V0` is installed. A successful whole gate ends with `GATE GREEN`.

`perl/t/20-docs.t` checks every exported name, the complete script block, and each
output line below. `perl/t/21-dist.t` copies the manifest files to a temporary
directory outside the checkout, runs `perl Makefile.PL`, `make distcheck` and
`make dist`, and checks the resulting tarball. It skips with a reason if make is
missing. Temporary files are cleaned automatically; packaging leaves the checkout
untouched. Neither packaging command publishes anything.

## Example

This is the complete `perl/examples/example.pl`. Its output is copied from a run
and compared exactly by the documentation test.

```perl
package main;

use strict;
use warnings;
use Carp qw(croak);

use Math::RiceMath::FiniteFieldsCodes qw(is_prime mul hamming_encode singleton_bound);

print 'prime: ', is_prime(17), "\n";
my $field   = Math::RiceMath::FiniteFieldsCodes::Fp->new(5);
my @product = (0) x 3;
mul( $field, [ 1, 1 ], [ 2, 1 ], \@product );
print 'product: ',         join( q{,}, @product ),     "\n";
print 'Hamming word: ',    hamming_encode( 3, 5 ),     "\n";
print 'Singleton bound: ', singleton_bound( 2, 7, 3 ), "\n";
my $success = eval { Math::RiceMath::FiniteFieldsCodes::Fp->new(4); 1 };

if ( !$success ) {
    my $error = $@;
    croak $error
        if !ref $error || !$error->isa('Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput');
    print 'caught: ', $error->kind, ' (', $error->name, ")\n";
}

1;
```

<!-- expected output of perl/examples/example.pl -->

```text
prime: 1
product: 2,3,1
Hamming word: 45
Singleton bound: 32
caught: InvalidInput (p)
```
