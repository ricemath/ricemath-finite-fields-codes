# finitefieldscodes, for COBOL

**Languages:** [Rust](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/fortran/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/pages/under-construction.md#vb) | [COBOL](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/cobol/README.md)

This library does exact arithmetic with small number systems that wrap around, and it builds codes that repair damaged data. Data on a disc, a QR code or a radio link can lose a few symbols. A code adds extra symbols to the data, so that the receiver can find the damage and put the data right again.

The COBOL binding calls the C library of this repository with `CALL`. It needs GnuCOBOL 3 or later. It has copybooks for the structs and the status codes of the C header. All numbers are whole numbers, so no result has a rounding error.

## Install

The COBOL binding has no release yet. Build it from a checkout of the repository.

Requirements:

- GnuCOBOL 3 or later (`cobc --version` shows the version).
- A Rust toolchain, to build the C library once.
- A 64-bit little-endian platform, such as Linux on x86-64 or ARM.

Steps:

```sh
git clone https://github.com/ricemath/ricemath-finite-fields-codes
cd ricemath-finite-fields-codes
cargo build --release -p ricemath-finite-fields-codes-capi
```

This makes the static library `target/release/libricemath_finite_fields_codes_capi.a`. The copybooks are in `cobol/copy`. Build your program in free format, with the copybook folder and the library:

```sh
cobc -x -free -I cobol/copy -o myprogram myprogram.cob \
  target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm
```

Put `COPY RMSTATUS.` and `COPY RMTYPES.` in the `WORKING-STORAGE SECTION`. `RMSTATUS` has the status codes as constants. `RMTYPES` has the groups `RM-ERROR-DETAIL`, `RM-U128`, `RM-I128`, `RM-QR-GENERATORS`, `RM-BINARY-DECODED` and `RM-FACTOR`.

## Quick start

This program tests if 17 is a prime, evaluates a polynomial, encodes a Hamming word, and then makes one bad call. The file is `cobol/examples/example.cob`.

```cobol
      >>SOURCE FREE
IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY RMSTATUS.
COPY RMTYPES.
01 WS-N          BINARY-LONG UNSIGNED.
01 WS-FIELD      BINARY-LONG UNSIGNED.
01 WS-X          BINARY-LONG UNSIGNED.
01 WS-R          BINARY-LONG UNSIGNED.
01 WS-M          BINARY-LONG UNSIGNED.
01 WS-LEN        BINARY-DOUBLE UNSIGNED.
01 WS-WORD       BINARY-DOUBLE UNSIGNED.
01 WS-MESSAGE    BINARY-DOUBLE UNSIGNED.
01 WS-VALUE      BINARY-LONG UNSIGNED.
01 WS-POLY.
   05 WS-COEFF   BINARY-LONG UNSIGNED OCCURS 3 TIMES.
01 WS-RC         BINARY-LONG.
01 WS-SHOW       PIC Z(9)9.
PROCEDURE DIVISION.
MAIN-PARA.
    MOVE 17 TO WS-N
    CALL STATIC "rm_finitefieldscodes_is_prime"
        USING BY VALUE WS-N BY REFERENCE WS-VALUE RM-ERROR-DETAIL
        RETURNING WS-RC
    MOVE WS-VALUE TO WS-SHOW
    DISPLAY "is_prime(17) = " FUNCTION TRIM(WS-SHOW)

    MOVE 1 TO WS-COEFF(1)
    MOVE 2 TO WS-COEFF(2)
    MOVE 3 TO WS-COEFF(3)
    MOVE 3 TO WS-LEN
    MOVE 5 TO WS-FIELD
    MOVE 2 TO WS-X
    CALL STATIC "rm_finitefieldscodes_poly_eval"
        USING BY VALUE WS-FIELD BY REFERENCE WS-POLY BY VALUE WS-LEN
        WS-X BY REFERENCE WS-VALUE RM-ERROR-DETAIL
        RETURNING WS-RC
    MOVE WS-VALUE TO WS-SHOW
    DISPLAY "poly_eval([1,2,3], 2, GF(5)) = " FUNCTION TRIM(WS-SHOW)

    MOVE 3 TO WS-R
    MOVE 5 TO WS-MESSAGE
    CALL STATIC "rm_finitefieldscodes_hamming_encode"
        USING BY VALUE WS-R WS-MESSAGE BY REFERENCE WS-WORD
        RM-ERROR-DETAIL
        RETURNING WS-RC
    MOVE WS-WORD TO WS-SHOW
    DISPLAY "hamming_encode(3, 5) = " FUNCTION TRIM(WS-SHOW)

    MOVE 1 TO WS-R
    MOVE 3 TO WS-M
    CALL STATIC "rm_finitefieldscodes_rm_dimension"
        USING BY VALUE WS-R WS-M BY REFERENCE WS-VALUE RM-ERROR-DETAIL
        RETURNING WS-RC
    MOVE WS-VALUE TO WS-SHOW
    DISPLAY "rm_dimension(1, 3) = " FUNCTION TRIM(WS-SHOW)

    *> A bad call: r is larger than m. The call returns a status and the program goes on.
    MOVE 9 TO WS-R
    CALL STATIC "rm_finitefieldscodes_rm_dimension"
        USING BY VALUE WS-R WS-M BY REFERENCE WS-VALUE RM-ERROR-DETAIL
        RETURNING WS-RC
    MOVE WS-RC TO WS-SHOW
    DISPLAY "rm_dimension(9, 3) status = " FUNCTION TRIM(WS-SHOW)
    MOVE RMD-CODE TO WS-SHOW
    DISPLAY "detail code = " FUNCTION TRIM(WS-SHOW)
    INSPECT RMD-FIELD REPLACING ALL LOW-VALUE BY SPACE
    DISPLAY "bad argument = " FUNCTION TRIM(RMD-FIELD)
    STOP RUN.
```

The output of the program is:

<!-- expected output of cobol/examples/example.cob -->
```text
is_prime(17) = 1
poly_eval([1,2,3], 2, GF(5)) = 2
hamming_encode(3, 5) = 45
rm_dimension(1, 3) = 4
rm_dimension(9, 3) status = 257
detail code = 257
bad argument = r
```

## How to pass the arguments

- A C `uint32_t` is `BINARY-LONG UNSIGNED`. A C `int32_t` is `BINARY-LONG`.
- A C `uint64_t` and a C `size_t` are `BINARY-DOUBLE UNSIGNED`.
- A C `double` is `COMP-2` and a C `float` is `COMP-1`. No function of this library takes or gives one. Only `RM-ERROR-DETAIL` has two `COMP-2` fields.
- A scalar that the C function takes by value goes `BY VALUE`. A pointer goes `BY REFERENCE`. A list is a table with `OCCURS`, passed `BY REFERENCE`.
- The result of the C function is the status. Take it with `RETURNING`.
- Every function that has a `detail` argument takes `RM-ERROR-DETAIL` there.

Callbacks: no function of this library takes a C callback. So no `PROCEDURE-POINTER` is needed.

Not in this language: Fp::new, Fp::modulus, Fp::reduce, Fp::add, Fp::sub, Fp::neg, Fp::mul, Fp::pow, Fp::inv, Fp::div, Fp::order, Fp::primitive_root, ExtField::new, ExtField::add, ExtField::sub, ExtField::mul, ExtField::inv, ExtField::pow, ExtField::frobenius, ExtField::trace, ExtField::norm, ExtField::min_poly, ExtField::order

Reed-Solomon over GF(2^m) is not in COBOL yet: `gf2m_add`, `gf2m_mul`, `gf2m_pow`, `gf2m_inv`, `gf2m_fill_tables`, `gf2m_mul_tables`, `rs2m_generator`, `rs2m_encode`, `rs2m_syndromes`, `rs2m_decode`, `rs2m_encode_bytes`, `rs2m_syndromes_bytes`, `rs2m_decode_bytes`. The C library has these functions. A later task adds the COBOL functions. Until then, use the C library page.

The C library has no function for the field types. Every other function of the library can be called from COBOL.

## Functions

Each section gives the C name, the inputs and the result. The `out` arguments are where the answer is written. A list argument comes with its length. An `out_cap` argument is the size of the list for the answer, and `out_len` tells you how much of it was used.

### `is_prime`

**In plain words:** Tells you if a number is a prime. You need it before you make a field.

**Inputs:** `n`, a whole number from 0 to 4294967295.

**Result:** True when `n` is a prime, and false if not.

**It fails when:** It does not fail.

**Call:** `CALL STATIC "rm_finitefieldscodes_is_prime"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`n`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rs_generator`

**In plain words:** Gives the polynomial that all words of a Reed-Solomon code share.

**Inputs:** A field; `n`, the length, from 2 to 64; `k`, the number of message symbols, from 1 to `n` - 1; `alpha`, a number of order `n`; `out`, a list of `n - k + 1` places.

**Result:** The generator polynomial, written to `out`.

**It fails when:** `n` or `k` is outside its range, `alpha` is 0 or does not have order `n`, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_rs_generator"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-LONG UNSIGNED (`alpha`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rs_encode`

**In plain words:** Turns a message into a Reed-Solomon codeword. The check symbols come first, then the message.

**Inputs:** A field; `n`; `k`; `alpha`; `message`, `k` symbols below `p`; `out`, a list of `n` places.

**Result:** The codeword, written to `out`.

**It fails when:** The code is not valid, a symbol is not below `p`, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_rs_encode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-LONG UNSIGNED (`alpha`); BY REFERENCE BINARY-LONG UNSIGNED (`message`); BY VALUE BINARY-DOUBLE UNSIGNED (`message_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rs_syndromes`

**In plain words:** Computes the check values of a received word. They are all zero when the word has no damage.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n - k` places.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word has a wrong length or symbol, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_rs_syndromes"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-LONG UNSIGNED (`alpha`); BY REFERENCE BINARY-LONG UNSIGNED (`word`); BY VALUE BINARY-DOUBLE UNSIGNED (`word_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rs_decode`

**In plain words:** Repairs a received word that has up to `(n - k) / 2` wrong symbols.

**Inputs:** A field; `n`; `k`; `alpha`; `word`, `n` symbols below `p`; `out`, a list of `n` places.

**Result:** The number of repaired symbols. The repaired word is in `out`.

**It fails when:** The code is not valid, the word is not valid, `out` is too short, or there are too many wrong symbols (a decoding failure).

**Call:** `CALL STATIC "rm_finitefieldscodes_rs_decode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-LONG UNSIGNED (`alpha`); BY REFERENCE BINARY-LONG UNSIGNED (`word`); BY VALUE BINARY-DOUBLE UNSIGNED (`word_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_errors`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rs_decode_erasures`

**In plain words:** `rs_decode_erasures`: writes symbols and zeros the remaining capacity; `out_errors` counts corrected symbols.

**Call:** `CALL STATIC "rm_finitefieldscodes_rs_decode_erasures"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-LONG UNSIGNED (`alpha`); BY REFERENCE BINARY-LONG UNSIGNED (`word`); BY VALUE BINARY-DOUBLE UNSIGNED (`word_len`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`erasures`); BY VALUE BINARY-DOUBLE UNSIGNED (`erasures_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_errors`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `gf2m_add`

**In plain words:** Adds two symbols of the field GF(2^m).

**Inputs:** `m`, the size of the field; `polynomial`, the field polynomial; `a` and `b`, two symbols.

**Result:** The sum of `a` and `b` (a bitwise exclusive or), written to `out`.

**It fails when:** `m` or `polynomial` is not valid, or `a` or `b` is not a symbol of the field.

**Call:** `CALL STATIC "rm_finitefieldscodes_gf2m_add"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-SHORT UNSIGNED (`a`); BY VALUE BINARY-SHORT UNSIGNED (`b`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `gf2m_mul`

**In plain words:** Multiplies two symbols of the field GF(2^m).

**Inputs:** `m`, `polynomial`, `a` and `b` as for `gf2m_add`.

**Result:** The product of `a` and `b` modulo the field polynomial, written to `out`.

**It fails when:** `m` or `polynomial` is not valid, or `a` or `b` is not a symbol of the field.

**Call:** `CALL STATIC "rm_finitefieldscodes_gf2m_mul"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-SHORT UNSIGNED (`a`); BY VALUE BINARY-SHORT UNSIGNED (`b`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `gf2m_pow`

**In plain words:** Raises a symbol of GF(2^m) to a power.

**Inputs:** `m`, `polynomial` and `a` as for `gf2m_add`; `e`, a whole number from 0.

**Result:** `a` to the power `e`, written to `out`.

**It fails when:** `m` or `polynomial` is not valid, or `a` is not a symbol of the field.

**Call:** `CALL STATIC "rm_finitefieldscodes_gf2m_pow"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-SHORT UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`e`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `gf2m_inv`

**In plain words:** Gives the inverse of a symbol of GF(2^m).

**Inputs:** `m`, `polynomial` and `a` as for `gf2m_add`; `a` is not 0.

**Result:** The symbol that gives 1 when you multiply it by `a`, written to `out`.

**It fails when:** `a` is 0, or `m` or `polynomial` is not valid.

**Call:** `CALL STATIC "rm_finitefieldscodes_gf2m_inv"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-SHORT UNSIGNED (`a`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `gf2m_fill_tables`

**In plain words:** Fills the exponent table and the logarithm table of GF(2^m).

**Inputs:** `m` and `polynomial` as for `gf2m_add`; `exp` and `log`, two lists of 2^m places each.

**Result:** The two tables, written to `exp` and `log`.

**It fails when:** `m` or `polynomial` is not valid, or a table is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_gf2m_fill_tables"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY REFERENCE BINARY-SHORT UNSIGNED (`exp`); BY VALUE BINARY-DOUBLE UNSIGNED (`exp_cap`); BY REFERENCE BINARY-SHORT UNSIGNED (`log`); BY VALUE BINARY-DOUBLE UNSIGNED (`log_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `gf2m_mul_tables`

**In plain words:** Multiplies two symbols of GF(2^m) with the tables.

**Inputs:** `m` and `polynomial` as for `gf2m_add`; `exp` and `log`, the tables of `gf2m_fill_tables`; `a` and `b`, two symbols.

**Result:** The product of `a` and `b`, written to `out`. It is the same as the result of `gf2m_mul`.

**It fails when:** A table has the wrong length, or `m` or `polynomial` is not valid.

**Call:** `CALL STATIC "rm_finitefieldscodes_gf2m_mul_tables"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY REFERENCE BINARY-SHORT UNSIGNED (`exp`); BY VALUE BINARY-DOUBLE UNSIGNED (`exp_len`); BY REFERENCE BINARY-SHORT UNSIGNED (`log`); BY VALUE BINARY-DOUBLE UNSIGNED (`log_len`); BY VALUE BINARY-SHORT UNSIGNED (`a`); BY VALUE BINARY-SHORT UNSIGNED (`b`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `rs2m_generator`

**In plain words:** Gives the generator polynomial of a Reed-Solomon code over GF(2^m).

**Inputs:** `m` and `polynomial` as for `gf2m_add`; `parity`, the number of parity symbols; `first_root`, the first power of the root; `out`, a list.

**Result:** The coefficients, lowest power first, written to `out`; `out_len` is their number.

**It fails when:** A size is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_rs2m_generator"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-DOUBLE UNSIGNED (`parity`); BY VALUE BINARY-DOUBLE UNSIGNED (`first_root`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `rs2m_encode`

**In plain words:** Encodes a message with a Reed-Solomon code over GF(2^m).

**Inputs:** `m` and `polynomial` as for `gf2m_add`; `n`, the length; `k`, the message length; `first_root`; `message`; `scratch`, a work list of 2(n-k)+1 places.

**Result:** A word of `n` symbols with the parity symbols first, written to `out`.

**It fails when:** A size is not valid, a message symbol is not in the field, or `out` or `scratch` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_rs2m_encode"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-DOUBLE UNSIGNED (`first_root`); BY REFERENCE BINARY-SHORT UNSIGNED (`message`); BY VALUE BINARY-DOUBLE UNSIGNED (`message_len`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-SHORT UNSIGNED (`scratch`); BY VALUE BINARY-DOUBLE UNSIGNED (`scratch_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `rs2m_syndromes`

**In plain words:** Computes the syndromes of a word of a Reed-Solomon code over GF(2^m).

**Inputs:** `m`, `polynomial`, `n`, `k` and `first_root` as for `rs2m_encode`; `word`, a list of `n` symbols.

**Result:** The n-k syndromes, written to `out`. All are 0 when the word has no error.

**It fails when:** A size is not valid, a symbol is not in the field, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_rs2m_syndromes"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-DOUBLE UNSIGNED (`first_root`); BY REFERENCE BINARY-SHORT UNSIGNED (`word`); BY VALUE BINARY-DOUBLE UNSIGNED (`word_len`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `rs2m_decode`

**In plain words:** Corrects a word of a Reed-Solomon code over GF(2^m).

**Inputs:** `m`, `polynomial`, `n`, `k`, `first_root` and `word` as for `rs2m_syndromes`; `erasures`, the known bad positions; `scratch`, a work list of 8(n-k+1) places.

**Result:** The corrected word, written to `out`; `out_errors` is the number of corrected symbols.

**It fails when:** A size or an erasure is not valid, `scratch` or `out` is too short, or the word has too many errors (kind DecodingFailure).

**Call:** `CALL STATIC "rm_finitefieldscodes_rs2m_decode"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-DOUBLE UNSIGNED (`first_root`); BY REFERENCE BINARY-SHORT UNSIGNED (`word`); BY VALUE BINARY-DOUBLE UNSIGNED (`word_len`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`erasures`); BY VALUE BINARY-DOUBLE UNSIGNED (`erasures_len`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-SHORT UNSIGNED (`scratch`); BY VALUE BINARY-DOUBLE UNSIGNED (`scratch_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_errors`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `rs2m_encode_bytes`

**In plain words:** Encodes a byte message with a Reed-Solomon code over GF(2^8).

**Inputs:** As for `rs2m_encode`, with bytes in `message` and `out`; `m` is 8.

**Result:** A word of `n` bytes with the parity bytes first, written to `out`.

**It fails when:** `m` is not 8, a size is not valid, or `out` or `scratch` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_rs2m_encode_bytes"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-DOUBLE UNSIGNED (`first_root`); BY REFERENCE BINARY-CHAR UNSIGNED (`message`); BY VALUE BINARY-DOUBLE UNSIGNED (`message_len`); BY REFERENCE BINARY-CHAR UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-SHORT UNSIGNED (`scratch`); BY VALUE BINARY-DOUBLE UNSIGNED (`scratch_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `rs2m_syndromes_bytes`

**In plain words:** Computes the syndromes of a byte word over GF(2^8).

**Inputs:** As for `rs2m_syndromes`, with bytes in `word`; `m` is 8.

**Result:** The n-k syndromes, written to `out`.

**It fails when:** `m` is not 8, a size is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_rs2m_syndromes_bytes"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-DOUBLE UNSIGNED (`first_root`); BY REFERENCE BINARY-CHAR UNSIGNED (`word`); BY VALUE BINARY-DOUBLE UNSIGNED (`word_len`); BY REFERENCE BINARY-SHORT UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `rs2m_decode_bytes`

**In plain words:** Corrects a byte word of a Reed-Solomon code over GF(2^8).

**Inputs:** As for `rs2m_decode`, with bytes in `word` and `out`; `m` is 8.

**Result:** The corrected word, written to `out`; `out_errors` is the number of corrected symbols.

**It fails when:** `m` is not 8, a size or an erasure is not valid, or the word has too many errors (kind DecodingFailure).

**Call:** `CALL STATIC "rm_finitefieldscodes_rs2m_decode_bytes"`. Arguments in order: BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`polynomial`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY VALUE BINARY-DOUBLE UNSIGNED (`first_root`); BY REFERENCE BINARY-CHAR UNSIGNED (`word`); BY VALUE BINARY-DOUBLE UNSIGNED (`word_len`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`erasures`); BY VALUE BINARY-DOUBLE UNSIGNED (`erasures_len`); BY REFERENCE BINARY-CHAR UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-SHORT UNSIGNED (`scratch`); BY VALUE BINARY-DOUBLE UNSIGNED (`scratch_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_errors`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value. The test program `cobol/tests/gf2m.cob` replays `tests/data/rs_gf2m.tsv` through it.

### `squarefree_factorization`

**In plain words:** Splits a polynomial into parts that have no repeated factor. You need it as the first step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial; `out`, a list of factor entries.

**Result:** The number of entries written to `out`. Each entry holds a polynomial and a multiplicity.

**It fails when:** An input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_squarefree_factorization"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`f`); BY VALUE BINARY-DOUBLE UNSIGNED (`f_len`); BY REFERENCE group RmFinitefieldscodesFactor (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `distinct_degree_factorization`

**In plain words:** Groups the factors of a polynomial by their degree. You need it as the second step of factoring.

**Inputs:** A field; `f`, a non-zero polynomial without a repeated factor; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** `f` has a repeated factor, an input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_distinct_degree_factorization"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`f`); BY VALUE BINARY-DOUBLE UNSIGNED (`f_len`); BY REFERENCE group RmFinitefieldscodesFactor (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `equal_degree_factorization`

**In plain words:** Splits a polynomial whose factors all have the same degree into those factors. You need it as the last step of factoring.

**Inputs:** A field; `f`, a non-constant polynomial without a repeated factor; `d`, the degree of each factor, which divides the degree of `f`; `out`, a list of factor entries.

**Result:** The number of factors written to `out`.

**It fails when:** `f` is constant, `d` does not divide the degree of `f`, the factors do not all have degree `d`, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_equal_degree_factorization"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`f`); BY VALUE BINARY-DOUBLE UNSIGNED (`f_len`); BY VALUE BINARY-DOUBLE UNSIGNED (`d`); BY REFERENCE group RmFinitefieldscodesFactor (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `factor`

**In plain words:** Splits a polynomial into its irreducible parts, with the number of times each part occurs. It answers the question: what is this polynomial made of?

**Inputs:** A field; `f`, a non-zero polynomial of degree at most 64; `out`, a list of factor entries.

**Result:** The number of entries written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_factor"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`f`); BY VALUE BINARY-DOUBLE UNSIGNED (`f_len`); BY REFERENCE group RmFinitefieldscodesFactor (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `weight_distribution`

**In plain words:** Counts how many codewords have each number of non-zero symbols. It shows how good a code is.

**Inputs:** A field; `n`, from 1 to 64; `k`, from 1 to `n`; `generator`, `k` times `n` symbols below `p`; `out`, a list of `n + 1` places.

**Result:** The counts, written to `out`. Place `i` holds the number of codewords of weight `i`.

**It fails when:** An input is outside its range, there are too many codewords, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_weight_distribution"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`k`); BY REFERENCE BINARY-LONG UNSIGNED (`generator`); BY VALUE BINARY-DOUBLE UNSIGNED (`generator_len`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `krawtchouk`

**In plain words:** Computes a number that you need to move between a code and its dual code.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `j`, from 0 to `n`; `x`, from 0 to `n`.

**Result:** A whole number, which can be negative.

**It fails when:** An input is outside its range, or the result is too large.

**Call:** `CALL STATIC "rm_finitefieldscodes_krawtchouk"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`q`); BY VALUE BINARY-LONG UNSIGNED (`n`); BY VALUE BINARY-LONG UNSIGNED (`j`); BY VALUE BINARY-LONG UNSIGNED (`x`); BY REFERENCE group RmFinitefieldscodesI128 (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `macwilliams`

**In plain words:** Gives the weight counts of the dual code when you know the weight counts of the code.

**Inputs:** `q`, at least 2; `n`, from 0 to 64; `k`, the dimension; `a`, the counts of the code, `n + 1` places; `out`, a list of `n + 1` places.

**Result:** The counts of the dual code, written to `out`.

**It fails when:** An input is outside its range, `a` is not a valid count list, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_macwilliams"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`q`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY VALUE BINARY-LONG UNSIGNED (`k`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_degree`

**In plain words:** Tells you the highest power of `x` in a polynomial. The zero polynomial has no degree.

**Inputs:** `a`, a list of coefficients.

**Result:** The degree, or nothing for the zero polynomial.

**It fails when:** It does not fail.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_degree"`. Arguments in order: BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE BINARY-LONG (`found`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_scale`

**In plain words:** Multiplies each coefficient of a polynomial by one number.

**Inputs:** A field; `a`, a list of coefficients below `p`; `c`, a number below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_scale"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY VALUE BINARY-LONG UNSIGNED (`c`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_div_rem`

**In plain words:** Divides one polynomial by another and gives the quotient and the remainder. You need it for long division, as with whole numbers.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `quotient` and `remainder`, lists to hold the answers.

**Result:** The lengths of the quotient and of the remainder.

**It fails when:** `b` is the zero polynomial, an input is not valid, or an output list is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_div_rem"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`b`); BY VALUE BINARY-DOUBLE UNSIGNED (`b_len`); BY REFERENCE BINARY-LONG UNSIGNED (`q`); BY VALUE BINARY-DOUBLE UNSIGNED (`q_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`q_len`); BY REFERENCE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-DOUBLE UNSIGNED (`r_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`r_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_eval`

**In plain words:** Puts a number into a polynomial and gives the result. You need it to check if a number is a root.

**Inputs:** A field; `a`, a list of coefficients below `p`; `x`, a number below `p`.

**Result:** A number from 0 to `p` - 1.

**It fails when:** An input is not valid.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_eval"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY VALUE BINARY-LONG UNSIGNED (`x`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_mul_mod`

**In plain words:** Multiplies two polynomials and keeps only the remainder after division by a third one. The answer stays small.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_mul_mod"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`b`); BY VALUE BINARY-DOUBLE UNSIGNED (`b_len`); BY REFERENCE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-DOUBLE UNSIGNED (`m_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_pow_mod`

**In plain words:** Raises a polynomial to a large power and keeps only the remainder after division by another polynomial.

**Inputs:** A field; `a`, a list of coefficients below `p`; `e`, the power, from 0 to 2^64 - 1; `m`, the modulus polynomial, not zero; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** `m` is the zero polynomial, an input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_pow_mod"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY VALUE BINARY-DOUBLE UNSIGNED (`e`); BY REFERENCE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-DOUBLE UNSIGNED (`m_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `bch_generator`

**In plain words:** Gives the polynomial that all words of a BCH code share. You need it to build the code.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`, written as bits; `t`, the number of bit errors to repair.

**Result:** The generator polynomial, written as bits.

**It fails when:** `m` is outside 2 to 6, `prim` is not a primitive polynomial of degree `m`, or the generator degree is not below `n`.

**Call:** `CALL STATIC "rm_finitefieldscodes_bch_generator"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`prim`); BY VALUE BINARY-LONG UNSIGNED (`t`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `bch_dimension`

**In plain words:** Tells you how many message bits one word of a BCH code holds.

**Inputs:** `m`, from 2 to 6; `prim`, a primitive polynomial of degree `m`; `t`, the number of errors to repair.

**Result:** The number of message bits, `n` minus the degree of the generator.

**It fails when:** The code is not valid, as for the generator.

**Call:** `CALL STATIC "rm_finitefieldscodes_bch_dimension"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`prim`); BY VALUE BINARY-LONG UNSIGNED (`t`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `bch_encode`

**In plain words:** Turns a message into a BCH codeword that can survive a few wrong bits.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `message`, a number below `2^k`, where `k` is the dimension.

**Result:** A codeword of `n` bits.

**It fails when:** The code is not valid, or the message is too large.

**Call:** `CALL STATIC "rm_finitefieldscodes_bch_encode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`prim`); BY VALUE BINARY-LONG UNSIGNED (`t`); BY VALUE BINARY-DOUBLE UNSIGNED (`message`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `bch_syndromes`

**In plain words:** Computes the check values of a received word. They are all zero when the word is a codeword.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`; `out`, a list for `2t` values.

**Result:** The values, written to `out`.

**It fails when:** The code is not valid, the word is too large, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_bch_syndromes"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`prim`); BY VALUE BINARY-LONG UNSIGNED (`t`); BY VALUE BINARY-DOUBLE UNSIGNED (`word`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `qr_generators`

**In plain words:** Both generators of the binary quadratic-residue code of length n (bit masks).

**Call:** `CALL STATIC "rm_finitefieldscodes_qr_generators"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`n`); BY REFERENCE group RmFinitefieldscodesQrGenerators (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `cyclic_encode`

**In plain words:** Systematic encoding with a cyclic generator bit mask; out is a codeword bit mask (dimensionless).

**Call:** `CALL STATIC "rm_finitefieldscodes_cyclic_encode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`n`); BY VALUE BINARY-DOUBLE UNSIGNED (`g`); BY VALUE BINARY-DOUBLE UNSIGNED (`message`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `bch_decode`

**In plain words:** Repairs a received word that has up to `t` wrong bits, and gives back the message.

**Inputs:** `m`, from 2 to 6; `prim`; `t`; `word`, a number below `2^n`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** The code is not valid, the word is too large, or there are more than `t` wrong bits.

**Call:** `CALL STATIC "rm_finitefieldscodes_bch_decode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-LONG UNSIGNED (`prim`); BY VALUE BINARY-LONG UNSIGNED (`t`); BY VALUE BINARY-DOUBLE UNSIGNED (`word`); BY REFERENCE group RmFinitefieldscodesBinaryDecoded (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `sphere_volume`

**In plain words:** Counts the words that differ from a given word in at most `r` places.

**Inputs:** `q`, at least 2; `n`, a length from 0; `r`, from 0 to `n`.

**Result:** A whole number.

**It fails when:** `q` is below 2, `r` is above `n`, or the result is too large for a 128-bit number.

**Call:** `CALL STATIC "rm_finitefieldscodes_sphere_volume"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`q`); BY VALUE BINARY-LONG UNSIGNED (`n`); BY VALUE BINARY-LONG UNSIGNED (`r`); BY REFERENCE group RmFinitefieldscodesU128 (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `plotkin_bound`

**In plain words:** Tells you the most codewords of a binary code when the distance is large.

**Inputs:** `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the bound does not hold for these values.

**Call:** `CALL STATIC "rm_finitefieldscodes_plotkin_bound"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`n`); BY VALUE BINARY-LONG UNSIGNED (`d`); BY REFERENCE group RmFinitefieldscodesU128 (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `griesmer_length`

**In plain words:** Tells you the shortest length that a code with `k` message symbols and distance `d` can have.

**Inputs:** `q`, at least 2; `k`, at least 1; `d`, at least 1.

**Result:** The least length.

**It fails when:** An input is outside its range, or the result is too large.

**Call:** `CALL STATIC "rm_finitefieldscodes_griesmer_length"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`q`); BY VALUE BINARY-LONG UNSIGNED (`k`); BY VALUE BINARY-DOUBLE UNSIGNED (`d`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `hamming_encode`

**In plain words:** Turns a short message into a longer word with check bits. It lets the receiver find and repair one wrong bit.

**Inputs:** `r`, the number of check bits, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r - 1` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Call:** `CALL STATIC "rm_finitefieldscodes_hamming_encode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-DOUBLE UNSIGNED (`message`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `hamming_syndrome`

**In plain words:** Computes a check number for a received word. A zero means no error was found. Any other number is the place of the wrong bit.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** A number from 0 to `2^r - 1`.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Call:** `CALL STATIC "rm_finitefieldscodes_hamming_syndrome"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-DOUBLE UNSIGNED (`word`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `hamming_decode`

**In plain words:** Repairs a received word that has at most one wrong bit, and gives back the message.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r - 1` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, or `word` has too many bits.

**Call:** `CALL STATIC "rm_finitefieldscodes_hamming_decode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-DOUBLE UNSIGNED (`word`); BY REFERENCE group RmFinitefieldscodesBinaryDecoded (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `extended_hamming_encode`

**In plain words:** Like the Hamming encoder, but it adds one more check bit. The receiver can then also see that two bits are wrong.

**Inputs:** `r`, from 2 to 6; `message`, a number with `2^r - r - 1` bits.

**Result:** A codeword of `2^r` bits.

**It fails when:** `r` is outside 2 to 6, or `message` has too many bits.

**Call:** `CALL STATIC "rm_finitefieldscodes_extended_hamming_encode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-DOUBLE UNSIGNED (`message`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `extended_hamming_decode`

**In plain words:** Repairs one wrong bit and reports when two bits are wrong, which it cannot repair.

**Inputs:** `r`, from 2 to 6; `word`, a number with `2^r` bits.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` is outside 2 to 6, `word` has too many bits, or two bits are wrong (a decoding failure).

**Call:** `CALL STATIC "rm_finitefieldscodes_extended_hamming_decode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-DOUBLE UNSIGNED (`word`); BY REFERENCE group RmFinitefieldscodesBinaryDecoded (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `is_irreducible`

**In plain words:** Tells you if a polynomial can be split into smaller polynomials. You need it to check a modulus for an extension field.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree from 1 to 64.

**Result:** True or false.

**It fails when:** The degree of `f` is below 1, or a coefficient is not below `p`.

**Call:** `CALL STATIC "rm_finitefieldscodes_is_irreducible"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`f`); BY VALUE BINARY-DOUBLE UNSIGNED (`f_len`); BY REFERENCE BINARY-LONG (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `order_of_x`

**In plain words:** Tells you how many times you must multiply `x` by itself, modulo a polynomial, to get 1.

**Inputs:** A field; `f`, a polynomial with a non-zero constant coefficient.

**Result:** A whole number.

**It fails when:** An input is not valid, or `x` has no order modulo `f`.

**Call:** `CALL STATIC "rm_finitefieldscodes_order_of_x"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`f`); BY VALUE BINARY-DOUBLE UNSIGNED (`f_len`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `is_primitive`

**In plain words:** Tells you if a polynomial is irreducible and if its root makes every non-zero element. You need it for the longest codes.

**Inputs:** A field; `f`, a list of coefficients below `p`, with degree `m` from 1 to 64.

**Result:** True or false.

**It fails when:** An input is not valid.

**Call:** `CALL STATIC "rm_finitefieldscodes_is_primitive"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`f`); BY VALUE BINARY-DOUBLE UNSIGNED (`f_len`); BY REFERENCE BINARY-LONG (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `first_irreducible`

**In plain words:** Finds the first irreducible polynomial of a given degree. You need it when you want some modulus and you do not mind which.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_first_irreducible"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `first_primitive`

**In plain words:** Finds the first primitive polynomial of a given degree.

**Inputs:** A field; `m`, the degree, from 1 to 64; `out`, a list of at least `m` + 1 places.

**Result:** The length of the polynomial, written to `out`.

**It fails when:** `m` is outside 1 to 64, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_first_primitive"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `count_irreducible`

**In plain words:** Number of monic irreducibles of degree m, as low and high 64-bit halves.

**Call:** `CALL STATIC "rm_finitefieldscodes_count_irreducible"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY REFERENCE group RmFinitefieldscodesU128 (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `count_primitive`

**In plain words:** Number of monic primitive polynomials of degree m.

**Call:** `CALL STATIC "rm_finitefieldscodes_count_primitive"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`m`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rm_dimension`

**In plain words:** Tells you how many message bits one word of a Reed-Muller code holds.

**Inputs:** `r`, from 0 to `m`; `m`, from 1 to 6.

**Result:** The number of message bits.

**It fails when:** `m` is outside 1 to 6, or `r` is above `m`.

**Call:** `CALL STATIC "rm_finitefieldscodes_rm_dimension"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-LONG UNSIGNED (`m`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rm_generator`

**In plain words:** Gives the rows that make up the code. Any sum of rows is a codeword.

**Inputs:** `r`; `m`; `rows`, a list of places for the rows.

**Result:** The number of rows, written to `rows`. Each row is a number of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or `rows` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_rm_generator"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-LONG UNSIGNED (`m`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`rows`); BY VALUE BINARY-DOUBLE UNSIGNED (`rows_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`rows_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rm_encode`

**In plain words:** Turns a message into a Reed-Muller codeword.

**Inputs:** `r`; `m`; `message`, a number below `2^k`.

**Result:** A codeword of `2^m` bits.

**It fails when:** `r` or `m` is outside its range, or the message is too large.

**Call:** `CALL STATIC "rm_finitefieldscodes_rm_encode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-DOUBLE UNSIGNED (`message`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rm_decode`

**In plain words:** Repairs a received word that has some wrong bits, and gives back the message.

**Inputs:** `r`; `m`; `word`, a number below `2^(2^m)`.

**Result:** The message, the repaired codeword and the number of repaired bits.

**It fails when:** `r` or `m` is outside its range, the word is too large, or there are too many wrong bits (a decoding failure).

**Call:** `CALL STATIC "rm_finitefieldscodes_rm_decode"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`r`); BY VALUE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-DOUBLE UNSIGNED (`word`); BY REFERENCE group RmFinitefieldscodesBinaryDecoded (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rm1_decode_ml`

**In plain words:** First-order Reed-Muller maximum-likelihood decoding of a word bit mask.

**Call:** `CALL STATIC "rm_finitefieldscodes_rm1_decode_ml"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`m`); BY VALUE BINARY-DOUBLE UNSIGNED (`word`); BY REFERENCE group RmFinitefieldscodesBinaryDecoded (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `rm1_decode_soft`

**In plain words:** First-order soft decoding; soft contains 2^m signed integer samples, positive for bit zero.

**Call:** `CALL STATIC "rm_finitefieldscodes_rm1_decode_soft"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`m`); BY REFERENCE BINARY-LONG (`soft`); BY VALUE BINARY-DOUBLE UNSIGNED (`soft_len`); BY REFERENCE group RmFinitefieldscodesBinaryDecoded (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_add`

**In plain words:** Adds two polynomials.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_add"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`b`); BY VALUE BINARY-DOUBLE UNSIGNED (`b_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_sub`

**In plain words:** Subtracts one polynomial from another.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_sub"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`b`); BY VALUE BINARY-DOUBLE UNSIGNED (`b_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_mul`

**In plain words:** Multiplies two polynomials.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, the answer has a degree above 64, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_mul"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`b`); BY VALUE BINARY-DOUBLE UNSIGNED (`b_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_rem`

**In plain words:** Gives the remainder when you divide one polynomial by another.

**Inputs:** A field; `a`, the polynomial to divide; `b`, the divisor, not zero; `out`, a list to hold the answer.

**Result:** The length of the remainder, written to `out`.

**It fails when:** `b` is the zero polynomial, an input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_rem"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`b`); BY VALUE BINARY-DOUBLE UNSIGNED (`b_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_gcd`

**In plain words:** Finds the largest polynomial that divides two polynomials. You need it to find out if two polynomials share a factor.

**Inputs:** A field; `a` and `b`, lists of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer (a monic polynomial), written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_gcd"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`b`); BY VALUE BINARY-DOUBLE UNSIGNED (`b_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_monic`

**In plain words:** Scales a polynomial so that its highest coefficient is 1. You need it to compare polynomials in a standard form.

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_monic"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `poly_derivative`

**In plain words:** Gives the slope polynomial of a polynomial, that is, its formal derivative. You need it to find repeated factors.

**Inputs:** A field; `a`, a list of coefficients below `p`; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out`.

**It fails when:** An input is not valid, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_poly_derivative"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `singleton_bound`

**In plain words:** Tells you the most codewords that a code of a given length and distance can have, by a simple rule.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords, `q^(n - d + 1)`.

**It fails when:** An input is outside its range, or the result is too large.

**Call:** `CALL STATIC "rm_finitefieldscodes_singleton_bound"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`q`); BY VALUE BINARY-LONG UNSIGNED (`n`); BY VALUE BINARY-LONG UNSIGNED (`d`); BY REFERENCE group RmFinitefieldscodesU128 (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `hamming_bound`

**In plain words:** Tells you the most codewords that a code can have if the spheres around the codewords must not overlap.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** The largest number of codewords.

**It fails when:** An input is outside its range, or the result is too large.

**Call:** `CALL STATIC "rm_finitefieldscodes_hamming_bound"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`q`); BY VALUE BINARY-LONG UNSIGNED (`n`); BY VALUE BINARY-LONG UNSIGNED (`d`); BY REFERENCE group RmFinitefieldscodesU128 (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `gilbert_varshamov_bound`

**In plain words:** Tells you how many codewords a code can surely have. A code of this size always exists.

**Inputs:** `q`, at least 2; `n`, at least 1; `d`, from 1 to `n`.

**Result:** A whole number.

**It fails when:** An input is outside its range, or the result is too large.

**Call:** `CALL STATIC "rm_finitefieldscodes_gilbert_varshamov_bound"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`q`); BY VALUE BINARY-LONG UNSIGNED (`n`); BY VALUE BINARY-LONG UNSIGNED (`d`); BY REFERENCE group RmFinitefieldscodesU128 (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `ntt_root`

**In plain words:** Finds a number that you can use as the root for a transform of a given length.

**Inputs:** A field; `n`, the transform length.

**Result:** A number below `p` whose order is `n`, written to `out`.

**It fails when:** `n` is zero, is not a power of two, or does not divide `p - 1`.

**Call:** `CALL STATIC "rm_finitefieldscodes_ntt_root"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY VALUE BINARY-DOUBLE UNSIGNED (`n`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `ntt`

**In plain words:** Turns a list of numbers into its transform, in place.

**Inputs:** A field; `data`, a list of `n` values below `p`; `root`, a primitive `n`-th root of unity; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out_len`. The transform is in `out`.

**It fails when:** The length is not a power of two or does not divide `p - 1`, a value is not below `p`, `root` does not have order `n`, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_ntt"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`data`); BY VALUE BINARY-DOUBLE UNSIGNED (`data_len`); BY VALUE BINARY-LONG UNSIGNED (`root`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `intt`

**In plain words:** Undoes the forward transform and gives back the original list.

**Inputs:** A field; `data`, a list of `n` values below `p`; `root`, the same root as for the forward transform; `out`, a list to hold the answer.

**Result:** The length of the answer, written to `out_len`. The inverse transform is in `out`.

**It fails when:** The length is not a power of two or does not divide `p - 1`, a value is not below `p`, `root` does not have order `n`, or `out` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_intt"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`data`); BY VALUE BINARY-DOUBLE UNSIGNED (`data_len`); BY VALUE BINARY-LONG UNSIGNED (`root`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `convolve_mod`

**In plain words:** Multiplies two polynomials exactly, mod a prime. The coefficients of the product are the linear convolution of the two lists.

**Inputs:** A field; `a` and `b`, non-empty lists of values below `p`; `out` and `scratch`, lists with room for `n` values, where `n` is the power of two at or above `len(a) + len(b) - 1`.

**Result:** The length `len(a) + len(b) - 1`, written to `out_len`. The product is at the start of `out`.

**It fails when:** An input is empty or has a value not below `p`, `n` does not divide `p - 1`, or `out` or `scratch` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_convolve_mod"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`b`); BY VALUE BINARY-DOUBLE UNSIGNED (`b_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-LONG UNSIGNED (`scratch`); BY VALUE BINARY-DOUBLE UNSIGNED (`scratch_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `convolve_cyclic_mod`

**In plain words:** Multiplies two lists of the same length, where the powers that pass the end wrap round to the start.

**Inputs:** A field; `a` and `b`, lists of the same length, a power of two that divides `p - 1`, with values below `p`; `out` and `scratch`, lists with room for that length.

**Result:** The common length, written to `out_len`. The wrapped product is in `out`.

**It fails when:** The lengths differ, the length is not a power of two or does not divide `p - 1`, a value is not below `p`, or `out` or `scratch` is too short.

**Call:** `CALL STATIC "rm_finitefieldscodes_convolve_cyclic_mod"`. Arguments in order: BY VALUE BINARY-LONG UNSIGNED (`field`); BY REFERENCE BINARY-LONG UNSIGNED (`a`); BY VALUE BINARY-DOUBLE UNSIGNED (`a_len`); BY REFERENCE BINARY-LONG UNSIGNED (`b`); BY VALUE BINARY-DOUBLE UNSIGNED (`b_len`); BY REFERENCE BINARY-LONG UNSIGNED (`out`); BY VALUE BINARY-DOUBLE UNSIGNED (`out_cap`); BY REFERENCE BINARY-LONG UNSIGNED (`scratch`); BY VALUE BINARY-DOUBLE UNSIGNED (`scratch_cap`); BY REFERENCE BINARY-DOUBLE UNSIGNED (`out_len`); BY REFERENCE group RmFinitefieldscodesErrorDetail (`detail`). The status is the `RETURNING` value.

### `error_kind`

**In plain words:** Return the low-byte error kind.

**Call:** `CALL STATIC "rm_finitefieldscodes_error_kind"`. Arguments in order: BY VALUE BINARY-LONG (`code`). The status is the `RETURNING` value.

### `error_kind_name`

**In plain words:** Return a static null-terminated error kind name.

**Call:** `CALL STATIC "rm_finitefieldscodes_error_kind_name"`. Arguments in order: BY VALUE BINARY-LONG (`code`). The `RETURNING` value is the result.

### `version`

**In plain words:** Return the static null-terminated library version.

**Call:** `CALL STATIC "rm_finitefieldscodes_version"`. Arguments in order: none. The `RETURNING` value is the result.


## Errors

Every function that can fail returns a status. 0 is OK. Any other status is an error. The call does not stop your program: you read the status and decide.

The low byte of the status is the kind of the error:

| Kind | Meaning |
|---|---|
| 0 | The call worked. |
| 1 | An input is not allowed. |
| 2 | The list for the answer is too short. |
| 3 | The number has no inverse. |
| 4 | The question has no answer. |
| 5 | The answer does not fit. |
| 6 | The word has too many errors to repair. |
| 7 | A required pointer is null. |
| 8 | An internal fault. |
| 9 | An error of an unknown kind. |

After an error, `RM-ERROR-DETAIL` tells you more. `RMD-CODE` is the status. `RMD-FIELD` is the name of the bad argument and `RMD-REASON` is a short text. The text ends with null bytes, so replace them with spaces before you show it. The function `rm_finitefieldscodes_error_kind` gives the kind of a status. The function `rm_finitefieldscodes_error_kind_name` gives its name.

## Number types

All arguments and results are whole numbers. A result that can be larger than 64 bits comes as two 64-bit halves (`RM-U128`, `RM-I128`): low half first.

## Release notes

The COBOL binding has no release yet. It calls the C library of this repository, so the notes of the library are below, newest first. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md).

- **Unreleased:** the COBOL binding is new. It calls every function of the C library.
- **0.1.1 (2026-12-08):** a small fix release of the Rust crate.
- **0.1.0 (2026-12-08):** the first release of the library. It has exact finite-field and coding-theory functions that use whole numbers only.

## Help

The source of the COBOL binding is in the folder [cobol](https://github.com/ricemath/ricemath-finite-fields-codes/tree/main/cobol).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
