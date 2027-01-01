# Ada library ricemath_finite_fields_codes

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

## In plain words

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. All results are whole numbers, so they are always exact. The Ada library is a native Ada 2022 port. It uses no other library.

## Install

Install with Alire using the crate name from `ada/alire.toml`:

```sh
alr with ricemath_finite_fields_codes
```

If the registry does not have this version, build it from the source. With Alire, make a copy and add the crate from it:

```sh
git clone https://github.com/ricemath/ricemath-finite-fields-codes
cd your-alire-project
alr with ricemath_finite_fields_codes --use=<path of the copy>/ada
```

Or build the library with GPRbuild from the project file in `ada/`:

```sh
git clone https://github.com/ricemath/ricemath-finite-fields-codes
cd ricemath-finite-fields-codes/ada
gprbuild -P ricemath_finite_fields_codes.gpr
```

Use `with "ricemath_finite_fields_codes.gpr";` in your own project file. Use the compiler switch `-gnat2022`.

## Types, units and errors

- `U32` and `U64` are 32-bit and 64-bit unsigned numbers. A word of a binary code is a `U64`; bit `i` is coordinate `i`.
- A polynomial is a `Poly.Vector` of coefficients, lowest power first. Each coefficient is below the modulus.
- A function that can fail returns a record with `Value` and `Status`, or it has an `out Status : Error` parameter. `Status.Kind` is `Ok` when the call worked.
- `Message (Status)` gives the text of an error. The error kinds are `Invalid_Input`, `No_Inverse`, `No_Value`, `Overflow`, `Buffer_Too_Small` and `Decoding_Failure`.
- A function never raises an exception for a wrong input. It returns an error.
- Limits: a polynomial has at most 64 degrees (`Max_Len` = 65 coefficients), and an extension degree is at most 32.

## Functions

### Fp::new

**In plain words:** Makes a number system that wraps around at a prime number. You need it first, before you do any other field work.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.New_Fp (P : U32) return Field_Result`

**Inputs:** `p`, a prime number from 2 to 4294967295 (it must fit in 32 bits).

**Result:** A field value for arithmetic modulo `p`.

**It fails when:** `p` is not a prime.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Field.Field_Result := Field.New_Fp (97);
```

### Fp::modulus

**In plain words:** Tells you the prime that the field wraps around at. You need it when you must loop over all numbers of the field.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Modulus (F : Fp) return U32`

**Inputs:** A field.

**Result:** The prime `p`.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
P : constant U32 := Field.Modulus (F);
```

### Fp::reduce

**In plain words:** Brings any large whole number into the field. The answer is the remainder after you divide by the prime.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Reduce (F : Fp; A : U64) return U32`

**Inputs:** `a`, a whole number from 0 to 2^64 - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
X : constant U32 := Field.Reduce (F, 1_000);
```

### Fp::add

**In plain words:** Adds two numbers of the field. The answer wraps around at the prime.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Add (F : Fp; A, B : U32) return U32`

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
X : constant U32 := Field.Add (F, 90, 20);
```

### Fp::sub

**In plain words:** Subtracts one number of the field from another. The answer wraps around at the prime, so it is never negative.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Sub (F : Fp; A, B : U32) return U32`

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
X : constant U32 := Field.Sub (F, 3, 5);
```

### Fp::neg

**In plain words:** Gives the number that you add to the input to get zero.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Neg (F : Fp; A : U32) return U32`

**Inputs:** `a`, from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
X : constant U32 := Field.Neg (F, 5);
```

### Fp::mul

**In plain words:** Multiplies two numbers of the field. The answer wraps around at the prime.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Mul (F : Fp; A, B : U32) return U32`

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
X : constant U32 := Field.Mul (F, 12, 9);
```

### Fp::pow

**In plain words:** Multiplies a number by itself many times, and keeps the answer in the field. You need it for large powers that you cannot do by hand.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Pow (F : Fp; A : U32; E : U64) return U32`

**Inputs:** `a`, from 0 to `p` - 1; `e`, the power, a whole number from 0 to 2^64 - 1.

**Result:** A number from 0 to `p` - 1. Any number to the power 0 gives 1.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
X : constant U32 := Field.Pow (F, 3, 10);
```

### Fp::inv

**In plain words:** Finds the number that you multiply by the input to get 1. You need it when you want to divide.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Inv (F : Fp; A : U32) return Element_Result`

**Inputs:** `a`, from 0 to `p` - 1.

**Result:** A number from 1 to `p` - 1.

**It fails when:** `a` is 0, because zero has no inverse.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Field.Element_Result := Field.Inv (F, 5);
```

### Fp::div

**In plain words:** Divides one number of the field by another. The answer is exact and it stays in the field.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Divide (F : Fp; A, B : U32) return Element_Result`

**Inputs:** `a` and `b`, each from 0 to `p` - 1.

**Result:** A number from 0 to `p` - 1.

**It fails when:** `b` is 0.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Field.Element_Result := Field.Divide (F, 6, 3);
```

### Fp::order

**In plain words:** Tells you how many times you must multiply a number by itself to get 1. It helps you to find numbers that make good codes.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Order (F : Fp; A : U32) return Order_Result`

**Inputs:** `a`, from 1 to `p` - 1.

**Result:** A whole number from 1 to `p` - 1 that divides `p` - 1.

**It fails when:** `a` is 0.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Field.Order_Result := Field.Order (F, 5);
```

### Fp::primitive_root

**In plain words:** Finds a number whose powers make every non-zero number of the field. You need it to build codes that use all the field.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Primitive_Root (F : Fp) return U32`

**Inputs:** A field.

**Result:** The smallest primitive root, a number from 1 to `p` - 1.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
G : constant U32 := Field.Primitive_Root (F);
```

### is_prime

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**Ada call:** `Ricemath_Finite_Fields_Codes.Field.Is_Prime (N : U32) return Boolean`

**Inputs:** `n`, a whole number from 0 to 4294967295.

**Result:** True when `n` is a prime, and false if not.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
B : constant Boolean := Field.Is_Prime (97);
```

### poly::degree

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Degree (A : Vector) return Integer`

**Inputs:** `a`, a list of coefficients.

**Result:** The degree, or nothing for the zero polynomial.

**It fails when:** It does not fail.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
D : constant Integer := Poly.Degree (A);
```

### poly::add

**In plain words:** Adds two polynomials.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Add (F : Fp; A, B : Vector; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Add (F, A, B, Out_V, Len, Status);
```

### poly::sub

**In plain words:** Subtracts one polynomial from another.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Sub (F : Fp; A, B : Vector; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Sub (F, A, B, Out_V, Len, Status);
```

### poly::scale

**In plain words:** Multiplies each coefficient of a polynomial by one number.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Scale (F : Fp; A : Vector; C : U32; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a`, a list of coefficients below `p`; `c`, a number below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Scale (F, A, 3, Out_V, Len, Status);
```

### poly::mul

**In plain words:** Multiplies two polynomials.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Mul (F : Fp; A, B : Vector; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, the answer has a degree above 64, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Mul (F, A, B, Out_V, Len, Status);
```

### poly::div_rem

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Div_Rem (F : Fp; A, B : Vector; Q, R : in out Vector; NQ, NR : out Natural; Status : out Error)`

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `quotient` and `remainder`, lists to hold the answers.

**Result:** The lengths of the quotient and of the remainder.

**It fails when:** `b` is the zero polynomial, an input is not valid, or an output list is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Div_Rem (F, A, B, Q, R, NQ, NR, Status);
```

### poly::rem

**In plain words:** Gives the remainder when you divide one polynomial by another.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Remainder (F : Fp; A, B : Vector; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `out`, a list to hold the answer.

**Result:** The length of the remainder, written to `out`.

**It fails when:** `b` is the zero polynomial, an input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Remainder (F, A, B, Out_V, Len, Status);
```

### poly::monic

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Monic (F : Fp; A : Vector; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Monic (F, A, Out_V, Len, Status);
```

### poly::gcd

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Gcd (F : Fp; A, B : Vector; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer (a monic polynomial), written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Gcd (F, A, B, Out_V, Len, Status);
```

### poly::eval

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Eval (F : Fp; A : Vector; X : U32) return Element_Result`

**Inputs:** A field; `a`, a list of coefficients below `p`; `x`, a number below `p`.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Poly.Element_Result := Poly.Eval (F, A, 2);
```

### poly::derivative

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Derivative (F : Fp; A : Vector; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Derivative (F, A, Out_V, Len, Status);
```

### poly::mul_mod

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Mul_Mod (F : Fp; A, B, M : Vector; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Mul_Mod (F, A, B, M, Out_V, Len, Status);
```

### poly::pow_mod

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

**Ada call:** `Ricemath_Finite_Fields_Codes.Poly.Pow_Mod (F : Fp; A : Vector; E : U64; M : Vector; Output : in out Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `a`, a list of coefficients below `p`; `e`, the power, from 0 to 2^64 - 1; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Poly.Pow_Mod (F, A, 5, M, Out_V, Len, Status);
```

### is_irreducible

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**Ada call:** `Ricemath_Finite_Fields_Codes.Irreducible.Is_Irreducible (F : Fp; A : Poly.Vector) return Boolean_Result`

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree from 1 to 64.

**Result:** True or false.

**It fails when:** The degree of `f` is below 1, or a coefficient is not below `p`.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Irreducible.Boolean_Result := Irreducible.Is_Irreducible (F, A);
```

### squarefree_factorization

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**Ada call:** `Ricemath_Finite_Fields_Codes.Sqfree.Squarefree_Factorization (F : Fp; Poly_F : Poly.Vector; Output : in out Factor_Vector; Count : out Natural; Status : out Error)`

**Inputs:** A field; `f`, a non-zero polynomial; `out`, a list of factor entries.

**Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.

**It fails when:** An input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Sqfree.Squarefree_Factorization (F, A, Parts, Count, Status);
```

### distinct_degree_factorization

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**Ada call:** `Ricemath_Finite_Fields_Codes.Sqfree.Distinct_Degree_Factorization (F : Fp; Poly_F : Poly.Vector; Output : in out Factor_Vector; Count : out Natural; Status : out Error)`

**Inputs:** A field; `f`, a non-zero polynomial without a repeated factor; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** `f` has a repeated factor, an input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Sqfree.Distinct_Degree_Factorization (F, A, Parts, Count, Status);
```

### equal_degree_factorization

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**Ada call:** `Ricemath_Finite_Fields_Codes.Factor_Poly.Equal_Degree_Factorization (F : Fp; Poly_F : Poly.Vector; D : Natural; Output : in out Sqfree.Factor_Vector; Count : out Natural; Status : out Error)`

**Inputs:** A field; `f`, a non-constant polynomial without a repeated factor; `d`, the degree of each factor, which divides the degree of `f`; `out`, a list of factor entries.

**Result:** The number of factors written to `out`.

**It fails when:** `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Factor_Poly.Equal_Degree_Factorization (F, A, 2, Parts, Count, Status);
```

### factor

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**Ada call:** `Ricemath_Finite_Fields_Codes.Factor_Poly.Factor (F : Fp; Poly_F : Poly.Vector; Output : in out Sqfree.Factor_Vector; Count : out Natural; Status : out Error)`

**Inputs:** A field; `f`, a non-zero polynomial of degree at most 64; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Factor_Poly.Factor (F, A, Parts, Count, Status);
```

### bch_generator

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bch.Bch_Generator (M, Prim, T : U32) return Word_Result`

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`, written as bits; `t`, the number of bit errors to repair.

**Result:** The generator polynomial, written as bits.

**It fails when:** `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Bch.Word_Result := Bch.Bch_Generator (4, 19, 1);
```

### bch_dimension

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bch.Bch_Dimension (M, Prim, T : U32) return Word_Result`

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`; `t`, the number of errors to repair.

**Result:** The number of message bits, `n` minus the degree of the generator.

**It fails when:** The code is not valid, as for the generator.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Bch.Word_Result := Bch.Bch_Dimension (4, 19, 1);
```

### bch_encode

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bch.Bch_Encode (M, Prim, T : U32; Message : U64) return Word_Result`

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `message`, a number below `2^k`, where `k` is the dimension.

**Result:** A codeword of `n` bits.

**It fails when:** The code is not valid, or the message is too large.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Bch.Word_Result := Bch.Bch_Encode (4, 19, 1, 11);
```

### bch_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bch.Bch_Syndromes (M, Prim, T : U32; Word : U64; Output : in out Poly.Vector; Status : out Error)`

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`; `out`, a list for `2t` values.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word is too large, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Bch.Bch_Syndromes (4, 19, 1, Word, Out_V, Status);
```

### bch_decode

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bch_Decode.Bch_Decode (M, Prim, T : U32; Word : U64) return Decode_Result`

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** The code is not valid, the word is too large, or there are more than `t` wrong bits.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
R : constant Bch_Decode.Decode_Result := Bch_Decode.Bch_Decode (4, 19, 1, Word);
```

### rs_generator

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**Ada call:** `Ricemath_Finite_Fields_Codes.Reed_Solomon.Rs_Generator (F : Fp; N, K : Natural; Alpha : U32; Output : in out Poly.Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `n`, the length, from 2 to 64; `k`, the number of message symbols, from 1 to `n` - 1; `alpha`, a number of order `n`; `out`, a list of `n - k + 1` places.

**Result:** The generator polynomial, written to `out`.

**It fails when:** `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Reed_Solomon.Rs_Generator (F, 6, 4, 3, Out_V, Len, Status);
```

### rs_encode

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**Ada call:** `Ricemath_Finite_Fields_Codes.Reed_Solomon.Rs_Encode (F : Fp; N, K : Natural; Alpha : U32; Message : Poly.Vector; Output : in out Poly.Vector; Status : out Error)`

**Inputs:** A field; `n`; `k`; `alpha`; `message`, `k` symbols below `p`; `out`, a list of `n` places.

**Result:** The codeword, written to `out`.

**It fails when:** The code is not valid, a symbol is not below `p`, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Reed_Solomon.Rs_Encode (F, 6, 4, 3, Msg, Out_V, Status);
```

### rs_syndromes

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**Ada call:** `Ricemath_Finite_Fields_Codes.Reed_Solomon.Rs_Syndromes (F : Fp; N, K : Natural; Alpha : U32; Word : Poly.Vector; Output : in out Poly.Vector; Status : out Error)`

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n - k` places.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word has a wrong length or symbol, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Reed_Solomon.Rs_Syndromes (F, 6, 4, 3, Word, Out_V, Status);
```

### rs_decode

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**Ada call:** `Ricemath_Finite_Fields_Codes.Rs_Decode.Rs_Decode (F : Fp; N, K : Natural; Alpha : U32; Word : Poly.Vector; Output : in out Poly.Vector; Changed : out Natural; Status : out Error)`

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n` places.

**Result:** The number of repaired symbols. The repaired word is in `out`.

**It fails when:** The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Rs_Decode.Rs_Decode (F, 6, 4, 3, Word, Out_V, Changed, Status);
```

### rm_dimension

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**Ada call:** `Ricemath_Finite_Fields_Codes.Reed_Muller.Rm_Dimension (R, M : U32) return Dimension_Result`

**Inputs:** `r`, from 0 to `m`; `m`, from 1 to 6.

**Result:** The number of message bits.

**It fails when:** `m` is outside 1 to 6, or `r` is above `m`.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
D : constant Reed_Muller.Dimension_Result := Reed_Muller.Rm_Dimension (1, 3);
```

### rm_generator

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**Ada call:** `Ricemath_Finite_Fields_Codes.Reed_Muller.Rm_Generator (R, M : U32; Rows : in out U64_Vector; Count : out Natural; Status : out Error)`

**Inputs:** `r`; `m`; `rows`, a list of places for the rows.

**Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or `rows` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Reed_Muller.Rm_Generator (1, 3, Rows, Count, Status);
```

### rm_encode

**In plain words:** Turns a message into a Reed-Muller codeword.

**Ada call:** `Ricemath_Finite_Fields_Codes.Reed_Muller.Rm_Encode (R, M : U32; Message : U64) return Word_Result`

**Inputs:** `r`; `m`; `message`, a number below `2^k`.

**Result:** A codeword of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or the message is too large.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
W : constant Reed_Muller.Word_Result := Reed_Muller.Rm_Encode (1, 3, 5);
```

### rm_decode

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**Ada call:** `Ricemath_Finite_Fields_Codes.Reed_Muller.Rm_Decode (R, M : U32; Word : U64) return Decode_Result`

**Inputs:** `r`; `m`; `word`, a number below `2^(2^m)`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
D : constant Reed_Muller.Decode_Result := Reed_Muller.Rm_Decode (1, 3, Word);
```

### weight_distribution

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**Ada call:** `Ricemath_Finite_Fields_Codes.Weights.Weight_Distribution (F : Fp; N, K : Natural; Generator : Poly.Vector; Output : in out Count_Vector; Status : out Error)`

**Inputs:** A field; `n`, from 1 to 64; `k`, from 1 to `n`; `generator`, `k` times `n` symbols below `p`; `out`, a list of `n + 1` places.

**Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.

**It fails when:** An input is outside its range, there are too many codewords, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Weights.Weight_Distribution (F, 7, 4, Gen, Counts, Status);
```

### krawtchouk

**In plain words:** Computes a number that you need to move between a code and its dual code.

**Ada call:** `Ricemath_Finite_Fields_Codes.Weights.Krawtchouk (Q, N, J, X : U32) return Int128_Result`

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `j`, from 0 to `n`; `x`, from 0 to `n`.

**Result:** A whole number, which can be negative.

**It fails when:** An input is outside its range, or the result is too large.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
K : constant Weights.Int128_Result := Weights.Krawtchouk (2, 7, 3, 1);
```

### macwilliams

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

**Ada call:** `Ricemath_Finite_Fields_Codes.Weights.Macwilliams (Q : U32; N : Natural; K : U32; A : Count_Vector; Output : in out Count_Vector; Status : out Error)`

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `k`, the dimension; `a`, the counts of the code, `n + 1` places; `out`, a list of `n + 1` places.

**Result:** The counts of the dual code, written to `out`.

**It fails when:** An input is outside its range, `a` is not a valid count list, or `out` is too short.

**Units and errors:** the inputs and results are whole numbers or polynomial coefficients. The error kind is in the `Status` of the result.

**Example:**

```ada
Weights.Macwilliams (2, 7, 4, A, Dual, Status);
```

### ntt

**In plain words:** Turns a list of numbers into its transform, in place.

**Ada call:** `Ricemath_Finite_Fields_Codes.Ntt.Ntt (F : Fp; Data : in out Poly.Vector; Root : U32; Status : out Error)`

**Inputs:** `f`, a field; `data`, `n` values below `p` (unitless), `n` a power of two that divides `p - 1`; `root`, a primitive `n`-th root of unity.

**Result:** `data` holds the transform. Every value is exact: the products use 64-bit integers.

**It fails when:** The length is not a power of two or does not divide `p - 1`, a value is not below `p`, or `root` does not have order `n`. The `Status` is `Invalid_Input` with the name `data` or `root`.

**Units and errors:** the inputs and results are whole numbers below `p` (unitless). The error kind is in the `Status` of the result; no value is rounded.

**Example:** for `p = 17` and `root = 4`.

```ada
Data : Poly.Vector := [1, 2, 3, 4];
Ntt.Ntt (F, Data, 4, Status);  --  Data is [10, 7, 15, 6]
```

### intt

**In plain words:** Undoes the forward transform and gives back the original list.

**Ada call:** `Ricemath_Finite_Fields_Codes.Ntt.Intt (F : Fp; Data : in out Poly.Vector; Root : U32; Status : out Error)`

**Inputs:** `f`, a field; `data`, `n` values below `p` (unitless); `root`, the same root as for the forward transform.

**Result:** `data` holds the inverse transform. Every value is exact.

**It fails when:** As for `Ntt`: `Invalid_Input` with the name `data` or `root`.

**Units and errors:** the inputs and results are whole numbers below `p` (unitless). The error kind is in the `Status` of the result; no value is rounded.

**Example:** for `p = 17` and `root = 4`.

```ada
Data : Poly.Vector := [10, 7, 15, 6];
Ntt.Intt (F, Data, 4, Status);  --  Data is [1, 2, 3, 4]
```

### convolve_mod

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

**Ada call:** `Ricemath_Finite_Fields_Codes.Ntt.Convolve_Mod (F : Fp; A, B : Poly.Vector; Output, Scratch : in out Poly.Vector; Length : out Natural; Status : out Error)`

**Inputs:** `f`, a field; `a` and `b`, non-empty lists of values below `p`; `output` and `scratch`, buffers with room for `n` values, `n` the power of two at or above `a'Length + b'Length - 1`.

**Result:** `length`, the number `a'Length + b'Length - 1`. The product is at the start of `output`. Every value is exact.

**It fails when:** An input is empty or has a value not below `p` (name `a` or `b`), `n` does not divide `p - 1` (name `n`), or `output` or `scratch` is too short (`Buffer_Too_Small`).

**Units and errors:** the inputs and results are whole numbers below `p` (unitless). The error kind is in the `Status` of the result; no value is rounded.

**Example:** for `p = 17` and `root = 4`.

```ada
Ntt.Convolve_Mod (F, [1, 6], [16, 4, 9], Output, Scratch, Length, Status);
--  Length is 4 and Output (0 .. 3) is [16, 15, 16, 3]
```

### convolve_cyclic_mod

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

**Ada call:** `Ricemath_Finite_Fields_Codes.Ntt.Convolve_Cyclic_Mod (F : Fp; A, B : Poly.Vector; Output, Scratch : in out Poly.Vector; Status : out Error)`

**Inputs:** `f`, a field; `a` and `b`, lists of `n` values below `p`, with `n` a power of two that divides `p - 1`; `output` and `scratch`, buffers with room for `n` values.

**Result:** `Output (0 .. n - 1)` holds the cyclic convolution. The procedure finds the root itself. Every value is exact.

**It fails when:** `n` is not a power of two that divides `p - 1` (name `a`), `b` has another length than `a` (name `b`), a value is not below `p` (name `a` or `b`), or `output` or `scratch` is too short (`Buffer_Too_Small`).

**Units and errors:** the inputs and results are whole numbers below `p` (unitless). The error kind is in the `Status` of the result; no value is rounded.

**Example:**

```ada
Ntt.Convolve_Cyclic_Mod (F, [1, 2, 3, 4], [1, 1, 1, 1], Output, Scratch, Status);
--  p = 17: Output (0 .. 3) is [10, 10, 10, 10]
```

### first_irreducible

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**Ada call:** `Ricemath_Finite_Fields_Codes.Irreducible_Search.First_Irreducible (F : Fp; M : Natural; Output : in out Poly.Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `m`, the degree, from 1 to 64; `output`, a buffer with room for `m + 1` values.

**Result:** `Len` is `m + 1`. `Output` holds the coefficients, low degree first; the rest of `Output` is 0. The search goes by the largest coefficient, then by the number the coefficients make.

**It fails when:** `m` is not from 1 to 64 (name `m`), or `output` is too short (`Buffer_Too_Small`).

**Units and errors:** the results are coefficients below `p` (unitless). The error kind is in the `Status` of the result.

**Example:**

```ada
Irreducible_Search.First_Irreducible (F, 2, Output, Len, Status);
--  p = 2: Len is 3 and Output (0 .. 2) is [1, 1, 1]
```

### first_primitive

**In plain words:** Finds the first primitive polynomial of a given degree.

**Ada call:** `Ricemath_Finite_Fields_Codes.Irreducible_Search.First_Primitive (F : Fp; M : Natural; Output : in out Poly.Vector; Len : out Natural; Status : out Error)`

**Inputs:** A field; `m`, the degree, from 1 to 64; `output`, a buffer with room for `m + 1` values.

**Result:** `Len` is `m + 1`. `Output` holds the coefficients, low degree first; the rest of `Output` is 0.

**It fails when:** `m` is not from 1 to 64 (name `m`), `output` is too short (`Buffer_Too_Small`), or `p**m - 1` is above 2**64 - 1 (`Overflow`).

**Units and errors:** the results are coefficients below `p` (unitless). The error kind is in the `Status` of the result.

**Example:**

```ada
Irreducible_Search.First_Primitive (F, 8, Output, Len, Status);
--  p = 2: Output (0 .. 8) is [1, 0, 1, 1, 1, 0, 0, 0, 1]
```

### hamming_syndrome

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**Ada call:** `Ricemath_Finite_Fields_Codes.Hamming.Hamming_Syndrome (R : U32; Word : U64) return Syndrome_Result`

**Inputs:** `r`, from 2 to 6; `word`, a bit mask of `2**r - 1` bits (bit `i - 1` is position `i`).

**Result:** `Value`, the XOR of the positions of the set bits.

**It fails when:** `r` is not from 2 to 6 (name `r`), or `word` has a bit above the word size (name `word`).

**Units and errors:** the inputs and results are bit masks (unitless). The error kind is in the `Status` of the result.

**Example:**

```ada
S : constant Hamming.Syndrome_Result := Hamming.Hamming_Syndrome (2, 4);
--  S.Value is 3
```

### extended_hamming_encode

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**Ada call:** `Ricemath_Finite_Fields_Codes.Hamming.Extended_Hamming_Encode (R : U32; Message : U64) return Word_Result`

**Inputs:** `r`, from 2 to 6; `message`, a bit mask below `2**k`, with `k = 2**r - 1 - r`.

**Result:** `Value`, a codeword of `2**r` bits with even weight.

**It fails when:** `r` is not from 2 to 6 (name `r`), or `message` is too large (name `message`).

**Units and errors:** the inputs and results are bit masks (unitless). The error kind is in the `Status` of the result.

**Example:**

```ada
W : constant Hamming.Word_Result := Hamming.Extended_Hamming_Encode (2, 1);
--  W.Value is 15
```

### extended_hamming_decode

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**Ada call:** `Ricemath_Finite_Fields_Codes.Hamming.Extended_Hamming_Decode (R : U32; Word : U64) return Decoded_Result`

**Inputs:** `r`, from 2 to 6; `word`, a bit mask of `2**r` bits.

**Result:** `Codeword`, the corrected word; `Message`, its message; `Errors`, the number of bits changed (0 or 1).

**It fails when:** `r` is not from 2 to 6 (name `r`), `word` is too large (name `word`), or two bits are wrong (`Decoding_Failure`).

**Units and errors:** the inputs and results are bit masks and counts (unitless). The error kind is in the `Status` of the result.

**Example:**

```ada
D : constant Hamming.Decoded_Result := Hamming.Extended_Hamming_Decode (2, 4);
--  D.Codeword is 0, D.Message is 0 and D.Errors is 1
```

### sphere_volume

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bounds.Sphere_Volume (Q, N, R : U32) return Count_Result`

**Inputs:** `q`, the number of symbols (at least 2); `n`, the length; `r`, the radius (at most `n`).

**Result:** `Value`, the sum of `C (n, i) * (q - 1)**i` for `i` from 0 to `r`.

**It fails when:** `q` is below 2 (name `q`), `r` is above `n` (name `r`), or the value is above 2**128 - 1 (`Overflow`).

**Units and errors:** the results are counts of words (dimensionless), exact in 128 bits. The error kind is in the `Status` of the result.

**Example:**

```ada
V : constant Bounds.Count_Result := Bounds.Sphere_Volume (2, 7, 1);
--  V.Value is 8
```

### singleton_bound

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bounds.Singleton_Bound (Q, N, D : U32) return Count_Result`

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** `Value`, the upper limit.

**It fails when:** `q`, `n` or `d` is out of range (name `q`, `n` or `d`), or the value is above 2**128 - 1 (`Overflow`).

**Units and errors:** the results are counts of words (dimensionless), exact in 128 bits. The error kind is in the `Status` of the result.

**Example:**

```ada
V : constant Bounds.Count_Result := Bounds.Singleton_Bound (2, 7, 3);
--  V.Value is 32
```

### hamming_bound

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bounds.Hamming_Bound (Q, N, D : U32) return Count_Result`

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** `Value`, the floor of `q**n` over the sphere volume for radius `(d - 1) / 2`.

**It fails when:** `q`, `n` or `d` is out of range (name `q`, `n` or `d`), or a value is above 2**128 - 1 (`Overflow`).

**Units and errors:** the results are counts of words (dimensionless), exact in 128 bits. The error kind is in the `Status` of the result.

**Example:**

```ada
V : constant Bounds.Count_Result := Bounds.Hamming_Bound (2, 7, 3);
--  V.Value is 16
```

### gilbert_varshamov_bound

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bounds.Gilbert_Varshamov_Bound (Q, N, D : U32) return Count_Result`

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** `Value`, `q**n` over the sphere volume for radius `d - 1`, rounded up.

**It fails when:** `q`, `n` or `d` is out of range (name `q`, `n` or `d`), or a value is above 2**128 - 1 (`Overflow`).

**Units and errors:** the results are counts of words (dimensionless), exact in 128 bits. The error kind is in the `Status` of the result.

**Example:**

```ada
V : constant Bounds.Count_Result := Bounds.Gilbert_Varshamov_Bound (2, 7, 3);
--  V.Value is 5
```

### plotkin_bound

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bounds.Plotkin_Bound (N, D : U32) return Count_Result`

**Inputs:** `n`, at least 1; `d`, from 1 to `n`.

**Result:** `Value`, the upper limit.

**It fails when:** `n` or `d` is out of range (name `n` or `d`), or `n` is above `2d` for even `d` or above `2d + 1` for odd `d` (`No_Value`).

**Units and errors:** the results are counts of words (dimensionless), exact in 128 bits. The error kind is in the `Status` of the result.

**Example:**

```ada
V : constant Bounds.Count_Result := Bounds.Plotkin_Bound (7, 4);
--  V.Value is 8
```

### griesmer_length

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**Ada call:** `Ricemath_Finite_Fields_Codes.Bounds.Griesmer_Length (Q, K : U32; D : U64) return Length_Result`

**Inputs:** `q`, at least 2; `k`, the dimension, at least 1; `d`, the distance, at least 1.

**Result:** `Value`, the sum of `ceil (d / q**i)` for `i` from 0 to `k - 1`.

**It fails when:** `q`, `k` or `d` is out of range (name `q`, `k` or `d`), or the length is above 2**64 - 1 (`Overflow`).

**Units and errors:** the result is a count of coordinates (dimensionless). The error kind is in the `Status` of the result.

**Example:**

```ada
L : constant Bounds.Length_Result := Bounds.Griesmer_Length (2, 4, 3);
--  L.Value is 7
```

Not in this language: ExtField::new, ExtField::add, ExtField::sub, ExtField::mul, ExtField::inv, ExtField::pow, ExtField::frobenius, ExtField::trace, ExtField::norm, ExtField::min_poly, ExtField::order, order_of_x, is_primitive, hamming_encode, hamming_decode, ntt_root

Reason: `ntt_root` is not ported to Ada; `Ntt` takes a root that the caller gives, and `Convolve_Cyclic_Mod` and `Convolve_Mod` find their own root.

## Example

The file `ada/examples/src/example.adb` is the program below. The AUnit tests check that this text, the program and its output stay equal.

```ada
with Ricemath_Finite_Fields_Codes; use Ricemath_Finite_Fields_Codes;
with Interfaces; use type Interfaces.Unsigned_64;
with Ricemath_Finite_Fields_Codes.Bch;
with Ricemath_Finite_Fields_Codes.Bch_Decode;
with Ricemath_Finite_Fields_Codes.Field;

package body Example is

   procedure Run (Put_Line : not null access procedure (Line : String)) is
      F   : constant Field.Field_Result := Field.New_Fp (97);
      Inv : constant Field.Element_Result := Field.Inv (F.Value, 5);
      Enc : constant Bch.Word_Result := Bch.Bch_Encode (4, 19, 1, 11);
      Bad : constant Bch_Decode.Decode_Result :=
        Bch_Decode.Bch_Decode (4, 19, 1, Enc.Value xor 4);
      Err : constant Field.Field_Result := Field.New_Fp (4);
   begin
      Put_Line ("Is_Prime (97) = " & Boolean'Image (Field.Is_Prime (97)));
      Put_Line ("Inv (5) mod 97 =" & U32'Image (Inv.Value));
      Put_Line ("Bch_Decode message =" & U64'Image (Bad.Value.Message));
      Put_Line ("Bch_Decode errors =" & U32'Image (Bad.Value.Errors));
      Put_Line ("error: " & Message (Err.Status));
   end Run;

end Example;
```

The output of the program:

<!-- expected output of ada/examples/src/example.adb -->
```text
Is_Prime (97) = TRUE
Inv (5) mod 97 = 39
Bch_Decode message = 11
Bch_Decode errors = 1
error: invalid input p: must be a prime
```

The last line is the error case: `New_Fp (4)` fails, because 4 is not a prime.

## Reed-Solomon over GF(2^m)

These functions are in the package `Ricemath_Finite_Fields_Codes.Rs_Gf2m`. The field is the record `Gf2m` from `New_Gf2m (M, Polynomial)`. Symbols are `Symbol` (16 bits) or `Byte` (the byte versions need `M = 8`). Each call returns a `Status` of type `Error`, as in the other units; there is no `scratch` argument. The plain call is `Encode`, then `Decode`. The test unit `ada/tests/src/rs_gf2m_tests.adb` replays `tests/data/rs_gf2m.tsv` exactly and tests invalid input; `Decode` gives `Status.Kind = Decoding_Failure` when no code word is in reach.

| Rust (`rs_gf2m::`) | Ada | Result |
|---|---|---|
| `Gf2m::new` | `New_Gf2m` | `Field_Result` |
| `Gf2m::order` | `Order` | number (`m` and `polynomial` are the record fields) |
| `Gf2m::add`, `mul`, `pow`, `inv` | `Add`, `Mul`, `Pow`, `Inv` | `Symbol_Result`; `No_Inverse` for 0 |
| `Gf2m::fill_tables`, `mul_tables` | `Fill_Tables`, `Mul_Tables` | tables; `Symbol_Result` |
| `rs2m_generator` | `Generator` | coefficient count in `Length` |
| `rs2m_encode`, `rs2m_encode_bytes` | `Encode`, `Encode_Bytes` | word, parity first |
| `rs2m_syndromes`, `rs2m_syndromes_bytes` | `Syndromes`, `Syndromes_Bytes` | `N - K` syndromes |
| `rs2m_decode`, `rs2m_decode_bytes` | `Decode`, `Decode_Bytes` | word; `Changed` count |

## Polynomial counts, orders and transform roots

These calls use `Ricemath_Finite_Fields_Codes.Irreducible` and
`Ricemath_Finite_Fields_Codes.Ntt`. Construct `F` with `Field.New_Fp`.

| C header name without its prefix | Ada call | Result |
| --- | --- | --- |
| `count_irreducible` | `Irreducible.Count_Irreducible (F, M)` | `Count_Result`, exact 128-bit count |
| `count_primitive` | `Irreducible.Count_Primitive (F, M)` | `Count_Result`, count fits 64 bits |
| `order_of_x` | `Irreducible.Order_Of_X (F, A)` | `Order_Result`, 64-bit order |
| `is_primitive` | `Irreducible.Is_Primitive (F, A)` | `Boolean_Result` |
| `ntt_root` | `Ntt.Ntt_Root (F, N)` | `Field.Element_Result` |

The count degree `M` is in `1 .. Max_Degree`. The primitive count and order
return `Overflow` if the multiplicative group size exceeds 64 bits; the
irreducible count checks each power and sum against 128 bits. `Order_Of_X`
requires an irreducible polynomial with a nonzero constant coefficient.
`Is_Primitive` returns false for reducible polynomials and zero constant
coefficients. Both accept scaling and trailing zero coefficients.
`Ntt_Root` requires a power of two `N` dividing `F.P - 1`; an invalid length
returns `Invalid_Input` named `n`. All results have a `Status` field.

## Release notes

- 0.1.1: the first Ada port. It has fields, polynomials, BCH, Reed-Solomon and Reed-Muller codes, factoring and weight functions.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
