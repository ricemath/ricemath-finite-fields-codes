# ricemath-finite-fields-codes

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. For example, you can encode 4 data bits as 7 bits. If the receiver gets one of the 7 bits wrong, the library finds which bit is wrong and gives back the right 4 bits. Engineers, students and teachers of coding theory use it. So do people who need exact results and not rounded ones. All results are whole numbers, so they are always exact.

- `no_std`, with no allocation.
- No unsafe code and no dependency.
- No `f32` and no `f64`: every value is an exact integer.
- The same result on every platform.

## Install

Run this command in your project:

```sh
cargo add ricemath-finite-fields-codes
```

Or add this line to the `[dependencies]` section of your `Cargo.toml`:

```toml
ricemath-finite-fields-codes = "0.1"
```

- **Supported Rust versions:** Rust 1.85 or newer (edition 2024).
- **Supported platforms:** every platform that Rust supports. The crate has no dependency, and the result is the same on every platform.
- **For `no_std`:** turn off the default feature `std`. Add `default-features = false` to the line above, for example `ricemath-finite-fields-codes = { version = "0.1", default-features = false }`.
- **Import line:** `use ricemath_finite_fields_codes::{Fp, rs_decode, rs_encode};`. Name the items that you need. The polynomial functions are in the module `poly`: `use ricemath_finite_fields_codes::poly;`.

The library has versions for other languages:

- Python: `pip install pyrmathfinitefieldscodes` (PyPI, release 0.1.1).
- JavaScript and TypeScript: `npm install @ricemath/finite-fields-codes` (npm, release 0.1.1).
- Perl: `cpanm Math::RiceMath::FiniteFieldsCodes`. See the [Perl install and usage guide](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md).
- Go, C, MATLAB and Octave, and Excel: build from a checkout of the repository. Use the page of the language in the **Languages** line above.
- Ada: the package is not in the Alire index yet, so `alr with ricemath_finite_fields_codes` does not work alone. Use a copy of the repository. The [Ada page](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) has the source steps.

## Quick start

This program encodes two symbols over GF(7), damages two symbols and corrects them:

```rust
use ricemath_finite_fields_codes::{Error, Fp, rs_decode, rs_encode};

fn main() -> Result<(), Error> {
    let gf7 = Fp::new(7)?;
    let (mut sent, mut fixed) = ([0; 6], [0; 6]);
    // n = 6, k = 2, alpha = 3
    rs_encode(gf7, 6, 2, 3, &[4, 5], &mut sent)?;
    let mut received = sent;
    received[0] = gf7.add(received[0], 1); // damage two symbols
    received[3] = gf7.add(received[3], 2);
    let errors = rs_decode(gf7, 6, 2, 3, &received, &mut fixed)?;
    println!("{errors} symbols repaired, message {:?}", &fixed[4..]);
    Ok(())
}
```

Printed result:

```text
2 symbols repaired, message [4, 5]
```

This program shows two errors. Zero has no inverse, and 12 is not a prime:

```rust
use ricemath_finite_fields_codes::{Error, Fp};

fn main() -> Result<(), Error> {
    let gf13 = Fp::new(13)?;
    println!("{:?} {:?}", gf13.inv(0), Fp::new(12));
    Ok(())
}
```

Printed result:

```text
Err(NoInverse) Err(InvalidInput { name: "p", reason: "must be a prime" })
```

## Functions

All values are exact integers. Polynomials are `&[u32]` slices of coefficients, lowest power first. A binary word is a `u64`: bit `i` is place `i`. A slice named `out` or `rows` is filled by the function. The functions of `Fp` are methods of the field, the functions of `ExtField` are methods of the extension field, and the `poly::` functions are in the module `poly`. The other functions are at the crate root.

Guides with more help: [index and Which function do I need?](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/index.md), [prime fields](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/prime-field-arithmetic-gf-p.md), [extension fields](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/extension-field-arithmetic-gf-p-m.md), [irreducible polynomials](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/irreducible-and-primitive-polynomials.md), [factoring](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/polynomial-factoring-over-gf-p.md), [Hamming and Reed-Muller](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/hamming-and-reed-muller-codes.md), [Reed-Solomon](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/reed-solomon-encode-and-decode.md), [BCH](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/bch-encode-and-decode.md), [weights and MacWilliams](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/weight-distribution-and-macwilliams-identity.md), [bounds](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/guide/code-size-bounds.md).

The tables of ranges, the test counts of each function and the old function index are on [this page](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/readme-reference-tables.md).

Index of the functions:

- [`Fp::new`](#fpnew): Makes a number system that wraps around at a prime number.
- [`Fp::modulus`](#fpmodulus): Tells you the prime that the field wraps around at.
- [`Fp::reduce`](#fpreduce): Brings any large whole number into the field.
- [`Fp::add`](#fpadd): Adds two numbers of the field.
- [`Fp::sub`](#fpsub): Subtracts one number of the field from another.
- [`Fp::neg`](#fpneg): Gives the number that you add to the input to get zero.
- [`Fp::mul`](#fpmul): Multiplies two numbers of the field.
- [`Fp::pow`](#fppow): Multiplies a number by itself many times, and keeps the answer in the field.
- [`Fp::inv`](#fpinv): Finds the number that you multiply by the input to get 1.
- [`Fp::div`](#fpdiv): Divides one number of the field by another.
- [`Fp::order`](#fporder): Tells you how many times you must multiply a number by itself to get 1.
- [`Fp::primitive_root`](#fpprimitive_root): Finds a number whose powers make every non-zero number of the field.
- [`is_prime`](#is_prime): Tells you if a number is a prime.
- [`poly::degree`](#polydegree): Tells you the highest power of `x` in a polynomial.
- [`poly::add`](#polyadd): Adds two polynomials.
- [`poly::sub`](#polysub): Subtracts one polynomial from another.
- [`poly::scale`](#polyscale): Multiplies each coefficient of a polynomial by one number.
- [`poly::mul`](#polymul): Multiplies two polynomials.
- [`poly::div_rem`](#polydiv_rem): Divides one polynomial by another and gives the quotient and the remainder.
- [`poly::rem`](#polyrem): Gives the remainder when you divide one polynomial by another.
- [`poly::monic`](#polymonic): Scales a polynomial so that its highest coefficient is 1.
- [`poly::gcd`](#polygcd): Finds the largest polynomial that divides two polynomials.
- [`poly::eval`](#polyeval): Puts a number into a polynomial and gives the result.
- [`poly::derivative`](#polyderivative): Gives the slope polynomial of a polynomial, that is, its formal derivative.
- [`poly::mul_mod`](#polymul_mod): Multiplies two polynomials and keeps only the remainder after division by a third one.
- [`poly::pow_mod`](#polypow_mod): Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.
- [`ExtField::new`](#extfieldnew): Makes a larger number system from a small field and a polynomial.
- [`ExtField::add`](#extfieldadd): Adds two elements of an extension field.
- [`ExtField::sub`](#extfieldsub): Subtracts one element of an extension field from another.
- [`ExtField::mul`](#extfieldmul): Multiplies two elements of an extension field.
- [`ExtField::inv`](#extfieldinv): Finds the element that you multiply by the input to get 1.
- [`ExtField::pow`](#extfieldpow): Multiplies an element by itself many times.
- [`ExtField::frobenius`](#extfieldfrobenius): Raises an element to the power `p`.
- [`ExtField::trace`](#extfieldtrace): Gives one number of the small field that sums up an element of the large field.
- [`ExtField::norm`](#extfieldnorm): Gives one number of the small field that is the product of an element and its conjugates.
- [`ExtField::min_poly`](#extfieldmin_poly): Finds the smallest polynomial over the small field that has the element as a root.
- [`ExtField::order`](#extfieldorder): Tells you how many times you must multiply an element by itself to get 1.
- [`is_irreducible`](#is_irreducible): Tells you if a polynomial can be split into smaller polynomials.
- [`order_of_x`](#order_of_x): Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.
- [`is_primitive`](#is_primitive): Tells you if a polynomial is irreducible and if its root makes every non-zero element.
- [`first_irreducible`](#first_irreducible): Finds the first irreducible polynomial of a given degree.
- [`first_primitive`](#first_primitive): Finds the first primitive polynomial of a given degree.
- [`squarefree_factorization`](#squarefree_factorization): Splits a polynomial into parts that have no repeated factor.
- [`distinct_degree_factorization`](#distinct_degree_factorization): Groups the factors of a polynomial by their degree.
- [`equal_degree_factorization`](#equal_degree_factorization): Splits a polynomial whose factors all have the same degree into those factors.
- [`factor`](#factor): Splits a polynomial into its irreducible parts, with the number of times each part occurs.
- [`ntt_root`](#ntt_root): Finds a number that you can use as the root for a transform of a given length.
- [`ntt`](#ntt): Turns a list of numbers into its transform, in place.
- [`intt`](#intt): Undoes the forward transform and gives back the original list.
- [`convolve_mod`](#convolve_mod): Multiplies two polynomials exactly, mod a prime.
- [`convolve_cyclic_mod`](#convolve_cyclic_mod): Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.
- [`hamming_encode`](#hamming_encode): Turns a short message into a longer word with check bits.
- [`hamming_syndrome`](#hamming_syndrome): Computes a check number for a received word.
- [`hamming_decode`](#hamming_decode): Repairs a received word that has at most one wrong bit, and gives back the message.
- [`extended_hamming_encode`](#extended_hamming_encode): Like the Hamming encoder, but it adds one more check bit.
- [`extended_hamming_decode`](#extended_hamming_decode): Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.
- [`bch_generator`](#bch_generator): Gives the polynomial that all words of a BCH code share.
- [`bch_dimension`](#bch_dimension): Tells you how many message bits one word of a BCH code holds.
- [`bch_encode`](#bch_encode): Turns a message into a BCH codeword that can survive a few wrong bits.
- [`bch_syndromes`](#bch_syndromes): Computes the check values of a received word.
- [`bch_decode`](#bch_decode): Repairs a received word that has up to `t` wrong bits, and gives back the message.
- [`rs_generator`](#rs_generator): Gives the polynomial that all words of a Reed-Solomon code share.
- [`rs_encode`](#rs_encode): Turns a message into a Reed-Solomon codeword.
- [`rs_syndromes`](#rs_syndromes): Computes the check values of a received word.
- [`rs_decode`](#rs_decode): Repairs a received word that has up to `(n - k) / 2` wrong symbols.
- [`rm_dimension`](#rm_dimension): Tells you how many message bits one word of a Reed-Muller code holds.
- [`rm_generator`](#rm_generator): Gives the rows that make up the code.
- [`rm_encode`](#rm_encode): Turns a message into a Reed-Muller codeword.
- [`rm_decode`](#rm_decode): Repairs a received word that has some wrong bits, and gives back the message.
- [`sphere_volume`](#sphere_volume): Counts the words that differ from a given word in at most `r` places.
- [`singleton_bound`](#singleton_bound): Tells you the most codewords that a code of a given length and distance can have, by a simple rule.
- [`hamming_bound`](#hamming_bound): Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.
- [`gilbert_varshamov_bound`](#gilbert_varshamov_bound): Tells you how many codewords a code can surely have.
- [`plotkin_bound`](#plotkin_bound): Tells you the most codewords of a binary code when the distance is large.
- [`griesmer_length`](#griesmer_length): Tells you the shortest length that a code with `k` message symbols and distance `d` can have.
- [`weight_distribution`](#weight_distribution): Counts how many codewords have each number of non-zero symbols.
- [`krawtchouk`](#krawtchouk): Computes a number that you need to move between a code and its dual code.
- [`macwilliams`](#macwilliams): Gives the weight counts of the dual code when you know the weight counts of the code.

### `Fp::new`

- **In plain words:** Makes a number system that wraps around at a prime number. You need it first, before you do any other field work.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn new(p: u32) -> Result<Self, Error>
  ```

- **Inputs:**

  - `p` (`u32`, unit integer): a prime number from 2 to 4294967295 (it must fit in 32 bits). Limits: from 2 to 4294967295 (it must fit in 32 bits).

- **Result:** type `Result<Self, Error>`. A field value for arithmetic modulo `p`.
  - `Fp` is a value that stores the prime `p`. It is `Copy`. Use `Fp::new` to make it, so that `p` is always a prime.
- **Errors:** the function fails when `p` is not a prime.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::Fp;

println!("{:?} {:?}", Fp::new(7).map(Fp::modulus), Fp::new(12));
```

  Printed result:

  ```text
  Ok(7) Err(InvalidInput { name: "p", reason: "must be a prime" })
  ```

- **Method:** It tests `p` with a primality test and stores it.

### `Fp::modulus`

- **In plain words:** Tells you the prime that the field wraps around at. You need it when you must loop over all numbers of the field.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn modulus(self) -> u32
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.

- **Result:** type `u32`. The prime `p`.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.modulus());
  ```

  Printed result:

  ```text
  7
  ```

- **Method:** It returns the stored value.

### `Fp::reduce`

- **In plain words:** Brings any large whole number into the field. The answer is the remainder after you divide by the prime.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn reduce(self, a: u64) -> u32
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.
  - `a` (`u64`, unit integer): a whole number from 0 to 2^64 - 1. Limits: from 0 to 2^64 - 1.

- **Result:** type `u32`. A number from 0 to `p` - 1.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.reduce(100));
  ```

  Printed result:

  ```text
  2
  ```

- **Method:** It takes the remainder of `a` divided by `p`.

### `Fp::add`

- **In plain words:** Adds two numbers of the field. The answer wraps around at the prime.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn add(self, a: u32, b: u32) -> u32
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.
  - `a` (`u32`, unit element): each from 0 to `p` - 1. Limits: from 0 to `p` - 1.
  - `b` (`u32`, unit element): each from 0 to `p` - 1. Limits: from 0 to `p` - 1.

- **Result:** type `u32`. A number from 0 to `p` - 1.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.add(5, 4));
  ```

  Printed result:

  ```text
  2
  ```

- **Method:** It adds with a wide integer and reduces the sum.

### `Fp::sub`

- **In plain words:** Subtracts one number of the field from another. The answer wraps around at the prime, so it is never negative.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn sub(self, a: u32, b: u32) -> u32
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.
  - `a` (`u32`, unit element): each from 0 to `p` - 1. Limits: from 0 to `p` - 1.
  - `b` (`u32`, unit element): each from 0 to `p` - 1. Limits: from 0 to `p` - 1.

- **Result:** type `u32`. A number from 0 to `p` - 1.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.sub(2, 5));
  ```

  Printed result:

  ```text
  4
  ```

- **Method:** It adds `p` to `a`, subtracts `b` and reduces the result.

### `Fp::neg`

- **In plain words:** Gives the number that you add to the input to get zero.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn neg(self, a: u32) -> u32
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.
  - `a` (`u32`, unit element): from 0 to `p` - 1. Limits: from 0 to `p` - 1.

- **Result:** type `u32`. A number from 0 to `p` - 1.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.neg(3));
  ```

  Printed result:

  ```text
  4
  ```

- **Method:** It returns `p` - `a`, or 0 when `a` is 0.

### `Fp::mul`

- **In plain words:** Multiplies two numbers of the field. The answer wraps around at the prime.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn mul(self, a: u32, b: u32) -> u32
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.
  - `a` (`u32`, unit element): each from 0 to `p` - 1. Limits: from 0 to `p` - 1.
  - `b` (`u32`, unit element): each from 0 to `p` - 1. Limits: from 0 to `p` - 1.

- **Result:** type `u32`. A number from 0 to `p` - 1.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.mul(3, 5));
  ```

  Printed result:

  ```text
  1
  ```

- **Method:** It multiplies with a wide integer and reduces the product.

### `Fp::pow`

- **In plain words:** Multiplies a number by itself many times, and keeps the answer in the field. You need it for large powers that you cannot do by hand.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn pow(self, a: u32, e: u64) -> u32
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.
  - `a` (`u32`, unit element): from 0 to `p` - 1. Limits: from 0 to `p` - 1.
  - `e` (`u64`, unit count (exponent)): the power, a whole number from 0 to 2^64 - 1. Limits: from 0 to 2^64 - 1.

- **Result:** type `u32`. A number from 0 to `p` - 1. Any number to the power 0 gives 1.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.pow(3, 6));
  ```

  Printed result:

  ```text
  1
  ```

- **Method:** It uses repeated squaring.

### `Fp::inv`

- **In plain words:** Finds the number that you multiply by the input to get 1. You need it when you want to divide.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn inv(self, a: u32) -> Result<u32, Error>
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.
  - `a` (`u32`, unit element): from 0 to `p` - 1. Limits: from 0 to `p` - 1.

- **Result:** type `Result<u32, Error>`. A number from 1 to `p` - 1.
- **Errors:** the function fails when `a` is 0, because zero has no inverse.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::NoInverse`. To correct it: Do not ask for the inverse of zero or of a zero divisor.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.inv(3));
  ```

  Printed result:

  ```text
  Ok(5)
  ```

- **Method:** It uses the extended Euclidean algorithm.

### `Fp::div`

- **In plain words:** Divides one number of the field by another. The answer is exact and it stays in the field.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn div(self, a: u32, b: u32) -> Result<u32, Error>
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.
  - `a` (`u32`, unit element): each from 0 to `p` - 1. Limits: from 0 to `p` - 1.
  - `b` (`u32`, unit element): each from 0 to `p` - 1. Limits: from 0 to `p` - 1.

- **Result:** type `Result<u32, Error>`. A number from 0 to `p` - 1.
- **Errors:** the function fails when `b` is 0.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::NoInverse`. To correct it: Do not ask for the inverse of zero or of a zero divisor.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.div(1, 3));
  ```

  Printed result:

  ```text
  Ok(5)
  ```

- **Method:** It multiplies `a` by the inverse of `b`.

### `Fp::order`

- **In plain words:** Tells you how many times you must multiply a number by itself to get 1. It helps you to find numbers that make good codes.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn order(self, a: u32) -> Result<u64, Error>
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.
  - `a` (`u32`, unit element): from 1 to `p` - 1. Limits: from 1 to `p` - 1.

- **Result:** type `Result<u64, Error>`. A whole number from 1 to `p` - 1 that divides `p` - 1.
- **Errors:** the function fails when `a` is 0.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.order(3));
  ```

  Printed result:

  ```text
  Ok(6)
  ```

- **Method:** It starts from `p` - 1 and removes each prime factor that it can.

### `Fp::primitive_root`

- **In plain words:** Finds a number whose powers make every non-zero number of the field. You need it to build codes that use all the field.

- **Call:**

  ```rust
  // a method of `Fp`
  pub fn primitive_root(self) -> u32
  ```

- **Inputs:**

  - `self` (`Fp`, no unit): the field that the method works in. Limits: made with `Fp::new`.

- **Result:** type `u32`. The smallest primitive root, a number from 1 to `p` - 1.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::Fp;

  let gf7 = Fp::new(7)?;
  println!("{:?}", gf7.primitive_root());
  ```

  Printed result:

  ```text
  3
  ```

- **Method:** It tests the candidates in order with the prime factors of `p` - 1.

### `is_prime`

- **In plain words:** Tells you if a number is a prime. You need it before you make a field.

- **Call:**

  ```rust
  pub fn is_prime(n: u32) -> bool
  ```

- **Inputs:**

  - `n` (`u32`, unit symbols): a whole number from 0 to 4294967295. Limits: from 0 to 4294967295.

- **Result:** type `bool`. True when `n` is a prime, and false if not.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::is_prime;

  println!("{:?}", is_prime(4_294_967_291));
  ```

  Printed result:

  ```text
  true
  ```

- **Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

### `poly::degree`

- **In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn degree(a: &[u32]) -> Option<usize>
  ```

- **Inputs:**

  - `a` (`&[u32]`, unit coefficients): a list of coefficients. Limits: see the meaning.

- **Result:** type `Option<usize>`. The degree, or nothing for the zero polynomial.
- **Errors:** none. This function does not give an error.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::poly;

  println!("{:?}", poly::degree(&[1, 2, 0, 3, 0]));
  ```

  Printed result:

  ```text
  Some(3)
  ```

- **Method:** It finds the last coefficient that is not zero.

### `poly::add`

- **In plain words:** Adds two polynomials.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn add(
      field: Fp,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `b` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the answer, written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  let len = poly::add(gf7, &[1, 2, 3], &[6, 6], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [0, 1, 3]
  ```

- **Method:** It adds the coefficients one by one.

### `poly::sub`

- **In plain words:** Subtracts one polynomial from another.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn sub(
      field: Fp,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `b` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the answer, written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  let len = poly::sub(gf7, &[1, 2, 3], &[6, 6], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [2, 3, 3]
  ```

- **Method:** It subtracts the coefficients one by one.

### `poly::scale`

- **In plain words:** Multiplies each coefficient of a polynomial by one number.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn scale(
      field: Fp,
      a: &[u32],
      c: u32,
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): a list of coefficients below `p`. Limits: below `p`.
  - `c` (`u32`, unit element): a number below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the answer, written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  let len = poly::scale(gf7, &[1, 2, 3], 3, &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [3, 6, 2]
  ```

- **Method:** It multiplies each coefficient by `c`.

### `poly::mul`

- **In plain words:** Multiplies two polynomials.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn mul(
      field: Fp,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `b` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the answer, written to `out`.
- **Errors:** the function fails when an input is not valid, the answer has a degree above 64, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  let len = poly::mul(gf7, &[1, 1], &[1, 1], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [1, 2, 1]
  ```

- **Method:** It uses the school method, with a sum for each power.

### `poly::div_rem`

- **In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn div_rem(
      field: Fp,
      a: &[u32],
      b: &[u32],
      q: &mut [u32],
      r: &mut [u32],
  ) -> Result<(usize, usize), Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): the polynomial to divide. Limits: see the meaning.
  - `b` (`&[u32]`, unit coefficients): the divisor, not zero. Limits: not zero.
  - `q` (`&mut [u32]`, unit coefficients or elements): see the function text. Limits: see the meaning.
  - `r` (`&mut [u32]`, unit coefficients or elements): the order or number of check bits. Limits: see the meaning.

- **Result:** type `Result<(usize, usize), Error>`. The lengths of the quotient and of the remainder.
- **Errors:** the function fails when `b` is the zero polynomial, an input is not valid, or an output list is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let (mut q, mut r) = ([0; 8], [0; 8]);
  let (nq, nr) =
      poly::div_rem(gf7, &[2, 0, 0, 1], &[1, 1], &mut q, &mut r)?;
  println!("{:?} {:?}", &q[..nq], &r[..nr]);
  ```

  Printed result:

  ```text
  [1, 6, 1] [1]
  ```

- **Method:** It uses polynomial long division.

### `poly::rem`

- **In plain words:** Gives the remainder when you divide one polynomial by another.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn rem(
      field: Fp,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): the polynomial to divide. Limits: see the meaning.
  - `b` (`&[u32]`, unit coefficients): the divisor, not zero. Limits: not zero.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the remainder, written to `out`.
- **Errors:** the function fails when `b` is the zero polynomial, an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  let len = poly::rem(gf7, &[2, 0, 0, 1], &[1, 1], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [1]
  ```

- **Method:** It does long division and keeps the remainder.

### `poly::monic`

- **In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn monic(
      field: Fp,
      a: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): a list of coefficients below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the answer, written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  let len = poly::monic(gf7, &[1, 2, 3], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [5, 3, 1]
  ```

- **Method:** It multiplies by the inverse of the highest coefficient.

### `poly::gcd`

- **In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn gcd(
      field: Fp,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `b` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the answer (a monic polynomial), written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  // (x + 1)(x + 2) and (x + 1)(x + 3)
  let len = poly::gcd(gf7, &[2, 3, 1], &[3, 4, 1], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [1, 1]
  ```

- **Method:** It uses the Euclidean algorithm.

### `poly::eval`

- **In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn eval(field: Fp, a: &[u32], x: u32) -> Result<u32, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): a list of coefficients below `p`. Limits: below `p`.
  - `x` (`u32`, unit element): a number below `p`. Limits: below `p`.

- **Result:** type `Result<u32, Error>`. A number from 0 to `p` - 1.
- **Errors:** the function fails when an input is not valid.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  println!("{:?}", poly::eval(gf7, &[1, 2, 3], 4));
  ```

  Printed result:

  ```text
  Ok(1)
  ```

- **Method:** It uses Horner's rule.

### `poly::derivative`

- **In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn derivative(
      field: Fp,
      a: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): a list of coefficients below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the answer, written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  let len = poly::derivative(gf7, &[1, 2, 3], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [2, 6]
  ```

- **Method:** It multiplies each coefficient by its power and lowers the power by 1.

### `poly::mul_mod`

- **In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn mul_mod(
      field: Fp,
      a: &[u32],
      b: &[u32],
      m: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `b` (`&[u32]`, unit coefficients): lists of coefficients below `p`. Limits: below `p`.
  - `m` (`&[u32]`, unit coefficients): the modulus polynomial, not zero. Limits: not zero.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the answer, written to `out`.
- **Errors:** the function fails when `m` is the zero polynomial, an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  let len = poly::mul_mod(gf7, &[1, 1], &[1, 1], &[1, 0, 1], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [0, 2]
  ```

- **Method:** It multiplies and then takes the remainder.

### `poly::pow_mod`

- **In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

- **Call:**

  ```rust
  // in the module `poly`
  pub fn pow_mod(
      field: Fp,
      a: &[u32],
      e: u64,
      m: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a` (`&[u32]`, unit coefficients): a list of coefficients below `p`. Limits: below `p`.
  - `e` (`u64`, unit count (exponent)): the power, from 0 to 2^64 - 1. Limits: from 0 to 2^64 - 1.
  - `m` (`&[u32]`, unit coefficients): the modulus polynomial, not zero. Limits: not zero.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list to hold the answer. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the answer, written to `out`.
- **Errors:** the function fails when `m` is the zero polynomial, an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, poly};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 8];
  let len = poly::pow_mod(gf7, &[0, 1], 5, &[1, 0, 1], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [0, 1]
  ```

- **Method:** It uses repeated squaring with a remainder at each step.

### `ExtField::new`

- **In plain words:** Makes a larger number system from a small field and a polynomial. You need it when a prime field is too small.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn new(field: Fp, modulus: &[u32]) -> Result<Self, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `modulus` (`&[u32]`, unit coefficients): a monic polynomial (highest coefficient 1) of degree 1 to 32 with coefficients below `p`. Limits: below `p`; monic.

- **Result:** type `Result<Self, Error>`. An extension field value.
  - `ExtField` stores the field `Fp` and the monic modulus. `ExtField::degree()` gives the degree `m`. `MAX_EXT_DEGREE` (32) is the largest degree. An element is a slice of exactly `m` coefficients. The modulus does not need to be irreducible when you make the field, but then the ring is not a field: use `is_irreducible` to test it.
- **Errors:** the function fails when the modulus is not monic, its degree is outside 1 to 32, a coefficient is not below `p`, or the polynomial is not irreducible.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{ExtField, Fp};

  let gf2 = Fp::new(2)?;
  let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1
  println!(
      "{:?} {:?}",
      gf8.degree(),
      ExtField::new(gf2, &[1, 1, 0]).is_err()
  );
  ```

  Printed result:

  ```text
  3 false
  ```

- **Method:** It checks the polynomial and stores it.

### `ExtField::add`

- **In plain words:** Adds two elements of an extension field.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn add(
      &self,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): elements of the field. Limits: see the meaning.
  - `b` (`&[u32]`, unit coefficients): elements of the field. Limits: see the meaning.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `m` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The sum, written to `out`.
- **Errors:** the function fails when an input has a wrong length or a coefficient that is not below `p`, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.add(&[1, 0, 1], &[1, 1, 0], &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [0, 1, 1]
  ```

- **Method:** It adds the coefficients one by one.

### `ExtField::sub`

- **In plain words:** Subtracts one element of an extension field from another.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn sub(
      &self,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): elements of the field. Limits: see the meaning.
  - `b` (`&[u32]`, unit coefficients): elements of the field. Limits: see the meaning.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `m` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The difference, written to `out`.
- **Errors:** the function fails when an input has a wrong length or a coefficient that is not below `p`, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.sub(&[1, 0, 1], &[1, 1, 0], &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [0, 1, 1]
  ```

- **Method:** It subtracts the coefficients one by one.

### `ExtField::mul`

- **In plain words:** Multiplies two elements of an extension field.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn mul(
      &self,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): elements of the field. Limits: see the meaning.
  - `b` (`&[u32]`, unit coefficients): elements of the field. Limits: see the meaning.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `m` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The product, written to `out`.
- **Errors:** the function fails when an input has a wrong length or a coefficient that is not below `p`, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.mul(&[1, 0, 1], &[1, 1, 0], &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [0, 0, 1]
  ```

- **Method:** It multiplies the polynomials and takes the remainder by the modulus.

### `ExtField::inv`

- **In plain words:** Finds the element that you multiply by the input to get 1. You need it to divide.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn inv(&self, a: &[u32], out: &mut [u32]) -> Result<(), Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): an element of the field. Limits: see the meaning.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `m` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The inverse, written to `out`.
- **Errors:** the function fails when `a` is zero, or an input is not valid.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::NoInverse`. To correct it: Do not ask for the inverse of zero or of a zero divisor.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.inv(&[0, 1, 0], &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [1, 0, 1]
  ```

- **Method:** It uses the extended Euclidean algorithm for polynomials.

### `ExtField::pow`

- **In plain words:** Multiplies an element by itself many times.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn pow(
      &self,
      a: &[u32],
      e: u64,
      out: &mut [u32],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): an element of the field. Limits: see the meaning.
  - `e` (`u64`, unit count (exponent)): the power, from 0 to 2^64 - 1. Limits: from 0 to 2^64 - 1.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `m` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The power, written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.pow(&[0, 1, 0], 5, &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [1, 1, 1]
  ```

- **Method:** It uses repeated squaring.

### `ExtField::frobenius`

- **In plain words:** Raises an element to the power `p`. This map keeps sums and products, and you need it to study roots of polynomials.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn frobenius(
      &self,
      a: &[u32],
      out: &mut [u32],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): an element of the field. Limits: see the meaning.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `m` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The element to the power `p`, written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{ExtField, Fp};

let gf2 = Fp::new(2)?;
let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?; // x^3 + x + 1 over GF(2)
let mut out = [0; 3];
gf8.frobenius(&[0, 1, 0], &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [0, 0, 1]
  ```

- **Method:** It uses the power function with the exponent `p`.

### `ExtField::trace`

- **In plain words:** Gives one number of the small field that sums up an element of the large field.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn trace(&self, a: &[u32]) -> Result<u32, Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): an element of the field. Limits: see the meaning.

- **Result:** type `Result<u32, Error>`. A number from 0 to `p` - 1.
- **Errors:** the function fails when an input is not valid.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{ExtField, Fp};

  let gf2 = Fp::new(2)?;
  // x^3 + x + 1 over GF(2)
  let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?;
  println!("{:?}", gf8.trace(&[1, 0, 1]));
  ```

  Printed result:

  ```text
  Ok(1)
  ```

- **Method:** It adds the element and its images under the Frobenius map.

### `ExtField::norm`

- **In plain words:** Gives one number of the small field that is the product of an element and its conjugates.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn norm(&self, a: &[u32]) -> Result<u32, Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): an element of the field. Limits: see the meaning.

- **Result:** type `Result<u32, Error>`. A number from 0 to `p` - 1.
- **Errors:** the function fails when an input is not valid.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{ExtField, Fp};

  let gf2 = Fp::new(2)?;
  // x^3 + x + 1 over GF(2)
  let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?;
  println!("{:?}", gf8.norm(&[1, 0, 1]));
  ```

  Printed result:

  ```text
  Ok(1)
  ```

- **Method:** It multiplies the element by its images under the Frobenius map.

### `ExtField::min_poly`

- **In plain words:** Finds the smallest polynomial over the small field that has the element as a root. You need it to build BCH codes.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn min_poly(
      &self,
      a: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): an element of the field. Limits: see the meaning.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list that holds the polynomial. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The length of the polynomial, written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{ExtField, Fp};

  let gf2 = Fp::new(2)?;
  // x^3 + x + 1 over GF(2)
  let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?;
  let mut out = [0; 4];
  let len = gf8.min_poly(&[0, 1, 0], &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [1, 1, 0, 1]
  ```

- **Method:** It multiplies the factors `x` minus each conjugate of the element.

### `ExtField::order`

- **In plain words:** Tells you how many times you must multiply an element by itself to get 1.

- **Call:**

  ```rust
  // a method of `ExtField`
  pub fn order(&self, a: &[u32]) -> Result<u64, Error>
  ```

- **Inputs:**

  - `self` (`ExtField`, no unit): the field that the method works in. Limits: made with `ExtField::new`.
  - `a` (`&[u32]`, unit coefficients): a non-zero element of the field. Limits: non-zero.

- **Result:** type `Result<u64, Error>`. A whole number.
- **Errors:** the function fails when `a` is zero, or an input is not valid.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{ExtField, Fp};

  let gf2 = Fp::new(2)?;
  // x^3 + x + 1 over GF(2)
  let gf8 = ExtField::new(gf2, &[1, 1, 0, 1])?;
  println!("{:?}", gf8.order(&[0, 1, 0]));
  ```

  Printed result:

  ```text
  Ok(7)
  ```

- **Method:** It starts from the size of the group and removes each prime factor that it can.

### `is_irreducible`

- **In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

- **Call:**

  ```rust
  pub fn is_irreducible(field: Fp, f: &[u32]) -> Result<bool, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `f` (`&[u32]`, unit coefficients): a list of coefficients below `p`, with degree from 1 to 64. Limits: from 1 to 64; below `p`.

- **Result:** type `Result<bool, Error>`. True or false.
- **Errors:** the function fails when the degree of `f` is below 1, or a coefficient is not below `p`.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, is_irreducible};

  let gf2 = Fp::new(2)?;
  println!("{:?}", is_irreducible(gf2, &[1, 1, 0, 1]));
  ```

  Printed result:

  ```text
  Ok(true)
  ```

- **Method:** It uses the test of Rabin with powers of `x`.

### `order_of_x`

- **In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

- **Call:**

  ```rust
  pub fn order_of_x(field: Fp, f: &[u32]) -> Result<u64, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `f` (`&[u32]`, unit coefficients): a polynomial with a non-zero constant coefficient. Limits: non-zero.

- **Result:** type `Result<u64, Error>`. A whole number.
- **Errors:** the function fails when an input is not valid, or `x` has no order modulo `f`.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::NoValue`. To correct it: Use inputs for which the value exists.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, order_of_x};

  let gf2 = Fp::new(2)?;
  println!("{:?}", order_of_x(gf2, &[1, 1, 0, 1]));
  ```

  Printed result:

  ```text
  Ok(7)
  ```

- **Method:** It finds the order from the prime factors of the size of the group.

### `is_primitive`

- **In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

- **Call:**

  ```rust
  pub fn is_primitive(field: Fp, f: &[u32]) -> Result<bool, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `f` (`&[u32]`, unit coefficients): a list of coefficients below `p`, with degree `m` from 1 to 64. Limits: from 1 to 64; below `p`.

- **Result:** type `Result<bool, Error>`. True or false.
- **Errors:** the function fails when an input is not valid.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, is_primitive};

  let gf2 = Fp::new(2)?;
  println!("{:?}", is_primitive(gf2, &[1, 1, 0, 1]));
  ```

  Printed result:

  ```text
  Ok(true)
  ```

- **Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### `first_irreducible`

- **In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

- **Call:**

  ```rust
  pub fn first_irreducible(
      field: Fp,
      m: usize,
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `m` (`usize`, unit degree): the degree, from 1 to 64. Limits: from 1 to 64.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of at least `m` + 1 places. Limits: at least `m` + 1 places.

- **Result:** type `Result<usize, Error>`. The length of the polynomial, written to `out`.
- **Errors:** the function fails when `m` is outside 1 to 64, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{first_irreducible, Fp};

  let gf2 = Fp::new(2)?;
  let mut out = [0; 8];
  let len = first_irreducible(gf2, 3, &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [1, 1, 0, 1]
  ```

- **Method:** It tries monic polynomials in order and tests each one.

### `first_primitive`

- **In plain words:** Finds the first primitive polynomial of a given degree.

- **Call:**

  ```rust
  pub fn first_primitive(
      field: Fp,
      m: usize,
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `m` (`usize`, unit degree): the degree, from 1 to 64. Limits: from 1 to 64.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of at least `m` + 1 places. Limits: at least `m` + 1 places.

- **Result:** type `Result<usize, Error>`. The length of the polynomial, written to `out`.
- **Errors:** the function fails when `m` is outside 1 to 64, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{first_primitive, Fp};

  let gf2 = Fp::new(2)?;
  let mut out = [0; 8];
  let len = first_primitive(gf2, 4, &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [1, 1, 0, 0, 1]
  ```

- **Method:** It tries monic polynomials in order and tests each one.

### `squarefree_factorization`

- **In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

- **Call:**

  ```rust
  pub fn squarefree_factorization(
      field: Fp,
      f: &[u32],
      out: &mut [Factor],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `f` (`&[u32]`, unit coefficients): a non-zero polynomial. Limits: non-zero.
  - `out` (`&mut [Factor]`, unit factor entries): a list of factor entries. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.
  - `Factor` is one entry of the answer. Its fields:
    - `multiplicity: u32`: the exponent of the factor, or the degree of the irreducible factors (the function text says which).
    - `len: usize`: the number of coefficients (the degree plus 1).
    - `coeffs: [u32; 65]`: the coefficients, lowest power first, zero from `len` on.
  - `Factor::poly()` gives the coefficients of one factor as a slice. `Factor::EMPTY` is an empty entry: use it to fill the `out` slice. The entries after the count are set to `Factor::EMPTY`.
  - `MAX_DEGREE` (64) is the largest degree and `MAX_LEN` (65) is the largest number of coefficients.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{
    Factor, Fp, squarefree_factorization,
};

let gf7 = Fp::new(7)?;
let mut out = [Factor::EMPTY; 4];
// (x + 1)^2 (x + 2)
let count = squarefree_factorization(gf7, &[2, 5, 4, 1], &mut out)?;
let parts: Vec<_> = out[..count]
    .iter()
    .map(|g| (g.multiplicity, g.poly()))
    .collect();
println!("{parts:?}");
```

  Printed result:

  ```text
  [(1, [2, 1]), (2, [1, 1])]
  ```

- **Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

### `distinct_degree_factorization`

- **In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

- **Call:**

  ```rust
  pub fn distinct_degree_factorization(
      field: Fp,
      f: &[u32],
      out: &mut [Factor],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `f` (`&[u32]`, unit coefficients): a non-zero polynomial without a repeated factor. Limits: non-zero.
  - `out` (`&mut [Factor]`, unit factor entries): a list of factor entries. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The number of entries written to `out`.
- **Errors:** the function fails when `f` has a repeated factor, an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{
    distinct_degree_factorization, Factor, Fp,
};

let gf7 = Fp::new(7)?;
let mut out = [Factor::EMPTY; 4];
// (x + 1)(x^2 + 1)
let count =
    distinct_degree_factorization(gf7, &[1, 1, 1, 1], &mut out)?;
let parts: Vec<_> = out[..count]
    .iter()
    .map(|g| (g.multiplicity, g.poly()))
    .collect();
println!("{parts:?}");
```

  Printed result:

  ```text
  [(1, [1, 1]), (2, [1, 0, 1])]
  ```

- **Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

### `equal_degree_factorization`

- **In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

- **Call:**

  ```rust
  pub fn equal_degree_factorization(
      field: Fp,
      f: &[u32],
      d: usize,
      out: &mut [Factor],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `f` (`&[u32]`, unit coefficients): a non-constant polynomial without a repeated factor. Limits: see the meaning.
  - `d` (`usize`, unit degree): the degree of each factor, which divides the degree of `f`. Limits: any size.
  - `out` (`&mut [Factor]`, unit factor entries): a list of factor entries. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The number of factors written to `out`.
- **Errors:** the function fails when `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{
    equal_degree_factorization, Factor, Fp,
};

let gf7 = Fp::new(7)?;
let mut out = [Factor::EMPTY; 4];
// (x + 1)(x + 2): two factors of degree 1
let count = equal_degree_factorization(gf7, &[2, 3, 1], 1, &mut out)?;
let parts: Vec<_> = out[..count].iter().map(Factor::poly).collect();
println!("{parts:?}");
```

  Printed result:

  ```text
  [[1, 1], [2, 1]]
  ```

- **Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

### `factor`

- **In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

- **Call:**

  ```rust
  pub fn factor(
      field: Fp,
      f: &[u32],
      out: &mut [Factor],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `f` (`&[u32]`, unit coefficients): a non-zero polynomial of degree at most 64. Limits: at most 64; non-zero.
  - `out` (`&mut [Factor]`, unit factor entries): a list of factor entries. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The number of entries written to `out`.
- **Errors:** the function fails when an input is not valid, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{factor, Factor, Fp};

let gf7 = Fp::new(7)?;
let mut out = [Factor::EMPTY; 4];
// (x + 1)^2 (x + 2)
let count = factor(gf7, &[2, 5, 4, 1], &mut out)?;
let parts: Vec<_> = out[..count]
    .iter()
    .map(|g| (g.multiplicity, g.poly()))
    .collect();
println!("{parts:?}");
```

  Printed result:

  ```text
  [(2, [1, 1]), (1, [2, 1])]
  ```

- **Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

### `ntt_root`

- **In plain words:** Finds a number that you can use as the root for a transform of a given length.

- **Call:**

  ```rust
  pub fn ntt_root(field: Fp, n: usize) -> Result<u32, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `n` (`usize`, unit values): the transform length. Limits: a power of two that divides `p - 1`.

- **Result:** type `Result<u32, Error>`. A number below `p` whose order is `n`.
- **Errors:** the function fails when `n` is zero, is not a power of two, or does not divide `p - 1`.
  - `Error::InvalidInput`. To correct it: Give an `n` that follows the limits above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, ntt::ntt_root};

  let f = Fp::new(17)?;
  assert_eq!(ntt_root(f, 4)?, 13);
  ```

- **Method:** It raises the smallest primitive root to the power `(p - 1) / n`.

### `ntt`

- **In plain words:** Turns a list of numbers into its transform, in place.

- **Call:**

  ```rust
  pub fn ntt(field: Fp, data: &mut [u32], root: u32) -> Result<(), Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `data` (`&mut [u32]`, unit values mod `p`): `n` values below `p`. Limits: `n` is a power of two that divides `p - 1`.
  - `root` (`u32`, unit value mod `p`): a primitive `n`-th root of unity. Limits: its order is `n`.

- **Result:** type `Result<(), Error>`. `data` holds the transform.
- **Errors:** the function fails when the length is not a power of two or does not divide `p - 1`, a value is not below `p`, or `root` does not have order `n`.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, ntt::ntt};

  let f = Fp::new(17)?;
  let mut data = [1, 2, 3, 4];
  ntt(f, &mut data, 4)?;
  assert_eq!(data, [10, 7, 15, 6]);
  ```

- **Method:** It reorders the list by reversed bits, then combines pairs in `log n` rounds.

### `intt`

- **In plain words:** Undoes the forward transform and gives back the original list.

- **Call:**

  ```rust
  pub fn intt(field: Fp, data: &mut [u32], root: u32) -> Result<(), Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `data` (`&mut [u32]`, unit values mod `p`): `n` values below `p`. Limits: `n` is a power of two that divides `p - 1`.
  - `root` (`u32`, unit value mod `p`): the same root as for the forward transform. Limits: its order is `n`.

- **Result:** type `Result<(), Error>`. `data` holds the inverse transform.
- **Errors:** the function fails when the length is not a power of two or does not divide `p - 1`, a value is not below `p`, or `root` does not have order `n`.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, ntt::intt};

  let f = Fp::new(17)?;
  let mut data = [10, 7, 15, 6];
  intt(f, &mut data, 4)?;
  assert_eq!(data, [1, 2, 3, 4]);
  ```

- **Method:** It runs the forward steps with the inverse root, then multiplies by the inverse of `n`.

### `convolve_mod`

- **In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

- **Call:**

  ```rust
  pub fn convolve_mod(
      field: Fp,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
      scratch: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a`, `b` (`&[u32]`, unit coefficients): non-empty lists of values below `p`. Limits: not empty.
  - `out`, `scratch` (`&mut [u32]`, unit values): buffers with room for `n` values. Limits: `n` is the power of two at or above `len(a) + len(b) - 1`, and it divides `p - 1`.

- **Result:** type `Result<usize, Error>`. The length `len(a) + len(b) - 1`. The product is at the start of `out`.
- **Errors:** the function fails when an input is empty or has a value not below `p`, `n` does not divide `p - 1`, or `out` or `scratch` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits above.
  - `Error::BufferTooSmall`. To correct it: Give longer buffers. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, ntt::convolve_mod};

  let f = Fp::new(17)?;
  let (mut out, mut scratch) = ([0; 4], [0; 4]);
  let m = convolve_mod(f, &[1, 2], &[3, 4, 5], &mut out, &mut scratch)?;
  assert_eq!(&out[..m], &[3, 10, 13, 10]);
  ```

- **Method:** It uses the transform, a product of entries, and the inverse transform.

### `convolve_cyclic_mod`

- **In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

- **Call:**

  ```rust
  pub fn convolve_cyclic_mod(
      field: Fp,
      a: &[u32],
      b: &[u32],
      out: &mut [u32],
      scratch: &mut [u32],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `a`, `b` (`&[u32]`, unit coefficients): lists of `n` values below `p`. Limits: `n` is a power of two that divides `p - 1`.
  - `out`, `scratch` (`&mut [u32]`, unit values): buffers with room for `n` values. Limits: at least `n` entries.

- **Result:** type `Result<(), Error>`. `out` holds the `n` entries of the cyclic convolution.
- **Errors:** the function fails when the length is not a power of two that divides `p - 1`, `b` has another length than `a`, a value is not below `p`, or a buffer is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits above.
  - `Error::BufferTooSmall`. To correct it: Give longer buffers. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, ntt::convolve_cyclic_mod};

  let f = Fp::new(17)?;
  let (mut out, mut scratch) = ([0; 2], [0; 2]);
  convolve_cyclic_mod(f, &[1, 2], &[3, 4], &mut out, &mut scratch)?;
  assert_eq!(out, [11, 10]);
  ```

- **Method:** It uses the transform, a product of entries, and the inverse transform.

### `hamming_encode`

- **In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

- **Call:**

  ```rust
  pub fn hamming_encode(r: u32, message: u64) -> Result<u64, Error>
  ```

- **Inputs:**

  - `r` (`u32`, unit check bits): the number of check bits, from 2 to 6. Limits: from 2 to 6.
  - `message` (`u64`, unit bits): a number with `2^r - r - 1` bits. Limits: 0 to 2^64 - 1.

- **Result:** type `Result<u64, Error>`. A codeword of `2^r - 1` bits.
- **Errors:** the function fails when `r` is outside 2 to 6, or `message` has too many bits.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::hamming_encode;

  println!("{:?}", hamming_encode(3, 0b1011));
  ```

  Printed result:

  ```text
  Ok(85)
  ```

- **Method:** It places the data bits and sets each check bit to the parity of its group.

### `hamming_syndrome`

- **In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

- **Call:**

  ```rust
  pub fn hamming_syndrome(r: u32, word: u64) -> Result<u32, Error>
  ```

- **Inputs:**

  - `r` (`u32`, unit check bits): from 2 to 6. Limits: from 2 to 6.
  - `word` (`u64`, unit bits): a number with `2^r - 1` bits. Limits: 0 to 2^64 - 1.

- **Result:** type `Result<u32, Error>`. A number from 0 to `2^r - 1`.
- **Errors:** the function fails when `r` is outside 2 to 6, or `word` has too many bits.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::hamming_syndrome;

println!("{:?}", hamming_syndrome(3, 0b001_0011));
```

  Printed result:

  ```text
  Ok(6)
  ```

- **Method:** It adds, with exclusive or, the positions of all bits that are set.

### `hamming_decode`

- **In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

- **Call:**

  ```rust
  pub fn hamming_decode(
      r: u32,
      word: u64,
  ) -> Result<BinaryDecoded, Error>
  ```

- **Inputs:**

  - `r` (`u32`, unit check bits): from 2 to 6. Limits: from 2 to 6.
  - `word` (`u64`, unit bits): a number with `2^r - 1` bits. Limits: 0 to 2^64 - 1.

- **Result:** type `Result<BinaryDecoded, Error>`. The message, the repaired codeword and the number of repaired bits.
  - `BinaryDecoded` has three fields:
    - `codeword: u64`: the codeword that the decoder chose.
    - `message: u64`: the message of that codeword.
    - `errors: u32`: the number of bits in which the received word and `codeword` differ.
- **Errors:** the function fails when `r` is outside 2 to 6, or `word` has too many bits.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::hamming_decode;

println!("{:?}", hamming_decode(3, 0b001_0011));
```

  Printed result:

  ```text
  Ok(BinaryDecoded { codeword: 51, message: 6, errors: 1 })
  ```

- **Method:** It computes the syndrome and flips the bit that it points to.

### `extended_hamming_encode`

- **In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

- **Call:**

  ```rust
  pub fn extended_hamming_encode(
      r: u32,
      message: u64,
  ) -> Result<u64, Error>
  ```

- **Inputs:**

  - `r` (`u32`, unit check bits): from 2 to 6. Limits: from 2 to 6.
  - `message` (`u64`, unit bits): a number with `2^r - r - 1` bits. Limits: 0 to 2^64 - 1.

- **Result:** type `Result<u64, Error>`. A codeword of `2^r` bits.
- **Errors:** the function fails when `r` is outside 2 to 6, or `message` has too many bits.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::extended_hamming_encode;

  println!("{:?}", extended_hamming_encode(3, 0b1011));
  ```

  Printed result:

  ```text
  Ok(85)
  ```

- **Method:** It encodes with Hamming and adds an overall parity bit.

### `extended_hamming_decode`

- **In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

- **Call:**

  ```rust
  pub fn extended_hamming_decode(
      r: u32,
      word: u64,
  ) -> Result<BinaryDecoded, Error>
  ```

- **Inputs:**

  - `r` (`u32`, unit check bits): from 2 to 6. Limits: from 2 to 6.
  - `word` (`u64`, unit bits): a number with `2^r` bits. Limits: 0 to 2^64 - 1.

- **Result:** type `Result<BinaryDecoded, Error>`. The message, the repaired codeword and the number of repaired bits.
- **Errors:** the function fails when `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::DecodingFailure`. To correct it: The word has more wrong symbols than the code can repair. Get the word again.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::extended_hamming_decode;

println!("{:?}", extended_hamming_decode(3, 0b001_0011));
```

  Printed result:

  ```text
  Ok(BinaryDecoded { codeword: 51, message: 6, errors: 1 })
  ```

- **Method:** It compares the syndrome with the overall parity.

### `bch_generator`

- **In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

- **Call:**

  ```rust
  pub fn bch_generator(m: u32, prim: u32, t: u32) -> Result<u64, Error>
  ```

- **Inputs:**

  - `m` (`u32`, unit degree): from 2 to 6. Limits: from 2 to 6.
  - `prim` (`u32`, unit bit mask): a primitive polynomial of degree `m`, written as bits. Limits: 0 to 4294967295.
  - `t` (`u32`, unit bits): the number of bit errors to repair. Limits: 0 to 4294967295.

- **Result:** type `Result<u64, Error>`. The generator polynomial, written as bits.
- **Errors:** the function fails when `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::bch_generator;

  // m = 4, prim = x^4 + x + 1, t = 2
  println!("{:?}", bch_generator(4, 0b10011, 2));
  ```

  Printed result:

  ```text
  Ok(465)
  ```

- **Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### `bch_dimension`

- **In plain words:** Tells you how many message bits one word of a BCH code holds.

- **Call:**

  ```rust
  pub fn bch_dimension(m: u32, prim: u32, t: u32) -> Result<u32, Error>
  ```

- **Inputs:**

  - `m` (`u32`, unit degree): from 2 to 6. Limits: from 2 to 6.
  - `prim` (`u32`, unit bit mask): a primitive polynomial of degree `m`. Limits: 0 to 4294967295.
  - `t` (`u32`, unit bits): the number of errors to repair. Limits: 0 to 4294967295.

- **Result:** type `Result<u32, Error>`. The number of message bits, `n` minus the degree of the generator.
- **Errors:** the function fails when the code is not valid, as for the generator.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::bch_dimension;

  // m = 4, prim = x^4 + x + 1, t = 2
  println!("{:?}", bch_dimension(4, 0b10011, 2));
  ```

  Printed result:

  ```text
  Ok(7)
  ```

- **Method:** It subtracts the generator degree from `n`.

### `bch_encode`

- **In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

- **Call:**

  ```rust
  pub fn bch_encode(
      m: u32,
      prim: u32,
      t: u32,
      message: u64,
  ) -> Result<u64, Error>
  ```

- **Inputs:**

  - `m` (`u32`, unit degree): from 2 to 6. Limits: from 2 to 6.
  - `prim` (`u32`, unit bit mask): a primitive polynomial of degree `m`, written as bits. Limits: 0 to 4294967295.
  - `t` (`u32`, unit bits): the number of bit errors to repair. Limits: 0 to 4294967295.
  - `message` (`u64`, unit bits): a number below `2^k`, where `k` is the dimension. Limits: below `2^k`.

- **Result:** type `Result<u64, Error>`. A codeword of `n` bits.
- **Errors:** the function fails when the code is not valid, or the message is too large.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::bch_encode;

  // m = 4, prim = x^4 + x + 1, t = 2
  println!("{:?}", bch_encode(4, 0b10011, 2, 0b10110));
  ```

  Printed result:

  ```text
  Ok(5807)
  ```

- **Method:** It shifts the message, divides by the generator and appends the remainder.

### `bch_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

- **Call:**

  ```rust
  pub fn bch_syndromes(
      m: u32,
      prim: u32,
      t: u32,
      word: u64,
      out: &mut [u32],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `m` (`u32`, unit degree): from 2 to 6. Limits: from 2 to 6.
  - `prim` (`u32`, unit bit mask): a primitive polynomial of degree `m`, written as bits. Limits: 0 to 4294967295.
  - `t` (`u32`, unit bits): the number of bit errors to repair. Limits: 0 to 4294967295.
  - `word` (`u64`, unit bits): a number below `2^n`. Limits: below `2^n`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list for `2t` values. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The values, written to `out`.
- **Errors:** the function fails when the code is not valid, the word is too large, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{bch_encode, bch_syndromes};

// one bit is wrong
let word = bch_encode(4, 0b10011, 2, 0b10110)? ^ 0b100;
let mut out = [0; 4];
bch_syndromes(4, 0b10011, 2, word, &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [4, 3, 12, 5]
  ```

- **Method:** It puts the powers of the root into the word polynomial.

### `bch_decode`

- **In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

- **Call:**

  ```rust
  pub fn bch_decode(
      m: u32,
      prim: u32,
      t: u32,
      word: u64,
  ) -> Result<BinaryDecoded, Error>
  ```

- **Inputs:**

  - `m` (`u32`, unit degree): from 2 to 6. Limits: from 2 to 6.
  - `prim` (`u32`, unit bit mask): a primitive polynomial of degree `m`, written as bits. Limits: 0 to 4294967295.
  - `t` (`u32`, unit bits): the number of bit errors to repair. Limits: 0 to 4294967295.
  - `word` (`u64`, unit bits): a number below `2^n`. Limits: below `2^n`.

- **Result:** type `Result<BinaryDecoded, Error>`. The message, the repaired codeword and the number of repaired bits.
- **Errors:** the function fails when the code is not valid, the word is too large, or there are more than `t` wrong bits.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::DecodingFailure`. To correct it: The word has more wrong symbols than the code can repair. Get the word again.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{bch_decode, bch_encode};

  // two bits are wrong
  let word = bch_encode(4, 0b10011, 2, 0b10110)? ^ 0b1001;
  println!("{:?}", bch_decode(4, 0b10011, 2, word));
  ```

  Printed result:

  ```text
  Ok(BinaryDecoded { codeword: 5807, message: 22, errors: 2 })
  ```

- **Method:** It finds the error positions from the syndromes and flips those bits.

### `rs_generator`

- **In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

- **Call:**

  ```rust
  pub fn rs_generator(
      field: Fp,
      n: usize,
      k: usize,
      alpha: u32,
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `n` (`usize`, unit symbols): the length, from 2 to 64. Limits: from 2 to 64.
  - `k` (`usize`, unit symbols): the number of message symbols, from 1 to `n` - 1. Limits: from 1 to `n` - 1.
  - `alpha` (`u32`, unit element): a number of order `n`. Limits: 0 to 4294967295.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `n - k + 1` places. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The generator polynomial, written to `out`.
- **Errors:** the function fails when `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{Fp, rs_generator};

  let gf7 = Fp::new(7)?;
  let mut out = [0; 5];
  // n = 6, k = 2, alpha = 3
  let len = rs_generator(gf7, 6, 2, 3, &mut out)?;
  println!("{:?}", &out[..len]);
  ```

  Printed result:

  ```text
  [4, 2, 3, 6, 1]
  ```

- **Method:** It multiplies the factors `x` minus a power of `alpha`.

### `rs_encode`

- **In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

- **Call:**

  ```rust
  pub fn rs_encode(
      field: Fp,
      n: usize,
      k: usize,
      alpha: u32,
      message: &[u32],
      out: &mut [u32],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `n` (`usize`, unit symbols): the length, from 2 to 64. Limits: from 2 to 64.
  - `k` (`usize`, unit symbols): symbols below `p`. Limits: below `p`.
  - `alpha` (`u32`, unit element): a number of order `n`. Limits: 0 to 4294967295.
  - `message` (`&[u32]`, unit symbols): symbols below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `n` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The codeword, written to `out`.
- **Errors:** the function fails when the code is not valid, a symbol is not below `p`, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{Fp, rs_encode};

let gf7 = Fp::new(7)?;
let mut out = [0; 6];
rs_encode(gf7, 6, 2, 3, &[4, 5], &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [1, 3, 2, 6, 4, 5]
  ```

- **Method:** It divides the shifted message by the generator and subtracts the remainder.

### `rs_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

- **Call:**

  ```rust
  pub fn rs_syndromes(
      field: Fp,
      n: usize,
      k: usize,
      alpha: u32,
      word: &[u32],
      out: &mut [u32],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `n` (`usize`, unit symbols): symbols below `p`. Limits: below `p`.
  - `k` (`usize`, unit symbols): the number of message symbols, from 1 to `n` - 1. Limits: from 1 to `n` - 1.
  - `alpha` (`u32`, unit element): a number of order `n`. Limits: 0 to 4294967295.
  - `word` (`&[u32]`, unit symbols): symbols below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `n - k` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The values, written to `out`.
- **Errors:** the function fails when the code is not valid, the word has a wrong length or symbol, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{Fp, rs_encode, rs_syndromes};

let gf7 = Fp::new(7)?;
let mut word = [0; 6];
rs_encode(gf7, 6, 2, 3, &[4, 5], &mut word)?;
word[1] = gf7.add(word[1], 1); // one symbol is wrong
let mut out = [0; 4];
rs_syndromes(gf7, 6, 2, 3, &word, &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [3, 2, 6, 4]
  ```

- **Method:** It puts the powers of `alpha` into the word polynomial.

### `rs_decode`

- **In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

- **Call:**

  ```rust
  pub fn rs_decode(
      field: Fp,
      n: usize,
      k: usize,
      alpha: u32,
      word: &[u32],
      out: &mut [u32],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `n` (`usize`, unit symbols): symbols below `p`. Limits: below `p`.
  - `k` (`usize`, unit symbols): the number of message symbols, from 1 to `n` - 1. Limits: from 1 to `n` - 1.
  - `alpha` (`u32`, unit element): a number of order `n`. Limits: 0 to 4294967295.
  - `word` (`&[u32]`, unit symbols): symbols below `p`. Limits: below `p`.
  - `out` (`&mut [u32]`, unit coefficients or elements): a list of `n` places. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The number of repaired symbols. The repaired word is in `out`.
- **Errors:** the function fails when the code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
  - `Error::DecodingFailure`. To correct it: The word has more wrong symbols than the code can repair. Get the word again.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{Fp, rs_decode, rs_encode};

let gf7 = Fp::new(7)?;
let mut word = [0; 6];
rs_encode(gf7, 6, 2, 3, &[4, 5], &mut word)?;
word[1] = gf7.add(word[1], 1); // two symbols are wrong
word[4] = gf7.add(word[4], 2);
let mut out = [0; 6];
let count = rs_decode(gf7, 6, 2, 3, &word, &mut out)?;
println!("{count:?} {out:?}");
```

  Printed result:

  ```text
  2 [1, 3, 2, 6, 4, 5]
  ```

- **Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

### `rm_dimension`

- **In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

- **Call:**

  ```rust
  pub fn rm_dimension(r: u32, m: u32) -> Result<u32, Error>
  ```

- **Inputs:**

  - `r` (`u32`, unit order): from 0 to `m`. Limits: from 0 to `m`.
  - `m` (`u32`, unit variables): from 1 to 6. Limits: from 1 to 6.

- **Result:** type `Result<u32, Error>`. The number of message bits.
- **Errors:** the function fails when `m` is outside 1 to 6, or `r` is above `m`.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::rm_dimension;

  println!("{:?}", rm_dimension(1, 3));
  ```

  Printed result:

  ```text
  Ok(4)
  ```

- **Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### `rm_generator`

- **In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

- **Call:**

  ```rust
  pub fn rm_generator(
      r: u32,
      m: u32,
      rows: &mut [u64],
  ) -> Result<usize, Error>
  ```

- **Inputs:**

  - `r` (`u32`, unit order): from 0 to `m`. Limits: from 0 to `m`.
  - `m` (`u32`, unit variables): from 1 to 6. Limits: from 1 to 6.
  - `rows` (`&mut [u64]`, unit bit words): a list of places for the rows. Limits: see the meaning.

- **Result:** type `Result<usize, Error>`. The number of rows, written to `rows`. Each row is a number of `2^m` bits.
- **Errors:** the function fails when `r` or `m` is outside its range, or `rows` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::rm_generator;

  let mut rows = [0; 8];
  let count = rm_generator(1, 3, &mut rows)?;
  println!("{:?}", &rows[..count]);
  ```

  Printed result:

  ```text
  [255, 170, 204, 240]
  ```

- **Method:** It makes one row for each product of at most `r` variables.

### `rm_encode`

- **In plain words:** Turns a message into a Reed-Muller codeword.

- **Call:**

  ```rust
  pub fn rm_encode(r: u32, m: u32, message: u64) -> Result<u64, Error>
  ```

- **Inputs:**

  - `r` (`u32`, unit order): from 0 to `m`. Limits: from 0 to `m`.
  - `m` (`u32`, unit variables): from 1 to 6. Limits: from 1 to 6.
  - `message` (`u64`, unit bits): a number below `2^k`. Limits: below `2^k`.

- **Result:** type `Result<u64, Error>`. A codeword of `2^m` bits.
- **Errors:** the function fails when `r` or `m` is outside its range, or the message is too large.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::rm_encode;

  println!("{:?}", rm_encode(1, 3, 0b1010));
  ```

  Printed result:

  ```text
  Ok(90)
  ```

- **Method:** It adds the rows of the generator that the message bits select.

### `rm_decode`

- **In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

- **Call:**

  ```rust
  pub fn rm_decode(
      r: u32,
      m: u32,
      word: u64,
  ) -> Result<BinaryDecoded, Error>
  ```

- **Inputs:**

  - `r` (`u32`, unit order): from 0 to `m`. Limits: from 0 to `m`.
  - `m` (`u32`, unit variables): from 1 to 6. Limits: from 1 to 6.
  - `word` (`u64`, unit bits): a number below `2^(2^m)`. Limits: below `2^.

- **Result:** type `Result<BinaryDecoded, Error>`. The message, the repaired codeword and the number of repaired bits.
- **Errors:** the function fails when `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::DecodingFailure`. To correct it: The word has more wrong symbols than the code can repair. Get the word again.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::{rm_decode, rm_encode};

  let word = rm_encode(1, 3, 0b1010)? ^ 0b0001_0000; // one bit is wrong
  println!("{:?}", rm_decode(1, 3, word));
  ```

  Printed result:

  ```text
  Ok(BinaryDecoded { codeword: 90, message: 10, errors: 1 })
  ```

- **Method:** It uses majority votes, one level after the other.

### `sphere_volume`

- **In plain words:** Counts the words that differ from a given word in at most `r` places.

- **Call:**

  ```rust
  pub fn sphere_volume(q: u32, n: u32, r: u32) -> Result<u128, Error>
  ```

- **Inputs:**

  - `q` (`u32`, unit symbols (alphabet size)): at least 2. Limits: at least 2.
  - `n` (`u32`, unit symbols): a length from 0. Limits: 0 to 4294967295.
  - `r` (`u32`, unit symbols): from 0 to `n`. Limits: from 0 to `n`.

- **Result:** type `Result<u128, Error>`. A whole number.
- **Errors:** the function fails when `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::Overflow`. To correct it: Use smaller inputs, so that the exact result fits its type.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::sphere_volume;

  println!("{:?}", sphere_volume(2, 7, 1));
  ```

  Printed result:

  ```text
  Ok(8)
  ```

- **Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### `singleton_bound`

- **In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

- **Call:**

  ```rust
  pub fn singleton_bound(q: u32, n: u32, d: u32) -> Result<u128, Error>
  ```

- **Inputs:**

  - `q` (`u32`, unit symbols (alphabet size)): at least 2. Limits: at least 2.
  - `n` (`u32`, unit symbols): at least 1. Limits: at least 1.
  - `d` (`u32`, unit symbols): from 1 to `n`. Limits: from 1 to `n`.

- **Result:** type `Result<u128, Error>`. The largest number of codewords, `q^(n - d + 1)`.
- **Errors:** the function fails when an input is outside its range, or the result is too large.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::Overflow`. To correct it: Use smaller inputs, so that the exact result fits its type.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::singleton_bound;

  println!("{:?}", singleton_bound(2, 7, 3));
  ```

  Printed result:

  ```text
  Ok(32)
  ```

- **Method:** It computes the power.

### `hamming_bound`

- **In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

- **Call:**

  ```rust
  pub fn hamming_bound(q: u32, n: u32, d: u32) -> Result<u128, Error>
  ```

- **Inputs:**

  - `q` (`u32`, unit symbols (alphabet size)): at least 2. Limits: at least 2.
  - `n` (`u32`, unit symbols): at least 1. Limits: at least 1.
  - `d` (`u32`, unit symbols): from 1 to `n`. Limits: from 1 to `n`.

- **Result:** type `Result<u128, Error>`. The largest number of codewords.
- **Errors:** the function fails when an input is outside its range, or the result is too large.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::Overflow`. To correct it: Use smaller inputs, so that the exact result fits its type.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::hamming_bound;

  println!("{:?}", hamming_bound(2, 7, 3));
  ```

  Printed result:

  ```text
  Ok(16)
  ```

- **Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### `gilbert_varshamov_bound`

- **In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

- **Call:**

  ```rust
  pub fn gilbert_varshamov_bound(
      q: u32,
      n: u32,
      d: u32,
  ) -> Result<u128, Error>
  ```

- **Inputs:**

  - `q` (`u32`, unit symbols (alphabet size)): at least 2. Limits: at least 2.
  - `n` (`u32`, unit symbols): at least 1. Limits: at least 1.
  - `d` (`u32`, unit symbols): from 1 to `n`. Limits: from 1 to `n`.

- **Result:** type `Result<u128, Error>`. A whole number.
- **Errors:** the function fails when an input is outside its range, or the result is too large.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::Overflow`. To correct it: Use smaller inputs, so that the exact result fits its type.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::gilbert_varshamov_bound;

  println!("{:?}", gilbert_varshamov_bound(2, 7, 3));
  ```

  Printed result:

  ```text
  Ok(5)
  ```

- **Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### `plotkin_bound`

- **In plain words:** Tells you the most codewords of a binary code when the distance is large.

- **Call:**

  ```rust
  pub fn plotkin_bound(n: u32, d: u32) -> Result<u128, Error>
  ```

- **Inputs:**

  - `n` (`u32`, unit symbols): at least 1. Limits: at least 1.
  - `d` (`u32`, unit symbols): from 1 to `n`. Limits: from 1 to `n`.

- **Result:** type `Result<u128, Error>`. The largest number of codewords.
- **Errors:** the function fails when an input is outside its range, or the bound does not hold for these values.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::NoValue`. To correct it: Use inputs for which the value exists.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::plotkin_bound;

  println!("{:?}", plotkin_bound(8, 5));
  ```

  Printed result:

  ```text
  Ok(4)
  ```

- **Method:** It uses the Plotkin formula for `2d > n`.

### `griesmer_length`

- **In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

- **Call:**

  ```rust
  pub fn griesmer_length(q: u32, k: u32, d: u64) -> Result<u64, Error>
  ```

- **Inputs:**

  - `q` (`u32`, unit symbols (alphabet size)): at least 2. Limits: at least 2.
  - `k` (`u32`, unit symbols): at least 1. Limits: at least 1.
  - `d` (`u64`, unit symbols): at least 1. Limits: at least 1.

- **Result:** type `Result<u64, Error>`. The least length.
- **Errors:** the function fails when an input is outside its range, or the result is too large.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::Overflow`. To correct it: Use smaller inputs, so that the exact result fits its type.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::griesmer_length;

  println!("{:?}", griesmer_length(2, 4, 3));
  ```

  Printed result:

  ```text
  Ok(7)
  ```

- **Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

### `weight_distribution`

- **In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

- **Call:**

  ```rust
  pub fn weight_distribution(
      field: Fp,
      n: usize,
      k: usize,
      generator: &[u32],
      out: &mut [u64],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `field` (`Fp`, no unit): the prime field to work in. Limits: see the meaning.
  - `n` (`usize`, unit symbols): from 1 to 64. Limits: from 1 to 64.
  - `k` (`usize`, unit symbols): times `n` symbols below `p`. Limits: below `p`.
  - `generator` (`&[u32]`, unit symbols): times `n` symbols below `p`. Limits: below `p`.
  - `out` (`&mut [u64]`, unit counts or bit words): a list of `n + 1` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.
- **Errors:** the function fails when an input is outside its range, there are too many codewords, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
  - `Error::Overflow`. To correct it: Use smaller inputs, so that the exact result fits its type.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::{Fp, weight_distribution};

let gf2 = Fp::new(2)?;
// the generator matrix of a [7, 4] Hamming code,
// one row after the other
let generator = [
    1, 0, 0, 0, 1, 1, 0,
    0, 1, 0, 0, 1, 0, 1,
    0, 0, 1, 0, 0, 1, 1,
    0, 0, 0, 1, 1, 1, 1,
];
let mut out = [0; 8];
weight_distribution(gf2, 7, 4, &generator, &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [1, 0, 0, 7, 7, 0, 0, 1]
  ```

- **Method:** It makes every codeword from the generator rows and counts its weight.

### `krawtchouk`

- **In plain words:** Computes a number that you need to move between a code and its dual code.

- **Call:**

  ```rust
  pub fn krawtchouk(
      q: u32,
      n: u32,
      j: u32,
      x: u32,
  ) -> Result<i128, Error>
  ```

- **Inputs:**

  - `q` (`u32`, unit symbols (alphabet size)): at least 2. Limits: at least 2.
  - `n` (`u32`, unit symbols): from 0 to 64. Limits: from 0 to 64.
  - `j` (`u32`, unit count): from 0 to `n`. Limits: from 0 to `n`.
  - `x` (`u32`, unit element): from 0 to `n`. Limits: from 0 to `n`.

- **Result:** type `Result<i128, Error>`. A whole number, which can be negative.
- **Errors:** the function fails when an input is outside its range, or the result is too large.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::Overflow`. To correct it: Use smaller inputs, so that the exact result fits its type.
- **Example:**

  ```rust
  use ricemath_finite_fields_codes::krawtchouk;

  println!("{:?}", krawtchouk(2, 7, 2, 3));
  ```

  Printed result:

  ```text
  Ok(-3)
  ```

- **Method:** It sums products of binomial numbers with signs.

### `macwilliams`

- **In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

- **Call:**

  ```rust
  pub fn macwilliams(
      q: u32,
      n: usize,
      k: u32,
      a: &[u64],
      out: &mut [u64],
  ) -> Result<(), Error>
  ```

- **Inputs:**

  - `q` (`u32`, unit symbols (alphabet size)): at least 2. Limits: at least 2.
  - `n` (`usize`, unit symbols): from 0 to 64. Limits: from 0 to 64.
  - `k` (`u32`, unit symbols): the dimension. Limits: 0 to 4294967295.
  - `a` (`&[u64]`, unit element): the counts of the code, `n + 1` places. Limits: see the meaning.
  - `out` (`&mut [u64]`, unit counts or bit words): a list of `n + 1` places. Limits: see the meaning.

- **Result:** type `Result<(), Error>`. The counts of the dual code, written to `out`.
- **Errors:** the function fails when an input is outside its range, `a` is not a valid count list, or `out` is too short.
  - `Error::InvalidInput`. To correct it: Give inputs that follow the limits in the table above.
  - `Error::BufferTooSmall`. To correct it: Give a longer `out`. The field `needed` of the error gives the length.
- **Example:**

  ```rust
use ricemath_finite_fields_codes::macwilliams;

// the weight counts of the [7, 4] Hamming code: 1, 0, 0, 7, 7, 0, 0, 1
let mut out = [0; 8];
macwilliams(2, 7, 4, &[1, 0, 0, 7, 7, 0, 0, 1], &mut out)?;
println!("{out:?}");
```

  Printed result:

  ```text
  [1, 0, 0, 0, 7, 0, 0, 0]
  ```

- **Method:** It applies the MacWilliams transform with Krawtchouk numbers.

## Errors

Every function that can fail returns `Result<_, Error>`. `Error` is `#[non_exhaustive]`. It implements `Display` and `core::error::Error`. The crate checks the inputs before it calculates. The cases of `Error` are:

| Error | Cause | What to correct |
|---|---|---|
| `InvalidInput { name, reason }` | A modulus that is not prime, a coefficient that is not below `p`, a size out of range, a slice of the wrong length, or a missing property (not square-free, `alpha` of the wrong order, `prim` not primitive). `name` is the argument. | Change the argument that `name` gives. |
| `BufferTooSmall { name, needed }` | An output slice is too short. | Give a slice of at least `needed` places. |
| `NoInverse` | `Fp::inv`, `Fp::div` or `ExtField::inv` of an element that has no inverse. | Do not divide by zero or by a zero divisor. |
| `NoValue { reason }` | `plotkin_bound` outside its condition; `first_irreducible` or `first_primitive` if the search finds none. | Use other values. |
| `Overflow { reason }` | An exact value does not fit its integer type (bounds, Krawtchouk, MacWilliams, `order_of_x`, `is_primitive`, `first_primitive`). | Use smaller values. |
| `DecodingFailure` | `rs_decode`, `bch_decode`, `rm_decode` or `extended_hamming_decode` found no codeword that it can accept. | The word has too many wrong places. Get the word again. |

The quick start shows two of these errors.

## Number types

- Every value is a whole number. The crate uses no `f32` and no `f64`, and there is no tolerance.
- A field element is a `u32` below `p`. The prime `p` is below 2^32.
- A polynomial is a `&[u32]` slice of coefficients, lowest power first, with degree at most `MAX_DEGREE` (64). A result polynomial has at most `MAX_LEN` (65) coefficients.
- An element of an extension field is a slice of exactly `m` coefficients, with `m` at most `MAX_EXT_DEGREE` (32).
- A binary word is a `u64`. Bit `i` is place `i`.
- Counts and bounds are `u64`, `u128` or `i128` (for example `krawtchouk` gives an `i128`). A value that does not fit gives `Error::Overflow`.
- `VERSION` is the version of the crate, as a string.

## Accuracy

We compared the functions with other ways to get the same answers. [The validation report](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/validation-report.json) covers 81 functions with 5675 test rows: 4761 rows with a value and 914 rows with an error. It records 0 rows with a different answer. A test compares each result by equality: the largest error is 0, because every value is an exact integer.

- The first way is the definition or the textbook method, written in Python integers.
- The second way is another method, such as a brute-force search or linear algebra.
- The third way is sympy 1.14.0, a Python library.

These tests show that the answers agree on these cases. They are not a proof for all inputs. We did not measure the speed.

## Sources

The code is written new from the mathematical definitions. No code of another library was copied. The methods are the standard ones: Rabin's test for irreducible polynomials, the Cantor-Zassenhaus method for factoring, Berlekamp-Massey, Chien search and Forney's formula for Reed-Solomon codes, and Reed's majority-logic decoder for Reed-Muller codes. For the values of the tests we used the Python standard library and sympy 1.14.0 (BSD-3-Clause licence).

The books and papers that the methods come from are named in [PROVENANCE.md](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/PROVENANCE.md), with a table that says for each source whether the authors read it. For most of them the table says `none`: the authors did not read them.

<!-- bibliography:begin -->
Sources and methods: 60 of 104 public functions are complete in the [bibliography](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/bibliography.md); 44 are still gaps.
<!-- bibliography:end -->

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md).

### Rust 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

### Rust 0.1.1 (2026-12-08)

- A small fix release of the crate `ricemath-finite-fields-codes`.

### Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-finite-fields-codes` on crates.io.
- Exact finite-field and coding-theory functions. They use whole numbers only, no floating point.
- The library has no dependency, no unsafe code and no heap allocation. It works with `no_std`.
- Licence: MIT or Apache-2.0, at your option.
- Field functions: prime fields and extension fields, with add, subtract, multiply, power and inverse.
- Polynomial functions: add, multiply, divide with remainder, greatest common divisor, evaluate and derivative.
- Factoring: square-free, distinct-degree, equal-degree and full factoring of polynomials.
- Irreducible and primitive polynomials: tests and search.
- Codes: Hamming, extended Hamming, BCH, Reed-Solomon and Reed-Muller. Each has encode and decode functions where it makes sense.
- Bounds and weights: sphere volume, Singleton, Hamming, Gilbert-Varshamov, Plotkin and Griesmer bounds, weight distribution, Krawtchouk polynomials and the MacWilliams transform.
- Shared items: `Error`, `Factor`, `BinaryDecoded`, `MAX_DEGREE`, `MAX_LEN`, `MAX_EXT_DEGREE` and `VERSION`.

## Help

If you find a fault or have a question, open an issue on the [issues page](https://github.com/ricemath/ricemath-finite-fields-codes/issues).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
