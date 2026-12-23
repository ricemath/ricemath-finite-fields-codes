# CI template

This repository holds its own full workflow files. No workflow calls a workflow of another repository.
The workflow templates come from `ricemath/ricemath-roots` at commit
`15fc77b485c44db343662499f8178473234f911f`. The source copies are in
`docs/sources/ci-template/`. These workflows do not read that repository.

## Values to change

Each template file has an `env` block at the top. The table lists this library's values.
The wheel jobs run `python/tests/test_replay.py` with `fixture_results.tsv`.
They set `PYRMATHFINITEFIELDSCODES_BACKEND=pyo3` to test the installed extension.

| Name | Value | Files |
| --- | --- | --- |
| `LIB_CRATE` | `ricemath-finite-fields-codes` | `release-ci.yml` |
| `LIB_CAPI_PACKAGE` | `ricemath-finite-fields-codes-capi` | all three |
| `LIB_CAPI_FILE` | `ricemath_finite_fields_codes_capi` | `release-ci.yml`, `c-release.yml` |
| `LIB_HEADER` | `ricemath_finitefieldscodes.h` | `c-release.yml` |
| `LIB_WASM_PACKAGE` | `ricemath-finite-fields-codes-wasm` | `release-ci.yml`, `wheels.yml` |
| `LIB_PYTHON_PACKAGE` | `pyrmathfinitefieldscodes` | `release-ci.yml`, `wheels.yml` |
| `LIB_REPLAY_EXAMPLE` | `fixture_results` | `release-ci.yml`, `wheels.yml` |

The `publish` job of `wheels.yml` has fixed text, because PyPI and `tools/gate.sh` check it.
Change its package name and URL by hand.

## Layers a library may lack

- No C library: delete `c-release.yml` and the C steps of `release-ci.yml`.
- No wasm crate: remove `LIB_WASM_PACKAGE` and the replay steps that use it in `wheels.yml`.
- No Python package: delete `wheels.yml`.

## Fixed rules

- Pin each action to a full commit id.
- Do not use `-march=native` or `target-cpu=native`.
- Do not use `macos-13` or `macos-14`.
- Line ends stay LF: the `GIT_CONFIG_*` values in `env` set `core.autocrlf` and `core.eol` before the checkout.

## crates.io

`release.yml` is separate from these three templates. It checks the gate and the tag version.
Its publish job uses the registry token. It checks the index path
`ri/ce/ricemath-finite-fields-codes` before it publishes a new version.
Only the owner can publish or tag a release.
