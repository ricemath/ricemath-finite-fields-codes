# pyrmathfinitefieldscodes: notes for Python users

## Number types

All numbers are Python integers.
The package has no float parameter and no float result.
A value must fit the C type of its parameter, for example `uint32` for `field` and `n`.
A value that does not fit raises `ValueError` and does not wrap.
A result is an exact `int`, also for the 128-bit values.

```python
import pyrmathfinitefieldscodes as ff

print(ff.sphere_volume(2, 100, 50))
try:
    ff.is_prime(2**32)
except ValueError as error:
    print(error)
```

## Floats, NaN and infinity

A float is not an integer, so the package rejects it.
This is also true for NaN and infinity.
The call raises `ValueError` with the text `value must fit C type u` (or the letter of another C type).

```python
import math
import pyrmathfinitefieldscodes as ff

for value in (7.0, math.nan, math.inf):
    try:
        ff.is_prime(value)
    except ValueError as error:
        print(error)
```

## Sequences and buffers

A polynomial is a list of coefficients.
The constant term is first.
An input sequence is any sized iterable of integers, for example a `list`, a `tuple`, `bytes`, an `array.array` or a `memoryview`.
The package copies the input, so you can change it after the call.

```python
import array
import pyrmathfinitefieldscodes as ff

out = [0] * 4
count = ff.poly_add(5, array.array("I", [1, 2]), (3, 4), out)
print(count, out[:count])
```

## Output buffers

Some functions write into a list that you supply.
The parameters are `out`, `q`, `r` and `rows`.
The call fills the first items of the list and returns the length.
It does not change the length of the list.
When the list is too small, the call raises `BufferTooSmallError`.

```python
import pyrmathfinitefieldscodes as ff

out = [0] * 2
try:
    ff.poly_add(5, [1, 2, 3], [1], out)
except ff.BufferTooSmallError as error:
    print(error)
```

The factor functions fill `out` with `Factor` records.
A `Factor` has the fields `multiplicity`, `len` and `coeffs`.
`coeffs` is a tuple that has zeros after the first `len` items.
`poly_div_rem` returns the tuple `(q_len, r_len)`.

## Results

A function returns the value, or `None` where no value can exist.
`poly_degree` returns `None` for the zero polynomial.
`is_prime`, `is_irreducible` and `is_primitive` return a `bool`.
The decode functions return `BinaryDecoded` with the fields `codeword`, `message` and `errors`.
`qr_generators` returns `QrGenerators` with the fields `g1` and `g2`.

## Errors

A failure raises a subclass of `FiniteFieldsCodesError`.
Each class has a second base class from Python.
The class and the Rust error and C status number are as follows:

| Class | Status | Also a |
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

The Rust errors `InvalidInput`, `BufferTooSmall`, `NoInverse`, `NoValue`, `Overflow` and `DecodingFailure` map to the statuses 1 to 6.
Any other Rust error maps to status 9.
The exception has the fields `status`, `kind`, `kind_name`, `name` and `reason`.
`kind` is the number of the error kind, the low byte of `status`.
`name` is the name of the parameter at fault.
`position` is the zero-based position of that parameter, or `None`.
The field `expected` is set when a buffer is too small.

```python
import pyrmathfinitefieldscodes as ff

try:
    ff.hamming_encode(7, 1)
except ff.InvalidInputError as error:
    print(error)
    print(error.status, error.name, error.position)
    print(isinstance(error, ValueError))
```

## Keyword arguments and defaults

Each parameter has the name of the Rust parameter, and you can pass it by keyword.
No function has a default value.
Use `inspect.signature` to see the names.

```python
import inspect
import pyrmathfinitefieldscodes as ff

print(inspect.signature(ff.poly_add))
print(ff.is_prime(n=7))
```

## Threads and the GIL

The compiled module releases the GIL while the Rust code runs.
The C library of the ctypes layer has no state, and `ctypes` releases the GIL during a C call.
Each call has its own buffers and its own error detail.
You can call the functions from many threads at the same time.
The test `python/tests/test_threads.py` runs every fixture call 4 times in 8 threads.
It requires the same results as a serial run.

## The layer in use

The package has two layers with the same names, signatures and error classes.
The compiled pyo3 module `_native_pyo3` is the first choice.
The ctypes layer over the C library is used when the compiled module is absent or incomplete.
`pyrmathfinitefieldscodes.BACKEND` is `"pyo3"` or `"ctypes"`.

```python
import pyrmathfinitefieldscodes as ff

print(ff.BACKEND in ("pyo3", "ctypes"))
```

For a source checkout, see [python-install.md](python-install.md).

## Differences from the Rust API

- Each function keeps the name and the argument order of the Rust function.
  The Python name of a function in a Rust module has the module as a prefix, for example `poly_add` for `poly::add`.
- A Rust prime field `Fp` is the prime in the integer parameter `field`.
- A Rust slice is a Python sequence of integers.
- A Rust output slice is a list that you supply.
- A Rust `Error` is an exception.
- A Rust `Option` is a value or `None`.
- A 128-bit Rust value is one Python `int`.

The test `python/tests/test_replay.py` replays the Rust fixture results through the package.
Each value equals the Rust value bit for bit.
Each error has the same status and the same field name.

## Source package and free-threaded wheels

The source package holds the Rust sources and builds the pyo3 module on the machine of the user; the module file keeps the C exports, so no separate C library is needed.
Free-threaded Python 3.14t cannot use the abi3 wheels, so the workflow builds its own wheels with `--no-default-features --features free-threaded`; the module then declares that it does not need the GIL.
Both are uploaded as artifacts with names that start with `extra-`; the publish job takes only `wheels-*`.
