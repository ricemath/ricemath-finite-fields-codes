# Install pyrmathfinitefieldscodes

## Install from PyPI

Run this command:

```sh
pip install pyrmathfinitefieldscodes
```

The package needs Python 3.11 or later.
It has no runtime dependency.
The wheel has the tag `cp311-abi3`.
One wheel works with Python 3.11 and with later versions on the same platform.
The platforms are in [python-wheels.md](python-wheels.md).

## Use a virtual environment

On Linux and macOS:

```sh
python3 -m venv .venv
. .venv/bin/activate
pip install pyrmathfinitefieldscodes
```

On Windows:

```bat
py -m venv .venv
.venv\Scripts\activate
pip install pyrmathfinitefieldscodes
```

## Check the install

Run this code.
It uses a call of the package README.

```python
import pyrmathfinitefieldscodes as ff

word = ff.hamming_encode(3, 5)
decoded = ff.hamming_decode(3, word ^ 4)
print(word, decoded.message, decoded.errors)
```

It prints this line:

```text
45 5 1
```

To see which layer serves the calls, print `ff.BACKEND`.
It is `pyo3` for a wheel.

## Build from source

Use this procedure when no wheel matches your platform.

1. Install Rust.
   The file `rust-toolchain.toml` names the `stable` channel.
   The wheel workflow uses Rust 1.100.1.
2. Install `maturin` 1.9 or later and before 2.
3. Build the wheel in the root folder of the repository.
   Use the command of `tools/gate.sh`:

   ```sh
   cd python
   maturin build --release --locked --offline --out ../target/wheels
   ```

4. Install the wheel:

   ```sh
   pip install ../target/wheels/pyrmathfinitefieldscodes-*.whl
   ```

The option `--offline` stops network use.
Fetch the Rust crates before you run the command.
The wheel holds the compiled pyo3 module and the ctypes layer files.
It holds no C library.

## Use your own C library

The ctypes layer calls a C library.
The package uses the ctypes layer only when the compiled module is absent or incomplete.
This is the case for a source checkout that is on `PYTHONPATH`.

Build the C library in the root folder of the repository:

```sh
cargo build --release -p ricemath-finite-fields-codes-capi
```

The package loads the C library in this order:

1. The file that the environment variable `RICEMATH_FINITE_FIELDS_CODES_LIB` names.
2. The folder `_lib/` next to `_native.py`.
3. The folder `target/release/` of the repository.

When `RICEMATH_FINITE_FIELDS_CODES_LIB` is set, the package tries only that file.
Set it to the path of the library that you built:

```sh
RICEMATH_FINITE_FIELDS_CODES_LIB=target/release/libricemath_finite_fields_codes_capi.so \
  PYTHONPATH=python python3 -c "import pyrmathfinitefieldscodes"
```

The library file is `libricemath_finite_fields_codes_capi.so` on Linux.
It is `libricemath_finite_fields_codes_capi.dylib` on macOS.
It is `ricemath_finite_fields_codes_capi.dll` on Windows.

## Error when no library is found

When the ctypes layer finds no library, `import pyrmathfinitefieldscodes` raises `LibraryNotFoundError`.
The message names the value of `RICEMATH_FINITE_FIELDS_CODES_LIB`, the wheel library and the repository library.
It has this form:

```text
RICEMATH_FINITE_FIELDS_CODES_LIB=None; wheel library: <path>; repository library: <path>
```

The compiled module in a wheel does not need the C library.
A wheel import does not fail for this reason.

## Uninstall

Run this command:

```sh
pip uninstall pyrmathfinitefieldscodes
```
