# Releasing pyrmathfinitefieldscodes to PyPI

The workflow `.github/workflows/wheels.yml` builds the wheels and publishes them when a `py-v*` tag is
pushed. The Python version follows the crate version: `version` in `python/pyproject.toml` is the same as
`version` in the root `Cargo.toml`. The first PyPI release is 0.1.1, the same as the crate, and its tag is
`py-v0.1.1`. The gate fails when the two versions differ (`tools/check_versions.py`). It uses PyPI trusted publishing: there is no token and no secret in the repository.

## One-time setup: the trusted publisher

On PyPI, add a trusted publisher for the project `pyrmathfinitefieldscodes` with these fields:

- PyPI project name: `pyrmathfinitefieldscodes`
- Owner: `ricemath`
- Repository name: `ricemath-finite-fields-codes`
- Workflow name: `wheels.yml`
- Environment name: `pypi`

The publisher must exist before the first tag is pushed.

## Release steps

1. Bump `version` in `python/pyproject.toml` (the publish job fails if it differs from the tag).
2. Merge the change to the main branch.
3. Push the tag `py-v<version>` on the main branch, for example `py-v0.1.1` for version `0.1.1`.
4. The `wheels` jobs build the wheels; the `publish` job checks the version against the tag, checks that
   every file in `dist` is a `pyrmathfinitefieldscodes-` file, and uploads them to PyPI.

The Rust tag `v*` does not start this workflow.
