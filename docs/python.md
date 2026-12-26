# Python package

## Status

The package `pyrmathfinitefieldscodes` in `python/` has two layers with the same public names, signatures
and error classes: the compiled pyo3 extension module `pyrmathfinitefieldscodes._native_pyo3`
(`python/pyo3/`) and a ctypes layer over the C library of `capi/`. The wheel uses the compiled module:
maturin builds platform wheels (`cp311-abi3-<platform>`, one wheel for CPython 3.11 and later) that hold
`_native_pyo3` and the ctypes layer files. `import pyrmathfinitefieldscodes` takes every function from
`_native_pyo3` (`pyrmathfinitefieldscodes.BACKEND == "pyo3"`); only when that module is absent or incomplete
(a source checkout on `PYTHONPATH`) does it fall back to the ctypes layer, which then needs the C library
(see Setup). The wheel holds no C library.

## Install

```sh
pip install pyrmathfinitefieldscodes
```

```python
import pyrmathfinitefieldscodes
```

The package needs Python 3.11 or later. A wheel has no runtime dependency.
The wheels are for these platforms:

- Linux x86_64 and aarch64 (manylinux_2_28 and musllinux_1_2)
- macOS x86_64 and arm64 (11.0 or later)
- Windows x64

### Build from source

You need a checkout of the repository, Rust and maturin 1.x.
Run this command from the repository root to build a wheel:

```sh
cd python && maturin build --release --locked --out ../target/wheels
```

Then install the wheel file from `target/wheels` with `pip install`.

The gate builds a wheel and installs it in a fresh virtual environment.
It checks that `pyrmathfinitefieldscodes._native_pyo3` is the compiled module in use.
Then it replays the fixture results of `python/tests/test_replay.py` through it.

### Call overhead: ctypes vs pyo3

A ctypes call converts each argument through its `argtypes`, builds the C detail struct, and goes through
libffi; a pyo3 call converts the arguments in compiled code and calls the Rust core directly. For small
inputs (for example `is_prime(7)`) the work is almost all call overhead, and the pyo3 call is several
times faster than the ctypes call. For large inputs the Rust work dominates and both are about equal.
The results are the same exact integers and the same error classes in both layers.

## Why ctypes

`ctypes` is part of the standard library, so the package has no dependency and no build step of its own.
The C library already has a stable ABI, caller-owned outputs and per-call error details, and the package
maps them one to one. The calls keep the exact integers of the Rust core: a Python `int` is checked
against the C type of the parameter, and a value that does not fit raises `ValueError` instead of wrapping.

## Setup

1. Build the C library from the repository root:

```sh
cargo build --offline --locked --release -p ricemath-finite-fields-codes-capi
```

2. Make the package visible: `PYTHONPATH=python`. The package loads, in this order, the file named by
   `RICEMATH_FINITE_FIELDS_CODES_LIB`, then `_lib/libricemath_finite_fields_codes_capi.so` next to
   `_native.py` (an installed wheel), then `target/release/libricemath_finite_fields_codes_capi.so`
   (`.dylib` on macOS, `ricemath_finite_fields_codes_capi.dll` on Windows).
   If the file cannot be loaded, `LibraryNotFoundError` names all three locations.

3. Run the example from the repository root:

```sh
PYTHONPATH=python python3 python/examples/example.py
```

## API

Every function keeps the name and the argument order of the Rust function. A list argument is a Python
`list` of `int`. An output buffer (`out`, `q`, `r`, `rows`) is a caller-owned `list`: the call fills its
first elements in place and returns the length. All other functions return the value.

Result types: `bool`; `int` (exact, also for the 128-bit values); `int | None` when there is no value;
`BinaryDecoded` (`codeword`, `message`, `errors`); `QrGenerators` (`g1`, `g2`); `Factor`
(`multiplicity`, `len`, `coeffs`) in the `out` list of the factor functions; a length `int` for the
buffer functions; `(q_len, r_len)` for `poly_div_rem`.

| Function | C function | Result |
|---|---|---|
| `is_prime` | `rm_finitefieldscodes_is_prime` | `bool` |
| `poly_degree` | `rm_finitefieldscodes_poly_degree` | `int \| None` |
| `poly_add` | `rm_finitefieldscodes_poly_add` | length, fills `out` |
| `poly_sub` | `rm_finitefieldscodes_poly_sub` | length, fills `out` |
| `poly_mul` | `rm_finitefieldscodes_poly_mul` | length, fills `out` |
| `poly_rem` | `rm_finitefieldscodes_poly_rem` | length, fills `out` |
| `poly_gcd` | `rm_finitefieldscodes_poly_gcd` | length, fills `out` |
| `poly_monic` | `rm_finitefieldscodes_poly_monic` | length, fills `out` |
| `poly_derivative` | `rm_finitefieldscodes_poly_derivative` | length, fills `out` |
| `poly_scale` | `rm_finitefieldscodes_poly_scale` | length, fills `out` |
| `poly_div_rem` | `rm_finitefieldscodes_poly_div_rem` | `(q_len, r_len)`, fills `q`, `r` |
| `poly_eval` | `rm_finitefieldscodes_poly_eval` | `int` |
| `poly_mul_mod` | `rm_finitefieldscodes_poly_mul_mod` | length, fills `out` |
| `poly_pow_mod` | `rm_finitefieldscodes_poly_pow_mod` | length, fills `out` |
| `ntt` | `rm_finitefieldscodes_ntt` | length, fills `out` |
| `intt` | `rm_finitefieldscodes_intt` | length, fills `out` |
| `convolve_mod` | `rm_finitefieldscodes_convolve_mod` | length, fills `out` and `scratch` |
| `ntt_root` | `rm_finitefieldscodes_ntt_root` | `int` |
| `convolve_cyclic_mod` | `rm_finitefieldscodes_convolve_cyclic_mod` | length, fills `out` and `scratch` |
| `bch_generator` | `rm_finitefieldscodes_bch_generator` | `int` |
| `bch_dimension` | `rm_finitefieldscodes_bch_dimension` | `int` |
| `bch_encode` | `rm_finitefieldscodes_bch_encode` | `int` |
| `bch_syndromes` | `rm_finitefieldscodes_bch_syndromes` | length, fills `out` |
| `qr_generators` | `rm_finitefieldscodes_qr_generators` | `QrGenerators` |
| `cyclic_encode` | `rm_finitefieldscodes_cyclic_encode` | `int` |
| `bch_decode` | `rm_finitefieldscodes_bch_decode` | `BinaryDecoded` |
| `sphere_volume` | `rm_finitefieldscodes_sphere_volume` | `int` (128 bit) |
| `singleton_bound` | `rm_finitefieldscodes_singleton_bound` | `int` (128 bit) |
| `hamming_bound` | `rm_finitefieldscodes_hamming_bound` | `int` (128 bit) |
| `gilbert_varshamov_bound` | `rm_finitefieldscodes_gilbert_varshamov_bound` | `int` (128 bit) |
| `plotkin_bound` | `rm_finitefieldscodes_plotkin_bound` | `int` (128 bit) |
| `griesmer_length` | `rm_finitefieldscodes_griesmer_length` | `int` |
| `hamming_encode` | `rm_finitefieldscodes_hamming_encode` | `int` |
| `hamming_syndrome` | `rm_finitefieldscodes_hamming_syndrome` | `int` |
| `hamming_decode` | `rm_finitefieldscodes_hamming_decode` | `BinaryDecoded` |
| `extended_hamming_encode` | `rm_finitefieldscodes_extended_hamming_encode` | `int` |
| `extended_hamming_decode` | `rm_finitefieldscodes_extended_hamming_decode` | `BinaryDecoded` |
| `is_irreducible` | `rm_finitefieldscodes_is_irreducible` | `bool` |
| `order_of_x` | `rm_finitefieldscodes_order_of_x` | `int` |
| `is_primitive` | `rm_finitefieldscodes_is_primitive` | `bool` |
| `first_irreducible` | `rm_finitefieldscodes_first_irreducible` | length, fills `out` |
| `first_primitive` | `rm_finitefieldscodes_first_primitive` | length, fills `out` |
| `count_irreducible` | `rm_finitefieldscodes_count_irreducible` | `int` (128 bit) |
| `count_primitive` | `rm_finitefieldscodes_count_primitive` | `int` |
| `rm_dimension` | `rm_finitefieldscodes_rm_dimension` | `int` |
| `rm_generator` | `rm_finitefieldscodes_rm_generator` | length, fills `rows` |
| `rm_encode` | `rm_finitefieldscodes_rm_encode` | `int` |
| `rm_decode` | `rm_finitefieldscodes_rm_decode` | `BinaryDecoded` |
| `rm1_decode_ml` | `rm_finitefieldscodes_rm1_decode_ml` | `BinaryDecoded` |
| `rm1_decode_soft` | `rm_finitefieldscodes_rm1_decode_soft` | `BinaryDecoded` |
| `rs_generator` | `rm_finitefieldscodes_rs_generator` | length, fills `out` |
| `rs_encode` | `rm_finitefieldscodes_rs_encode` | length, fills `out` |
| `rs_syndromes` | `rm_finitefieldscodes_rs_syndromes` | length, fills `out` |
| `rs_decode` | `rm_finitefieldscodes_rs_decode` | count, fills `out` |
| `rs_decode_erasures` | `rm_finitefieldscodes_rs_decode_erasures` | count, fills `out` |
| `squarefree_factorization` | `rm_finitefieldscodes_squarefree_factorization` | count, fills `out` with `Factor` |
| `distinct_degree_factorization` | `rm_finitefieldscodes_distinct_degree_factorization` | count, fills `out` with `Factor` |
| `equal_degree_factorization` | `rm_finitefieldscodes_equal_degree_factorization` | count, fills `out` with `Factor` |
| `factor` | `rm_finitefieldscodes_factor` | count, fills `out` with `Factor` |
| `weight_distribution` | `rm_finitefieldscodes_weight_distribution` | count, fills `out` |
| `krawtchouk` | `rm_finitefieldscodes_krawtchouk` | `int` (signed 128 bit) |
| `macwilliams` | `rm_finitefieldscodes_macwilliams` | count, fills `out` |
| `gf2m_add` | `rm_finitefieldscodes_gf2m_add` | `int` |
| `gf2m_mul` | `rm_finitefieldscodes_gf2m_mul` | `int` |
| `gf2m_pow` | `rm_finitefieldscodes_gf2m_pow` | `int` |
| `gf2m_inv` | `rm_finitefieldscodes_gf2m_inv` | `int` |
| `gf2m_fill_tables` | `rm_finitefieldscodes_gf2m_fill_tables` | `None`, fills `exp` and `log` |
| `gf2m_mul_tables` | `rm_finitefieldscodes_gf2m_mul_tables` | `int` |
| `rs2m_generator` | `rm_finitefieldscodes_rs2m_generator` | length, fills `out` |
| `rs2m_encode` | `rm_finitefieldscodes_rs2m_encode` | length, fills `out` |
| `rs2m_syndromes` | `rm_finitefieldscodes_rs2m_syndromes` | length, fills `out` |
| `rs2m_decode` | `rm_finitefieldscodes_rs2m_decode` | error count, fills `out` |
| `rs2m_encode_bytes` | `rm_finitefieldscodes_rs2m_encode_bytes` | `bytes` |
| `rs2m_syndromes_bytes` | `rm_finitefieldscodes_rs2m_syndromes_bytes` | `bytes` |
| `rs2m_decode_bytes` | `rm_finitefieldscodes_rs2m_decode_bytes` | corrected `bytes` and error count |

Errors: a nonzero C status raises a subclass of `FiniteFieldsCodesError`. Each class also has a
built-in base, so `except ValueError` and `except ArithmeticError` work.

| Class | Kind | Also a |
|---|---:|---|
| `InvalidInputError` | 1 | `ValueError` |
| `BufferTooSmallError` | 2 | `ValueError` |
| `NoInverseError` | 3 | `ArithmeticError` |
| `NoValueError` | 4 | `ArithmeticError` |
| `NumericOverflowError` | 5 | `ArithmeticError` |
| `DecodingFailureError` | 6 | `ArithmeticError` |
| `NullPointerError` | 7 | `ValueError` |
| `PanicError` | 8 | `RuntimeError` |
| `UnknownError` | 9 | `RuntimeError` |

Fields of the exception: `status` (the full C code), `kind` (`ErrorKind`), `kind_name`, `name` (the
argument name), `reason`, `position` (zero-based, or `None`), and, only when the C library sets them,
`expected`, `found`, `index`, `expected_value` and `found_value`.

## Threads

The C library has no state and no last-error slot. Each Python call makes its own buffers and its own
detail struct, and `ctypes` releases the interpreter lock during the C call. Calls from many threads
therefore run at the same time without shared data. `python/tests/test_threads.py` runs every fixture
call 4 times in 8 threads and requires the serial result.

## Equal bits

`python/tests/test_replay.py` replays every row of the native fixture results through the package.
Each value equals the Rust value bit for bit, and each error has the same status and field name.
Integers are exact: there is no float in a result, and a 128-bit value is one Python `int`.

## Example

Source: [python/examples/example.py](../python/examples/example.py) (the package and `sys` only).
It makes the same calls as the C example and prints the same lines in the same formats.
`python/tests/test_example.py` runs it and compares the output with this block, and this block with
the block of [docs/c-api.md](c-api.md).

<!-- expected output of python/examples/example.py -->
```text
is_prime(17) = 1
poly_eval([1,2,3], 2, GF(5)) = 2
hamming_encode(3, 5) = 45
rm_dimension(1, 3) = 4
griesmer_length(2, 3, 4) = 7
error: code=257 kind=1 name=invalid_input position=0 field=r reason=must be in 2..=6
```
