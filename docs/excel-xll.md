# Excel XLL

The main page for Excel, with a section for every function, is [Excel](excel.md). This page keeps the install and technical text of the XLL.

## Status

64-bit Excel for Windows only. The XLL is not signed and not published.
It calls the Rust core through the C static library. There is no 32-bit Excel,
Mac, or Excel web XLL build.

## Which route

Use the [Office.js add-in](excel.md) on web, Mac and Windows where custom
functions are supported. The XLL runs in Windows desktop Excel without a web
server and provides the native route for faster calculation on large sheets;
no performance benchmark is claimed here. Both register the same names
`FFCODES.<ID>`, so load only one route in a workbook.

The interfaces differ for wide integers. The current XLL transports each 64-bit
integer as the raw bits of a double, not as a decimal number or decimal text.
A normal cell containing `11` is therefore not the binary message integer 11.
Use Office.js for ordinary worksheet entry of wide integer values. Do not copy
its wide-integer formulas into the XLL without adapting the bit representation.

## Functions

The table lists all 49 registered UDFs in Excel argument order. All units are
counts, bits, symbols, or dimensionless integers; there are no physical units.
The C names have the common prefix `rm_finitefieldscodes_`. See the
[C API](c-api.md) for its output buffers and error-detail argument, which are
managed by the XLL rather than passed as worksheet arguments.

`u32` means an exact numeric integer from 0 through 4294967295. `field` is a
prime modulus in that range, at least 2. `W` means an unsigned 64-bit integer
transported as raw double bits, with the full range 0 through 18446744073709551615.
It is not a numeric conversion. Polynomial ranges contain u32 coefficients below
`field`, constant coefficient first, degree at most 64, trailing zeros allowed.
Ranges flatten row by row and have at most 512 numeric cells. No input range is
an output buffer. Returned arrays spill across a single row, so leave room.

For BCH, `m` is 2..6, `prim` is a primitive degree-m polynomial mask including its
leading bit, `n = 2^m - 1` bits, and `t` is a positive correction radius in bits
whose generator degree is below n. A message has k bits and a received word n
bits. For Hamming, `r` is 2..6, n is `2^r - 1` bits (one more for extended),
and k is `2^r - r - 1` bits. For Reed-Muller RM(r,m), `0 <= r <= m <= 6`,
n is `2^m` bits and k is the returned dimension; first-order decoders use
`1 <= m <= 6`. For RS, lengths are symbols, `1 <= k <= n <= 64`, n divides
`field - 1`, and alpha has multiplicative order n. Erasure positions are
zero-based symbol indexes, unique and below n; correction obeys `2e + v <= n-k`.

| Excel name | Arguments with units and ranges | C function |
| --- | --- | --- |
| `FFCODES.IS_PRIME` | `n`: u32, dimensionless. | `rm_finitefieldscodes_is_prime` |
| `FFCODES.BCH_GENERATOR` | `m`: extension degree; `prim`: u32 polynomial mask; `t`: correctable bits (BCH ranges above). | `rm_finitefieldscodes_bch_generator` |
| `FFCODES.BCH_DIMENSION` | `m`: extension degree; `prim`: u32 polynomial mask; `t`: correctable bits (BCH ranges above). | `rm_finitefieldscodes_bch_dimension` |
| `FFCODES.BCH_ENCODE` | `m,prim,t`: BCH parameters; `message`: W, k message bits. | `rm_finitefieldscodes_bch_encode` |
| `FFCODES.BCH_SYNDROMES` | `m,prim,t`: BCH parameters; `word`: W, n received bits. | `rm_finitefieldscodes_bch_syndromes` |
| `FFCODES.QR_GENERATORS` | `n`: prime bit length 7..63, congruent to 1 or 7 modulo 8. | `rm_finitefieldscodes_qr_generators` |
| `FFCODES.CYCLIC_ENCODE` | `n`: bit length 2..63; `g`: W generator mask dividing x^n+1, degree 1..n-1; `message`: W, n-degree(g) bits. | `rm_finitefieldscodes_cyclic_encode` |
| `FFCODES.BCH_DECODE` | `m,prim,t`: BCH parameters; `word`: W, n received bits. | `rm_finitefieldscodes_bch_decode` |
| `FFCODES.SPHERE_VOLUME` | `q`: u32 alphabet size >=2; `n`: u32 symbol count (zero allowed); `r`: radius in symbols, 0..n. | `rm_finitefieldscodes_sphere_volume` |
| `FFCODES.SINGLETON_BOUND` | `q`: u32 alphabet size >=2; `n`: positive u32 symbol count; `d`: minimum distance in symbols, 1..n. | `rm_finitefieldscodes_singleton_bound` |
| `FFCODES.HAMMING_BOUND` | `q`: u32 alphabet size >=2; `n`: positive u32 symbol count; `d`: minimum distance in symbols, 1..n. | `rm_finitefieldscodes_hamming_bound` |
| `FFCODES.GILBERT_VARSHAMOV_BOUND` | `q`: u32 alphabet size >=2; `n`: positive u32 symbol count; `d`: minimum distance in symbols, 1..n. | `rm_finitefieldscodes_gilbert_varshamov_bound` |
| `FFCODES.PLOTKIN_BOUND` | `n`: positive u32 bit count; `d`: minimum bit distance, 1..n; binary alphabet. | `rm_finitefieldscodes_plotkin_bound` |
| `FFCODES.GRIESMER_LENGTH` | `q`: u32 alphabet size >=2; `k`: positive u32 dimension; `d`: positive W minimum distance in symbols. | `rm_finitefieldscodes_griesmer_length` |
| `FFCODES.HAMMING_ENCODE` | `r`: Hamming parity-bit count; `message`: W, k message bits. | `rm_finitefieldscodes_hamming_encode` |
| `FFCODES.EXTENDED_HAMMING_ENCODE` | `r`: Hamming parity-bit count; `message`: W, k message bits. | `rm_finitefieldscodes_extended_hamming_encode` |
| `FFCODES.HAMMING_SYNDROME` | `r`: Hamming parity-bit count; `word`: W, received bits. | `rm_finitefieldscodes_hamming_syndrome` |
| `FFCODES.HAMMING_DECODE` | `r`: Hamming parity-bit count; `word`: W, received bits. | `rm_finitefieldscodes_hamming_decode` |
| `FFCODES.EXTENDED_HAMMING_DECODE` | `r`: Hamming parity-bit count; `word`: W, received bits. | `rm_finitefieldscodes_extended_hamming_decode` |
| `FFCODES.RM1_DECODE_ML` | `m`: first-order length exponent; `word`: W, 2^m received bits. | `rm_finitefieldscodes_rm1_decode_ml` |
| `FFCODES.IS_IRREDUCIBLE` | `field`: prime modulus; `f`: coefficient range, degree 1..64; order requires irreducible f with nonzero constant. | `rm_finitefieldscodes_is_irreducible` |
| `FFCODES.IS_PRIMITIVE` | `field`: prime modulus; `f`: coefficient range, degree 1..64; order requires irreducible f with nonzero constant. | `rm_finitefieldscodes_is_primitive` |
| `FFCODES.ORDER_OF_X` | `field`: prime modulus; `f`: coefficient range, degree 1..64; order requires irreducible f with nonzero constant. | `rm_finitefieldscodes_order_of_x` |
| `FFCODES.FIRST_IRREDUCIBLE` | `field`: prime modulus; `m`: polynomial degree, 1..64. | `rm_finitefieldscodes_first_irreducible` |
| `FFCODES.FIRST_PRIMITIVE` | `field`: prime modulus; `m`: polynomial degree, 1..64. | `rm_finitefieldscodes_first_primitive` |
| `FFCODES.COUNT_IRREDUCIBLE` | `field`: prime modulus; `m`: polynomial degree, 1..64. | `rm_finitefieldscodes_count_irreducible` |
| `FFCODES.COUNT_PRIMITIVE` | `field`: prime modulus; `m`: polynomial degree, 1..64. | `rm_finitefieldscodes_count_primitive` |
| `FFCODES.RM_DIMENSION` | `r,m`: Reed-Muller order and length exponent (dimensionless). | `rm_finitefieldscodes_rm_dimension` |
| `FFCODES.RM_GENERATOR` | `r,m`: Reed-Muller order and length exponent (dimensionless). | `rm_finitefieldscodes_rm_generator` |
| `FFCODES.RM_ENCODE` | `r,m`: Reed-Muller parameters; `message`: W, k message bits. | `rm_finitefieldscodes_rm_encode` |
| `FFCODES.RM_DECODE` | `r,m`: Reed-Muller parameters; `word`: W, 2^m received bits. | `rm_finitefieldscodes_rm_decode` |
| `FFCODES.RM1_DECODE_SOFT` | `m`: first-order length exponent; `soft`: 2^m signed i32 samples (-2147483648..2147483647), positive favors zero. | `rm_finitefieldscodes_rm1_decode_soft` |
| `FFCODES.RS_GENERATOR` | `field,n,k,alpha`: RS parameters (modulus, symbol length, symbol dimension, field element). | `rm_finitefieldscodes_rs_generator` |
| `FFCODES.RS_ENCODE` | `field,n,k,alpha`: RS parameters; `message`: k symbols, coefficient range. | `rm_finitefieldscodes_rs_encode` |
| `FFCODES.RS_SYNDROMES` | `field,n,k,alpha`: RS parameters; `word`: n symbols, coefficient range. | `rm_finitefieldscodes_rs_syndromes` |
| `FFCODES.RS_DECODE` | `field,n,k,alpha`: RS parameters; `word`: n symbols, coefficient range. | `rm_finitefieldscodes_rs_decode` |
| `FFCODES.RS_DECODE_ERASURES` | `field,n,k,alpha`: RS parameters; `word`: n symbols; `erasures`: range of zero-based symbol indexes. | `rm_finitefieldscodes_rs_decode_erasures` |
| `FFCODES.SQUAREFREE_FACTORIZATION` | `field`: prime modulus; `f`: nonzero coefficient range. | `rm_finitefieldscodes_squarefree_factorization` |
| `FFCODES.DISTINCT_DEGREE_FACTORIZATION` | `field`: prime modulus; `f`: nonzero coefficient range. | `rm_finitefieldscodes_distinct_degree_factorization` |
| `FFCODES.FACTOR` | `field`: prime modulus; `f`: nonzero coefficient range. | `rm_finitefieldscodes_factor` |
| `FFCODES.EQUAL_DEGREE_FACTORIZATION` | `field`: prime modulus; `f`: monic square-free product of degree-d irreducibles; `d`: positive degree dividing degree(f). | `rm_finitefieldscodes_equal_degree_factorization` |
| `FFCODES.WEIGHT_DISTRIBUTION` | `field`: prime modulus; `n`: symbol length 1..64; `k`: dimension 0..n, field^k <=2^24; `generator`: k*n coefficients, row-major. | `rm_finitefieldscodes_weight_distribution` |
| `FFCODES.KRAWTCHOUK` | `q`: u32 alphabet size >=2; `n`: u32 symbol length; `j,x`: u32 weights 0..n. | `rm_finitefieldscodes_krawtchouk` |
| `FFCODES.MACWILLIAMS` | `q`: u32 alphabet size >=2; `n`: symbol length <=64; `k`: u32 code dimension <=n; `a`: n+1 W weight counts. | `rm_finitefieldscodes_macwilliams` |
| `FFCODES.NTT` | `field`: prime modulus; `root`: primitive root of unity of order n; `data`: n values below the modulus, n a power of two that divides field-1 (n up to 512). | `rm_finitefieldscodes_ntt` |
| `FFCODES.INTT` | `field`: prime modulus; `root`: the root of the forward transform; `data`: n values below the modulus, n a power of two that divides field-1 (n up to 512). | `rm_finitefieldscodes_intt` |
| `FFCODES.CONVOLVE_MOD` | `field`: prime modulus; `a`, `b`: non-empty ranges of values below the modulus; the next power of two at or above len(a)+len(b)-1 divides field-1 and is at most 512. | `rm_finitefieldscodes_convolve_mod` |
| `FFCODES.NTT_ROOT` | `field`: prime modulus; `n`: transform length, a power of two that divides field-1. | `rm_finitefieldscodes_ntt_root` |
| `FFCODES.CONVOLVE_CYCLIC_MOD` | `field`: prime modulus; `a`, `b`: ranges of the same length n, a power of two that divides field-1 (n up to 512), values below the modulus. | `rm_finitefieldscodes_convolve_cyclic_mod` |
| `FFCODES.GF2M_ADD` | `m`: field degree 2..16; `poly`: field polynomial as bits; `a,b`: symbols below 2^16. | `rm_finitefieldscodes_gf2m_add` |
| `FFCODES.GF2M_MUL` | `m,poly`: field; `a,b`: symbols below 2^16. | `rm_finitefieldscodes_gf2m_mul` |
| `FFCODES.GF2M_POW` | `m,poly`: field; `a`: symbol; `e`: W, the exponent. | `rm_finitefieldscodes_gf2m_pow` |
| `FFCODES.GF2M_INV` | `m,poly`: field; `a`: non-zero symbol. | `rm_finitefieldscodes_gf2m_inv` |
| `FFCODES.GF2M_FILL_TABLES` | `m`: field degree 2..8 (the result has 2^m exponent cells, then 2^m logarithm cells); `poly`: field polynomial. | `rm_finitefieldscodes_gf2m_fill_tables` |
| `FFCODES.GF2M_MUL_TABLES` | `m,poly`: field; `exp`, `log`: the two halves of the result of GF2M_FILL_TABLES; `a,b`: symbols. | `rm_finitefieldscodes_gf2m_mul_tables` |
| `FFCODES.RS2M_GENERATOR` | `m,poly`: field; `parity`: n-k; `first_root`: exponent of the first root. | `rm_finitefieldscodes_rs2m_generator` |
| `FFCODES.RS2M_ENCODE` | `m,poly`: field; `n,k`: code length and dimension in symbols; `first_root`; `message`: k symbols. The result is n symbols, parity first. | `rm_finitefieldscodes_rs2m_encode` |
| `FFCODES.RS2M_SYNDROMES` | `m,poly,n,k,first_root`: code; `word`: n symbols. The result is n-k symbols. | `rm_finitefieldscodes_rs2m_syndromes` |
| `FFCODES.RS2M_DECODE` | `m,poly,n,k,first_root`: code; `word`: n symbols; `erasures`: zero-based positions, a blank cell is ignored. The result is the count of corrected symbols, then n symbols. | `rm_finitefieldscodes_rs2m_decode` |
| `FFCODES.RS2M_ENCODE_BYTES` | As RS2M_ENCODE with m = 8; `message`: k bytes (cells below 256). | `rm_finitefieldscodes_rs2m_encode_bytes` |
| `FFCODES.RS2M_SYNDROMES_BYTES` | As RS2M_SYNDROMES with m = 8; `word`: n bytes. | `rm_finitefieldscodes_rs2m_syndromes_bytes` |
| `FFCODES.RS2M_DECODE_BYTES` | As RS2M_DECODE with m = 8; `word`: n bytes. The result is the count of corrected symbols, then n bytes. | `rm_finitefieldscodes_rs2m_decode_bytes` |

Primality, irreducibility and primitivity tests return numeric 0 or 1.
Dimensions and syndromes with u32 outputs return ordinary numbers. All u64
outputs (masks, orders and counts) use W slots. Unsigned 128-bit results
(bounds and COUNT_IRREDUCIBLE) return `[hi, lo]`, each a W slot; KRAWTCHOUK
uses the same order with a signed high half represented by its raw bits.
There is no decimal formatting or text parser for these slots in this XLL.

Binary decoders return `[codeword W, message W, corrected-bit count]`.
QR_GENERATORS returns `[g1 W, g2 W]`. Polynomial constructors return their
written coefficients; RM_GENERATOR returns its written W generator rows.
BCH_SYNDROMES returns 2t symbols. RS_ENCODE returns n symbols; RS_SYNDROMES
returns n-k symbols. RS decoders return n corrected symbols followed by the
corrected-symbol count. Factor functions concatenate entries of
`[multiplicity, degree, 65 coefficients]`; DISTINCT_DEGREE_FACTORIZATION uses
the factor degree in the multiplicity slot. Weight transforms return n+1 W
counts. Results needing more than 512 cells fail with `#VALUE!`.

The numerical enum values at the boundary are: C success 0; invalid_input 1,
buffer_too_small 2, no_inverse 3, no_value 4, overflow 5, decoding_failure 6,
null_pointer 7, panic 8, unknown_error 9 (kind is the low eight bits).
Excel error values are `xlerrValue = 15` and `xlerrNum = 36`; XLOPER12 tags
used here are number 1, string 2, boolean 4, error 16, multi 64 and integer
2048, with DLL-free flag 16384. No enum argument selects a code family;
the UDF name selects it.

For GF(2^m), `m` is 2..16 and `poly` is a primitive field polynomial including its
leading bit (for example 285 for m = 8). A result of 1 to 512 cells is a row;
the codes need n of 512 or less. The functions with a 64-bit argument or result
use raw double bits, as above. All 13 `gf2m_*` and `rs2m_*` functions of the C
library are here; none of them takes a callback.

## Errors

`#NUM!` represents invalid input or no value for the requested parameters.
Malformed numeric arguments, nonintegral u32 inputs and nonnumeric range cells
also yield `#NUM!`. `#VALUE!` represents the other C failures, including
insufficient output capacity, no inverse, overflow and decoding failure.
These functions return Excel error cells; the XLL does not attach C diagnostic
text to them. The core checks exact integers and reports overflow.

## Build

Run from the repository root with cargo, Python 3, mingw-w64
(`x86_64-w64-mingw32-gcc`), the Rust `x86_64-pc-windows-gnu` target and Wine
installed. The full project check is:

```sh
nice -n 10 tools/gate.sh
```

The gate uses `cargo --offline --locked -j 2`, builds the C static library with
`cargo build --release --target x86_64-pc-windows-gnu -p ricemath-finite-fields-codes-capi`,
links `excel-xll/src/xll.c`, then builds `excel-xll/tests/harness.c` against
the same library. Its output is
`target/xll/ricemath_finitefieldscodes.xll`; the console host is
`target/xll/harness.exe`. The native link libraries come from
`cargo rustc --crate-type staticlib -- --print native-static-libs`.
Missing optional tools or targets produce `SKIPPED` messages; a gate run that
skips the XLL is not evidence of an XLL harness pass. A complete gate ends in
`GATE GREEN`. There is no signing step or certificate placeholder in the build.

## Install and unblock

Owner steps (on Windows, with 64-bit desktop Excel):

1. Copy `ricemath_finitefieldscodes.xll` to a trusted folder that you control.
2. The add-in is never signed (owner decision D55). For a downloaded file,
   right-click the copied XLL, choose **Properties**, tick **Unblock** on the
   General tab if present, then choose **Apply** and **OK** before adding it.
3. In Excel, choose **File > Options > Add-ins**. In **Manage**, select
   **Excel Add-ins**, choose **Go**, then **Browse**. Select the XLL and enable
   its checkbox. Disable the Office.js route before loading the XLL.
4. Windows SmartScreen or Excel may warn about an unsigned add-in. Confirm the
   file's origin and follow the owner's local policy; Unblock does not sign it
   or bypass an organization's add-in restrictions. There is no certificate to
   install for this project.
5. Try `=FFCODES.IS_PRIME(97)`. To unload, clear the add-in checkbox; close
   workbooks using its functions before replacing the file.

## The declarations

`excel-xll/src/xll_abi.h` contains our own interoperability declarations written
from the public Excel C API reference, as recorded in [provenance](../PROVENANCE.md).
There is no Microsoft SDK file in the tree or fetched by the build. The
reference supplied layout and calling facts, not copied SDK implementation.
These project declarations use the repository's `MIT OR Apache-2.0` licence;
this does not relicense Microsoft's reference or an SDK.

Compile-time size checks pin eight-byte pointers, two-byte XCHAR, 32-byte
XLOPER12 and its xltype offset of 24 bytes. They reserve the union's 24 bytes,
including unused reference variants. These checks protect this 64-bit layout;
they do not provide compatibility with 32-bit Excel.

## Lint and tests

The gate's XLL gcc flags are `-std=c11 -O2 -Wall -Wextra -Wpedantic -Werror
-Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes
-Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference
-Wdouble-promotion -Wvla -fanalyzer`, with includes `capi/include` and
`excel-xll/src`. It runs clang-tidy with `excel-xll/.clang-tidy` and the
Windows target headers, and cppcheck with `--platform=win64
--enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr
--std=c11`. Exceptions use only `// NOLINT(<check>): <reason>` or
`// cppcheck-suppress <id> ; <reason>` at the applicable line.

The harness checks registrations, input errors, range coercion and fixture
replay. Its `docs.c` check calls exported UDFs, requires exactly one table row
per registered Excel id, checks the install text, and compares the example
block line by line. The first difference prints its line number, expected
line and found line. It also rejects a missing document, marker or text fence.
The gate builds one translation unit, so `harness.c` includes `docs.c` with a
`bugprone-suspicious-include` exception that is counted in the lint baseline.

The gate writes native fixture results with the wasm crate's `fixture_results`
example, then runs this command from the repository root:

```sh
WINEPREFIX="$PWD/target/xll/wine" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml=" wine target/xll/harness.exe target/xll/ricemath_finitefieldscodes.xll target/xll/fixture_results.tsv tests/fixtures
```

The isolated Wine prefix is `target/xll/wine`. DLL overrides disable the
`mscoree` and `mshtml` loaders. This is a console-host check without Excel;
installation and workbook behavior still require the owner's Windows Excel.

## Example

The harness prints three scalar UDF results from the prime-field, BCH and
Reed-Muller modules, then an invalid-input `#NUM!` case. Numbers use 12
significant digits (`%.12g`), with trailing zeros omitted. These examples use
ordinary u32 inputs and outputs, so no W slot conversion is needed.

<!-- expected output of the XLL harness example -->
```text
=FFCODES.IS_PRIME(97) | 1
=FFCODES.BCH_DIMENSION(4,19,1) | 11
=FFCODES.RM_DIMENSION(1,3) | 4
=FFCODES.IS_PRIME(-1) | #NUM!
```
