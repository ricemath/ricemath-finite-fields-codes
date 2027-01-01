# ricemath-finite-fields-codes, for Excel

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/vb/README.md) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again. For example, you can encode 4 data bits as 7 bits. If the receiver gets one of the 7 bits wrong, the library finds which bit is wrong and gives back the right 4 bits. Engineers, students and teachers of coding theory use it. So do people who need exact results and not rounded ones. All results are whole numbers, so they are always exact.

In Excel you call each function as a formula in a cell, for example `=FFCODES.IS_PRIME(97)`. There are 57 functions. There are two ways to add them to Excel: the Office add-in and the XLL. This page is the main page for both. The page [Excel XLL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel-xll.md) has the technical text for the XLL.

## Install

For the private Office add-in, use the source build steps below. Choose one route:

- **Office add-in (Office.js).** Use it on Excel for the web, for Mac and for Windows, where Excel supports custom functions. It needs a local HTTPS server and a build. Follow [Build and sideload](#build-and-sideload).
- **XLL.** Use it on 64-bit Excel for Windows only. It needs no web server. It is not signed. Follow the install steps in [Excel XLL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel-xll.md).

Load only one route in a workbook, because both register the same names. The XLL sends 64-bit whole numbers as the raw bits of a double. For normal sheets, use the Office add-in.

- **Supported versions:** an Excel that supports the custom functions runtime and the shared runtime (Office add-in); 64-bit Excel for Windows (XLL). The build needs Rust, Node 22 and TypeScript.
- **Import line:** none. After the add-in loads, type `=FFCODES.` in a cell and Excel shows the names.

## Quick start

A result: type this formula in a cell.

```text
=FFCODES.SPHERE_VOLUME(2,7,3) | 64
```

An error: a code needs an alphabet of at least 2 symbols. The cell shows `#NUM!` and the hover text gives the cause.

```text
=FFCODES.SPHERE_VOLUME(1,7,3) | #NUM! q: must be at least 2
```

The sphere of radius 3 around a word of 7 bits holds 64 words. Excel shows the value in the cell. The text after the bar above is the cell value.

## Functions

All numeric cells use double precision only. There is no single precision (`f32`) interface. The Rust core computes exact integers. This section lists the functions. Each name links to its section. Some functions have no Excel version: see the line at the end of this section.

| Excel formula | Section |
| --- | --- |
| `=FFCODES.IS_PRIME` | [`is_prime`](#isprime) |
| `=FFCODES.DEGREE` | [`poly::degree`](#polydegree) |
| `=FFCODES.ADD` | [`poly::add`](#polyadd) |
| `=FFCODES.SUB` | [`poly::sub`](#polysub) |
| `=FFCODES.SCALE` | [`poly::scale`](#polyscale) |
| `=FFCODES.MUL` | [`poly::mul`](#polymul) |
| `=FFCODES.REM` | [`poly::rem`](#polyrem) |
| `=FFCODES.MONIC` | [`poly::monic`](#polymonic) |
| `=FFCODES.GCD` | [`poly::gcd`](#polygcd) |
| `=FFCODES.DERIVATIVE` | [`poly::derivative`](#polyderivative) |
| `=FFCODES.MUL_MOD` | [`poly::mul_mod`](#polymulmod) |
| `=FFCODES.POW_MOD` | [`poly::pow_mod`](#polypowmod) |
| `=FFCODES.EVAL` | [`poly::eval`](#polyeval) |
| `=FFCODES.DIV_REM` | [`poly::div_rem`](#polydivrem) |
| `=FFCODES.BCH_GENERATOR` | [`bch_generator`](#bchgenerator) |
| `=FFCODES.BCH_DIMENSION` | [`bch_dimension`](#bchdimension) |
| `=FFCODES.BCH_ENCODE` | [`bch_encode`](#bchencode) |
| `=FFCODES.BCH_SYNDROMES` | [`bch_syndromes`](#bchsyndromes) |
| `=FFCODES.BCH_DECODE` | [`bch_decode`](#bchdecode) |
| `=FFCODES.QR_GENERATORS` | [`qr_generators`](#qrgenerators) |
| `=FFCODES.CYCLIC_ENCODE` | [`cyclic_encode`](#cyclicencode) |
| `=FFCODES.SPHERE_VOLUME` | [`sphere_volume`](#spherevolume) |
| `=FFCODES.SINGLETON_BOUND` | [`singleton_bound`](#singletonbound) |
| `=FFCODES.HAMMING_BOUND` | [`hamming_bound`](#hammingbound) |
| `=FFCODES.GILBERT_VARSHAMOV_BOUND` | [`gilbert_varshamov_bound`](#gilbertvarshamovbound) |
| `=FFCODES.PLOTKIN_BOUND` | [`plotkin_bound`](#plotkinbound) |
| `=FFCODES.GRIESMER_LENGTH` | [`griesmer_length`](#griesmerlength) |
| `=FFCODES.HAMMING_ENCODE` | [`hamming_encode`](#hammingencode) |
| `=FFCODES.HAMMING_SYNDROME` | [`hamming_syndrome`](#hammingsyndrome) |
| `=FFCODES.HAMMING_DECODE` | [`hamming_decode`](#hammingdecode) |
| `=FFCODES.EXTENDED_HAMMING_ENCODE` | [`extended_hamming_encode`](#extendedhammingencode) |
| `=FFCODES.EXTENDED_HAMMING_DECODE` | [`extended_hamming_decode`](#extendedhammingdecode) |
| `=FFCODES.IS_IRREDUCIBLE` | [`is_irreducible`](#isirreducible) |
| `=FFCODES.ORDER_OF_X` | [`order_of_x`](#orderofx) |
| `=FFCODES.IS_PRIMITIVE` | [`is_primitive`](#isprimitive) |
| `=FFCODES.FIRST_IRREDUCIBLE` | [`first_irreducible`](#firstirreducible) |
| `=FFCODES.COUNT_IRREDUCIBLE` | [`count_irreducible`](#countirreducible) |
| `=FFCODES.FIRST_PRIMITIVE` | [`first_primitive`](#firstprimitive) |
| `=FFCODES.COUNT_PRIMITIVE` | [`count_primitive`](#countprimitive) |
| `=FFCODES.RM_DIMENSION` | [`rm_dimension`](#rmdimension) |
| `=FFCODES.RM_GENERATOR` | [`rm_generator`](#rmgenerator) |
| `=FFCODES.RM_ENCODE` | [`rm_encode`](#rmencode) |
| `=FFCODES.RM_DECODE` | [`rm_decode`](#rmdecode) |
| `=FFCODES.RM1_DECODE_ML` | [`rm1_decode_ml`](#rm1decodeml) |
| `=FFCODES.RM1_DECODE_SOFT` | [`rm1_decode_soft`](#rm1decodesoft) |
| `=FFCODES.RS_GENERATOR` | [`rs_generator`](#rsgenerator) |
| `=FFCODES.RS_ENCODE` | [`rs_encode`](#rsencode) |
| `=FFCODES.RS_SYNDROMES` | [`rs_syndromes`](#rssyndromes) |
| `=FFCODES.RS_DECODE` | [`rs_decode`](#rsdecode) |
| `=FFCODES.RS_DECODE_ERASURES` | [`rs_decode_erasures`](#rsdecodeerasures) |
| `=FFCODES.SQUAREFREE_FACTORIZATION` | [`squarefree_factorization`](#squarefreefactorization) |
| `=FFCODES.DISTINCT_DEGREE_FACTORIZATION` | [`distinct_degree_factorization`](#distinctdegreefactorization) |
| `=FFCODES.EQUAL_DEGREE_FACTORIZATION` | [`equal_degree_factorization`](#equaldegreefactorization) |
| `=FFCODES.FACTOR` | [`factor`](#factor) |
| `=FFCODES.WEIGHT_DISTRIBUTION` | [`weight_distribution`](#weightdistribution) |
| `=FFCODES.KRAWTCHOUK` | [`krawtchouk`](#krawtchouk) |
| `=FFCODES.MACWILLIAMS` | [`macwilliams`](#macwilliams) |
| `=FFCODES.NTT` | [`ntt`](#ntt) |
| `=FFCODES.INTT` | [`intt`](#intt) |
| `=FFCODES.CONVOLVE_MOD` | [`convolve_mod`](#convolvemod) |
| `=FFCODES.NTT_ROOT` | [`ntt_root`](#nttroot) |
| `=FFCODES.CONVOLVE_CYCLIC_MOD` | [`convolve_cyclic_mod`](#convolvecyclicmod) |
| `=FFCODES.GF2M_ADD` | [`gf2m_add`](#gf2madd) |
| `=FFCODES.GF2M_MUL` | [`gf2m_mul`](#gf2mmul) |
| `=FFCODES.GF2M_POW` | [`gf2m_pow`](#gf2mpow) |
| `=FFCODES.GF2M_INV` | [`gf2m_inv`](#gf2minv) |
| `=FFCODES.GF2M_FILL_TABLES` | [`gf2m_fill_tables`](#gf2mfilltables) |
| `=FFCODES.GF2M_MUL_TABLES` | [`gf2m_mul_tables`](#gf2mmultables) |
| `=FFCODES.RS2M_GENERATOR` | [`rs2m_generator`](#rs2mgenerator) |
| `=FFCODES.RS2M_ENCODE` | [`rs2m_encode`](#rs2mencode) |
| `=FFCODES.RS2M_SYNDROMES` | [`rs2m_syndromes`](#rs2msyndromes) |
| `=FFCODES.RS2M_DECODE` | [`rs2m_decode`](#rs2mdecode) |
| `=FFCODES.RS2M_ENCODE_BYTES` | [`rs2m_encode_bytes`](#rs2mencodebytes) |
| `=FFCODES.RS2M_SYNDROMES_BYTES` | [`rs2m_syndromes_bytes`](#rs2msyndromesbytes) |
| `=FFCODES.RS2M_DECODE_BYTES` | [`rs2m_decode_bytes`](#rs2mdecodebytes) |

Not in this language: `ExtField::add`, `ExtField::frobenius`, `ExtField::inv`, `ExtField::min_poly`, `ExtField::mul`, `ExtField::new`, `ExtField::norm`, `ExtField::order`, `ExtField::pow`, `ExtField::sub`, `ExtField::trace`, `Fp::add`, `Fp::div`, `Fp::inv`, `Fp::modulus`, `Fp::mul`, `Fp::neg`, `Fp::new`, `Fp::order`, `Fp::pow`, `Fp::primitive_root`, `Fp::reduce`, `Fp::sub`

Each section has a title that is the function name in the library. The line **Call** gives the Excel formula. Arguments appear in Excel order. A range is a block of cells. Ranges flatten row by row. The first coefficient of a polynomial is the constant coefficient.

### `is_prime`

- **In plain words:** Tells you if a number is a prime. You need it before you make a field.

- **Call:** `=FFCODES.IS_PRIME(n)`, in the namespace `FFCODES`. In the Rust page this function is `field::is_prime`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | none (whole number) | Integer | 0 through 4294967295; 0 and 1 are not primes |

- **Result:** True when `n` is a prime, and false if not. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: It does not fail.
- **Example:**

```text
=FFCODES.IS_PRIME(97) | TRUE
```

- **Method:** It uses a fixed set of bases in the Miller-Rabin test, which is exact for all 32-bit numbers.

### `poly::degree`

- **In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

- **Call:** `=FFCODES.DEGREE(a)`, in the namespace `FFCODES`. In the Rust page this function is `poly::degree`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `a` | range of cells (numbers) | none (whole number) | Coefficient range | lowest degree first, integers 0 through 4294967295; trailing zeros allowed |

- **Result:** The degree, or nothing for the zero polynomial. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: It does not fail.
- **Example:**

```text
=FFCODES.DEGREE({1;2;3;0}) | 2; TRUE
```

- **Method:** It finds the last coefficient that is not zero.

### `poly::add`

- **In plain words:** Adds two polynomials.

- **Call:** `=FFCODES.ADD(field, a, b, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::add`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2 through 4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficient range | integers 0 through field-1, lowest degree first, degree at most 64 |
| `b` | range of cells (numbers) | none (whole number) | Coefficient range | integers 0 through field-1, lowest degree first, degree at most 64 |
| `out` | range of cells (numbers) | cells | Output capacity range of u32 integers; needs room for the trimmed sum | none beyond the meaning |

- **Result:** The length of the answer, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.ADD(5,{1;2},{3;4},{0;0}) | 4; 1
=FFCODES.ADD(5,{1;2},{3;4},{0}) | #VALUE! out: needs room for the trimmed result
```

- **Method:** It adds the coefficients one by one.

### `poly::sub`

- **In plain words:** Subtracts one polynomial from another.

- **Call:** `=FFCODES.SUB(field, a, b, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::sub`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2 through 4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficient range | integers 0 through field-1, lowest degree first, degree at most 64 |
| `b` | range of cells (numbers) | none (whole number) | Coefficient range | integers 0 through field-1, lowest degree first, degree at most 64 |
| `out` | range of cells (numbers) | cells | Output capacity range of u32 integers; needs room for the trimmed difference | none beyond the meaning |

- **Result:** The length of the answer, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.SUB(5,{1;2},{3;4},{0;0}) | 3; 3
```

- **Method:** It subtracts the coefficients one by one.

### `poly::scale`

- **In plain words:** Multiplies each coefficient of a polynomial by one number.

- **Call:** `=FFCODES.SCALE(field, a, c, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::scale`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `c` | number | none (whole number) | Scalar integer 0..4294967295 | none beyond the meaning |
| `out` | range of cells (numbers) | cells | Capacity range | u32 entries, room for trimmed result |

- **Result:** The length of the answer, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.SCALE(5,{1;2},3,{0;0}) | 3; 1
```

- **Method:** It multiplies each coefficient by `c`.

### `poly::mul`

- **In plain words:** Multiplies two polynomials.

- **Call:** `=FFCODES.MUL(field, a, b, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::mul`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `b` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `out` | range of cells (numbers) | cells | Capacity range | u32 entries, room for trimmed result |

- **Result:** The length of the answer, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is not valid, the answer has a degree above 64, or `out` is too short.
- **Example:**

```text
=FFCODES.MUL(5,{1;2},{3;4},{0;0;0}) | 3; 0; 3
```

- **Method:** It uses the school method, with a sum for each power.

### `poly::rem`

- **In plain words:** Gives the remainder when you divide one polynomial by another.

- **Call:** `=FFCODES.REM(field, a, b, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::rem`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `b` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `out` | range of cells (numbers) | cells | Capacity range | u32 entries, room for trimmed result |

- **Result:** The length of the remainder, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `b` is the zero polynomial, an input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.REM(5,{1;2;3},{1;1},{0;0}) | 2
```

- **Method:** It does long division and keeps the remainder.

### `poly::monic`

- **In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

- **Call:** `=FFCODES.MONIC(field, a, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::monic`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `out` | range of cells (numbers) | cells | Capacity range | u32 entries, room for trimmed result |

- **Result:** The length of the answer, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.MONIC(5,{1;2},{0;0}) | 3; 1
```

- **Method:** It multiplies by the inverse of the highest coefficient.

### `poly::gcd`

- **In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

- **Call:** `=FFCODES.GCD(field, a, b, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::gcd`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `b` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `out` | range of cells (numbers) | cells | Capacity range | u32 entries, room for trimmed result |

- **Result:** The length of the answer (a monic polynomial), written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.GCD(5,{4;4;1},{2;1},{0;0}) | 2; 1
```

- **Method:** It uses the Euclidean algorithm.

### `poly::derivative`

- **In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

- **Call:** `=FFCODES.DERIVATIVE(field, a, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::derivative`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `out` | range of cells (numbers) | cells | Capacity range | u32 entries, room for trimmed result |

- **Result:** The length of the answer, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.DERIVATIVE(5,{1;2;3},{0;0}) | 2; 1
```

- **Method:** It multiplies each coefficient by its power and lowers the power by 1.

### `poly::mul_mod`

- **In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

- **Call:** `=FFCODES.MUL_MOD(field, a, b, m, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::mul_mod`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `b` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `m` | range of cells (numbers) | none (whole number) | Modulus coefficients | nonzero, degree <=64, integers 0..field-1 |
| `out` | range of cells (numbers) | cells | Capacity range | u32 entries, room for trimmed result |

- **Result:** The length of the answer, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `m` is the zero polynomial, an input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.MUL_MOD(5,{1;2},{3;4},{2;0;1},{0;0}) | 2
```

- **Method:** It multiplies and then takes the remainder.

### `poly::pow_mod`

- **In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

- **Call:** `=FFCODES.POW_MOD(field, a, e, m, out)`, in the namespace `FFCODES`. In the Rust page this function is `poly::pow_mod`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `e` | number or digit text | none (whole number) | Exponent 0..18446744073709551615; digit text above 2^53-1 | none beyond the meaning |
| `m` | range of cells (numbers) | none (whole number) | Modulus coefficients | nonzero, degree <=64, integers 0..field-1 |
| `out` | range of cells (numbers) | cells | Capacity range | u32 entries, room for trimmed result |

- **Result:** The length of the answer, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `m` is the zero polynomial, an input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.POW_MOD(5,{1;1},10,{1;0;1},{0;0}) | 0; 2
```

- **Method:** It uses repeated squaring with a remainder at each step.

### `poly::eval`

- **In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

- **Call:** `=FFCODES.EVAL(field, a, x)`, in the namespace `FFCODES`. In the Rust page this function is `poly::eval`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `x` | number | none (whole number) | Field element | integer 0..4294967295 |

- **Result:** A number from 0 to `p` - 1. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: An input is not valid.
- **Example:**

```text
=FFCODES.EVAL(5,{1;2;3},2) | 2
```

- **Method:** It uses Horner's rule.

### `poly::div_rem`

- **In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

- **Call:** `=FFCODES.DIV_REM(field, a, b, q, r)`, in the namespace `FFCODES`. In the Rust page this function is `poly::div_rem`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `b` | range of cells (numbers) | none (whole number) | Coefficients | degree <=64, integers 0..field-1, lowest first |
| `q` | range of cells (numbers) | cells | Quotient capacity range | u32 entries |
| `r` | range of cells (numbers) | cells | Remainder capacity range | u32 entries |

- **Result:** The lengths of the quotient and of the remainder. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `b` is the zero polynomial, an input is not valid, or an output list is too short.
- **Example:**

```text
=FFCODES.DIV_REM(5,{1;2;3},{1;1},{0;0;0},{0;0}) | [4,3]; [2]
```

- **Method:** It uses polynomial long division.

### `bch_generator`

- **In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

- **Call:** `=FFCODES.BCH_GENERATOR(m, prim, t)`, in the namespace `FFCODES`. In the Rust page this function is `bch::bch_generator`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | bits | Extension degree | integer 2..6; n=2^m-1 bits |
| `prim` | number | bits | Primitive polynomial mask | degree m, leading bit included |
| `t` | number | bits | Correctable bit count | integer >=1, generator degree <n |

- **Result:** The generator polynomial, written as bits. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.
- **Example:**

```text
=FFCODES.BCH_GENERATOR(4,19,2) | 465
```

- **Method:** It multiplies the minimal polynomials of the first `2t` powers of the root.

### `bch_dimension`

- **In plain words:** Tells you how many message bits one word of a BCH code holds.

- **Call:** `=FFCODES.BCH_DIMENSION(m, prim, t)`, in the namespace `FFCODES`. In the Rust page this function is `bch::bch_dimension`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | bits | Extension degree | integer 2..6; n=2^m-1 bits |
| `prim` | number | bits | Primitive polynomial mask | degree m, leading bit included |
| `t` | number | bits | Correctable bit count | integer >=1, generator degree <n |

- **Result:** The number of message bits, `n` minus the degree of the generator. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The code is not valid, as for the generator.
- **Example:**

```text
=FFCODES.BCH_DIMENSION(4,19,2) | 7
```

- **Method:** It subtracts the generator degree from `n`.

### `bch_encode`

- **In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

- **Call:** `=FFCODES.BCH_ENCODE(m, prim, t, message)`, in the namespace `FFCODES`. In the Rust page this function is `bch::bch_encode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | bits | Extension degree | integer 2..6; n=2^m-1 bits |
| `prim` | number | bits | Primitive polynomial mask | degree m, leading bit included |
| `t` | number | bits | Correctable bit count | integer >=1, generator degree <n |
| `message` | number or digit text | bits | Message bits | 0..2^k-1; digit text above 2^53-1 |

- **Result:** A codeword of `n` bits. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The code is not valid, or the message is too large.
- **Example:**

```text
=FFCODES.BCH_ENCODE(4,19,2,5) | 1335
```

- **Method:** It shifts the message, divides by the generator and appends the remainder.

### `bch_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

- **Call:** `=FFCODES.BCH_SYNDROMES(m, prim, t, word, out)`, in the namespace `FFCODES`. In the Rust page this function is `bch::bch_syndromes`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | bits | Extension degree | integer 2..6; n=2^m-1 bits |
| `prim` | number | bits | Primitive polynomial mask | degree m, leading bit included |
| `t` | number | bits | Correctable bit count | integer >=1, generator degree <n |
| `word` | number or digit text | bits | Word bits | 0..2^n-1; digit text above 2^53-1 |
| `out` | range of cells (numbers) | cells | Capacity range | u32 entries, room for trimmed result |

- **Result:** The values, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: The code is not valid, the word is too large, or `out` is too short.
- **Example:**

```text
=FFCODES.BCH_SYNDROMES(4,19,2,5,{0;0;0;0}) | 5; 2; 13; 4
```

- **Method:** It puts the powers of the root into the word polynomial.

### `bch_decode`

- **In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

- **Call:** `=FFCODES.BCH_DECODE(m, prim, t, word)`, in the namespace `FFCODES`. In the Rust page this function is `bch_decode::bch_decode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | bits | Extension degree | integer 2..6; n=2^m-1 bits |
| `prim` | number | bits | Primitive polynomial mask | degree m, leading bit included |
| `t` | number | bits | Correctable bit count | integer >=1, generator degree <n |
| `word` | number or digit text | bits | Word bits | 0..2^n-1; digit text above 2^53-1 |

- **Result:** The message, the repaired codeword and the number of repaired bits. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The code is not valid, the word is too large, or there are more than `t` wrong bits.
- **Example:**

```text
=FFCODES.BCH_DECODE(4,19,2,5) | 0; 0; 2
```

- **Method:** It finds the error positions from the syndromes and flips those bits.

### `qr_generators`

- **In plain words:** Gives the generator masks of the quadratic-residue codes of a prime length. You need a mask to encode a message with a cyclic code.

- **Call:** `=FFCODES.QR_GENERATORS(n)`, in the namespace `FFCODES`. In the Rust page this function is `bch::qr_generators`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | none (whole number) | Prime length 7..63 | congruent to 1 or 7 modulo 8 |

- **Result:** One row of whole-number masks. Bit i of a mask is the coefficient of x^i. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The length is not a prime from 7 to 63 that leaves 1 or 7 when you divide it by 8.
- **Example:**

```text
=FFCODES.QR_GENERATORS(7) | 11; 13
```

- **Method:** It factors x^n + 1 over the field of 2 elements and keeps the two factors that come from the quadratic residues.

### `cyclic_encode`

- **In plain words:** Encodes a message with a binary cyclic code. The code has a generator mask that divides x^n + 1.

- **Call:** `=FFCODES.CYCLIC_ENCODE(n, g, message)`, in the namespace `FFCODES`. In the Rust page this function is `bch::cyclic_encode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | bits | Code length in bits | integer 2..63 |
| `g` | number or digit text | none (whole number) | Generator mask dividing x^n+1 | degree 1..n-1; digit text allowed |
| `message` | number or digit text | bits | Message bits | 0..2^k-1; digit text above 2^53-1 |

- **Result:** The code word as a whole number. Bit i is coordinate i. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The length is outside 2 to 63, the mask does not divide x^n + 1, or the message has too many bits.
- **Example:**

```text
=FFCODES.CYCLIC_ENCODE(7,11,5) | 44
```

- **Method:** It multiplies the message polynomial by the generator polynomial over the field of 2 elements.

### `sphere_volume`

- **In plain words:** Counts the words that differ from a given word in at most `r` places.

- **Call:** `=FFCODES.SPHERE_VOLUME(q, n, r)`, in the namespace `FFCODES`. In the Rust page this function is `bounds::sphere_volume`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | number | none (whole number) | Alphabet size | integer 2..4294967295 |
| `n` | number | symbols | Length in symbols | integer 0..4294967295 |
| `r` | number | symbols | Radius in symbols | integer 0..n |

- **Result:** A whole number. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.
- **Example:**

```text
=FFCODES.SPHERE_VOLUME(2,7,3) | 64
=FFCODES.SPHERE_VOLUME(1,7,3) | #NUM! q: must be at least 2
```

- **Method:** It sums `n` choose `i` times `(q - 1)^i`, for `i` from 0 to `r`.

### `singleton_bound`

- **In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

- **Call:** `=FFCODES.SINGLETON_BOUND(q, n, d)`, in the namespace `FFCODES`. In the Rust page this function is `bounds::singleton_bound`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | number | none (whole number) | Alphabet size | integer 2..4294967295 |
| `n` | number | symbols | Code length in symbols | integer 1..4294967295 |
| `d` | number | symbols | Minimum distance in symbols | integer 1..n |

- **Result:** The largest number of codewords, `q^(n - d + 1)`. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is outside its range, or the result is too large.
- **Example:**

```text
=FFCODES.SINGLETON_BOUND(2,7,3) | 32
```

- **Method:** It computes the power.

### `hamming_bound`

- **In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

- **Call:** `=FFCODES.HAMMING_BOUND(q, n, d)`, in the namespace `FFCODES`. In the Rust page this function is `bounds::hamming_bound`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | number | none (whole number) | Alphabet size | integer 2..4294967295 |
| `n` | number | symbols | Code length in symbols | integer 1..4294967295 |
| `d` | number | symbols | Minimum distance in symbols | integer 1..n |

- **Result:** The largest number of codewords. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is outside its range, or the result is too large.
- **Example:**

```text
=FFCODES.HAMMING_BOUND(2,7,3) | 16
```

- **Method:** It divides `q^n` by the sphere volume of radius `(d - 1) / 2`, rounded down.

### `gilbert_varshamov_bound`

- **In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

- **Call:** `=FFCODES.GILBERT_VARSHAMOV_BOUND(q, n, d)`, in the namespace `FFCODES`. In the Rust page this function is `bounds::gilbert_varshamov_bound`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | number | none (whole number) | Alphabet size | integer 2..4294967295 |
| `n` | number | symbols | Code length in symbols | integer 1..4294967295 |
| `d` | number | symbols | Minimum distance in symbols | integer 1..n |

- **Result:** A whole number. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is outside its range, or the result is too large.
- **Example:**

```text
=FFCODES.GILBERT_VARSHAMOV_BOUND(2,7,3) | 5
```

- **Method:** It divides `q^n` by the sphere volume of radius `d - 1`, rounded up.

### `plotkin_bound`

- **In plain words:** Tells you the most codewords of a binary code when the distance is large.

- **Call:** `=FFCODES.PLOTKIN_BOUND(n, d)`, in the namespace `FFCODES`. In the Rust page this function is `bounds::plotkin_bound`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `n` | number | symbols | Code length in symbols | integer 1..4294967295 |
| `d` | number | symbols | Minimum distance in symbols | integer 1..n |

- **Result:** The largest number of codewords. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: An input is outside its range, or the bound does not hold for these values.
- **Example:**

```text
=FFCODES.PLOTKIN_BOUND(10,6) | 6
```

- **Method:** It uses the Plotkin formula for `2d > n`.

### `griesmer_length`

- **In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

- **Call:** `=FFCODES.GRIESMER_LENGTH(q, k, d)`, in the namespace `FFCODES`. In the Rust page this function is `bounds::griesmer_length`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | number | none (whole number) | Alphabet size | integer 2..4294967295 |
| `k` | number | none (whole number) | Dimension | integer 1..4294967295 |
| `d` | number or digit text | none (whole number) | Distance | integer 1..18446744073709551615; digit text allowed |

- **Result:** The least length. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is outside its range, or the result is too large.
- **Example:**

```text
=FFCODES.GRIESMER_LENGTH(2,4,3) | 7
```

- **Method:** It sums `d` divided by `q^i`, rounded up, for `i` from 0 to `k` - 1.

### `hamming_encode`

- **In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

- **Call:** `=FFCODES.HAMMING_ENCODE(r, message)`, in the namespace `FFCODES`. In the Rust page this function is `hamming::hamming_encode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number | bits | Parity bit count | integer 2..6; n=2^r-1, k=n-r |
| `message` | number or digit text | bits | Message bits | 0..2^k-1; digit text above 2^53-1 |

- **Result:** A codeword of `2^r - 1` bits. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `r` is outside 2 to 6, or `message` has too many bits.
- **Example:**

```text
=FFCODES.HAMMING_ENCODE(3,11) | 85
```

- **Method:** It places the data bits and sets each check bit to the parity of its group.

### `hamming_syndrome`

- **In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

- **Call:** `=FFCODES.HAMMING_SYNDROME(r, word)`, in the namespace `FFCODES`. In the Rust page this function is `hamming::hamming_syndrome`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number | bits | Parity bit count | integer 2..6; n=2^r-1, k=n-r |
| `word` | number or digit text | bits | Word bits | 0..2^n-1; digit text above 2^53-1 |

- **Result:** A number from 0 to `2^r - 1`. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `r` is outside 2 to 6, or `word` has too many bits.
- **Example:**

```text
=FFCODES.HAMMING_SYNDROME(3,85) | 0
```

- **Method:** It adds, with exclusive or, the positions of all bits that are set.

### `hamming_decode`

- **In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

- **Call:** `=FFCODES.HAMMING_DECODE(r, word)`, in the namespace `FFCODES`. In the Rust page this function is `hamming::hamming_decode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number | bits | Parity bit count | integer 2..6; n=2^r-1, k=n-r |
| `word` | number or digit text | bits | Word bits | 0..2^n-1; digit text above 2^53-1 |

- **Result:** The message, the repaired codeword and the number of repaired bits. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `r` is outside 2 to 6, or `word` has too many bits.
- **Example:**

```text
=FFCODES.HAMMING_DECODE(3,85) | 85; 11; 0
```

- **Method:** It computes the syndrome and flips the bit that it points to.

### `extended_hamming_encode`

- **In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

- **Call:** `=FFCODES.EXTENDED_HAMMING_ENCODE(r, message)`, in the namespace `FFCODES`. In the Rust page this function is `hamming::extended_hamming_encode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number | bits | Parity bit count | integer 2..6; n=2^r-1, k=n-r |
| `message` | number or digit text | bits | Message bits | 0..2^k-1; digit text above 2^53-1 |

- **Result:** A codeword of `2^r` bits. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `r` is outside 2 to 6, or `message` has too many bits.
- **Example:**

```text
=FFCODES.EXTENDED_HAMMING_ENCODE(3,11) | 85
```

- **Method:** It encodes with Hamming and adds an overall parity bit.

### `extended_hamming_decode`

- **In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

- **Call:** `=FFCODES.EXTENDED_HAMMING_DECODE(r, word)`, in the namespace `FFCODES`. In the Rust page this function is `hamming::extended_hamming_decode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number | bits | Redundancy bits | integer 2..6 |
| `word` | number or digit text | bits | Word bits | u64; digit text above 2^53-1, below 2^(2^r) |

- **Result:** The message, the repaired codeword and the number of repaired bits. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).
- **Example:**

```text
=FFCODES.EXTENDED_HAMMING_DECODE(3,85) | 85; 11; 0
```

- **Method:** It compares the syndrome with the overall parity.

### `is_irreducible`

- **In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

- **Call:** `=FFCODES.IS_IRREDUCIBLE(field, f)`, in the namespace `FFCODES`. In the Rust page this function is `irreducible::is_irreducible`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `f` | range of cells (numbers) | none (whole number) | Coefficients | lowest first, degree 1..64, integers 0..field-1 |

- **Result:** True or false. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The degree of `f` is below 1, or a coefficient is not below `p`.
- **Example:**

```text
=FFCODES.IS_IRREDUCIBLE(2,{1;1;1}) | TRUE
```

- **Method:** It uses the test of Rabin with powers of `x`.

### `order_of_x`

- **In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

- **Call:** `=FFCODES.ORDER_OF_X(field, f)`, in the namespace `FFCODES`. In the Rust page this function is `irreducible::order_of_x`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `f` | range of cells (numbers) | none (whole number) | Coefficients | lowest first, degree 1..64, integers 0..field-1 |

- **Result:** A whole number. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: An input is not valid, or `x` has no order modulo `f`.
- **Example:**

```text
=FFCODES.ORDER_OF_X(2,{1;1;1}) | 3
```

- **Method:** It finds the order from the prime factors of the size of the group.

### `is_primitive`

- **In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

- **Call:** `=FFCODES.IS_PRIMITIVE(field, f)`, in the namespace `FFCODES`. In the Rust page this function is `irreducible::is_primitive`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `f` | range of cells (numbers) | none (whole number) | Coefficients | lowest first, degree 1..64, integers 0..field-1 |

- **Result:** True or false. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: An input is not valid.
- **Example:**

```text
=FFCODES.IS_PRIMITIVE(2,{1;1;1}) | TRUE
```

- **Method:** It tests if `f` is irreducible and if `x` has the largest possible order.

### `first_irreducible`

- **In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

- **Call:** `=FFCODES.FIRST_IRREDUCIBLE(field, m, out)`, in the namespace `FFCODES`. In the Rust page this function is `irreducible::first_irreducible`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `m` | number | none (whole number) | Degree | integer 1..64 |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The length of the polynomial, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `m` is outside 1 to 64, or `out` is too short.
- **Example:**

```text
=FFCODES.FIRST_IRREDUCIBLE(2,3,{0;0;0;0}) | 1; 1; 0; 1
```

- **Method:** It tries monic polynomials in order and tests each one.

### `count_irreducible`

- **In plain words:** Counts the monic irreducible polynomials of a given degree over a prime field. A polynomial is irreducible when it has no factor of lower degree.

- **Call:** `=FFCODES.COUNT_IRREDUCIBLE(field, m)`, in the namespace `FFCODES`. In the Rust page this function is `irreducible::count_irreducible`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `m` | number | none (whole number) | Degree | integer 1..64 |

- **Result:** A whole number: the count. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The modulus is not prime, or the degree is outside 1 to 64, or the count does not fit in 64 bits.
- **Example:**

```text
=FFCODES.COUNT_IRREDUCIBLE(2,4) | 3
```

- **Method:** It sums the Moebius function times q^d over the divisors d of the degree, and divides by the degree.

### `first_primitive`

- **In plain words:** Finds the first primitive polynomial of a given degree.

- **Call:** `=FFCODES.FIRST_PRIMITIVE(field, m, out)`, in the namespace `FFCODES`. In the Rust page this function is `irreducible::first_primitive`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `m` | number | none (whole number) | Degree | integer 1..64 |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The length of the polynomial, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `m` is outside 1 to 64, or `out` is too short.
- **Example:**

```text
=FFCODES.FIRST_PRIMITIVE(2,3,{0;0;0;0}) | 1; 1; 0; 1
```

- **Method:** It tries monic polynomials in order and tests each one.

### `count_primitive`

- **In plain words:** Counts the monic primitive polynomials of a given degree over a prime field. A primitive polynomial is an irreducible polynomial whose root generates all non-zero elements of the extension field.

- **Call:** `=FFCODES.COUNT_PRIMITIVE(field, m)`, in the namespace `FFCODES`. In the Rust page this function is `irreducible::count_primitive`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `m` | number | none (whole number) | Degree | integer 1..64 |

- **Result:** A whole number: the count. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The modulus is not prime, or the degree is outside 1 to 64, or the count does not fit in 64 bits.
- **Example:**

```text
=FFCODES.COUNT_PRIMITIVE(2,4) | 2
```

- **Method:** It divides Euler's totient of q^m - 1 by m.

### `rm_dimension`

- **In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

- **Call:** `=FFCODES.RM_DIMENSION(r, m)`, in the namespace `FFCODES`. In the Rust page this function is `reed_muller::rm_dimension`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number | none (whole number) | Order | integer 0..m |
| `m` | number | bits | Variable count | integer 1..6; length 2^m bits |

- **Result:** The number of message bits. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `m` is outside 1 to 6, or `r` is above `m`.
- **Example:**

```text
=FFCODES.RM_DIMENSION(1,3) | 4
```

- **Method:** It adds the binomial numbers of `m` choose `i`, for `i` from 0 to `r`.

### `rm_generator`

- **In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

- **Call:** `=FFCODES.RM_GENERATOR(r, m, rows)`, in the namespace `FFCODES`. In the Rust page this function is `reed_muller::rm_generator`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number | none (whole number) | Order | integer 0..m |
| `m` | number | bits | Variable count | integer 1..6; length 2^m bits |
| `rows` | range of cells (numbers) | cells | Capacity range of u32 entries | at least k rows |

- **Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `r` or `m` is outside its range, or `rows` is too short.
- **Example:**

```text
=FFCODES.RM_GENERATOR(1,3,{0;0;0;0}) | 255; 170; 204; 240
```

- **Method:** It makes one row for each product of at most `r` variables.

### `rm_encode`

- **In plain words:** Turns a message into a Reed-Muller codeword.

- **Call:** `=FFCODES.RM_ENCODE(r, m, message)`, in the namespace `FFCODES`. In the Rust page this function is `reed_muller::rm_encode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number | none (whole number) | Order | integer 0..m |
| `m` | number | bits | Variable count | integer 1..6; length 2^m bits |
| `message` | number or digit text | bits | Message bits | below 2^k; digit text above 2^53-1 |

- **Result:** A codeword of `2^m` bits. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `r` or `m` is outside its range, or the message is too large.
- **Example:**

```text
=FFCODES.RM_ENCODE(1,3,5) | 51
```

- **Method:** It adds the rows of the generator that the message bits select.

### `rm_decode`

- **In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

- **Call:** `=FFCODES.RM_DECODE(r, m, word)`, in the namespace `FFCODES`. In the Rust page this function is `reed_muller::rm_decode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `r` | number | none (whole number) | Order | integer 0..m |
| `m` | number | bits | Variable count | integer 1..6; length 2^m bits |
| `word` | number or digit text | bits | Word bits | below 2^(2^m); digit text above 2^53-1 |

- **Result:** The message, the repaired codeword and the number of repaired bits. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).
- **Example:**

```text
=FFCODES.RM_DECODE(1,3,90) | 90; 10; 0
```

- **Method:** It uses majority votes, one level after the other.

### `rm1_decode_ml`

- **In plain words:** Decodes a first-order Reed-Muller word with the maximum-likelihood rule. It finds the code word that is closest to the word that you give.

- **Call:** `=FFCODES.RM1_DECODE_ML(m, word)`, in the namespace `FFCODES`. In the Rust page this function is `reed_muller::rm1_decode_ml`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | bits | Variable count | integer 1..6; length 2^m bits |
| `word` | number or digit text | bits | Word bits | below 2^(2^m); digit text above 2^53-1 |

- **Result:** One row: the code word, the message and the number of bit errors. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The variable count is outside 1 to 6 or the word has too many bits.
- **Example:**

```text
=FFCODES.RM1_DECODE_ML(3,90) | 90; 10; 0
```

- **Method:** It runs a fast Walsh-Hadamard transform and picks the largest absolute coefficient.

### `rm1_decode_soft`

- **In plain words:** Decodes a first-order Reed-Muller word from soft samples. Each sample is a signed whole number that tells how sure the receiver is about one bit.

- **Call:** `=FFCODES.RM1_DECODE_SOFT(m, soft)`, in the namespace `FFCODES`. In the Rust page this function is `reed_muller::rm1_decode_soft`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | bits | Variable count | integer 1..6; length 2^m bits |
| `soft` | range of cells (numbers) | bits | Exactly 2^m signed integer samples | magnitude <=2^20; positive favors bit 0 |

- **Result:** One row: the code word, the message and the number of bits where the word differs from the hard decisions. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. Read the hover message.
  - Cause in the library: The range does not hold exactly 2^m samples, or a sample has a magnitude above 2^20.
- **Example:**

```text
=FFCODES.RM1_DECODE_SOFT(3,{1;-1;1;-1;1;-1;1;-1}) | 170; 2; 0
```

- **Method:** It runs a fast Walsh-Hadamard transform over the samples and picks the largest absolute coefficient.

### `rs_generator`

- **In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

- **Call:** `=FFCODES.RS_GENERATOR(field, n, k, alpha, out)`, in the namespace `FFCODES`. In the Rust page this function is `reed_solomon::rs_generator`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `n` | number | symbols | Length in symbols | integer 2..64, divides field-1 |
| `k` | number | symbols | Dimension in symbols | integer 1..n-1 |
| `alpha` | number | none (whole number) | Field element | u32, multiplicative order exactly n |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The generator polynomial, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.
- **Example:**

```text
=FFCODES.RS_GENERATOR(7,6,4,3,{0;0;0}) | 6; 2; 1
```

- **Method:** It multiplies the factors `x` minus a power of `alpha`.

### `rs_encode`

- **In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

- **Call:** `=FFCODES.RS_ENCODE(field, n, k, alpha, message, out)`, in the namespace `FFCODES`. In the Rust page this function is `reed_solomon::rs_encode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `n` | number | symbols | Length in symbols | integer 2..64, divides field-1 |
| `k` | number | symbols | Dimension in symbols | integer 1..n-1 |
| `alpha` | number | none (whole number) | Field element | u32, multiplicative order exactly n |
| `message` | range of cells (numbers) | symbols | Exactly k symbols | integers 0..field-1 |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The codeword, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: The code is not valid, a symbol is not below `p`, or `out` is too short.
- **Example:**

```text
=FFCODES.RS_ENCODE(7,6,4,3,{1;2;3;4},{0;0;0;0;0;0}) | 1; 3; 1; 2; 3; 4
```

- **Method:** It divides the shifted message by the generator and subtracts the remainder.

### `rs_syndromes`

- **In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

- **Call:** `=FFCODES.RS_SYNDROMES(field, n, k, alpha, word, out)`, in the namespace `FFCODES`. In the Rust page this function is `reed_solomon::rs_syndromes`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `n` | number | symbols | Length in symbols | integer 2..64, divides field-1 |
| `k` | number | symbols | Dimension in symbols | integer 1..n-1 |
| `alpha` | number | none (whole number) | Field element | u32, multiplicative order exactly n |
| `word` | range of cells (numbers) | symbols | Exactly n symbols | integers 0..field-1 |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The values, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: The code is not valid, the word has a wrong length or symbol, or `out` is too short.
- **Example:**

```text
=FFCODES.RS_SYNDROMES(7,6,4,3,{1;3;1;2;3;5},{0;0}) | 5; 4
```

- **Method:** It puts the powers of `alpha` into the word polynomial.

### `rs_decode`

- **In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

- **Call:** `=FFCODES.RS_DECODE(field, n, k, alpha, word, out)`, in the namespace `FFCODES`. In the Rust page this function is `rs_decode::rs_decode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `n` | number | symbols | Length in symbols | integer 2..64, divides field-1 |
| `k` | number | symbols | Dimension in symbols | integer 1..n-1 |
| `alpha` | number | none (whole number) | Field element | u32, multiplicative order exactly n |
| `word` | range of cells (numbers) | symbols | Exactly n symbols | integers 0..field-1 |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The number of repaired symbols. The repaired word is in `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).
- **Example:**

```text
=FFCODES.RS_DECODE(7,6,4,3,{1;3;1;2;3;5},{0;0;0;0;0;0}) | 1; [1,3,1,2,3,4]
```

- **Method:** It finds the error locator with the Berlekamp-Massey method, and finds the error values with the Forney method.

### `rs_decode_erasures`

- **In plain words:** Decodes a Reed-Solomon word when you know the positions of some lost symbols. A lost symbol is called an erasure.

- **Call:** `=FFCODES.RS_DECODE_ERASURES(field, n, k, alpha, word, erasures, out)`, in the namespace `FFCODES`. In the Rust page this function is `rs_decode::rs_decode_erasures`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `n` | number | symbols | Length in symbols | integer 2..64, divides field-1 |
| `k` | number | symbols | Dimension in symbols | integer 1..n-1 |
| `alpha` | number | none (whole number) | Field element | u32, multiplicative order exactly n |
| `word` | range of cells (numbers) | symbols | Exactly n symbols | integers 0..field-1 |
| `erasures` | range of cells (numbers) | symbols | Distinct erased symbol positions | integers 0..n-1; 2*errors+erasures <= n-k |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** One row: the number of errors and the corrected code word as JSON text. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: A position is repeated or outside the word, or 2 times the errors plus the erasures is more than n-k.
- **Example:**

```text
=FFCODES.RS_DECODE_ERASURES(7,6,4,3,{1;3;1;2;3;5},{5},{0;0;0;0;0;0}) | 1; [1,3,1,2,3,4]
```

- **Method:** It builds the erasure locator, then solves for the error locator and the values with the Berlekamp-Massey method and the Forney formula.

### `squarefree_factorization`

- **In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

- **Call:** `=FFCODES.SQUAREFREE_FACTORIZATION(field, f, out)`, in the namespace `FFCODES`. In the Rust page this function is `sqfree::squarefree_factorization`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `f` | range of cells (numbers) | none (whole number) | Nonzero coefficients | lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.SQUAREFREE_FACTORIZATION(5,{4;4;1},{0;0;0;0}) | 2; 2; [2,1]
```

- **Method:** It uses the derivative and the gcd, and takes the p-th root when needed.

### `distinct_degree_factorization`

- **In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

- **Call:** `=FFCODES.DISTINCT_DEGREE_FACTORIZATION(field, f, out)`, in the namespace `FFCODES`. In the Rust page this function is `sqfree::distinct_degree_factorization`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `f` | range of cells (numbers) | none (whole number) | Nonzero coefficients | lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The number of entries written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `f` has a repeated factor, an input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.DISTINCT_DEGREE_FACTORIZATION(2,{1;0;0;1},{0;0;0;0;0;0}) | 1; 2; [1,1]; 2; 3; [1,1,1]
```

- **Method:** It takes the gcd of `f` with `x` to the power `p^d` minus `x`, for each degree `d`.

### `equal_degree_factorization`

- **In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

- **Call:** `=FFCODES.EQUAL_DEGREE_FACTORIZATION(field, f, d, out)`, in the namespace `FFCODES`. In the Rust page this function is `factor::equal_degree_factorization`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `f` | range of cells (numbers) | none (whole number) | Nonzero coefficients | lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f |
| `d` | number | none (whole number) | Common irreducible degree | integer 1..degree(f), dividing degree(f) |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The number of factors written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.
- **Example:**

```text
=FFCODES.EQUAL_DEGREE_FACTORIZATION(3,{2;0;1},1,{0;0;0;0;0;0}) | 1; 2; [1,1]; 1; 2; [2,1]
```

- **Method:** It uses the Cantor-Zassenhaus method with powers and gcds.

### `factor`

- **In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

- **Call:** `=FFCODES.FACTOR(field, f, out)`, in the namespace `FFCODES`. In the Rust page this function is `factor::factor`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `f` | range of cells (numbers) | none (whole number) | Nonzero coefficients | lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The number of entries written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is not valid, or `out` is too short.
- **Example:**

```text
=FFCODES.FACTOR(5,{4;4;1},{0;0;0;0;0;0}) | 2; 2; [2,1]
```

- **Method:** It runs the three steps in order: square-free, distinct-degree and equal-degree.

### `weight_distribution`

- **In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

- **Call:** `=FFCODES.WEIGHT_DISTRIBUTION(field, n, k, generator, out)`, in the namespace `FFCODES`. In the Rust page this function is `weights::weight_distribution`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `n` | number | symbols | Length in symbols | integer 1..64 |
| `k` | number | none (whole number) | Dimension | integer 1..n; field^k <= 2^24 |
| `generator` | range of cells (numbers) | symbols | Exactly k*n symbols | row by row, integers 0..field-1 |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is outside its range, there are too many codewords, or `out` is too short.
- **Example:**

```text
=FFCODES.WEIGHT_DISTRIBUTION(2,3,2,{1;0;1;0;1;1},{0;0;0;0}) | 1; 0; 3; 0
```

- **Method:** It makes every codeword from the generator rows and counts its weight.

### `krawtchouk`

- **In plain words:** Computes a number that you need to move between a code and its dual code.

- **Call:** `=FFCODES.KRAWTCHOUK(q, n, j, x)`, in the namespace `FFCODES`. In the Rust page this function is `weights::krawtchouk`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | number | none (whole number) | Alphabet size | integer 2..4294967295 |
| `n` | number | symbols | Length in symbols | integer 0..64 |
| `j` | number | none (whole number) | Polynomial degree | integer 0..n |
| `x` | number | none (whole number) | Weight | integer 0..n |

- **Result:** A whole number, which can be negative. Excel returns one cell; the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is outside its range, or the result is too large.
- **Example:**

```text
=FFCODES.KRAWTCHOUK(2,5,2,1) | 2
```

- **Method:** It sums products of binomial numbers with signs.

### `macwilliams`

- **In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

- **Call:** `=FFCODES.MACWILLIAMS(q, n, k, a, out)`, in the namespace `FFCODES`. In the Rust page this function is `weights::macwilliams`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `q` | number | none (whole number) | Alphabet size | integer 2..4294967295 |
| `n` | number | symbols | Length in symbols | integer 0..64 |
| `k` | number | none (whole number) | Code dimension | u32; distribution sums to q^k |
| `a` | range of cells (numbers) | none (whole number) | Exactly n+1 u64 counts | weight 0 first; digit text above 2^53-1 |
| `out` | range of cells (numbers) | cells | Capacity range of u32 entries; room for the result | none beyond the meaning |

- **Result:** The counts of the dual code, written to `out`. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a word that cannot be decoded. A capacity range that is too small also gives `#VALUE!`; make it bigger. Read the hover message.
  - Cause in the library: An input is outside its range, `a` is not a valid count list, or `out` is too short.
- **Example:**

```text
=FFCODES.MACWILLIAMS(2,3,2,{1;0;3;0},{0;0;0;0}) | 1; 0; 0; 1
```

- **Method:** It applies the MacWilliams transform with Krawtchouk numbers.

### `ntt`

- **In plain words:** Turns a list of numbers into its transform, in place.

- **Call:** `=FFCODES.NTT(field, root, data)`, in the namespace `FFCODES`. In the Rust page this function is `ntt::ntt`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `root` | number | none (whole number) | Root of unity whose order is the length | integer 0..field-1 |
| `data` | range of cells (numbers) | none (whole number) | Values | integers 0..field-1; the count is a power of two |

- **Result:** A column of the transformed values, integers 0..field-1. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The modulus is not prime, a value is not below the modulus, the length is not allowed, or the root does not have order equal to the length.
- **Example:**

```text
=FFCODES.NTT(17,16,{3;10}) | 13; 10
```

- **Method:** It computes the sum of each value times a power of the root, modulo the prime.

### `intt`

- **In plain words:** Undoes the forward transform and gives back the original list.

- **Call:** `=FFCODES.INTT(field, root, data)`, in the namespace `FFCODES`. In the Rust page this function is `ntt::intt`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `root` | number | none (whole number) | Root of unity whose order is the length | integer 0..field-1 |
| `data` | range of cells (numbers) | none (whole number) | Values | integers 0..field-1; the count is a power of two |

- **Result:** A column of the restored values, integers 0..field-1. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The modulus is not prime, a value is not below the modulus, the length is not allowed, or the root does not have order equal to the length.
- **Example:**

```text
=FFCODES.INTT(17,16,{13;10}) | 3; 10
```

- **Method:** It uses the inverse root and divides by the length modulo the prime.

### `convolve_mod`

- **In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

- **Call:** `=FFCODES.CONVOLVE_MOD(field, a, b)`, in the namespace `FFCODES`. In the Rust page this function is `ntt::convolve_mod`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | First list of values | integers 0..field-1 |
| `b` | range of cells (numbers) | none (whole number) | Second list of values | integers 0..field-1 |

- **Result:** A column with the full convolution, integers 0..field-1. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The modulus is not prime, a value is not below the modulus, or the result is too long for the field.
- **Example:**

```text
=FFCODES.CONVOLVE_MOD(17,{1;2},{3;4}) | 3; 10; 8
```

- **Method:** It uses the transform and the inverse transform with exact whole-number arithmetic.

### `ntt_root`

- **In plain words:** Finds a number that you can use as the root for a transform of a given length.

- **Call:** `=FFCODES.NTT_ROOT(field, n)`, in the namespace `FFCODES`. In the Rust page this function is `ntt::ntt_root`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `n` | number | none (whole number) | Transform length | power of two that divides field-1 |

- **Result:** One integer, a root of unity of order `n`, 0..field-1.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The modulus is not prime, or the length is not a power of two that divides the modulus minus 1.
- **Example:**

```text
=FFCODES.NTT_ROOT(17,4) | 13
```

- **Method:** It raises a primitive root of the field to the power (field-1)/n.

### `convolve_cyclic_mod`

- **In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

- **Call:** `=FFCODES.CONVOLVE_CYCLIC_MOD(field, a, b)`, in the namespace `FFCODES`. In the Rust page this function is `ntt::convolve_cyclic_mod`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `field` | number | none (whole number) | Prime modulus | integer 2..4294967295 |
| `a` | range of cells (numbers) | none (whole number) | First list of values | integers 0..field-1; the count is a power of two that divides field-1 |
| `b` | range of cells (numbers) | none (whole number) | Second list of values | integers 0..field-1; the same count as `a` |

- **Result:** A column with the cyclic convolution, the same count as `a`, integers 0..field-1. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The modulus is not prime, a value is not below the modulus, the counts differ or the count is not allowed.
- **Example:**

```text
=FFCODES.CONVOLVE_CYCLIC_MOD(17,{1;2},{3;4}) | 11; 10
```

- **Method:** It uses the transform, a product of entries, and the inverse transform.

### `gf2m_add`

- **In plain words:** Adds two symbols of the field with 2^m elements.

- **Call:** `=FFCODES.GF2M_ADD(m, polynomial, a, b)`, in the namespace `FFCODES`. In the Rust page this function is `gf2m::Gf2m::add`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `a` | number | none (whole number) | Symbol | integer 0..2^m-1 |
| `b` | number | none (whole number) | Symbol | integer 0..2^m-1 |

- **Result:** One integer, the sum symbol.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The degree or the polynomial is not allowed, or a symbol is not below 2^m.
- **Example:**

```text
=FFCODES.GF2M_ADD(4,19,7,9) | 14
```

- **Method:** It is the bitwise exclusive or of the two symbols.

### `gf2m_mul`

- **In plain words:** Multiplies two symbols of the field with 2^m elements.

- **Call:** `=FFCODES.GF2M_MUL(m, polynomial, a, b)`, in the namespace `FFCODES`. In the Rust page this function is `gf2m::Gf2m::mul`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `a` | number | none (whole number) | Symbol | integer 0..2^m-1 |
| `b` | number | none (whole number) | Symbol | integer 0..2^m-1 |

- **Result:** One integer, the product symbol.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The degree or the polynomial is not allowed, or a symbol is not below 2^m.
- **Example:**

```text
=FFCODES.GF2M_MUL(4,19,7,9) | 10
```

- **Method:** It multiplies the polynomials and reduces by the field polynomial.

### `gf2m_pow`

- **In plain words:** Raises a symbol to a power.

- **Call:** `=FFCODES.GF2M_POW(m, polynomial, a, e)`, in the namespace `FFCODES`. In the Rust page this function is `gf2m::Gf2m::pow`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `a` | number | none (whole number) | Symbol | integer 0..2^m-1 |
| `e` | number or text | none (whole number) | Exponent | integer 0..2^64-1; digit text above 2^53-1 |

- **Result:** One integer, the power symbol.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The degree or the polynomial is not allowed, a symbol is not below 2^m, or the exponent is not an exact integer.
- **Example:**

```text
=FFCODES.GF2M_POW(4,19,2,5) | 6
```

- **Method:** It squares and multiplies.

### `gf2m_inv`

- **In plain words:** Finds the inverse of a symbol.

- **Call:** `=FFCODES.GF2M_INV(m, polynomial, a)`, in the namespace `FFCODES`. In the Rust page this function is `gf2m::Gf2m::inv`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `a` | number | none (whole number) | Symbol | integer 1..2^m-1 |

- **Result:** One integer, the inverse symbol.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The degree or the polynomial is not allowed, or the symbol is 0 (no inverse).
- **Example:**

```text
=FFCODES.GF2M_INV(4,19,7) | 6
```

- **Method:** It raises the symbol to the power 2^m-2.

### `gf2m_fill_tables`

- **In plain words:** Makes the exponent table and the logarithm table of the field.

- **Call:** `=FFCODES.GF2M_FILL_TABLES(m, polynomial)`, in the namespace `FFCODES`. In the Rust page this function is `gf2m::Gf2m::fill_tables`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |

- **Result:** A block of 2^m rows and 2 columns: the exponent table, then the logarithm table. Excel returns a spill array (a block of cells that fills by itself); the layout is in [Number types](#number-types).
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The degree is not allowed, or the polynomial is not primitive.
- **Example:**

```text
=FFCODES.GF2M_FILL_TABLES(2,7) | 1; 0; 2; 0; 3; 1; 0; 2
```

- **Method:** It runs through the powers of the symbol 2.

### `gf2m_mul_tables`

- **In plain words:** Multiplies two symbols with the tables of `GF2M_FILL_TABLES`.

- **Call:** `=FFCODES.GF2M_MUL_TABLES(m, polynomial, exp, log, a, b)`, in the namespace `FFCODES`. In the Rust page this function is `gf2m::Gf2m::mul_tables`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `exp` | range of cells (numbers) | none (whole number) | Exponent table | 2^m integers; the first column of `GF2M_FILL_TABLES` |
| `log` | range of cells (numbers) | none (whole number) | Logarithm table | 2^m integers; the second column of `GF2M_FILL_TABLES` |
| `a` | number | none (whole number) | Symbol | integer 0..2^m-1 |
| `b` | number | none (whole number) | Symbol | integer 0..2^m-1 |

- **Result:** One integer, the product symbol.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example no inverse, an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: A table is too short, a symbol is not below 2^m, or the degree or the polynomial is not allowed.
- **Example:**

```text
=FFCODES.GF2M_MUL_TABLES(2,7,{1;2;3;1},{0;0;1;2},2,3) | 1
```

- **Method:** It adds the two logarithms and reads the exponent table.

### `rs2m_generator`

- **In plain words:** Builds the generator polynomial of a Reed-Solomon code over GF(2^m).

- **Call:** `=FFCODES.RS2M_GENERATOR(m, polynomial, parity, first_root, out)`, in the namespace `FFCODES`. In the Rust page this function is `rs_gf2m::rs2m_generator`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `parity` | number | symbols | Parity symbol count | integer >= 1 |
| `first_root` | number | none (whole number) | First root exponent | integer >= 0 |
| `out` | range of cells (numbers) | none (whole number) | Capacity range | room for the result |

- **Result:** A column of parity+1 symbols, lowest power first.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: The field is not allowed or the parity count is not allowed.
- **Example:**

```text
=FFCODES.RS2M_GENERATOR(3,11,4,0,{0;0;0;0;0}) | 5,7,7,4,1 (one column)
```

- **Method:** It multiplies the factors (x - alpha^(first_root+i)) in the field.

### `rs2m_encode`

- **In plain words:** Encodes a message as a systematic Reed-Solomon word over GF(2^m). The parity symbols come first.

- **Call:** `=FFCODES.RS2M_ENCODE(m, polynomial, n, k, first_root, message, out)`, in the namespace `FFCODES`. In the Rust page this function is `rs_gf2m::rs2m_encode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `n` | number | symbols | Length in symbols | integer |
| `k` | number | symbols | Dimension in symbols | integer 1..n-1 |
| `first_root` | number | none (whole number) | First root exponent | integer >= 0 |
| `message` | range of cells (numbers) | none (whole number) | Message | exactly k integers 0..2^m-1 |
| `out` | range of cells (numbers) | none (whole number) | Capacity range | room for the result |

- **Result:** A column of n symbols, parity first.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: A length or a position is wrong, a symbol is not below 2^m, the field is not allowed, or the word has more errors than the code can correct.
- **Example:**

```text
=FFCODES.RS2M_ENCODE(3,11,7,3,0,{1;2;3},{0;0;0;0;0;0;0}) | 5,0,5,0,1,2,3 (one column)
```

- **Method:** It divides the shifted message by the generator and keeps the remainder as parity.

### `rs2m_syndromes`

- **In plain words:** Computes the n-k syndromes of a word over GF(2^m). All zero means a code word.

- **Call:** `=FFCODES.RS2M_SYNDROMES(m, polynomial, n, k, first_root, word, out)`, in the namespace `FFCODES`. In the Rust page this function is `rs_gf2m::rs2m_syndromes`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `n` | number | symbols | Length in symbols | integer |
| `k` | number | symbols | Dimension in symbols | integer 1..n-1 |
| `first_root` | number | none (whole number) | First root exponent | integer >= 0 |
| `word` | range of cells (numbers) | none (whole number) | Word | exactly n integers 0..2^m-1 |
| `out` | range of cells (numbers) | none (whole number) | Capacity range | room for the result |

- **Result:** A column of n-k symbols.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: A length or a position is wrong, a symbol is not below 2^m, the field is not allowed, or the word has more errors than the code can correct.
- **Example:**

```text
=FFCODES.RS2M_SYNDROMES(3,11,7,3,0,{5;0;5;0;1;2;3},{0;0;0;0}) | 0,0,0,0 (one column)
```

- **Method:** It evaluates the word at the roots of the generator.

### `rs2m_decode`

- **In plain words:** Corrects a word over GF(2^m) when you know the positions of some lost symbols, or when no position is known.

- **Call:** `=FFCODES.RS2M_DECODE(m, polynomial, n, k, first_root, word, erasures, out)`, in the namespace `FFCODES`. In the Rust page this function is `rs_gf2m::rs2m_decode`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 2..16 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `n` | number | symbols | Length in symbols | integer |
| `k` | number | symbols | Dimension in symbols | integer 1..n-1 |
| `first_root` | number | none (whole number) | First root exponent | integer >= 0 |
| `word` | range of cells (numbers) | none (whole number) | Word | exactly n integers 0..2^m-1 |
| `erasures` | range of cells (numbers) | none (whole number) | Erased positions | distinct integers 0..n-1; 2*errors+erasures <= n-k |
| `out` | range of cells (numbers) | none (whole number) | Capacity range | room for the result |

- **Result:** One row: the count of corrected symbols, and the code word as a JSON array.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: A length or a position is wrong, a symbol is not below 2^m, the field is not allowed, or the word has more errors than the code can correct.
- **Example:**

```text
=FFCODES.RS2M_DECODE(3,11,7,3,0,{5;0;5;0;1;3;3},{0},{0;0;0;0;0;0;0}) | 1; [5,0,5,0,1,2,3]  (the erasure range can be empty)
```

- **Method:** It finds the error locator from the syndromes and the erasures, and corrects the symbols.

### `rs2m_encode_bytes`

- **In plain words:** The byte version of `RS2M_ENCODE` for the field with 256 elements.

- **Call:** `=FFCODES.RS2M_ENCODE_BYTES(m, polynomial, n, k, first_root, message, out)`, in the namespace `FFCODES`. In the Rust page this function is `rs_gf2m::rs2m_encode_bytes`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 8 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `n` | number | bytes | Length in bytes | integer |
| `k` | number | bytes | Dimension in bytes | integer 1..n-1 |
| `first_root` | number | none (whole number) | First root exponent | integer >= 0 |
| `message` | range of cells (numbers) | none (whole number) | Message | exactly k integers 0..255 |
| `out` | range of cells (numbers) | none (whole number) | Capacity range | room for the result |

- **Result:** A column of n bytes, parity first.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: A length or a position is wrong, a symbol is not below 2^m, the field is not allowed, or the word has more errors than the code can correct. The byte forms need m = 8.
- **Example:**

```text
=FFCODES.RS2M_ENCODE_BYTES(8,285,8,4,0,{1;2;3;4},{0;0;0;0;0;0;0;0}) | 227,28,155,96,1,2,3,4 (one column)
```

- **Method:** As `RS2M_ENCODE`.

### `rs2m_syndromes_bytes`

- **In plain words:** The byte version of `RS2M_SYNDROMES`.

- **Call:** `=FFCODES.RS2M_SYNDROMES_BYTES(m, polynomial, n, k, first_root, word, out)`, in the namespace `FFCODES`. In the Rust page this function is `rs_gf2m::rs2m_syndromes_bytes`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 8 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `n` | number | bytes | Length in bytes | integer |
| `k` | number | bytes | Dimension in bytes | integer 1..n-1 |
| `first_root` | number | none (whole number) | First root exponent | integer >= 0 |
| `word` | range of cells (numbers) | none (whole number) | Word | exactly n integers 0..255 |
| `out` | range of cells (numbers) | none (whole number) | Capacity range | room for the result |

- **Result:** A column of n-k symbols.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: A length or a position is wrong, a symbol is not below 2^m, the field is not allowed, or the word has more errors than the code can correct. The byte forms need m = 8.
- **Example:**

```text
=FFCODES.RS2M_SYNDROMES_BYTES(8,285,8,4,0,{227;28;155;96;1;2;3;4},{0;0;0;0}) | 0,0,0,0 (one column)
```

- **Method:** As `RS2M_SYNDROMES`.

### `rs2m_decode_bytes`

- **In plain words:** The byte version of `RS2M_DECODE`.

- **Call:** `=FFCODES.RS2M_DECODE_BYTES(m, polynomial, n, k, first_root, word, erasures, out)`, in the namespace `FFCODES`. In the Rust page this function is `rs_gf2m::rs2m_decode_bytes`.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
| --- | --- | --- | --- | --- |
| `m` | number | none (whole number) | Field degree | integer 8 |
| `polynomial` | number | none (whole number) | Field polynomial as a bit mask | integer of degree m, irreducible |
| `n` | number | bytes | Length in bytes | integer |
| `k` | number | bytes | Dimension in bytes | integer 1..n-1 |
| `first_root` | number | none (whole number) | First root exponent | integer >= 0 |
| `word` | range of cells (numbers) | none (whole number) | Word | exactly n integers 0..255 |
| `erasures` | range of cells (numbers) | none (whole number) | Erased positions | distinct integers 0..n-1; 2*errors+erasures <= n-k |
| `out` | range of cells (numbers) | none (whole number) | Capacity range | room for the result |

- **Result:** One row: the count of corrected bytes, and the code word as a JSON array.
- **Errors:**
  - `#NUM!`: an input is not allowed, for example a number outside its limits or a text that is not a whole number. Correct the input named in the hover message.
  - `#VALUE!`: another failure, for example an overflow or a length that is not allowed. Read the hover message.
  - Cause in the library: A length or a position is wrong, a symbol is not below 2^m, the field is not allowed, or the word has more errors than the code can correct. The byte forms need m = 8.
- **Example:**

```text
=FFCODES.RS2M_DECODE_BYTES(8,285,8,4,0,{227;28;155;96;1;2;2;4},{0},{0;0;0;0;0;0;0;0}) | 1; [227,28,155,96,1,2,3,4]  (the erasure range can be empty)
```

- **Method:** As `RS2M_DECODE`.

## Errors

| Failure | Excel cell | Hover message |
| --- | --- | --- |
| Invalid input (`invalid_input`), including noninteger and out-of-range cells | `#NUM!` | `input: reason` |
| No value (`no_value`) | `#NUM!` | `input: reason` |
| All other wrapper/core errors, including too-small capacity, no inverse, division by zero, overflow and decoding failure | `#VALUE!` | `input: reason` |

The hover message uses the diagnostic field and reason from the wasm wrapper;
when the reason is empty, it uses the error kind name. For example, an invalid
alphabet gives `q: must be at least 2`. `#N/A` is supported by the runtime error
factory but no current core-error mapping selects it. Exceptions outside the
wrapper's typed errors propagate to the host. Excel's own spill and formula
errors are handled by Excel.

## Number types

- Excel numbers are double precision. A whole number is exact up to 9007199254740991.
- A result above that limit comes back as decimal text, not as a rounded number.
- Give a big whole number as text, for example `"18446744073709551615"`. Excel can round a long number that you type as a number.
- `u32` means 0 to 4294967295. `u64` means 0 to 18446744073709551615.
- A prime `field` must be prime. The largest prime that is allowed is 4294967291.
- An `out`, `rows`, `q` or `r` range gives only the number of cells that the result may use. The function writes no value into it. The function spills the result, so leave the cells beside and below the formula empty.
- Polynomial and symbol-list results spill as columns. `DEGREE` returns one row, `degree, found`. The zero polynomial has degree 0 and found FALSE.
- Binary decoders return one row, `codeword, message, errors`. `DIV_REM` returns one row with the quotient and the remainder as JSON text. `QR_GENERATORS` returns one row of masks.
- RS decoders return one row, `errors, codeword`, with the codeword as JSON text.
- Factorization returns rows `multiplicity, len, coefficients`, with the coefficients as JSON text. Distinct-degree factorization puts the degree in the multiplicity column.
- A generator mask and a binary word use bit i for coordinate i. Extended Hamming adds one overall parity bit.

## Accuracy

The core uses whole numbers only. There is no rounding and no tolerance. The page tests compare every example on this page with a run of the same wrapper code that the add-in uses, and the results are equal. The largest error is 0. The only risk is that Excel rounds a long number that you type as a number; use text for long whole numbers.

## Release notes

Newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md).

- **Unreleased:** nothing yet for Excel.
- **Excel:** the Excel add-in and the XLL have no release. They are in this repository only. The Rust crate `ricemath-finite-fields-codes` is on crates.io. The Excel build uses the same core.

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-finite-fields-codes/issues).

## Technical notes

### Status

The Office.js custom-function add-in is private and uses the source build steps above. The XLL chain follows this Office.js chain; this document covers Office.js.
The checked Node example and tests do not require Excel.

### How it works

`excel/src/functions.html` is the shared runtime page. It loads Office.js and
`register.js`; after `Office.onReady`, registration fetches
`finite_fields_codes.wasm`, calls `load` and `setEngine`, installs the Excel error
factory and associates every custom-function ID. Each runtime uses its own module
instance: the wasm buffers are shared within an instance and are not thread safe.

`excel/generated/functions.json` is generated from the JSDoc of
`excel/src/functions.ts` by `excel/tools/addin.mjs functions-json`. Do not edit it
by hand. The manifest sets the namespace and points to the runtime page, script
and metadata. TypeScript wrappers adapt cell ranges and exact integer text to the
JavaScript wrapper in `wasm/js/finite-fields-codes.js`. The wasm crate dispatches
to the C ABI and then the Rust core. See [WebAssembly](wasm.md) and [C ABI](c-api.md)
for the Rust bits, buffers, status codes and exact integer transport.

### Build and sideload

These are **owner steps**, not sideload actions run by the gate. Use an Excel host
that supports the manifest's CustomFunctionsRuntime and SharedRuntime requirements.

1. Install the Rust target if needed: `rustup target add wasm32-unknown-unknown`.
   Build the wasm module and copy it to the location consumed by the add-in build:

   ```sh
   nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-finite-fields-codes-wasm
   mkdir -p target/wasm
   cp target/wasm32-unknown-unknown/release/ricemath_finite_fields_codes_wasm.wasm target/wasm/finite_fields_codes.wasm
   ```

2. With TypeScript available on PATH, run from the repository root:

   ```sh
   node excel/tools/addin.mjs build target/excel/dist
   ```

   The build checks the metadata and manifest, compiles TypeScript, and copies the
   page, manifest, metadata, JS wrapper and wasm into the distribution. If the wasm
   input is missing it reports `SKIPPED`; build it before sideloading.

3. Serve `target/excel/dist` as the HTTPS root on `localhost:3000`, using a
   certificate trusted by the Excel host. The manifest URLs are placeholders for
   this local setup. Preserve paths such as `/excel/src/functions.html` and
   `/excel/generated/functions.json`. The page also needs the hosted Office.js
   script. This repository does not start a server or install certificates.
4. In Excel, use **Insert > Add-ins > Upload My Add-in** and select
   `target/excel/dist/excel/manifest.xml`. Host UI wording and sideload support
   can vary. Wait for runtime registration, then enter the example formulas.
5. Online `office-addin-manifest validate target/excel/dist/excel/manifest.xml`
   is an owner check with separately installed host tooling. The gate's offline
   manifest check validates the repository's XML and resource constraints; it
   does not claim Office-host certification.

### Lint and tests

Install host tools separately, outside this private package:

```sh
npm install --prefix ~/.local/share/ricemath-js-tools typescript eslint typescript-eslint prettier @types/node
export PATH="$HOME/.local/share/ricemath-js-tools/node_modules/.bin:$PATH"
```

`RICEMATH_JS_TOOLS` can select another host-tool prefix. The package has no runtime
dependency. The gate never runs `npm install`. Use Node 22 with TypeScript stripping
support; source syntax is erasable TypeScript.

Run `nice -n 10 tools/gate.sh` from the repository root. Its Excel steps check:

- `functions.json` against the JSDoc.
- `tsc --strict --noEmit`, including test types when `@types/node` is installed.
- ESLint with typescript-eslint strict rules and Prettier on `excel/`.
- The manifest's offline XML, version, namespace and resource checks.
- Every `excel/tests/*.test.ts` with `node:test` over the built wasm module:
  dispatch validation, fixture replay, wrapper parity, add-in build and metadata,
  and documentation output, embedded source and function coverage.
- The add-in distribution build.

Missing optional tools or the wasm Rust target produce `SKIPPED` messages.
Lint exceptions must use `// eslint-disable-next-line <rule> -- <reason>` on the
smallest applicable line. Do not use an unqualified disable.

To run only the documentation checks after building the module:

```sh
RICEMATH_FINITE_FIELDS_CODES_WASM="$PWD/target/wasm/finite_fields_codes.wasm" node --experimental-strip-types --test excel/tests/docs.test.ts
```

### Example program

Source: [excel/examples/example.ts](../excel/examples/example.ts). Run from the
repository root, passing the wasm file as the first argument:

```sh
node --experimental-strip-types excel/examples/example.ts target/wasm/finite_fields_codes.wasm
```

The table uses English-locale Excel formulas: commas separate arguments and
semicolons separate rows in array constants. A semicolon in the printed value
separates spilled rows. Numbers are displayed with 12 significant digits;
trailing zeros are omitted. Results and both error cells come from actual wrapper
calls. In Excel the error cell shows the code and the hover text shows the message;
the Node example prints both on one line.

<!-- expected output of excel/examples/example.ts -->
```text
Formula | Cell value (12 significant digits)
=FFCODES.IS_PRIME(97) | TRUE
=FFCODES.SPHERE_VOLUME(2,7,3) | 64
=FFCODES.MUL(5,{1;2},{3;4},{0;0;0}) | 3; 0; 3
=FFCODES.HAMMING_ENCODE(3,11) | 85
=FFCODES.RM_DIMENSION(1,3) | 4
=FFCODES.SPHERE_VOLUME(1,7,3) | #NUM! q: must be at least 2
=FFCODES.ADD(5,{1;2},{3;4},{0}) | #VALUE! out: needs room for the trimmed result
```

```ts
//! Excel formulas evaluated through the same wrappers as the add-in.
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/finite-fields-codes.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function display(value: unknown): string {
  if (typeof value === "number") return String(Number(value.toPrecision(12)));
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  if (Array.isArray(value)) return value.map((v: unknown): string => display(v)).join("; ");
  return String(value);
}
function row(formula: string, evaluate: () => unknown): void {
  try {
    console.log(`${formula} | ${display(evaluate())}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
console.log("Formula | Cell value (12 significant digits)");
row("=FFCODES.IS_PRIME(97)", (): boolean => functions.is_prime(97));
row("=FFCODES.SPHERE_VOLUME(2,7,3)", (): number | string => functions.sphere_volume(2, 7, 3));
row("=FFCODES.MUL(5,{1;2},{3;4},{0;0;0})", (): number[][] =>
  functions.mul(5, [[1], [2]], [[3], [4]], [[0], [0], [0]]),
);
row("=FFCODES.HAMMING_ENCODE(3,11)", (): number | string => functions.hamming_encode(3, 11));
row("=FFCODES.RM_DIMENSION(1,3)", (): number => functions.rm_dimension(1, 3));
row("=FFCODES.SPHERE_VOLUME(1,7,3)", (): number | string => functions.sphere_volume(1, 7, 3));
row("=FFCODES.ADD(5,{1;2},{3;4},{0})", (): number[][] =>
  functions.add(5, [[1], [2]], [[3], [4]], [[0]]),
);
```

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
