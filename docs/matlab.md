# MATLAB and Octave functions

## Status

The `ricemath.finitefieldscodes` functions and the local Octave package
`ricemath-finitefieldscodes` are not published. One MEX gateway calls the exact integer C
library. The wrappers provide shapes and diagnostics without duplicating its mathematics.
Version: 0.1.0. Licence: MIT OR Apache-2.0.

## Build with Octave

From the repository root, with Rust, Python 3, Octave >= 8.0.0 and `mkoctfile`, run the
Linux commands used by `tools/gate.sh`:

```sh
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-finite-fields-codes-capi
mkdir -p target/matlab
CFLAGS="-std=c99 -Wall -Wextra -Werror" mkoctfile --mex -Icapi/include -Imatlab/src -Imatlab/generated matlab/src/mex_core.c target/release/libricemath_finite_fields_codes_capi.a -ldl -lpthread -lm -o target/matlab/ricemath_finitefieldscodes_mex.mex
```

Then in Octave, from the same directory:

```octave
addpath('matlab/src', 'matlab/generated', 'target/matlab');
eval(fileread('matlab/examples/example.m'));
addpath('matlab/pkg');
archive = build_pkg(tempname(), which('ricemath_finitefieldscodes_mex'));
pkg('install', '-local', archive);
pkg('load', 'ricemath-finitefieldscodes');
ricemath.finitefieldscodes.is_prime(17)
```

`build_pkg(out_dir, mex_file)` requires an output directory outside the checkout. It stages
`matlab/src`, the generated `+ricemath` namespace, the supplied MEX, `DESCRIPTION`, both licences
and an `INDEX` from `tools/matlab/gen_mex.py --list`. It removes staging on return or failure
and leaves `ricemath-finitefieldscodes-<version>.tar.gz`. Python 3 is needed to build the archive,
not to install or use it. The prebuilt MEX targets the build's Octave ABI and platform; rebuild
for another platform. Use `pkg unload ricemath-finitefieldscodes` and
`pkg uninstall -local ricemath-finitefieldscodes` to remove an installation.

## Build with MATLAB

The MATLAB build is an owner step (D54). The gate has no MATLAB licence and does not run
MATLAB or `checkcode`. Build the C static library above, then run this Linux command in MATLAB:

```octave
mex('-R2018a', '-Icapi/include', '-Imatlab/src', '-Imatlab/generated', ...
    'matlab/src/mex_core.c', 'target/release/libricemath_finite_fields_codes_capi.a', ...
    '-ldl', '-lpthread', '-lm', '-outdir', 'target/matlab', ...
    '-output', 'ricemath_finitefieldscodes_mex');
addpath('matlab/src', 'matlab/generated', 'target/matlab');
```

System link options differ outside Linux. Before distribution, the owner runs `checkcode`
on the wrapper and example files in MATLAB. The package builder and `%!test` runner use Octave.

## API

Prefix every call below with `ricemath.finitefieldscodes.`. Arguments are dimensionless real
integers. `field` is a prime modulus, not a handle. The [C API](c-api.md) and [core specs](../spec/)
define ranges and validation. Polynomial coefficients are lowest degree first.
The wrappers infer slice lengths, allocate outputs and trim results: callers pass no output
buffer, capacity, pointer or diagnostic argument.

Scalar-only operations broadcast compatible arrays, including singleton dimensions. Slice
operations require scalars for other parameters and row or column vectors for slices; outputs
are columns, including empty columns. Complex, sparse, fractional, nonfinite and out-of-range
inputs raise `ricemath:finitefieldscodes:invalid_input`. Numeric and logical inputs are accepted;
ordinary inputs convert to `double`, so supply exactly representable integers. Use `uint64`
for full-width words and exponents. Nonnegative `int64` slice inputs also preserve their bits
through `uint64`.

`result = function(...)` raises native errors with identifier
`ricemath:finitefieldscodes:<kind_name>`. `[result, err] = function(...)` returns `err = []` on
success. On a C error it returns `result = []` and a diagnostic struct. Wrapper and MEX argument
validation still raises in either form. Diagnostic fields are `status` (int32), `kind_name`,
`field`, `reason`, `set` (uint32) and `message`. Presence bits in `set` control optional
`expected`, `found`, `index` (uint64), `expected_value`, `found_value` (double). The last two slots
are reserved and unset by this exact integer library. Native kind identifiers are `invalid_input`,
`buffer_too_small`, `no_inverse`, `no_value`, `overflow`, `decoding_failure`, `null_pointer`,
`panic` and `unknown_error`; see the C API for status encoding. No last-error state is stored.

The table covers every name from `--list`. C helpers `error_kind` and `error_kind_name` supply
diagnostic information through `err`; they have no separate MATLAB wrappers. Structs retain
C field names. A Factor is a struct column with `multiplicity` (uint32), `len` (uint64) and
`coeffs` (trimmed uint32 column). Distinct-degree factoring uses `multiplicity` as a degree label.

| C export | MATLAB call (prefix above) | Arguments | Result / fields |
|---|---|---|---|
| `rm_finitefieldscodes_bch_decode` | `bch_decode(m, prim, t, word)` | `m, prim, t, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_bch_dimension` | `bch_dimension(m, prim, t)` | `m, prim, t` | uint32 array |
| `rm_finitefieldscodes_bch_encode` | `bch_encode(m, prim, t, message)` | `m, prim, t, message` | uint64 array |
| `rm_finitefieldscodes_bch_generator` | `bch_generator(m, prim, t)` | `m, prim, t` | uint64 array |
| `rm_finitefieldscodes_bch_syndromes` | `bch_syndromes(m, prim, t, word)` | `m, prim, t, word` | uint32 column |
| `rm_finitefieldscodes_count_irreducible` | `count_irreducible(field, m)` | `field, m` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_count_primitive` | `count_primitive(field, m)` | `field, m` | uint64 array |
| `rm_finitefieldscodes_cyclic_encode` | `cyclic_encode(n, g, message)` | `n, g, message` | uint64 array |
| `rm_finitefieldscodes_distinct_degree_factorization` | `distinct_degree_factorization(field, f)` | `field, f` | Factor column |
| `rm_finitefieldscodes_equal_degree_factorization` | `equal_degree_factorization(field, f, d)` | `field, f, d` | Factor column |
| `rm_finitefieldscodes_extended_hamming_decode` | `extended_hamming_decode(r, word)` | `r, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_extended_hamming_encode` | `extended_hamming_encode(r, message)` | `r, message` | uint64 array |
| `rm_finitefieldscodes_factor` | `factor(field, f)` | `field, f` | Factor column |
| `rm_finitefieldscodes_first_irreducible` | `first_irreducible(field, m)` | `field, m` | uint32 column |
| `rm_finitefieldscodes_first_primitive` | `first_primitive(field, m)` | `field, m` | uint32 column |
| `rm_finitefieldscodes_gilbert_varshamov_bound` | `gilbert_varshamov_bound(q, n, d)` | `q, n, d` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_griesmer_length` | `griesmer_length(q, k, d)` | `q, k, d` | uint64 array |
| `rm_finitefieldscodes_hamming_bound` | `hamming_bound(q, n, d)` | `q, n, d` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_hamming_decode` | `hamming_decode(r, word)` | `r, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_hamming_encode` | `hamming_encode(r, message)` | `r, message` | uint64 array |
| `rm_finitefieldscodes_hamming_syndrome` | `hamming_syndrome(r, word)` | `r, word` | uint32 array |
| `rm_finitefieldscodes_is_irreducible` | `is_irreducible(field, f)` | `field, f` | int32 array |
| `rm_finitefieldscodes_is_prime` | `is_prime(n)` | `n` | uint32 array |
| `rm_finitefieldscodes_is_primitive` | `is_primitive(field, f)` | `field, f` | int32 array |
| `rm_finitefieldscodes_krawtchouk` | `krawtchouk(q, n, j, x)` | `q, n, j, x` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_macwilliams` | `macwilliams(q, n, k, a)` | `q, n, k, a` | uint64 column |
| `rm_finitefieldscodes_order_of_x` | `order_of_x(field, f)` | `field, f` | uint64 array |
| `rm_finitefieldscodes_plotkin_bound` | `plotkin_bound(n, d)` | `n, d` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_poly_add` | `poly_add(field, a, b)` | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_poly_degree` | `poly_degree(a)` | `a` | struct: `out`, `found` |
| `rm_finitefieldscodes_poly_derivative` | `poly_derivative(field, a)` | `field, a` | uint32 column |
| `rm_finitefieldscodes_poly_div_rem` | `poly_div_rem(field, a, b)` | `field, a, b` | struct: `q`, `r` |
| `rm_finitefieldscodes_poly_eval` | `poly_eval(field, a, x)` | `field, a, x` | uint32 array |
| `rm_finitefieldscodes_poly_gcd` | `poly_gcd(field, a, b)` | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_poly_monic` | `poly_monic(field, a)` | `field, a` | uint32 column |
| `rm_finitefieldscodes_poly_mul` | `poly_mul(field, a, b)` | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_poly_mul_mod` | `poly_mul_mod(field, a, b, m)` | `field, a, b, m` | uint32 column |
| `rm_finitefieldscodes_poly_pow_mod` | `poly_pow_mod(field, a, e, m)` | `field, a, e, m` | uint32 column |
| `rm_finitefieldscodes_poly_rem` | `poly_rem(field, a, b)` | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_poly_scale` | `poly_scale(field, a, c)` | `field, a, c` | uint32 column |
| `rm_finitefieldscodes_poly_sub` | `poly_sub(field, a, b)` | `field, a, b` | uint32 column |
| `rm_finitefieldscodes_qr_generators` | `qr_generators(n)` | `n` | struct: `g1`, `g2` |
| `rm_finitefieldscodes_rm1_decode_ml` | `rm1_decode_ml(m, word)` | `m, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_rm1_decode_soft` | `rm1_decode_soft(m, soft)` | `m, soft` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_rm_decode` | `rm_decode(r, m, word)` | `r, m, word` | struct: `codeword`, `message`, `errors` |
| `rm_finitefieldscodes_rm_dimension` | `rm_dimension(r, m)` | `r, m` | uint32 array |
| `rm_finitefieldscodes_rm_encode` | `rm_encode(r, m, message)` | `r, m, message` | uint64 array |
| `rm_finitefieldscodes_rm_generator` | `rm_generator(r, m)` | `r, m` | uint64 column |
| `rm_finitefieldscodes_rs_decode` | `rs_decode(field, n, k, alpha, word)` | `field, n, k, alpha, word` | struct: `out`, `errors` |
| `rm_finitefieldscodes_rs_decode_erasures` | `rs_decode_erasures(field, n, k, alpha, word, erasures)` | `field, n, k, alpha, word, erasures` | struct: `out`, `errors` |
| `rm_finitefieldscodes_rs_encode` | `rs_encode(field, n, k, alpha, message)` | `field, n, k, alpha, message` | uint32 column |
| `rm_finitefieldscodes_rs_generator` | `rs_generator(field, n, k, alpha)` | `field, n, k, alpha` | uint32 column |
| `rm_finitefieldscodes_rs_syndromes` | `rs_syndromes(field, n, k, alpha, word)` | `field, n, k, alpha, word` | uint32 column |
| `rm_finitefieldscodes_singleton_bound` | `singleton_bound(q, n, d)` | `q, n, d` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_sphere_volume` | `sphere_volume(q, n, r)` | `q, n, r` | struct: `lo`, `hi` |
| `rm_finitefieldscodes_squarefree_factorization` | `squarefree_factorization(field, f)` | `field, f` | Factor column |
| `rm_finitefieldscodes_version` | `version()` | `none` | character vector |
| `rm_finitefieldscodes_weight_distribution` | `weight_distribution(field, n, k, generator)` | `field, n, k, generator` | uint64 column |

## Bits

Results retain exact C integer classes. Binary coordinate `i` is bit `i` (MATLAB bit position
`i+1`); use `bitset`, `bitget`, `bitxor` and `uint64` to avoid conversion through `double`.
Binary decoded structs have uint64 `codeword`, `message` and uint32 `errors`. Reed-Solomon
decoded structs have `out` (uint32 column), `errors` (uint64). Division returns uint32 columns
`q`, `r`. Degree returns `out` (uint64), `found` (int32); `found = 0` for the zero polynomial.
Quadratic-residue generators return uint64 `g1`, `g2`.

Unsigned 128-bit results have uint64 fields `hi`, `lo`, representing `hi * 2^64 + lo`.
`krawtchouk` has signed int64 `hi` and unsigned uint64 `lo`, with the same formula. Keep halves
separate for exact arithmetic. Converting 64-bit values or halves to `double` can lose bits above
2^53. The example prints only small exactly representable values using `%.12g`.

## Lint and tests

Run `nice -n 10 tools/gate.sh`. The gate checks generated files with
`python3 -I tools/matlab/gen_mex.py --check`, runs `mh_style matlab/`, `mh_lint matlab/` and
`mh_metric --ci matlab/` when installed, and applies C warnings, static analysis and available
C lint tools to the MEX gateway. Never edit generated files by hand.

Exceptions use `%| pragma Justify(mh_metric, "<metric>", "<reason>");` or
`% mh:ignore_style -- <reason>`, on the smallest scope. No exception is needed here.

The gate builds the MEX and runs every `matlab/tests/test_*.m` through `run_tests`:

```sh
cargo run --offline --locked -j 2 --quiet -p ricemath-finite-fields-codes-wasm --example fixture_results > target/matlab/fixture_results.tsv
RICEMATH_FINITE_FIELDS_CODES_RESULTS="$PWD/target/matlab/fixture_results.tsv" octave --no-gui --no-window-system --norc --quiet --eval "addpath('matlab/src', 'matlab/generated', 'target/matlab', 'matlab/tests'); exit(run_tests())"
```

Fixture replay compares native result bits and error details across all computation functions.
`test_docs.m` compares the script and output against both blocks below and checks every public
name. Its drift test changes one output line in memory and requires a line-specific failure.
`test_pkg.m` builds and installs in a temporary prefix and registry, removes checkout paths,
loads and calls the package, then uninstalls and removes its folders with `onCleanup`.

## Example

Source: [matlab/examples/example.m](../matlab/examples/example.m).

```matlab
% EXAMPLE Typical calls through the MATLAB/Octave C gateway.
% Copyright (c) 2026 Kevin J. Rice

fprintf('is_prime(17) = %.12g\n', ricemath.finitefieldscodes.is_prime(17));
fprintf('poly_eval([1,2,3], 2, GF(5)) = %.12g\n', ...
        ricemath.finitefieldscodes.poly_eval(5, [1, 2, 3], 2));
fprintf('hamming_encode(3, 5) = %.12g\n', ...
        ricemath.finitefieldscodes.hamming_encode(3, 5));
fprintf('rm_dimension(1, 3) = %.12g\n', ricemath.finitefieldscodes.rm_dimension(1, 3));
fprintf('griesmer_length(2, 3, 4) = %.12g\n', ...
        ricemath.finitefieldscodes.griesmer_length(2, 3, 4));
[result, err] = ricemath.finitefieldscodes.hamming_encode(0, 0);
fprintf('error: code=%.12g name=%s field=%s reason=%s\n', ...
        err.status, err.kind_name, err.field, err.reason);
```

<!-- expected output of matlab/examples/example.m -->
```text
is_prime(17) = 1
poly_eval([1,2,3], 2, GF(5)) = 2
hamming_encode(3, 5) = 45
rm_dimension(1, 3) = 4
griesmer_length(2, 3, 4) = 7
error: code=257 name=invalid_input field=r reason=must be in 2..=6
```
