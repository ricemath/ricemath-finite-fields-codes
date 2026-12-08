# pyrmathfinitefieldscodes wheels

## Wheels that the workflow builds

The workflow `.github/workflows/wheels.yml` builds one wheel on each platform below.
It uses `PyO3/maturin-action`.
Each wheel is an abi3 wheel for Python 3.11 and later.
The Python tag is `cp311` and the ABI tag is `abi3`.

| Operating system | CPU | Runner | Wheel platform tag |
|---|---|---|---|
| Linux (glibc) | x86_64 | `ubuntu-24.04` | `manylinux_2_28_x86_64` |
| Linux (musl) | x86_64 | `ubuntu-24.04` | `musllinux_1_2_x86_64` |
| Linux (glibc) | aarch64 | `ubuntu-24.04-arm` | `manylinux_2_28_aarch64` |
| Linux (musl) | aarch64 | `ubuntu-24.04-arm` | `musllinux_1_2_aarch64` |
| macOS | x86_64 | `macos-15-intel` | `macosx_11_0_x86_64` |
| macOS | arm64 | `macos-15` | `macosx_11_0_arm64` |
| Windows | x64 | `windows-2022` | `win_amd64` |

The workflow sets `MACOSX_DEPLOYMENT_TARGET` to `11.0`.
The Linux wheels use the `manylinux_2_28` and `musllinux_1_2` settings.
A wheel with `py3-none` tags is not built.

## What is inside a wheel

A wheel built with the gate command holds these files:

- The compiled pyo3 module `pyrmathfinitefieldscodes/_native_pyo3.abi3.so` (`_native_pyo3.pyd` on Windows).
- The ctypes layer: `_native.py`, `_functions.py`, `_errors.py` and `_types.py`.
- `__init__.py` and the stub file `__init__.pyi`.
- The marker file `py.typed`.
- The files `LICENSE-MIT` and `LICENSE-APACHE`.
- A software bill of materials file in the `dist-info` folder.

A wheel holds no C library.
`import pyrmathfinitefieldscodes` uses the compiled module.
The ctypes layer is the fallback when the compiled module is absent or incomplete.
`pyrmathfinitefieldscodes.BACKEND` is `"pyo3"` or `"ctypes"`.

## Dependencies

The package has no runtime dependency.
The `dependencies` list in `python/pyproject.toml` is empty.
The build needs `maturin` 1.9 or later and before 2.

## Source distribution

No workflow step builds a source distribution.
To build from source, see [python-install.md](python-install.md).

## How a release is made

The workflow `wheels.yml` starts on a tag that begins with `py-v` and on a manual start.
Each job builds the wheel and keeps it as a workflow artifact.
The jobs on glibc, macOS and Windows install the wheel in a fresh virtual environment.
They run `python/tests/test_replay.py` against it.
The musl jobs only build the wheel.

A tag `py-v<version>` also starts the `publish` job.
It checks that the version in `python/pyproject.toml` equals the tag.
It checks that each file in `dist` starts with `pyrmathfinitefieldscodes-`.
It uploads the wheels to PyPI with trusted publishing.
It uses no token and no secret.
The steps of a release are in [python-release.md](python-release.md).
