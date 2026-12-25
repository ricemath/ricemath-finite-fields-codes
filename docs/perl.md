# Math::RiceMath::FiniteFieldsCodes, for Perl

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. For example, you can encode 4 data bits as 7 bits. If the receiver gets one of the 7 bits wrong, the library finds which bit is wrong and gives back the right 4 bits. Engineers, students and teachers of coding theory use it. So do people who need exact results and not rounded ones. All results are whole numbers, so they are always exact.

The Perl module `Math::RiceMath::FiniteFieldsCodes` is a pure-Perl version of the library. It needs no compiler and no module outside the Perl core.

## Install

Install the module from CPAN with `cpanm Math::RiceMath::FiniteFieldsCodes`. Read the
[module page on MetaCPAN](https://metacpan.org/pod/Math::RiceMath::FiniteFieldsCodes).

- **Supported versions:** Perl 5.20 or newer.
- **Platforms:** any platform that runs Perl 5.20. The code is pure Perl.
- **Needed modules:** only core modules (`Math::BigInt` keeps large numbers exact). The test suite also needs `Test2::V0`.

To run a program with no install, give Perl the library folder from the repository root:

```sh
perl -Iperl/lib perl/examples/example.pl
```

To build the module from this repository, use these commands:

```sh
cd perl
perl Makefile.PL
make
make test
make install
```

Use `perl Makefile.PL INSTALL_BASE=/chosen/path` for a private install. Then add its `lib/perl5` folder to `PERL5LIB`.

Import only the functions that you use:

```perl
use Math::RiceMath::FiniteFieldsCodes qw(is_prime hamming_encode);
```

All functions are also in their own module, for example `Math::RiceMath::FiniteFieldsCodes::Poly::sub`. Use the full name for the two polynomial functions `sub` and `eval`, so that Perl does not read them as keywords.

## Quick start

This program gets results and catches an error. It is the file `perl/examples/example.pl`.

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

This second program shows an error by itself. An error is an object, so you test it with `ref` and `isa`.

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(hamming_encode);

my $ok = eval { hamming_encode( 9, 1 ); 1 };
my $error = $@;
if ( !$ok && ref $error ) {
    print $error->kind, ': ', $error->name, "\n";
}
```

```text
InvalidInput: r
```

## Functions

Each function has its own section below. The table is an index: click a name to go to its section.

| Group | Function | Perl name |
|---|---|---|
| Prime fields | [`Fp->new`](#fp-new) | Fp->new |
| Prime fields | [`Fp->modulus`](#fp-modulus) | $field->modulus |
| Prime fields | [`is_prime`](#is_prime) | is_prime |
| Polynomials over a prime field | [`poly::degree`](#polydegree) | degree |
| Polynomials over a prime field | [`poly::add`](#polyadd) | add |
| Polynomials over a prime field | [`poly::sub`](#polysub) | Poly::sub |
| Polynomials over a prime field | [`poly::scale`](#polyscale) | scale |
| Polynomials over a prime field | [`poly::mul`](#polymul) | mul |
| Polynomials over a prime field | [`poly::div_rem`](#polydiv_rem) | div_rem |
| Polynomials over a prime field | [`poly::rem`](#polyrem) | rem |
| Polynomials over a prime field | [`poly::monic`](#polymonic) | monic |
| Polynomials over a prime field | [`poly::gcd`](#polygcd) | gcd |
| Polynomials over a prime field | [`poly::eval`](#polyeval) | Poly::eval |
| Polynomials over a prime field | [`poly::derivative`](#polyderivative) | derivative |
| Polynomials over a prime field | [`poly::mul_mod`](#polymul_mod) | mul_mod |
| Polynomials over a prime field | [`poly::pow_mod`](#polypow_mod) | pow_mod |
| Extension fields | [`ExtField->new`](#extfield-new) | ExtField->new |
| Extension fields | [`ExtField->add`](#extfield-add) | $ext->add |
| Extension fields | [`ExtField->sub`](#extfield-sub) | $ext->sub |
| Extension fields | [`ExtField->mul`](#extfield-mul) | $ext->mul |
| Extension fields | [`ExtField->inv`](#extfield-inv) | $ext->inv |
| Extension fields | [`ExtField->pow`](#extfield-pow) | $ext->pow |
| Extension fields | [`ExtField->frobenius`](#extfield-frobenius) | $ext->frobenius |
| Extension fields | [`ExtField->trace`](#extfield-trace) | $ext->trace |
| Extension fields | [`ExtField->norm`](#extfield-norm) | $ext->norm |
| Extension fields | [`ExtField->min_poly`](#extfield-min_poly) | $ext->min_poly |
| Extension fields | [`ExtField->order`](#extfield-order) | $ext->order |
| Irreducible and primitive polynomials | [`is_irreducible`](#is_irreducible) | is_irreducible |
| Irreducible and primitive polynomials | [`order_of_x`](#order_of_x) | order_of_x |
| Irreducible and primitive polynomials | [`is_primitive`](#is_primitive) | is_primitive |
| Irreducible and primitive polynomials | [`first_irreducible`](#first_irreducible) | first_irreducible |
| Irreducible and primitive polynomials | [`first_primitive`](#first_primitive) | first_primitive |
| Irreducible and primitive polynomials | [`count_irreducible`](#count_irreducible) | count_irreducible |
| Irreducible and primitive polynomials | [`count_primitive`](#count_primitive) | count_primitive |
| Factoring | [`squarefree_factorization`](#squarefree_factorization) | squarefree_factorization |
| Factoring | [`distinct_degree_factorization`](#distinct_degree_factorization) | distinct_degree_factorization |
| Factoring | [`equal_degree_factorization`](#equal_degree_factorization) | equal_degree_factorization |
| Factoring | [`factor`](#factor) | factor |
| Hamming codes | [`hamming_encode`](#hamming_encode) | hamming_encode |
| Hamming codes | [`hamming_syndrome`](#hamming_syndrome) | hamming_syndrome |
| Hamming codes | [`hamming_decode`](#hamming_decode) | hamming_decode |
| Hamming codes | [`extended_hamming_encode`](#extended_hamming_encode) | extended_hamming_encode |
| Hamming codes | [`extended_hamming_decode`](#extended_hamming_decode) | extended_hamming_decode |
| BCH codes | [`bch_generator`](#bch_generator) | bch_generator |
| BCH codes | [`bch_dimension`](#bch_dimension) | bch_dimension |
| BCH codes | [`bch_encode`](#bch_encode) | bch_encode |
| BCH codes | [`bch_syndromes`](#bch_syndromes) | bch_syndromes |
| BCH codes | [`bch_decode`](#bch_decode) | bch_decode |
| BCH codes | [`qr_generators`](#qr_generators) | qr_generators |
| BCH codes | [`cyclic_encode`](#cyclic_encode) | cyclic_encode |
| Reed-Solomon codes | [`rs_generator`](#rs_generator) | rs_generator |
| Reed-Solomon codes | [`rs_encode`](#rs_encode) | rs_encode |
| Reed-Solomon codes | [`rs_syndromes`](#rs_syndromes) | rs_syndromes |
| Reed-Solomon codes | [`rs_decode`](#rs_decode) | rs_decode |
| Reed-Solomon codes | [`rs_decode_erasures`](#rs_decode_erasures) | rs_decode_erasures |
| Reed-Solomon codes over GF(2^m) | [`gf2m_add`](#gf2m_add) | gf2m_add |
| Reed-Solomon codes over GF(2^m) | [`gf2m_mul`](#gf2m_mul) | gf2m_mul |
| Reed-Solomon codes over GF(2^m) | [`gf2m_pow`](#gf2m_pow) | gf2m_pow |
| Reed-Solomon codes over GF(2^m) | [`gf2m_inv`](#gf2m_inv) | gf2m_inv |
| Reed-Solomon codes over GF(2^m) | [`gf2m_fill_tables`](#gf2m_fill_tables) | gf2m_fill_tables |
| Reed-Solomon codes over GF(2^m) | [`gf2m_mul_tables`](#gf2m_mul_tables) | gf2m_mul_tables |
| Reed-Solomon codes over GF(2^m) | [`rs2m_generator`](#rs2m_generator) | rs2m_generator |
| Reed-Solomon codes over GF(2^m) | [`rs2m_encode`](#rs2m_encode) | rs2m_encode |
| Reed-Solomon codes over GF(2^m) | [`rs2m_syndromes`](#rs2m_syndromes) | rs2m_syndromes |
| Reed-Solomon codes over GF(2^m) | [`rs2m_decode`](#rs2m_decode) | rs2m_decode |
| Reed-Solomon codes over GF(2^m) | [`rs2m_encode_bytes`](#rs2m_encode_bytes) | rs2m_encode_bytes |
| Reed-Solomon codes over GF(2^m) | [`rs2m_syndromes_bytes`](#rs2m_syndromes_bytes) | rs2m_syndromes_bytes |
| Reed-Solomon codes over GF(2^m) | [`rs2m_decode_bytes`](#rs2m_decode_bytes) | rs2m_decode_bytes |
| Reed-Muller codes | [`rm_dimension`](#rm_dimension) | rm_dimension |
| Reed-Muller codes | [`rm_generator`](#rm_generator) | rm_generator |
| Reed-Muller codes | [`rm_encode`](#rm_encode) | rm_encode |
| Reed-Muller codes | [`rm_decode`](#rm_decode) | rm_decode |
| Reed-Muller codes | [`rm1_decode_ml`](#rm1_decode_ml) | rm1_decode_ml |
| Reed-Muller codes | [`rm1_decode_soft`](#rm1_decode_soft) | rm1_decode_soft |
| Bounds | [`sphere_volume`](#sphere_volume) | sphere_volume |
| Bounds | [`singleton_bound`](#singleton_bound) | singleton_bound |
| Bounds | [`hamming_bound`](#hamming_bound) | hamming_bound |
| Bounds | [`gilbert_varshamov_bound`](#gilbert_varshamov_bound) | gilbert_varshamov_bound |
| Bounds | [`plotkin_bound`](#plotkin_bound) | plotkin_bound |
| Bounds | [`griesmer_length`](#griesmer_length) | griesmer_length |
| Weights | [`weight_distribution`](#weight_distribution) | weight_distribution |
| Weights | [`krawtchouk`](#krawtchouk) | krawtchouk |
| Weights | [`macwilliams`](#macwilliams) | macwilliams |
| Number-theoretic transform | [`ntt`](#ntt) | ntt |
| Number-theoretic transform | [`intt`](#intt) | intt |
| Number-theoretic transform | [`convolve_mod`](#convolve_mod) | convolve_mod |

Every function takes plain Perl values. A polynomial is an array reference of coefficients, lowest power first. Each coefficient is below the prime `p`. A polynomial has at most 65 coefficients (degree 64). A packed binary word is an integer: coordinate `i` is bit `i`. An output list (`@out`) must have enough entries before the call. The call clears the entries after the answer. Do not use one list as both input and output.

Not in this language: `Fp->reduce`, `Fp->add`, `Fp->sub`, `Fp->neg`, `Fp->mul`, `Fp->pow`, `Fp->inv`, `Fp->div`, `Fp->order`, `Fp->primitive_root`, `ntt_root`, `convolve_cyclic_mod`

Reed-Solomon over GF(2^m) is in Perl: the functions `gf2m_*` and `rs2m_*` are in the module `Math::RiceMath::FiniteFieldsCodes::Gf2m`. They take the field as `m` and `poly`, not as one `Fp` object.

Reason: `convolve_cyclic_mod` is not ported to Perl in this release. `ntt_root` is not ported because the Perl field class has no primitive-root helper inside the exported API; pass a root that you know, as in the examples.


### `Fp->new`

- **In plain words:** Makes a number system that wraps around at a prime number. You need it first, before you do any other field work.

- **Call:** `Math::RiceMath::FiniteFieldsCodes::Fp->new($p)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `p` | integer | none (a field number) | A prime number from 2 to 4294967295 (it must fit in 32 bits) | a prime; from 2 to 4294967295 |

- **Result:** `Fp` object, the field for arithmetic modulo `p`.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `p` is not a prime.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
print ref($f), q{ }, $f->modulus, "\n";
```

```text
Math::RiceMath::FiniteFieldsCodes::Fp 7
```

- **Method:** It tests `p` with a primality test and stores it.

### `Fp->modulus`

- **In plain words:** Tells you the prime that the field wraps around at. You need it when you must loop over all numbers of the field.

- **Call:** `$field->modulus()`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |

- **Result:** Integer. The prime `p`.

- **Errors:**
  - None. This function does not throw an error for valid values.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
print $f->modulus, "\n";
```

```text
7
```

- **Method:** It returns the stored value.

### `is_prime`

- **In plain words:** Tells you if a number is a prime. You need it before you make a field.

- **Call:** `is_prime($n)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (a count) | A whole number from 0 to 4294967295 | from 0 to 4294967295 |

- **Result:** Integer, 1 for true and 0 for false.

- **Errors:**
  - None. This function does not throw an error for valid values.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(is_prime);

print is_prime(97), q{ }, is_prime(91), "\n";
```

```text
1 0
```

- **Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.


### `poly::degree`

- **In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

- **Call:** `degree(\@a)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `a` | array reference of integers | coefficients, lowest power first | A list of coefficients | see the meaning |

- **Result:** Integer, the highest power with a non-zero coefficient, or `undef` for the zero polynomial.

- **Errors:**
  - None. This function does not throw an error for valid values.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(degree);

print degree( [ 1, 2, 3 ] ), "\n";
print defined degree( [ 0, 0 ] ) ? q{defined} : q{undef}, "\n";
```

```text
2
undef
```

- **Method:** It finds the last coefficient that is not zero.

### `poly::add`

- **In plain words:** Adds two polynomials.

- **Call:** `add($field, \@a, \@b, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `b` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the answer, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(add);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = add( $f, [ 1, 2, 3 ], [ 5, 1 ], \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 3: 6,3,3
```

- **Method:** It adds the coefficients one by one.

### `poly::sub`

- **In plain words:** Subtracts one polynomial from another.

- **Call:** `Math::RiceMath::FiniteFieldsCodes::Poly::sub($field, \@a, \@b, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `b` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the answer, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = Math::RiceMath::FiniteFieldsCodes::Poly::sub( $f, [ 1, 2, 3 ], [ 5, 1 ], \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 3: 3,1,3
```

- **Method:** It subtracts the coefficients one by one.

### `poly::scale`

- **In plain words:** Multiplies each coefficient of a polynomial by one number.

- **Call:** `scale($field, \@a, $c, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | A list of coefficients below `p` | below `p` |
  | `c` | integer | none (a field number) | A number below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the answer, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(scale);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = scale( $f, [ 1, 2, 3 ], 3, \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 3: 3,6,2
```

- **Method:** It multiplies each coefficient by `c`.

### `poly::mul`

- **In plain words:** Multiplies two polynomials.

- **Call:** `mul($field, \@a, \@b, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `b` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the answer, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, the answer has a degree above 64, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(mul);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = mul( $f, [ 1, 2, 3 ], [ 5, 1 ], \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 4: 5,4,3,3
```

- **Method:** It uses the school method, with a sum for each power.

### `poly::div_rem`

- **In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

- **Call:** `div_rem($field, \@a, \@b, \@quotient, \@remainder)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | The polynomial to divide | see the meaning |
  | `b` | array reference of integers | coefficients, lowest power first | The divisor, not zero | not zero |
  | `quotient` | array reference of integers | field numbers (below p) | Lists to hold the answers | see the meaning |
  | `remainder` | array reference of integers | field numbers (below p) | Lists to hold the answers | see the meaning |

- **Result:** A list of two integers: the length of the quotient and the length of the remainder. Each length counts coefficients; the zero polynomial has length 0.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `b` is the zero polynomial, an input is not valid, or an output list is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(div_rem);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @q = (0) x 4;
my @r = (0) x 4;
my ( $ql, $rl ) = div_rem( $f, [ 1, 2, 3 ], [ 5, 1 ], \@q, \@r );
print "q: ", join( q{,}, @q[ 0 .. $ql - 1 ] ), "\n";
print "r: ", join( q{,}, @r[ 0 .. $rl - 1 ] ), "\n";
```

```text
q: 1,3
r: 3
```

- **Method:** It uses polynomial long division.

### `poly::rem`

- **In plain words:** Gives the remainder when you divide one polynomial by another.

- **Call:** `rem($field, \@a, \@b, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | The polynomial to divide | see the meaning |
  | `b` | array reference of integers | coefficients, lowest power first | The divisor, not zero | not zero |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the remainder, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `b` is the zero polynomial, an input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rem);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = rem( $f, [ 1, 2, 3 ], [ 5, 1 ], \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 1: 3
```

- **Method:** It does long division and keeps the remainder.

### `poly::monic`

- **In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

- **Call:** `monic($field, \@a, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | A list of coefficients below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the answer, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(monic);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = monic( $f, [ 1, 2, 3 ], \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 3: 5,3,1
```

- **Method:** It multiplies by the inverse of the highest coefficient.

### `poly::gcd`

- **In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

- **Call:** `gcd($field, \@a, \@b, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `b` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the answer (a monic polynomial), written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(gcd);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = gcd( $f, [ 5, 6, 1 ], [ 5, 1 ], \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 2: 5,1
```

- **Method:** It uses the Euclidean algorithm.

### `poly::eval`

- **In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

- **Call:** `Math::RiceMath::FiniteFieldsCodes::Poly::eval($field, \@a, $x)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | A list of coefficients below `p` | below `p` |
  | `x` | integer | none (a field number) | A number below `p` | below `p` |

- **Result:** Integer. A number from 0 to `p` - 1.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
print Math::RiceMath::FiniteFieldsCodes::Poly::eval( $f, [ 1, 2, 3 ], 2 ), "\n";
```

```text
3
```

- **Method:** It uses Horner's rule.

### `poly::derivative`

- **In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

- **Call:** `derivative($field, \@a, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | A list of coefficients below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the answer, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(derivative);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = derivative( $f, [ 1, 2, 3 ], \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 2: 2,6
```

- **Method:** It multiplies each coefficient by its power and lowers the power by 1.

### `poly::mul_mod`

- **In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

- **Call:** `mul_mod($field, \@a, \@b, \@m, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `b` | array reference of integers | coefficients, lowest power first | Lists of coefficients below `p` | below `p` |
  | `m` | array reference of integers | none (a count) | The modulus polynomial, not zero | not zero |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the answer, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is the zero polynomial, an input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(mul_mod);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = mul_mod( $f, [ 1, 2, 3 ], [ 5, 1 ], [ 1, 0, 1 ], \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 2: 2,1
```

- **Method:** It multiplies and then takes the remainder.

### `poly::pow_mod`

- **In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

- **Call:** `pow_mod($field, \@a, $e, \@m, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | A list of coefficients below `p` | below `p` |
  | `e` | integer | none (a count) | The power, from 0 to 2^64 - 1 | from 0 to 2^64 - 1 |
  | `m` | array reference of integers | none (a count) | The modulus polynomial, not zero | not zero |
  | `out` | array reference of integers | field numbers (below p) | A list to hold the answer | see the meaning |

- **Result:** Integer. The length of the answer, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is the zero polynomial, an input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(pow_mod);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 8;
my $len = pow_mod( $f, [ 1, 1 ], 5, [ 1, 0, 1 ], \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 2: 3,3
```

- **Method:** It uses repeated squaring with a remainder at each step.


### `ExtField->new`

- **In plain words:** Makes a larger number system from a small field and a polynomial. You need it when a prime field is too small.

- **Call:** `Math::RiceMath::FiniteFieldsCodes::ExtField->new($field, \@modulus)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `modulus` | array reference of integers | coefficients, lowest power first | A monic polynomial (highest coefficient 1) of degree 1 to 32 with coefficients below `p` | below `p` |

- **Result:** `ExtField` object, the extension field.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The modulus is not monic, its degree is outside 1 to 32, a coefficient is not below `p`, or the polynomial is not irreducible.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
print ref($x), q{ degree }, $x->degree, "\n";
```

```text
Math::RiceMath::FiniteFieldsCodes::ExtField degree 2
```

- **Method:** It checks the polynomial and stores it.

### `ExtField->add`

- **In plain words:** Adds two elements of an extension field.

- **Call:** `$ext->add(\@a, \@b, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | Elements of the field | see the meaning |
  | `b` | array reference of integers | coefficients, lowest power first | Elements of the field | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list of `m` places | see the meaning |

- **Result:** The sum, written to `out`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input has a wrong length or a coefficient that is not below `p`, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
my @out = (0) x 2;
$x->add( [ 1, 2 ], [ 2, 2 ], \@out );
print join( q{,}, @out ), "\n";
```

```text
0,1
```

- **Method:** It adds the coefficients one by one.

### `ExtField->sub`

- **In plain words:** Subtracts one element of an extension field from another.

- **Call:** `$ext->sub(\@a, \@b, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | Elements of the field | see the meaning |
  | `b` | array reference of integers | coefficients, lowest power first | Elements of the field | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list of `m` places | see the meaning |

- **Result:** The difference, written to `out`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input has a wrong length or a coefficient that is not below `p`, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
my @out = (0) x 2;
$x->sub( [ 1, 2 ], [ 2, 2 ], \@out );
print join( q{,}, @out ), "\n";
```

```text
2,0
```

- **Method:** It subtracts the coefficients one by one.

### `ExtField->mul`

- **In plain words:** Multiplies two elements of an extension field.

- **Call:** `$ext->mul(\@a, \@b, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | Elements of the field | see the meaning |
  | `b` | array reference of integers | coefficients, lowest power first | Elements of the field | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list of `m` places | see the meaning |

- **Result:** The product, written to `out`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input has a wrong length or a coefficient that is not below `p`, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
my @out = (0) x 2;
$x->mul( [ 1, 2 ], [ 2, 2 ], \@out );
print join( q{,}, @out ), "\n";
```

```text
1,0
```

- **Method:** It multiplies the polynomials and takes the remainder by the modulus.

### `ExtField->inv`

- **In plain words:** Finds the element that you multiply by the input to get 1. You need it to divide.

- **Call:** `$ext->inv(\@a, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | An element of the field | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list of `m` places | see the meaning |

- **Result:** The inverse, written to `out`. The call returns `undef`.

- **Errors:**
  - `NoInverse`: The value has no inverse. Do not use zero.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `a` is zero, or an input is not valid.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
my @out = (0) x 2;
$x->inv( [ 1, 2 ], \@out );
print join( q{,}, @out ), "\n";
```

```text
2,2
```

- **Method:** It uses the extended Euclidean algorithm for polynomials.

### `ExtField->pow`

- **In plain words:** Multiplies an element by itself many times.

- **Call:** `$ext->pow(\@a, $e, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | An element of the field | see the meaning |
  | `e` | integer | none (a count) | The power, from 0 to 2^64 - 1 | from 0 to 2^64 - 1 |
  | `out` | array reference of integers | field numbers (below p) | A list of `m` places | see the meaning |

- **Result:** The power, written to `out`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
my @out = (0) x 2;
$x->pow( [ 1, 2 ], 5, \@out );
print join( q{,}, @out ), "\n";
```

```text
2,1
```

- **Method:** It uses repeated squaring.

### `ExtField->frobenius`

- **In plain words:** Raises an element to the power `p`. This map keeps sums and products, and you need it to study roots of polynomials.

- **Call:** `$ext->frobenius(\@a, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | An element of the field | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list of `m` places | see the meaning |

- **Result:** The element to the power `p`, written to `out`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
my @out = (0) x 2;
$x->frobenius( [ 1, 2 ], \@out );
print join( q{,}, @out ), "\n";
```

```text
1,1
```

- **Method:** It uses the power function with the exponent `p`.

### `ExtField->trace`

- **In plain words:** Gives one number of the small field that sums up an element of the large field.

- **Call:** `$ext->trace(\@a)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | An element of the field | see the meaning |

- **Result:** Integer. A number from 0 to `p` - 1.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
print $x->trace( [ 1, 2 ] ), "\n";
```

```text
2
```

- **Method:** It adds the element and its images under the Frobenius map.

### `ExtField->norm`

- **In plain words:** Gives one number of the small field that is the product of an element and its conjugates.

- **Call:** `$ext->norm(\@a)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | An element of the field | see the meaning |

- **Result:** Integer. A number from 0 to `p` - 1.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
print $x->norm( [ 1, 2 ] ), "\n";
```

```text
2
```

- **Method:** It multiplies the element by its images under the Frobenius map.

### `ExtField->min_poly`

- **In plain words:** Finds the smallest polynomial over the small field that has the element as a root. You need it to build BCH codes.

- **Call:** `$ext->min_poly(\@a, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | An element of the field | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list that holds the polynomial | see the meaning |

- **Result:** Integer. The length of the polynomial, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
my @poly = (0) x 3;
my $len = $x->min_poly( [ 1, 2 ], \@poly );
print "length $len: ", join( q{,}, @poly[ 0 .. $len - 1 ] ), "\n";
```

```text
length 3: 2,1,1
```

- **Method:** It multiplies the factors `x` minus each conjugate of the element.

### `ExtField->order`

- **In plain words:** Tells you how many times you must multiply an element by itself to get 1.

- **Call:** `$ext->order(\@a)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `ext` | `ExtField` object | none | A field | see the meaning |
  | `a` | array reference of integers | coefficients, lowest power first | A non-zero element of the field | non-zero |

- **Result:** `Math::BigInt` object. A whole number.

- **Errors:**
  - `NoInverse`: The value has no inverse. Do not use zero.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `a` is zero, or an input is not valid.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes ();

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(3);
my $x = Math::RiceMath::FiniteFieldsCodes::ExtField->new( $f, [ 1, 0, 1 ] );
print $x->order( [ 1, 2 ] ), "\n";
```

```text
8
```

- **Method:** It starts from the size of the group and removes each prime factor that it can.


### `is_irreducible`

- **In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

- **Call:** `is_irreducible($field, \@f)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `f` | array reference of integers | coefficients, lowest power first | A list of coefficients below `p`, with degree from 1 to 64 | below `p`; from 1 to 64 |

- **Result:** Integer, 1 for true and 0 for false.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The degree of `f` is below 1, or a coefficient is not below `p`.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(is_irreducible);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
print is_irreducible( $f, [ 1, 0, 1 ] ), q{ }, is_irreducible( $f, [ 6, 0, 1 ] ), "\n";
```

```text
1 0
```

- **Method:** It uses the test of Rabin with powers of `x`.

### `order_of_x`

- **In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

- **Call:** `order_of_x($field, \@f)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `f` | array reference of integers | coefficients, lowest power first | A polynomial with a non-zero constant coefficient | non-zero |

- **Result:** Integer. A whole number.

- **Errors:**
  - `NoValue`: No answer exists for these values. Change the inputs.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `x` has no order modulo `f`.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(order_of_x);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
print order_of_x( $f, [ 1, 0, 1 ] ), "\n";
```

```text
4
```

- **Method:** It finds the order from the prime factors of the size of the group.

### `is_primitive`

- **In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

- **Call:** `is_primitive($field, \@f)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `f` | array reference of integers | coefficients, lowest power first | A list of coefficients below `p`, with degree `m` from 1 to 64 | below `p`; from 1 to 64 |

- **Result:** Integer, 1 for true and 0 for false.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(is_primitive);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
print is_primitive( $f, [ 1, 0, 1 ] ), q{ }, is_primitive( $f, [ 3, 1, 1 ] ), "\n";
```

```text
0 1
```

- **Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### `first_irreducible`

- **In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

- **Call:** `first_irreducible($field, $m, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `m` | integer | none (a count) | The degree, from 1 to 64 | from 1 to 64 |
  | `out` | array reference of integers | field numbers (below p) | A list of at least `m` + 1 places | see the meaning |

- **Result:** Integer. The length of the polynomial, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is outside 1 to 64, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(first_irreducible);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(2);
my @out = (0) x 4;
my $len = first_irreducible( $f, 3, \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 4: 1,1,0,1
```

- **Method:** It tries monic polynomials in order and tests each one.

### `first_primitive`

- **In plain words:** Finds the first primitive polynomial of a given degree.

- **Call:** `first_primitive($field, $m, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `m` | integer | none (a count) | The degree, from 1 to 64 | from 1 to 64 |
  | `out` | array reference of integers | field numbers (below p) | A list of at least `m` + 1 places | see the meaning |

- **Result:** Integer. The length of the polynomial, written to `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is outside 1 to 64, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(first_primitive);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(2);
my @out = (0) x 4;
my $len = first_primitive( $f, 3, \@out );
print "length $len: ", join( q{,}, @out[ 0 .. $len - 1 ] ), "\n";
```

```text
length 4: 1,1,0,1
```

- **Method:** It tries monic polynomials in order and tests each one.

### `count_irreducible`

- **In plain words:** Counts the monic irreducible polynomials of a given degree over the field.

- **Call:** `count_irreducible($field, $m)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `m` | integer | none (a count) | The degree, from 1 to 64 | from 1 to 64 |

- **Result:** `Math::BigInt` object. The exact count. It is a decimal number.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is outside 1 to 64 (InvalidInput), or the count does not fit 128 bits (Overflow).

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(count_irreducible);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
print count_irreducible( $f, 2 ), "\n";
```

```text
21
```

- **Method:** It sums the Moebius function over the divisors of `m` with the powers of `p`.

### `count_primitive`

- **In plain words:** Counts the primitive polynomials of a given degree over the field.

- **Call:** `count_primitive($field, $m)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `m` | integer | none (a count) | The degree, from 1 to 64, with `p^m - 1` below 2^64 | from 1 to 64,; below 2 |

- **Result:** `Math::BigInt` object. The exact count. It is a decimal number.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is outside its range (InvalidInput), or `p^m - 1` does not fit 64 bits (Overflow).

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(count_primitive);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
print count_primitive( $f, 2 ), "\n";
```

```text
8
```

- **Method:** It uses the Euler totient of `p^m - 1`, divided by `m`.


### `gf2m_add`

- **In plain words:** Adds two symbols of GF(2^m). The sum is the bitwise exclusive or.

- **Call:** `gf2m_add($m, $poly, $a, $b)`

- **Inputs:** `m`, `poly`; `a` and `b`, symbols below `2^m`.

- **Result:** The sum, one integer.

- **Errors:** `m`, `poly` or a symbol is not valid (`InvalidInput`).

### `gf2m_mul`

- **In plain words:** Multiplies two symbols of GF(2^m) modulo the field polynomial.

- **Call:** `gf2m_mul($m, $poly, $a, $b)`

- **Inputs:** `m`, `poly`; `a` and `b`, symbols below `2^m`.

- **Result:** The product, one integer.

- **Errors:** `m`, `poly` or a symbol is not valid (`InvalidInput`).

### `gf2m_pow`

- **In plain words:** Raises a symbol of GF(2^m) to a power.

- **Call:** `gf2m_pow($m, $poly, $a, $e)`

- **Inputs:** `m`, `poly`; `a`, a symbol; `e`, the exponent (0 to 2^64-1).

- **Result:** The power, one integer.

- **Errors:** `m`, `poly`, `a` or `e` is not valid (`InvalidInput`).

### `gf2m_inv`

- **In plain words:** Gives the inverse of a non-zero symbol of GF(2^m).

- **Call:** `gf2m_inv($m, $poly, $a)`

- **Inputs:** `m`, `poly`; `a`, a symbol.

- **Result:** The inverse, one integer.

- **Errors:** `a` is zero (`NoInverse`), or an input is not valid (`InvalidInput`).

### `gf2m_fill_tables`

- **In plain words:** Makes the exponent table and the logarithm table of GF(2^m).

- **Call:** `gf2m_fill_tables($m, $poly, \@exp, \@log)`

- **Inputs:** `m`, `poly`; `exp`, a list of `2^m - 1` places; `log`, a list of `2^m` places.

- **Result:** The tables, written to `exp` and `log`. The call returns `undef`.

- **Errors:** A list is too short (`BufferTooSmall`), or `m` or `poly` is not valid (`InvalidInput`).

### `gf2m_mul_tables`

- **In plain words:** Multiplies two symbols with the tables of `gf2m_fill_tables`.

- **Call:** `gf2m_mul_tables($m, $poly, \@exp, \@log, $a, $b)`

- **Inputs:** `m`, `poly`; the two tables; `a` and `b`, symbols.

- **Result:** The product, one integer.

- **Errors:** A table is too short, or an input is not valid (`InvalidInput`).

### `rs2m_generator`

- **In plain words:** Gives the generator polynomial of a Reed-Solomon code over GF(2^m), lowest power first.

- **Call:** `rs2m_generator($m, $poly, $parity, $first_root, \@out)`

- **Inputs:** `m`, `poly`; `parity`, the number of check symbols `n - k`; `first_root`, the exponent of the first root; `out`, a list of `parity + 1` places.

- **Result:** The coefficients, written to `out`. The call returns their count, `parity + 1`.

- **Errors:** The field or the code is not valid (`InvalidInput`), or `out` is too short (`BufferTooSmall`).

### `rs2m_encode`

- **In plain words:** Turns a message into a Reed-Solomon codeword over GF(2^m). The check symbols come first.

- **Call:** `rs2m_encode($m, $poly, $n, $k, $first_root, \@message, \@out)`

- **Inputs:** `m`, `poly`, `n`, `k`, `first_root`; `message`, `k` symbols; `out`, a list of `n` places.

- **Result:** The codeword, written to `out`. The call returns `undef`.

- **Errors:** The code or the message is not valid (`InvalidInput`), or `out` is too short (`BufferTooSmall`).

### `rs2m_syndromes`

- **In plain words:** Computes the `n - k` check values of a word over GF(2^m). They are all zero when the word has no damage.

- **Call:** `rs2m_syndromes($m, $poly, $n, $k, $first_root, \@word, \@out)`

- **Inputs:** `m`, `poly`, `n`, `k`, `first_root`; `word`, `n` symbols; `out`, a list of `n - k` places.

- **Result:** The values, written to `out`. The call returns `undef`.

- **Errors:** The code or the word is not valid (`InvalidInput`), or `out` is too short (`BufferTooSmall`).

### `rs2m_decode`

- **In plain words:** Corrects errors and known erasures of a Reed-Solomon word over GF(2^m).

- **Call:** `rs2m_decode($m, $poly, $n, $k, $first_root, \@word, \@erasures, \@out)`

- **Inputs:** `m`, `poly`, `n`, `k`, `first_root`; `word`, `n` symbols; `erasures`, the erased places (each below `n`, at most `n - k`); `out`, a list of `n` places.

- **Result:** The corrected word, written to `out`. The call returns the number of symbols that changed.

- **Errors:** The input is not valid (`InvalidInput`), `out` is too short (`BufferTooSmall`), or the word has too many errors (`DecodingFailure`).

### `rs2m_encode_bytes`

- **In plain words:** The byte version of `rs2m_encode`, for the field with 256 elements.

- **Call:** `rs2m_encode_bytes($m, $poly, $n, $k, $first_root, \@message, \@out)`

- **Inputs:** As `rs2m_encode`, with `m` = 8 and byte values 0 to 255.

- **Result:** As `rs2m_encode`.

- **Errors:** As `rs2m_encode`, or `m` is not 8 (`InvalidInput`).

### `rs2m_syndromes_bytes`

- **In plain words:** The byte version of `rs2m_syndromes`, for the field with 256 elements.

- **Call:** `rs2m_syndromes_bytes($m, $poly, $n, $k, $first_root, \@word, \@out)`

- **Inputs:** As `rs2m_syndromes`, with `m` = 8 and byte values.

- **Result:** As `rs2m_syndromes`.

- **Errors:** As `rs2m_syndromes`, or `m` is not 8 (`InvalidInput`).

### `rs2m_decode_bytes`

- **In plain words:** The byte version of `rs2m_decode`, for the field with 256 elements.

- **Call:** `rs2m_decode_bytes($m, $poly, $n, $k, $first_root, \@word, \@erasures, \@out)`

- **Inputs:** As `rs2m_decode`, with `m` = 8 and byte values.

- **Result:** As `rs2m_decode`.

- **Errors:** As `rs2m_decode`, or `m` is not 8 (`InvalidInput`).

### `squarefree_factorization`

- **In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

- **Call:** `squarefree_factorization($field, \@f, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `f` | array reference of integers | coefficients, lowest power first | A non-zero polynomial | non-zero |
  | `out` | array reference of integers | field numbers (below p) | A list of factor entries | see the meaning |

- **Result:** Integer: the number of entries written to `@out`. Each entry is a hash reference with two fields: `poly` (array reference of coefficients, lowest power first) and `multiplicity` (integer). Give `@out` 64 hash references.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(squarefree_factorization);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = map { {} } 1 .. 64;
my $count = squarefree_factorization( $f, [ 1, 0, 6, 0, 0, 1 ], \@out );
for my $i ( 0 .. $count - 1 ) {
    print $out[$i]{multiplicity}, q{ x }, join( q{,}, @{ $out[$i]{poly} } ), "\n";
}
```

```text
1 x 2,5,3,1
2 x 2,1
```

- **Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

### `distinct_degree_factorization`

- **In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

- **Call:** `distinct_degree_factorization($field, \@f, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `f` | array reference of integers | coefficients, lowest power first | A non-zero polynomial without a repeated factor | non-zero |
  | `out` | array reference of integers | field numbers (below p) | A list of factor entries | see the meaning |

- **Result:** Integer: the number of entries written to `@out`. Each entry is a hash reference with two fields: `poly` (array reference of coefficients, lowest power first) and `multiplicity` (integer). For this call, `multiplicity` is the degree of the factors in the group. Give `@out` 64 hash references.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `f` has a repeated factor, an input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(distinct_degree_factorization);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = map { {} } 1 .. 64;
my $count = distinct_degree_factorization( $f, [ 6, 0, 0, 1 ], \@out );
for my $i ( 0 .. $count - 1 ) {
    print $out[$i]{multiplicity}, q{ x }, join( q{,}, @{ $out[$i]{poly} } ), "\n";
}
```

```text
1 x 6,0,0,1
```

- **Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

### `equal_degree_factorization`

- **In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

- **Call:** `equal_degree_factorization($field, \@f, $d, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `f` | array reference of integers | coefficients, lowest power first | A non-constant polynomial without a repeated factor | see the meaning |
  | `d` | integer | none (a count) | The degree of each factor, which divides the degree of `f` | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list of factor entries | see the meaning |

- **Result:** Integer: the number of entries written to `@out`. Each entry is a hash reference with two fields: `poly` (array reference of coefficients, lowest power first) and `multiplicity` (integer). Give `@out` 64 hash references.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(equal_degree_factorization);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = map { {} } 1 .. 64;
my $count = equal_degree_factorization( $f, [ 6, 0, 0, 1 ], 1, \@out );
for my $i ( 0 .. $count - 1 ) {
    print $out[$i]{multiplicity}, q{ x }, join( q{,}, @{ $out[$i]{poly} } ), "\n";
}
```

```text
1 x 3,1
1 x 5,1
1 x 6,1
```

- **Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

### `factor`

- **In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

- **Call:** `factor($field, \@f, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `f` | array reference of integers | coefficients, lowest power first | A non-zero polynomial of degree at most 64 | non-zero; at most 64 |
  | `out` | array reference of integers | field numbers (below p) | A list of factor entries | see the meaning |

- **Result:** Integer: the number of entries written to `@out`. Each entry is a hash reference with two fields: `poly` (array reference of coefficients, lowest power first) and `multiplicity` (integer). Give `@out` 64 hash references.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is not valid, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(factor);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = map { {} } 1 .. 64;
my $count = factor( $f, [ 6, 0, 0, 1 ], \@out );
for my $i ( 0 .. $count - 1 ) {
    print $out[$i]{multiplicity}, q{ x }, join( q{,}, @{ $out[$i]{poly} } ), "\n";
}
```

```text
1 x 3,1
1 x 5,1
1 x 6,1
```

- **Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.


### `hamming_encode`

- **In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

- **Call:** `hamming_encode($r, $message)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | integer | none (a count) | The number of check bits, from 2 to 6 | from 2 to 6 |
  | `message` | integer (packed bits) | bits (bit i is coordinate i) | A number with `2^r - r - 1` bits | see the meaning |

- **Result:** Integer. A codeword of `2^r - 1` bits.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `r` is outside 2 to 6, or `message` has too many bits.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(hamming_encode);

print hamming_encode( 3, 5 ), "\n";
```

```text
45
```

- **Method:** It places the data bits and sets each check bit to the parity of its group.

### `hamming_syndrome`

- **In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

- **Call:** `hamming_syndrome($r, $word)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | integer | none (a count) | From 2 to 6 | from 2 to 6 |
  | `word` | integer (packed bits) | bits (bit i is coordinate i) | A number with `2^r - 1` bits | see the meaning |

- **Result:** Integer. A number from 0 to `2^r - 1`.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `r` is outside 2 to 6, or `word` has too many bits.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(hamming_syndrome);

print hamming_syndrome( 3, 45 ), q{ }, hamming_syndrome( 3, 41 ), "\n";
```

```text
0 3
```

- **Method:** It adds, with exclusive or, the positions of all bits that are set.

### `hamming_decode`

- **In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

- **Call:** `hamming_decode($r, $word)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | integer | none (a count) | From 2 to 6 | from 2 to 6 |
  | `word` | integer (packed bits) | bits (bit i is coordinate i) | A number with `2^r - 1` bits | see the meaning |

- **Result:** `BinaryDecoded` object. Its fields are:
  - `codeword()`: the repaired codeword, an integer of bits.
  - `message()`: the message, an integer of bits.
  - `errors()`: the number of changed bits, an integer.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `r` is outside 2 to 6, or `word` has too many bits.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(hamming_decode);

my $d = hamming_decode( 3, 41 );
print join( q{ }, $d->codeword, $d->message, $d->errors ), "\n";
```

```text
45 5 1
```

- **Method:** It computes the syndrome and flips the bit that it points to.

### `extended_hamming_encode`

- **In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

- **Call:** `extended_hamming_encode($r, $message)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | integer | none (a count) | From 2 to 6 | from 2 to 6 |
  | `message` | integer (packed bits) | bits (bit i is coordinate i) | A number with `2^r - r - 1` bits | see the meaning |

- **Result:** Integer. A codeword of `2^r` bits.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `r` is outside 2 to 6, or `message` has too many bits.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(extended_hamming_encode);

print extended_hamming_encode( 3, 5 ), "\n";
```

```text
45
```

- **Method:** It encodes with Hamming and adds an overall parity bit.

### `extended_hamming_decode`

- **In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

- **Call:** `extended_hamming_decode($r, $word)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | integer | none (a count) | From 2 to 6 | from 2 to 6 |
  | `word` | integer (packed bits) | bits (bit i is coordinate i) | A number with `2^r` bits | see the meaning |

- **Result:** `BinaryDecoded` object. Its fields are:
  - `codeword()`: the repaired codeword, an integer of bits.
  - `message()`: the message, an integer of bits.
  - `errors()`: the number of changed bits, an integer.

- **Errors:**
  - `DecodingFailure`: The word has more damage than the code can repair. Ask for the word again.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(extended_hamming_decode extended_hamming_encode);

my $d = extended_hamming_decode( 3, extended_hamming_encode( 3, 5 ) ^ 4 );
print join( q{ }, $d->codeword, $d->message, $d->errors ), "\n";
```

```text
45 5 1
```

- **Method:** It compares the syndrome with the overall parity.


### `bch_generator`

- **In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

- **Call:** `bch_generator($m, $prim, $t)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | integer | none (a count) | From 2 to 6 | from 2 to 6 |
  | `prim` | integer (packed bits) | bits (bit i is coordinate i) | A primitive polynomial of degree `m`, written as bits | see the meaning |
  | `t` | integer | none (a count) | The number of bit errors to repair | see the meaning |

- **Result:** Integer. The generator polynomial, written as bits.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(bch_generator);

print bch_generator( 3, 11, 1 ), "\n";
```

```text
11
```

- **Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### `bch_dimension`

- **In plain words:** Tells you how many message bits one word of a BCH code holds.

- **Call:** `bch_dimension($m, $prim, $t)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | integer | none (a count) | From 2 to 6 | from 2 to 6 |
  | `prim` | integer (packed bits) | bits (bit i is coordinate i) | A primitive polynomial of degree `m` | see the meaning |
  | `t` | integer | none (a count) | The number of errors to repair | see the meaning |

- **Result:** Integer. The number of message bits, `n` minus the degree of the generator.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The code is not valid, as for the generator.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(bch_dimension);

print bch_dimension( 3, 11, 1 ), "\n";
```

```text
4
```

- **Method:** It subtracts the generator degree from `n`.

### `bch_encode`

- **In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

- **Call:** `bch_encode($m, $prim, $t, $message)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | integer | none (a count) | From 2 to 6 | from 2 to 6 |
  | `prim` | integer (packed bits) | bits (bit i is coordinate i) | The prim argument. | see the meaning |
  | `t` | integer | none (a count) | The t argument. | see the meaning |
  | `message` | integer (packed bits) | bits (bit i is coordinate i) | A number below `2^k`, where `k` is the dimension | below `2 |

- **Result:** Integer. A codeword of `n` bits.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The code is not valid, or the message is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(bch_encode);

print bch_encode( 3, 11, 1, 5 ), "\n";
```

```text
44
```

- **Method:** It shifts the message, divides by the generator and appends the remainder.

### `bch_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

- **Call:** `bch_syndromes($m, $prim, $t, $word, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | integer | none (a count) | From 2 to 6 | from 2 to 6 |
  | `prim` | integer (packed bits) | bits (bit i is coordinate i) | The prim argument. | see the meaning |
  | `t` | integer | none (a count) | The t argument. | see the meaning |
  | `word` | integer (packed bits) | bits (bit i is coordinate i) | A number below `2^n` | below `2 |
  | `out` | array reference of integers | integers | A list for `2t` values | see the meaning |

- **Result:** The values, written to `out`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The code is not valid, the word is too large, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(bch_encode bch_syndromes);

my @out = (0) x 2;
bch_syndromes( 3, 11, 1, bch_encode( 3, 11, 1, 5 ) ^ 4, \@out );
print join( q{,}, @out ), "\n";
```

```text
4,6
```

- **Method:** It puts the powers of the root into the word polynomial.

### `bch_decode`

- **In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

- **Call:** `bch_decode($m, $prim, $t, $word)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | integer | none (a count) | From 2 to 6 | from 2 to 6 |
  | `prim` | integer (packed bits) | bits (bit i is coordinate i) | The prim argument. | see the meaning |
  | `t` | integer | none (a count) | The t argument. | see the meaning |
  | `word` | integer (packed bits) | bits (bit i is coordinate i) | A number below `2^n` | below `2 |

- **Result:** `BinaryDecoded` object. Its fields are:
  - `codeword()`: the repaired codeword, an integer of bits.
  - `message()`: the message, an integer of bits.
  - `errors()`: the number of changed bits, an integer.

- **Errors:**
  - `DecodingFailure`: The word has more damage than the code can repair. Ask for the word again.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The code is not valid, the word is too large, or there are more than `t` wrong bits.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(bch_decode bch_encode);

my $d = bch_decode( 3, 11, 1, bch_encode( 3, 11, 1, 5 ) ^ 4 );
print join( q{ }, $d->codeword, $d->message, $d->errors ), "\n";
```

```text
44 5 1
```

- **Method:** It finds the error positions from the syndromes and flips those bits.

### `qr_generators`

- **In plain words:** Gives the two generator polynomials of the binary quadratic-residue code of a prime length.

- **Call:** `qr_generators($n)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (a count) | A prime from 7 to 63 with `n` mod 8 equal to 1 or 7 | a prime; from 7 to 63 |

- **Result:** A list of two integers (packed generators), the smaller first.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `n` is not valid (InvalidInput), or the generators are not found (NoValue).

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(qr_generators);

print join( q{,}, qr_generators(7) ), "\n";
```

```text
11,13
```

- **Method:** It builds the generators from the quadratic residues modulo `n`.

### `cyclic_encode`

- **In plain words:** Encodes a message with a binary cyclic code that you describe by its generator polynomial.

- **Call:** `cyclic_encode($n, $g, $message)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (a count) | From 2 to 63 | from 2 to 63 |
  | `g` | integer (packed bits) | bits (bit i is coordinate i) | A packed generator that is not constant, has a degree below `n` and divides `x^n + 1` | below `n` |
  | `message` | integer (packed bits) | bits (bit i is coordinate i) | A number below `2^(n - degree of g)` | below `2 |

- **Result:** Integer. A codeword of `n` bits.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `n` or `g` is not valid, or the message is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(cyclic_encode);

print cyclic_encode( 7, 11, 5 ), "\n";
```

```text
44
```

- **Method:** It multiplies the message by `g` and puts the check bits in the low places.


### `rs_generator`

- **In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

- **Call:** `rs_generator($field, $n, $k, $alpha, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `n` | integer | none (a count) | The length, from 2 to 64 | from 2 to 64 |
  | `k` | integer | none (a count) | The number of message symbols, from 1 to `n` - 1 | from 1 to `n` - 1 |
  | `alpha` | integer | none (a field number) | A number of order `n` | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list of `n - k + 1` places | see the meaning |

- **Result:** Integer, the length of the generator, written to `@out` as coefficients. The generator has `n - k + 1` coefficients.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rs_generator);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @out = (0) x 3;
my $len = rs_generator( $f, 6, 4, 3, \@out );
print "length $len: ", join( q{,}, @out ), "\n";
```

```text
length 3: 6,2,1
```

- **Method:** It multiplies the factors `x` minus a power of `alpha`.

### `rs_encode`

- **In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

- **Call:** `rs_encode($field, $n, $k, $alpha, \@message, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `n` | integer | none (a count) | The n argument. | see the meaning |
  | `k` | integer | none (a count) | The k argument. | see the meaning |
  | `alpha` | integer | none (a field number) | The alpha argument. | see the meaning |
  | `message` | array reference of integers | field symbols | `k` symbols below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list of `n` places | see the meaning |

- **Result:** The codeword, written to `out`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The code is not valid, a symbol is not below `p`, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rs_encode);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @cw = (0) x 6;
rs_encode( $f, 6, 4, 3, [ 1, 2, 3, 4 ], \@cw );
print join( q{,}, @cw ), "\n";
```

```text
1,3,1,2,3,4
```

- **Method:** It divides the shifted message by the generator and subtracts the remainder.

### `rs_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

- **Call:** `rs_syndromes($field, $n, $k, $alpha, \@word, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `n` | integer | none (a count) | The n argument. | see the meaning |
  | `k` | integer | none (a count) | The k argument. | see the meaning |
  | `alpha` | integer | none (a field number) | The alpha argument. | see the meaning |
  | `word` | array reference of integers | field symbols | `n` symbols below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list of `n - k` places | see the meaning |

- **Result:** The values, written to `out`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The code is not valid, the word has a wrong length or symbol, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rs_encode rs_syndromes);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @cw = (0) x 6;
rs_encode( $f, 6, 4, 3, [ 1, 2, 3, 4 ], \@cw );
my @syn = (0) x 2;
rs_syndromes( $f, 6, 4, 3, \@cw, \@syn );
print join( q{,}, @syn ), "\n";
$cw[0] = ( $cw[0] + 1 ) % 7;
rs_syndromes( $f, 6, 4, 3, \@cw, \@syn );
print join( q{,}, @syn ), "\n";
```

```text
0,0
1,1
```

- **Method:** It puts the powers of `alpha` into the word polynomial.

### `rs_decode`

- **In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

- **Call:** `rs_decode($field, $n, $k, $alpha, \@word, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `n` | integer | none (a count) | The n argument. | see the meaning |
  | `k` | integer | none (a count) | The k argument. | see the meaning |
  | `alpha` | integer | none (a field number) | The alpha argument. | see the meaning |
  | `word` | array reference of integers | field symbols | `n` symbols below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list of `n` places | see the meaning |

- **Result:** Integer. The number of repaired symbols. The repaired word is in `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `DecodingFailure`: The word has more damage than the code can repair. Ask for the word again.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rs_decode rs_encode);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @cw = (0) x 6;
rs_encode( $f, 6, 4, 3, [ 1, 2, 3, 4 ], \@cw );
$cw[0] = ( $cw[0] + 1 ) % 7;
my @fixed = (0) x 6;
my $changed = rs_decode( $f, 6, 4, 3, \@cw, \@fixed );
print "changed $changed: ", join( q{,}, @fixed ), "\n";
```

```text
changed 1: 1,3,1,2,3,4
```

- **Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

### `rs_decode_erasures`

- **In plain words:** Repairs a Reed-Solomon word when you know which places are damaged. A known damaged place costs less than an unknown one.

- **Call:** `rs_decode_erasures($field, $n, $k, $alpha, \@word, \@erasures, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `n` | integer | none (a count) | The n argument. | see the meaning |
  | `k` | integer | none (a count) | The k argument. | see the meaning |
  | `alpha` | integer | none (a field number) | The alpha argument. | see the meaning |
  | `word` | array reference of integers | field symbols | `n` symbols below `p` | below `p` |
  | `erasures` | array reference of integers | none | A list of distinct damaged places counted from 0 | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list of `n` places | see the meaning |

- **Result:** Integer. The number of repaired symbols. The repaired word is in `out`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: The code is not valid, an erasure place is repeated or out of range, 2 times the unknown errors plus the erasures is above `n - k`, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rs_decode_erasures rs_encode);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(7);
my @cw = (0) x 6;
rs_encode( $f, 6, 4, 3, [ 1, 2, 3, 4 ], \@cw );
$cw[0] = 0;
my @fixed = (0) x 6;
my $changed = rs_decode_erasures( $f, 6, 4, 3, \@cw, [0], \@fixed );
print "changed $changed: ", join( q{,}, @fixed ), "\n";
```

```text
changed 1: 1,3,1,2,3,4
```

- **Method:** It finds the error values from the syndromes with a locator that has the erasure places built in.


### `rm_dimension`

- **In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

- **Call:** `rm_dimension($r, $m)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | integer | none (a count) | From 0 to `m` | from 0 to `m` |
  | `m` | integer | none (a count) | From 0 to `m` | from 0 to `m` |

- **Result:** Integer. The number of message bits.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is outside 1 to 6, or `r` is above `m`.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rm_dimension);

print rm_dimension( 1, 3 ), "\n";
```

```text
4
```

- **Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### `rm_generator`

- **In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

- **Call:** `rm_generator($r, $m, \@rows)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | integer | none (a count) | The r argument. | see the meaning |
  | `m` | integer | none (a count) | The m argument. | see the meaning |
  | `rows` | array reference of integers | none | A list of places for the rows | see the meaning |

- **Result:** Integer, the number of rows `k`. The rows are written to `@rows` as integers of `2^m` bits.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `r` or `m` is outside its range, or `rows` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rm_generator);

my @rows = (0) x 4;
my $k = rm_generator( 1, 3, \@rows );
print "$k rows: ", join( q{,}, @rows ), "\n";
```

```text
4 rows: 255,170,204,240
```

- **Method:** It makes one row for each product of at most `r` variables.

### `rm_encode`

- **In plain words:** Turns a message into a Reed-Muller codeword.

- **Call:** `rm_encode($r, $m, $message)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | integer | none (a count) | The r argument. | see the meaning |
  | `m` | integer | none (a count) | The m argument. | see the meaning |
  | `message` | integer (packed bits) | bits (bit i is coordinate i) | A number below `2^k` | below `2 |

- **Result:** Integer. A codeword of `2^m` bits.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `r` or `m` is outside its range, or the message is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rm_encode);

print rm_encode( 1, 3, 5 ), "\n";
```

```text
51
```

- **Method:** It adds the rows of the generator that the message bits select.

### `rm_decode`

- **In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

- **Call:** `rm_decode($r, $m, $word)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `r` | integer | none (a count) | The r argument. | see the meaning |
  | `m` | integer | none (a count) | The m argument. | see the meaning |
  | `word` | integer (packed bits) | bits (bit i is coordinate i) | A number below `2^(2^m)` | below `2 |

- **Result:** `BinaryDecoded` object. Its fields are:
  - `codeword()`: the repaired codeword, an integer of bits.
  - `message()`: the message, an integer of bits.
  - `errors()`: the number of changed bits, an integer.

- **Errors:**
  - `DecodingFailure`: The word has more damage than the code can repair. Ask for the word again.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rm_decode rm_encode);

my $d = rm_decode( 1, 3, rm_encode( 1, 3, 5 ) ^ 4 );
print join( q{ }, $d->codeword, $d->message, $d->errors ), "\n";
```

```text
51 5 1
```

- **Method:** It uses majority votes, one level after the other.

### `rm1_decode_ml`

- **In plain words:** Repairs a first-order Reed-Muller word by trying all codewords and keeping the nearest one.

- **Call:** `rm1_decode_ml($m, $word)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | integer | none (a count) | From 1 to 6 | from 1 to 6 |
  | `word` | integer (packed bits) | bits (bit i is coordinate i) | A number below `2^(2^m)` | below `2 |

- **Result:** `BinaryDecoded` object. Its fields are:
  - `codeword()`: the repaired codeword, an integer of bits.
  - `message()`: the message, an integer of bits.
  - `errors()`: the number of changed bits, an integer.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is outside 1 to 6 or the word is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rm1_decode_ml rm_encode);

my $d = rm1_decode_ml( 3, rm_encode( 1, 3, 5 ) ^ 4 );
print join( q{ }, $d->codeword, $d->message, $d->errors ), "\n";
```

```text
51 5 1
```

- **Method:** It uses a fast transform to find the codeword with the most agreements. A tie gives the least codeword.

### `rm1_decode_soft`

- **In plain words:** Repairs a first-order Reed-Muller word from soft values. A soft value says how sure the receiver is about each bit.

- **Call:** `rm1_decode_soft($m, \@soft)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `m` | integer | none (a count) | From 1 to 6 | from 1 to 6 |
  | `soft` | array reference of integers | none | A list of `2^m` whole numbers whose absolute value is at most `2^20` | at most `2^20` |

- **Result:** `BinaryDecoded` object. Its fields are:
  - `codeword()`: the repaired codeword, an integer of bits.
  - `message()`: the message, an integer of bits.
  - `errors()`: the number of changed bits, an integer.

- **Errors:**
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `m` is outside 1 to 6, the list has a wrong length or a value is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(rm1_decode_soft);

my $d = rm1_decode_soft( 3, [ -5, -4, -1, 5, -4, -5, 5, 4 ] );
print join( q{ }, $d->codeword, $d->message, $d->errors ), "\n";
```

```text
51 5 1
```

- **Method:** It uses a fast transform on the soft values and keeps the codeword with the highest score.


### `sphere_volume`

- **In plain words:** Counts the words that differ from a given word in at most `r` places.

- **Call:** `sphere_volume($q, $n, $r)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | integer | none (a count) | At least 2 | at least 2 |
  | `n` | integer | none (a count) | A length from 0 | see the meaning |
  | `r` | integer | none (a count) | From 0 to `n` | from 0 to `n` |

- **Result:** `Math::BigInt` object. A whole number.

- **Errors:**
  - `Overflow`: The exact result does not fit the checked size. Use smaller inputs.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(sphere_volume);

print sphere_volume( 2, 7, 1 ), "\n";
```

```text
8
```

- **Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### `singleton_bound`

- **In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

- **Call:** `singleton_bound($q, $n, $d)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | integer | none (a count) | At least 2 | at least 2 |
  | `n` | integer | none (a count) | At least 1 | at least 1 |
  | `d` | integer | none (a count) | From 1 to `n` | from 1 to `n` |

- **Result:** `Math::BigInt` object. The largest number of codewords, `q^(n - d + 1)`.

- **Errors:**
  - `Overflow`: The exact result does not fit the checked size. Use smaller inputs.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is outside its range, or the result is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(singleton_bound);

print singleton_bound( 2, 7, 3 ), "\n";
```

```text
32
```

- **Method:** It computes the power.

### `hamming_bound`

- **In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

- **Call:** `hamming_bound($q, $n, $d)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | integer | none (a count) | At least 2 | at least 2 |
  | `n` | integer | none (a count) | At least 1 | at least 1 |
  | `d` | integer | none (a count) | From 1 to `n` | from 1 to `n` |

- **Result:** `Math::BigInt` object. The largest number of codewords.

- **Errors:**
  - `Overflow`: The exact result does not fit the checked size. Use smaller inputs.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is outside its range, or the result is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(hamming_bound);

print hamming_bound( 2, 7, 3 ), "\n";
```

```text
16
```

- **Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### `gilbert_varshamov_bound`

- **In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

- **Call:** `gilbert_varshamov_bound($q, $n, $d)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | integer | none (a count) | At least 2 | at least 2 |
  | `n` | integer | none (a count) | At least 1 | at least 1 |
  | `d` | integer | none (a count) | From 1 to `n` | from 1 to `n` |

- **Result:** `Math::BigInt` object. A whole number.

- **Errors:**
  - `Overflow`: The exact result does not fit the checked size. Use smaller inputs.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is outside its range, or the result is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(gilbert_varshamov_bound);

print gilbert_varshamov_bound( 2, 7, 3 ), "\n";
```

```text
5
```

- **Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### `plotkin_bound`

- **In plain words:** Tells you the most codewords of a binary code when the distance is large.

- **Call:** `plotkin_bound($n, $d)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `n` | integer | none (a count) | At least 1 | at least 1 |
  | `d` | integer | none (a count) | From 1 to `n` | from 1 to `n` |

- **Result:** `Math::BigInt` object. The largest number of codewords.

- **Errors:**
  - `NoValue`: No answer exists for these values. Change the inputs.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is outside its range, or the bound does not hold for these values.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(plotkin_bound);

print plotkin_bound( 8, 5 ), "\n";
```

```text
4
```

- **Method:** It uses the Plotkin formula for `2d > n`.

### `griesmer_length`

- **In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

- **Call:** `griesmer_length($q, $k, $d)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | integer | none (a count) | At least 2 | at least 2 |
  | `k` | integer | none (a count) | At least 1 | at least 1 |
  | `d` | integer | none (a count) | At least 1 | at least 1 |

- **Result:** `Math::BigInt` object. The least length.

- **Errors:**
  - `Overflow`: The exact result does not fit the checked size. Use smaller inputs.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is outside its range, or the result is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(griesmer_length);

print griesmer_length( 2, 4, 3 ), "\n";
```

```text
7
```

- **Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.


### `weight_distribution`

- **In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

- **Call:** `weight_distribution($field, $n, $k, \@generator, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | `Fp` object | none | A field | see the meaning |
  | `n` | integer | none (a count) | From 1 to 64 | from 1 to 64 |
  | `k` | integer | none (a count) | From 1 to `n` | from 1 to `n` |
  | `generator` | array reference of integers | field symbols, row by row | `k` times `n` symbols below `p` | below `p` |
  | `out` | array reference of integers | field numbers (below p) | A list of `n + 1` places | see the meaning |

- **Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `Overflow`: The exact result does not fit the checked size. Use smaller inputs.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is outside its range, there are too many codewords, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(weight_distribution);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(2);
my @out = (0) x 4;
weight_distribution( $f, 3, 2, [ 1, 0, 1, 0, 1, 1 ], \@out );
print join( q{,}, @out ), "\n";
```

```text
1,0,3,0
```

- **Method:** It makes every codeword from the generator rows and counts its weight.

### `krawtchouk`

- **In plain words:** Computes a number that you need to move between a code and its dual code.

- **Call:** `krawtchouk($q, $n, $j, $x)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | integer | none (a count) | At least 2 | at least 2 |
  | `n` | integer | none (a count) | From 0 to 64 | from 0 to 64 |
  | `j` | integer | none (a count) | From 0 to `n` | from 0 to `n` |
  | `x` | integer | none (a field number) | From 0 to `n` | from 0 to `n` |

- **Result:** `Math::BigInt` object. A whole number, which can be negative.

- **Errors:**
  - `Overflow`: The exact result does not fit the checked size. Use smaller inputs.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is outside its range, or the result is too large.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(krawtchouk);

print krawtchouk( 2, 3, 1, 1 ), "\n";
```

```text
1
```

- **Method:** It sums products of binomial numbers with signs.

### `macwilliams`

- **In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

- **Call:** `macwilliams($q, $n, $k, \@a, \@out)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `q` | integer | none (a count) | At least 2 | at least 2 |
  | `n` | integer | none (a count) | From 0 to 64 | from 0 to 64 |
  | `k` | integer | none (a count) | The dimension | see the meaning |
  | `a` | array reference of integers | none | The counts of the code, `n + 1` places | see the meaning |
  | `out` | array reference of integers | field numbers (below p) | A list of `n + 1` places | see the meaning |

- **Result:** The counts of the dual code, written to `out`. The call returns `undef`.

- **Errors:**
  - `BufferTooSmall`: An output list is too short. Make it longer.
  - `InvalidInput`: An input is outside its range. Read the name and the reason in the error, and correct that input. Cause: An input is outside its range, `a` is not a valid count list, or `out` is too short.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(macwilliams);

my @out = (0) x 4;
macwilliams( 2, 3, 2, [ 1, 0, 3, 0 ], \@out );
print join( q{,}, @out ), "\n";
```

```text
1,0,0,1
```

- **Method:** It applies the MacWilliams transform with Krawtchouk numbers.

### `ntt`

- **In plain words:** Turns a list of numbers into its transform, in place.

- **Call:** `ntt($field, \@data, $root)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | Math::RiceMath::FiniteFieldsCodes::Fp object | none | The prime field | see the meaning |
  | `data` | array reference of integers | field numbers (below p) | n values, n a power of two that divides p - 1 | see the meaning |
  | `root` | integer | a field number (below p) | A primitive n-th root of unity | see the meaning |

- **Result:** The call returns `undef`. `data` holds the transform.

- **Errors:**
  - `InvalidInput`: The length is not a power of two or does not divide p - 1; a value is not a plain integer below p (a float is rejected, never rounded); or root does not have order n. The name is data or root.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(ntt);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(17);
my @data = (1, 2, 3, 4);
ntt($f, \@data, 4);
print join(q{,}, @data), "\n";
```

```text
10,7,15,6
```

- **Method:** It reorders the list by reversed bits, then combines pairs in log n rounds, with 64-bit integer products.

### `intt`

- **In plain words:** Undoes the forward transform and gives back the original list.

- **Call:** `intt($field, \@data, $root)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | Math::RiceMath::FiniteFieldsCodes::Fp object | none | The prime field | see the meaning |
  | `data` | array reference of integers | field numbers (below p) | n values, n a power of two that divides p - 1 | see the meaning |
  | `root` | integer | a field number (below p) | The same root as for the forward transform | see the meaning |

- **Result:** The call returns `undef`. `data` holds the inverse transform.

- **Errors:**
  - `InvalidInput`: As for ntt: the name is data or root.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(intt);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(17);
my @data = (10, 7, 15, 6);
intt($f, \@data, 4);
print join(q{,}, @data), "\n";
```

```text
1,2,3,4
```

- **Method:** It runs the forward steps with the inverse root, then multiplies by the inverse of n.

### `convolve_mod`

- **In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

- **Call:** `convolve_mod($field, \@a, \@b, \@out, \@scratch)`

- **Inputs:**

  | Name | Type | Unit | Meaning | Limits |
  |---|---|---|---|---|
  | `field` | Math::RiceMath::FiniteFieldsCodes::Fp object | none | The prime field | see the meaning |
  | `a` | array reference of integers | field numbers (below p) | Not empty | see the meaning |
  | `b` | array reference of integers | field numbers (below p) | Not empty | see the meaning |
  | `out` | array reference | field numbers (below p) | Room for n values, n the power of two at or above len(a) + len(b) - 1 | see the meaning |
  | `scratch` | array reference | field numbers (below p) | Room for n values | see the meaning |

- **Result:** The integer len(a) + len(b) - 1. The product coefficients are in `out`.

- **Errors:**
  - `InvalidInput`: a or b is empty or holds a value that is not a plain integer below p; or n does not divide p - 1 (name n). BufferTooSmall names out or scratch.

- **Example:**

```perl
use strict;
use warnings;
use Math::RiceMath::FiniteFieldsCodes qw(convolve_mod);

my $f = Math::RiceMath::FiniteFieldsCodes::Fp->new(17);
my @out     = (0) x 4;
my @scratch = (0) x 4;
my $len = convolve_mod($f, [1, 6], [16, 4, 9], \@out, \@scratch);
print join(q{,}, @out[0 .. $len - 1]), "\n";
```

```text
16,15,16,3
```

- **Method:** It pads both lists with zeros to n, transforms them, multiplies entry by entry, and transforms back.

## Errors

A call throws an object. The object class derives from `Math::RiceMath::FiniteFieldsCodes::Error`. The classes are:

- `InvalidInput`: an input is outside its range. `name()` gives the argument and `reason()` gives the cause.
- `BufferTooSmall`: an output list is too short. `name()` gives the list and `needed()` gives the entries that it needs.
- `NoInverse`: a value has no inverse.
- `NoValue`: no answer exists for these values. `reason()` gives the cause.
- `Overflow`: the exact result does not fit the checked size. `reason()` gives the cause.
- `DecodingFailure`: a word has more damage than the code can repair.

Every error has `kind()`, the class name, and `message()`, the text. An error object turns into its message text when you print it.

To catch an error, run the call in `eval`. Save `$@` at once. Test it with `ref` and `isa`. Do not read the message text to find the kind. Do not use an output list after a failed call.

```perl
my $ok = eval { Math::RiceMath::FiniteFieldsCodes::Fp->new(4); 1 };
my $error = $@;
if ( !$ok && ref $error && $error->isa('Math::RiceMath::FiniteFieldsCodes::Error::InvalidInput') ) {
    print 'bad argument: ', $error->name, "\n";
}
```

## Number types

- **Small integers:** plain Perl integers. Use them for counts, lengths, field numbers and packed words.
- **Large exact numbers:** the bound functions, `krawtchouk`, `sphere_volume` and `ExtField->order` return `Math::BigInt` objects. They keep the full exact value. Do not turn them into floating-point numbers.
- **Exponents and counts above the Perl integer range:** pass a decimal string. The function reads the string as an exact whole number.
- **True and false:** 1 and 0.
- **Polynomials and symbol lists:** array references of integers.
- **`Fp` object:** a checked prime field. `Fp->new($p)` needs a prime `p` below 2^32. `modulus()` gives `p`.
- **`ExtField` object:** the quotient algebra of polynomials modulo a monic polynomial of degree 1 to 32. An element has exactly `m` coefficients, each below `p`. If you give a modulus that you can split, the object is not a field and some elements have no inverse.
- **`BinaryDecoded` object:** the result of a binary decoder. The methods `codeword()`, `message()` and `errors()` give the repaired word, the message and the number of changed bits.
- **Factor entries:** hash references `{ poly => [...], multiplicity => $count }`.
- **Limits:** `Math::RiceMath::FiniteFieldsCodes::Types::MAX_DEGREE()` is 64 and `MAX_LEN()` is 65.

A decoder gives back a nearby codeword. When the damage is beyond the correction radius, the decoder can fail, or it can give another codeword.

## Accuracy

All results are exact whole numbers. The module uses no floating-point number, no rounding and no tolerance.

The tests in `perl/t/` compare each result with a stored list of expected answers. The expected answers come from the checks that the Rust library also passes. A test compares the text of each result for equality. The largest error is 0 on every case that was compared. These cases show agreement on the cases tried. They are not a proof for all inputs.

## Release notes

Newest first. These notes show only what a Perl user can see. The [full change log](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md) has the other languages.

### Unreleased

Nothing yet.

### 0.1.1 (2026-12-08)

- Install the module from CPAN with `cpanm Math::RiceMath::FiniteFieldsCodes`. The module version is 0.1.2. The module is also in this repository, where you can build it from a checkout.

### 0.1.0 (2026-12-08)

- First release of the library: exact finite-field and coding-theory functions that use whole numbers only.
- Field functions: prime fields and extension fields.
- Polynomial functions: add, multiply, divide with remainder, greatest common divisor, evaluate and derivative.
- Factoring: square-free, distinct-degree, equal-degree and full factoring.
- Irreducible and primitive polynomials: tests and search.
- Codes: Hamming, extended Hamming, BCH, Reed-Solomon and Reed-Muller, with encode and decode functions.
- Bounds and weights: sphere volume, Singleton, Hamming, Gilbert-Varshamov, Plotkin and Griesmer bounds, weight distribution, Krawtchouk polynomials and the MacWilliams transform.

## Help

If you find a fault or have a question, open an issue: [issues page](https://github.com/ricemath/ricemath-finite-fields-codes/issues).

## Technical notes

These notes are for people who work on the Perl code.

- The Perl module is a pure-Perl port. It uses no compiler, no Rust library and no C binding.
- The module does not give the field arithmetic methods of the Rust `Fp` type. `Fp` has a checked prime and its reader.
- Polynomial searches use height first, then lower-coefficient integer order. Order and primitive calculations need `p^degree - 1` to fit in 64 bits.
- Reed-Solomon needs `n` from 2 to 64, `k` from 1 to `n - 1`, `alpha` of order `n`, a message of `k` symbols and a word of `n` symbols, all below `p`. The error-only decoder repairs up to `floor((n - k) / 2)` errors.
- BCH needs `m` from 2 to 6, a primitive binary `prim` of degree `m`, `t` at least 1, a generator degree below `n = 2^m - 1` and words that fit `n` bits. Hamming parity is at the power-of-two places. BCH and cyclic encoders put parity in the low bits. Reed-Solomon words hold the parity symbols before the message.
- The three q-ary size bounds need `q` at least 2, `n` at least 1 and `d` from 1 to `n`. Their results fit 128 bits.
- Square-free groups use `multiplicity` as the repeat count. Distinct-degree groups use it as the degree of the factors. Full and equal-degree factors are sorted by degree, then by lower-coefficient integer order. These hashes differ from the stand-alone `Factor` value class, which has `multiplicity()`, `len()`, `coeffs()` and `poly()`.
- `ExtField` accepts a modulus that you can split, so it can stand for a quotient algebra with zero divisors.
- The helper classes are loaded by the main module and are not exported. `Error` and its subclasses have `new` and `throw` with named fields.

### Lint and tests

From the repository root, `bash tools/gate.sh` runs a syntax check with `perl -Iperl/lib -c`, `podchecker -warnings -warnings`, the lint exception format check, `perlcritic --profile perl/.perlcriticrc perl` and a `perltidy` comparison with `perl/.perltidyrc` (the last two when installed). A needed lint exception uses `## no critic (Policy::Name) -- reason` on the smallest scope. The gate runs `prove -I perl/lib -r perl/t` when `Test2::V0` is installed. A good gate run ends with `GATE GREEN`.

`perl/t/20-docs.t` checks that every exported name is on this page and that the Quick start program equals `perl/examples/example.pl`. It also runs every Perl example block of this page and compares its printed output with the text block after it. `perl/t/21-dist.t` copies the manifest files to a temporary folder outside the checkout, runs `perl Makefile.PL`, `make distcheck` and `make dist`, and checks the tarball. It skips with a reason when `make` is missing. Neither packaging command publishes anything.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
