# Excel add-in

## Status

The Office.js custom-function add-in is private. Nothing is published to AppSource
or npm. The XLL chain follows this Office.js chain; this document covers Office.js.
The checked Node example and tests do not require Excel.

## Functions

The namespace is `FFCODES`: enter `=FFCODES.IS_PRIME(97)` in a cell.
All numeric cells use double precision only; there is no f32 interface. The Rust
core computes exact integers. Integers outside the JavaScript safe range
(-9007199254740991 through 9007199254740991) are returned as decimal text, not
rounded numbers. Supply large unsigned 64-bit inputs as digit text, for example
`"18446744073709551615"`. Numeric inputs must already be exact safe integers;
Excel can round long numeric literals before the add-in receives them, so use
text cells for long integers. This preserves the exact-integer API.

Arguments appear below in Excel order. Counts, degrees, weights and masks are
dimensionless integers unless bits or symbols are specified. `u32` means
0..4294967295; `u64` means 0..18446744073709551615. A prime `field` must be prime
(the largest allowed prime is 4294967291). Ranges flatten row by row; polynomial
coefficients start with the constant coefficient. Trailing zeros are allowed.
For factorization, the polynomial must be nonzero; individual coefficients may be zero.
An `out`, `rows`, `q` or `r` capacity range supplies its number of cells, not a
write destination; its entries must be u32. The function returns a spill array,
so leave the cells beside or below the formula empty.

| Excel name | Arguments with units and ranges | Rust function |
| --- | --- | --- |
| `FFCODES.IS_PRIME` | `n`: Integer, 0 through 4294967295; 0 and 1 are not primes. | `field::is_prime` |
| `FFCODES.DEGREE` | `a`: Coefficient range, lowest degree first, integers 0 through 4294967295; trailing zeros allowed. | `poly::degree` |
| `FFCODES.ADD` | `field`: Prime modulus, integer 2 through 4294967295.; `a`: Coefficient range, integers 0 through field-1, lowest degree first, degree at most 64.; `b`: Coefficient range, integers 0 through field-1, lowest degree first, degree at most 64.; `out`: Output capacity range of u32 integers; needs room for the trimmed sum. | `poly::add` |
| `FFCODES.SUB` | `field`: Prime modulus, integer 2 through 4294967295.; `a`: Coefficient range, integers 0 through field-1, lowest degree first, degree at most 64.; `b`: Coefficient range, integers 0 through field-1, lowest degree first, degree at most 64.; `out`: Output capacity range of u32 integers; needs room for the trimmed difference. | `poly::sub` |
| `FFCODES.SCALE` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `c`: Scalar integer 0..4294967295.; `out`: Capacity range, u32 entries, room for trimmed result. | `poly::scale` |
| `FFCODES.MUL` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `b`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `out`: Capacity range, u32 entries, room for trimmed result. | `poly::mul` |
| `FFCODES.REM` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `b`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `out`: Capacity range, u32 entries, room for trimmed result. | `poly::rem` |
| `FFCODES.MONIC` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `out`: Capacity range, u32 entries, room for trimmed result. | `poly::monic` |
| `FFCODES.GCD` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `b`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `out`: Capacity range, u32 entries, room for trimmed result. | `poly::gcd` |
| `FFCODES.DERIVATIVE` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `out`: Capacity range, u32 entries, room for trimmed result. | `poly::derivative` |
| `FFCODES.MUL_MOD` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `b`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `m`: Modulus coefficients, nonzero, degree <=64, integers 0..field-1.; `out`: Capacity range, u32 entries, room for trimmed result. | `poly::mul_mod` |
| `FFCODES.POW_MOD` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `e`: Exponent 0..18446744073709551615; digit text above 2^53-1.; `m`: Modulus coefficients, nonzero, degree <=64, integers 0..field-1.; `out`: Capacity range, u32 entries, room for trimmed result. | `poly::pow_mod` |
| `FFCODES.EVAL` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `x`: Field element, integer 0..4294967295. | `poly::eval` |
| `FFCODES.DIV_REM` | `field`: Prime modulus, integer 2..4294967295.; `a`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `b`: Coefficients, degree <=64, integers 0..field-1, lowest first.; `q`: Quotient capacity range, u32 entries.; `r`: Remainder capacity range, u32 entries. | `poly::div_rem` |
| `FFCODES.BCH_GENERATOR` | `m`: Extension degree, integer 2..6; n=2^m-1 bits.; `prim`: Primitive polynomial mask, degree m, leading bit included.; `t`: Correctable bit count, integer >=1, generator degree <n. | `bch::bch_generator` |
| `FFCODES.BCH_DIMENSION` | `m`: Extension degree, integer 2..6; n=2^m-1 bits.; `prim`: Primitive polynomial mask, degree m, leading bit included.; `t`: Correctable bit count, integer >=1, generator degree <n. | `bch::bch_dimension` |
| `FFCODES.BCH_ENCODE` | `m`: Extension degree, integer 2..6; n=2^m-1 bits.; `prim`: Primitive polynomial mask, degree m, leading bit included.; `t`: Correctable bit count, integer >=1, generator degree <n.; `message`: Message bits, 0..2^k-1; digit text above 2^53-1. | `bch::bch_encode` |
| `FFCODES.BCH_SYNDROMES` | `m`: Extension degree, integer 2..6; n=2^m-1 bits.; `prim`: Primitive polynomial mask, degree m, leading bit included.; `t`: Correctable bit count, integer >=1, generator degree <n.; `word`: Word bits, 0..2^n-1; digit text above 2^53-1.; `out`: Capacity range, u32 entries, room for trimmed result. | `bch::bch_syndromes` |
| `FFCODES.BCH_DECODE` | `m`: Extension degree, integer 2..6; n=2^m-1 bits.; `prim`: Primitive polynomial mask, degree m, leading bit included.; `t`: Correctable bit count, integer >=1, generator degree <n.; `word`: Word bits, 0..2^n-1; digit text above 2^53-1. | `bch_decode::bch_decode` |
| `FFCODES.QR_GENERATORS` | `n`: Prime length 7..63, congruent to 1 or 7 modulo 8. | `bch::qr_generators` |
| `FFCODES.CYCLIC_ENCODE` | `n`: Code length in bits, integer 2..63.; `g`: Generator mask dividing x^n+1, degree 1..n-1; digit text allowed.; `message`: Message bits, 0..2^k-1; digit text above 2^53-1. | `bch::cyclic_encode` |
| `FFCODES.SPHERE_VOLUME` | `q`: Alphabet size, integer 2..4294967295.; `n`: Length in symbols, integer 0..4294967295.; `r`: Radius in symbols, integer 0..n. | `bounds::sphere_volume` |
| `FFCODES.SINGLETON_BOUND` | `q`: Alphabet size, integer 2..4294967295.; `n`: Code length in symbols, integer 1..4294967295.; `d`: Minimum distance in symbols, integer 1..n. | `bounds::singleton_bound` |
| `FFCODES.HAMMING_BOUND` | `q`: Alphabet size, integer 2..4294967295.; `n`: Code length in symbols, integer 1..4294967295.; `d`: Minimum distance in symbols, integer 1..n. | `bounds::hamming_bound` |
| `FFCODES.GILBERT_VARSHAMOV_BOUND` | `q`: Alphabet size, integer 2..4294967295.; `n`: Code length in symbols, integer 1..4294967295.; `d`: Minimum distance in symbols, integer 1..n. | `bounds::gilbert_varshamov_bound` |
| `FFCODES.PLOTKIN_BOUND` | `n`: Code length in symbols, integer 1..4294967295.; `d`: Minimum distance in symbols, integer 1..n. | `bounds::plotkin_bound` |
| `FFCODES.GRIESMER_LENGTH` | `q`: Alphabet size, integer 2..4294967295.; `k`: Dimension, integer 1..4294967295.; `d`: Distance, integer 1..18446744073709551615; digit text allowed. | `bounds::griesmer_length` |
| `FFCODES.HAMMING_ENCODE` | `r`: Parity bit count, integer 2..6; n=2^r-1, k=n-r.; `message`: Message bits, 0..2^k-1; digit text above 2^53-1. | `hamming::hamming_encode` |
| `FFCODES.HAMMING_SYNDROME` | `r`: Parity bit count, integer 2..6; n=2^r-1, k=n-r.; `word`: Word bits, 0..2^n-1; digit text above 2^53-1. | `hamming::hamming_syndrome` |
| `FFCODES.HAMMING_DECODE` | `r`: Parity bit count, integer 2..6; n=2^r-1, k=n-r.; `word`: Word bits, 0..2^n-1; digit text above 2^53-1. | `hamming::hamming_decode` |
| `FFCODES.EXTENDED_HAMMING_ENCODE` | `r`: Parity bit count, integer 2..6; n=2^r-1, k=n-r.; `message`: Message bits, 0..2^k-1; digit text above 2^53-1. | `hamming::extended_hamming_encode` |
| `FFCODES.EXTENDED_HAMMING_DECODE` | `r`: Redundancy bits, integer 2..6.; `word`: Word bits, u64; digit text above 2^53-1, below 2^(2^r). | `hamming::extended_hamming_decode` |
| `FFCODES.IS_IRREDUCIBLE` | `field`: Prime modulus, integer 2..4294967295.; `f`: Coefficients, lowest first, degree 1..64, integers 0..field-1. | `irreducible::is_irreducible` |
| `FFCODES.ORDER_OF_X` | `field`: Prime modulus, integer 2..4294967295.; `f`: Coefficients, lowest first, degree 1..64, integers 0..field-1. | `irreducible::order_of_x` |
| `FFCODES.IS_PRIMITIVE` | `field`: Prime modulus, integer 2..4294967295.; `f`: Coefficients, lowest first, degree 1..64, integers 0..field-1. | `irreducible::is_primitive` |
| `FFCODES.FIRST_IRREDUCIBLE` | `field`: Prime modulus, integer 2..4294967295.; `m`: Degree, integer 1..64.; `out`: Capacity range of u32 entries; room for the result. | `irreducible::first_irreducible` |
| `FFCODES.COUNT_IRREDUCIBLE` | `field`: Prime modulus, integer 2..4294967295.; `m`: Degree, integer 1..64. | `irreducible::count_irreducible` |
| `FFCODES.FIRST_PRIMITIVE` | `field`: Prime modulus, integer 2..4294967295.; `m`: Degree, integer 1..64.; `out`: Capacity range of u32 entries; room for the result. | `irreducible::first_primitive` |
| `FFCODES.COUNT_PRIMITIVE` | `field`: Prime modulus, integer 2..4294967295.; `m`: Degree, integer 1..64. | `irreducible::count_primitive` |
| `FFCODES.RM_DIMENSION` | `r`: Order, integer 0..m.; `m`: Variable count, integer 1..6; length 2^m bits. | `reed_muller::rm_dimension` |
| `FFCODES.RM_GENERATOR` | `r`: Order, integer 0..m.; `m`: Variable count, integer 1..6; length 2^m bits.; `rows`: Capacity range of u32 entries, at least k rows. | `reed_muller::rm_generator` |
| `FFCODES.RM_ENCODE` | `r`: Order, integer 0..m.; `m`: Variable count, integer 1..6; length 2^m bits.; `message`: Message bits, below 2^k; digit text above 2^53-1. | `reed_muller::rm_encode` |
| `FFCODES.RM_DECODE` | `r`: Order, integer 0..m.; `m`: Variable count, integer 1..6; length 2^m bits.; `word`: Word bits, below 2^(2^m); digit text above 2^53-1. | `reed_muller::rm_decode` |
| `FFCODES.RM1_DECODE_ML` | `m`: Variable count, integer 1..6; length 2^m bits.; `word`: Word bits, below 2^(2^m); digit text above 2^53-1. | `reed_muller::rm1_decode_ml` |
| `FFCODES.RM1_DECODE_SOFT` | `m`: Variable count, integer 1..6; length 2^m bits.; `soft`: Exactly 2^m signed integer samples, magnitude <=2^20; positive favors bit 0. | `reed_muller::rm1_decode_soft` |
| `FFCODES.RS_GENERATOR` | `field`: Prime modulus, integer 2..4294967295.; `n`: Length in symbols, integer 2..64, divides field-1.; `k`: Dimension in symbols, integer 1..n-1.; `alpha`: Field element, u32, multiplicative order exactly n.; `out`: Capacity range of u32 entries; room for the result. | `reed_solomon::rs_generator` |
| `FFCODES.RS_ENCODE` | `field`: Prime modulus, integer 2..4294967295.; `n`: Length in symbols, integer 2..64, divides field-1.; `k`: Dimension in symbols, integer 1..n-1.; `alpha`: Field element, u32, multiplicative order exactly n.; `message`: Exactly k symbols, integers 0..field-1.; `out`: Capacity range of u32 entries; room for the result. | `reed_solomon::rs_encode` |
| `FFCODES.RS_SYNDROMES` | `field`: Prime modulus, integer 2..4294967295.; `n`: Length in symbols, integer 2..64, divides field-1.; `k`: Dimension in symbols, integer 1..n-1.; `alpha`: Field element, u32, multiplicative order exactly n.; `word`: Exactly n symbols, integers 0..field-1.; `out`: Capacity range of u32 entries; room for the result. | `reed_solomon::rs_syndromes` |
| `FFCODES.RS_DECODE` | `field`: Prime modulus, integer 2..4294967295.; `n`: Length in symbols, integer 2..64, divides field-1.; `k`: Dimension in symbols, integer 1..n-1.; `alpha`: Field element, u32, multiplicative order exactly n.; `word`: Exactly n symbols, integers 0..field-1.; `out`: Capacity range of u32 entries; room for the result. | `rs_decode::rs_decode` |
| `FFCODES.RS_DECODE_ERASURES` | `field`: Prime modulus, integer 2..4294967295.; `n`: Length in symbols, integer 2..64, divides field-1.; `k`: Dimension in symbols, integer 1..n-1.; `alpha`: Field element, u32, multiplicative order exactly n.; `word`: Exactly n symbols, integers 0..field-1.; `erasures`: Distinct erased symbol positions, integers 0..n-1; 2*errors+erasures <= n-k.; `out`: Capacity range of u32 entries; room for the result. | `rs_decode::rs_decode_erasures` |
| `FFCODES.SQUAREFREE_FACTORIZATION` | `field`: Prime modulus, integer 2..4294967295.; `f`: Nonzero coefficients, lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f.; `out`: Capacity range of u32 entries; room for the result. | `sqfree::squarefree_factorization` |
| `FFCODES.DISTINCT_DEGREE_FACTORIZATION` | `field`: Prime modulus, integer 2..4294967295.; `f`: Nonzero coefficients, lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f.; `out`: Capacity range of u32 entries; room for the result. | `sqfree::distinct_degree_factorization` |
| `FFCODES.EQUAL_DEGREE_FACTORIZATION` | `field`: Prime modulus, integer 2..4294967295.; `f`: Nonzero coefficients, lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f.; `d`: Common irreducible degree, integer 1..degree(f), dividing degree(f).; `out`: Capacity range of u32 entries; room for the result. | `factor::equal_degree_factorization` |
| `FFCODES.FACTOR` | `field`: Prime modulus, integer 2..4294967295.; `f`: Nonzero coefficients, lowest first, degree <=64, integers 0..field-1; distinct/equal degree require square-free f.; `out`: Capacity range of u32 entries; room for the result. | `factor::factor` |
| `FFCODES.WEIGHT_DISTRIBUTION` | `field`: Prime modulus, integer 2..4294967295.; `n`: Length in symbols, integer 1..64.; `k`: Dimension, integer 1..n; field^k <= 2^24.; `generator`: Exactly k*n symbols, row by row, integers 0..field-1.; `out`: Capacity range of u32 entries; room for the result. | `weights::weight_distribution` |
| `FFCODES.KRAWTCHOUK` | `q`: Alphabet size, integer 2..4294967295.; `n`: Length in symbols, integer 0..64.; `j`: Polynomial degree, integer 0..n.; `x`: Weight, integer 0..n. | `weights::krawtchouk` |
| `FFCODES.MACWILLIAMS` | `q`: Alphabet size, integer 2..4294967295.; `n`: Length in symbols, integer 0..64.; `k`: Code dimension, u32; distribution sums to q^k.; `a`: Exactly n+1 u64 counts, weight 0 first; digit text above 2^53-1.; `out`: Capacity range of u32 entries; room for the result. | `weights::macwilliams` |

Polynomial and symbol-list results spill as columns. `DEGREE` returns one row
`degree, found`; the zero polynomial has degree 0 and found FALSE. Binary decoders
return one row `codeword, message, errors`. `DIV_REM` returns one row containing
quotient and remainder as JSON strings. `QR_GENERATORS` returns one row of masks.
RS decoders return one row `errors, codeword` with the codeword as JSON text.
Factorization returns rows `multiplicity, len, coefficients` with coefficients as JSON
text; distinct-degree factorization uses the degree in the multiplicity column.
Generator masks and binary words use bit i for coordinate i. Extended Hamming
adds one overall parity bit to the ordinary Hamming length.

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

## How it works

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

## Build and sideload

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

## Lint and tests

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

## Example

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
