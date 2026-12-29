# Release notes

## Unreleased
- Pages: Kotlin, PHP, Swift and Visual Basic have their own page (package in preparation), a Languages line link on every page, and a gate step each.

- R: `r/src/Makevars` links the static C library (`libricemath_finite_fields_codes_capi.a`, then `-ldl -lpthread -lm`) instead of the shared one, so the installed package loads after the C library's build folder is moved or deleted. `r/tests/testthat/test-readme-examples.R` runs the `r` examples of `r/README.md` in order in one new environment. The gate checks that the installed R package links no shared C library and stores no run path.
- C library: the shared library names itself (`libricemath_finite_fields_codes_capi.so` on Linux, `@rpath/libricemath_finite_fields_codes_capi.dylib` on macOS), so a program built with it starts on another machine where the library is installed, not only in the build folder. The C release workflow checks the name and runs the library from a copy in a new folder.
- Wheels: `tools/python/stage_licences.sh` copies `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` into `python/` and stops when a root file is missing. Each step of `wheels.yml` that runs `maturin build` calls it first, and the free-threaded job does too; the `sdist` job does not. `tools/python/check_wheel_licences.py FOLDER` checks that each wheel has the three files equal to the root files (line ends compared as LF) before the upload. The gate runs both on its wheel. `tests/wheel_licences.rs` reads the workflow and refuses a step without the calls. `platform-wheels.yml` does not exist in this tree.
- Source package: `tools/python/build_sdist.sh OUT_FOLDER` builds the Python source package. It moves `LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE` out of `python/` for the build (maturin stops when they are there twice) and puts them back at exit, also after a failure. The gate and the `sdist` job of `wheels.yml` call it; the job copies no licence file. `tests/build_sdist.rs` checks it.
- Licences: `NOTICE` ends with the licence texts of the crates that the compiled packages contain (`tools/third_party_notices.py --write`; the gate checks it with `--check`). The wheel, the npm package and the C archive carry `NOTICE` with `LICENSE-MIT` and `LICENSE-APACHE`; the gate checks the copies. The licence copies in `python/` are git-ignored.
- Ada: the gate puts `$HOME/.local/opt/gnatcheck/gate-bin` at the front of `PATH` when it exists, so gnatcheck runs (the step still prints `SKIPPED: gnatcheck` where the tool is not installed). `ada/gnatcheck.rules` names the complexity rule `Metrics_Cyclomatic_Complexity`; four subprograms above 20 are divided into private helpers with no change of result. When gprbuild is found, a missing AUnit is an error (the gate looks in `GPR_PROJECT_PATH` and `/usr/share/gpr`, not in the Alire build folder).
- Ada: a missing `gprbuild` is an error, not a skipped step. The gate stops with a line that names the tool `gprbuild` and says to install the package gprbuild; `ada/tests/gate.test.mjs` runs the Ada part with a PATH that has no gprbuild and checks the exit status and the tool name. gnatformat, gnatcheck and gnatprove still print their skip line.

- `griesmer_length` stops summing at the first power `q^i >= d` and adds the count of the remaining terms (each is 1), with an overflow check: `griesmer_length(2, 2147483647, 1)` returns at once. Results are unchanged.
- Package: the gate and `release-ci.yml` test the unpacked crate package (`cargo test` with no python3, node or git); `include` leaves out the tests that read the repository or start another program.

- CI: the workflow `gate` runs for pushes to `main`, `dev-*` and `release/**` and for tags and pull requests only; a push of a `task/...` branch no longer starts a run, and a newer run of the same branch cancels the older one (not for tags and release branches).

- Python: 13 new functions for Reed-Solomon codes over GF(2^m) (`gf2m_add` to `rs2m_decode_bytes`, the byte forms take and give `bytes`), with a replay test of `tests/data/rs_gf2m.tsv`. The COBOL and R pages no longer say that these functions or `ntt_root` and `convolve_cyclic_mod` are missing.

- Gate: when the Ada step `gnatcheck` fails, the gate prints each finding of `gnatcheck.out` (file, line, column and rule), or the output and the path it looked for; an old `gnatcheck.out` is deleted before the step.
- Ada: 12 new functions, native code with no C call: `Ntt.Convolve_Cyclic_Mod`, the new package `Bounds` (`Sphere_Volume`, `Singleton_Bound`, `Hamming_Bound`, `Gilbert_Varshamov_Bound`, `Plotkin_Bound`, `Griesmer_Length`), the new package `Hamming` (`Hamming_Syndrome`, `Extended_Hamming_Encode`, `Extended_Hamming_Decode`) and the new package `Irreducible_Search` (`First_Irreducible`, `First_Primitive`). A replay test of `tests/fixtures/values.tsv` and `tests/data/ntt_more.tsv` covers them, and `ada/tests/coverage.test.mjs` fails when a function of the C header is neither in the Ada folder nor named on the Ada page.
- Go: new function `ConvolveCyclicMod`. Excel: new functions `NTT_ROOT`, `CONVOLVE_CYCLIC_MOD` and `GF2M_ADD`, `GF2M_MUL`, `GF2M_POW`, `GF2M_INV`, `GF2M_FILL_TABLES`, `GF2M_MUL_TABLES` (the WebAssembly module and the JavaScript package have them too). C# already had `ntt_root` and `convolve_cyclic_mod`. The Ada functions are not written yet.
- Excel XLL: the 13 functions `gf2m_*` and `rs2m_*` are now UDFs (`FFCODES.GF2M_ADD` to `FFCODES.RS2M_DECODE_BYTES`), with a replay test of `tests/data/rs_gf2m.tsv`, an invalid-input test and a coverage check of the C header, `excel-xll/tests/check_coverage.py`. None of the 13 needs a callback, so none is left out.
- COBOL: the 13 functions `gf2m_*` and `rs2m_*` have a page section each and a replay test, `cobol/tests/gf2m.cob`, of `tests/data/rs_gf2m.tsv` (cases made by `cobol/tools/gen_gf2m_cases.py`), with invalid-input and null-pointer checks; `cobol/tools/check_coverage.py` (in the gate) fails when a function of the C header has no page section or no `CALL STATIC`. The Excel XLL does not have these 13 functions yet.
- C#, Fortran and MATLAB: the 13 functions `gf2m_*` and `rs2m_*` are now in each language; C# also has `ntt`, `intt`, `convolve_mod`, `ntt_root` and `convolve_cyclic_mod`. Each folder has a replay test of `tests/data/rs_gf2m.tsv` (C#: also `tests/data/ntt.tsv`), an invalid-input test and a coverage test of the C header. `tools/matlab/gen_mex.py` now binds 16-bit and 8-bit symbol buffers.
- WebAssembly and JavaScript: the gate has two new checks of the number theoretic transform, `wasm/tests/ntt-precision.mjs` (an integer above 2^53 is rejected with an error, never changed silently) and `wasm/tests/ntt-limits.mjs` (the combined size limit of the inputs: reject above it, succeed at it).
- R, Perl and Java: the 13 functions `gf2m_*` and `rs2m_*` (fields of 2^m elements and Reed-Solomon codes over them) are now in each language, with a replay test of `tests/data/rs_gf2m.tsv` and a coverage test of the C header.
- Package: the crate include list now holds `/benches/**`, so the source package has every `[[bench]]` file; `tools/check_package_files.py` (in the gate) fails when a named bench, test or example is not packed.
- Python: the workflow `wheels.yml` builds a source package (it needs no built C library) and wheels for free-threaded Python 3.14t; both are artifacts named `extra-...` and are not published.
- WebAssembly and JavaScript: the 13 `rs_gf2m` functions (call numbers 60 to 72, `gf2mAdd` to `rs2mDecodeBytes`), with a replay test of the reference file.
- Go and Ada: native ports of the `rs_gf2m` functions (Reed-Solomon over GF(2^m), with byte versions).
- New Rust module `rs_gf2m`: Reed-Solomon codes over the fields with 2^m elements (m 2 to 16, bytes with m = 8): the field `Gf2m`, `rs2m_generator`, `rs2m_encode`, `rs2m_syndromes` and an errors-and-erasures decoder `rs2m_decode`, with byte versions.
- C library: 13 new exports for the `rs_gf2m` functions (`gf2m_*`, `rs2m_*`), with a replay test of the reference file; the other languages follow.
- C release: new archives for Windows on ARM64 and for the processor levels x86-64-v3 and x86-64-v4 (Linux and Windows); the normal archives stay baseline.
- New Rust module `ntt`: the number-theoretic transform `ntt` and `intt`, the root finder `ntt_root`, and the exact convolutions `convolve_mod` (linear) and `convolve_cyclic_mod`, in a prime field, with caller buffers and no allocation.
- New R user page `r/README.md`: install, a complete example with its real output, how to read an error, and each function with its inputs and result. The field types, extension fields and transforms are named there as not in R.
- R: new functions `ntt`, `intt`, `convolve_mod`, `ntt_root` and `convolve_cyclic_mod` over the C library. A number above 2^53 must be text of digits; the error names that limit.
- Python, Fortran and Java: new functions `ntt`, `intt`, `convolve_mod`, `ntt_root` and `convolve_cyclic_mod` (Java: `nttRoot`, `convolveCyclicMod`) over the C library, with tests in `python/tests/test_ntt_replay.py`, `fortran/test/replay.f90` and `NttReplayTest`, which replay `tests/data/ntt.tsv`.
- COBOL and Excel XLL: new functions `ntt`, `intt`, `convolve_mod`, `ntt_root` and `convolve_cyclic_mod` over the C library, with a replay of `tests/data/ntt.tsv` and `tests/data/ntt_more.tsv` (`cobol/tests/replay.cob`, the XLL harness) and the user pages `cobol/README.md` and `docs/excel-xll.md`. MATLAB, Octave and the Excel add-in already had the five functions.

## Rust 0.1.2 and Python 0.1.2 (2026-12-14)

- New pages. Each function has a section in plain words with its inputs, its result, its errors and an example.
- No change to the functions or their results.

## Python 0.1.1 (2026-12-11)

- The Python package `pyrmathfinitefieldscodes` is on PyPI.
- It wraps the C library with `ctypes`. It has the same functions as the Rust crate.

## JavaScript 0.1.1 (2026-12-10)

- The npm package `@ricemath/finite-fields-codes` is out.
- It holds a WebAssembly module and a JavaScript wrapper with 57 functions.

## Rust 0.1.1 (2026-12-08)

- A small fix release of the crate `ricemath-finite-fields-codes`.

## Rust 0.1.0 (2026-12-08)

- First release of the crate `ricemath-finite-fields-codes` on crates.io.
- Exact finite-field and coding-theory functions. They use whole numbers only, no floating point.
- The library has no dependency, no unsafe code and no heap allocation. It works with `no_std`.
- Licence: MIT or Apache-2.0, at your option.
- Field functions: prime fields and extension fields, with add, subtract, multiply, power and inverse.
- Polynomial functions: add, multiply, divide with remainder, greatest common divisor, evaluate and derivative.
- Factoring: square-free, distinct-degree, equal-degree and full factoring of polynomials.
- Irreducible and primitive polynomials: tests and search.
- Codes: Hamming, extended Hamming, BCH, Reed-Solomon and Reed-Muller. Each has encode and decode functions where it makes sense.
- Bounds and weights: sphere volume, Singleton, Hamming, Gilbert-Varshamov, Plotkin and Griesmer bounds, weight distribution, Krawtchouk polynomials and the MacWilliams transform.
- Shared items: `Error`, `Factor`, `BinaryDecoded`, `MAX_DEGREE`, `MAX_LEN`, `MAX_EXT_DEGREE` and `VERSION`.

- Use Montgomery multiplication for repeated modular products in odd-prime field powers and orders.

## Unreleased

- `griesmer_length` (Rust, C and every binding) no longer loops once per dimension. After the first power `q^i >= d` each remaining term is 1, so the rest of the sum is added as a count. `griesmer_length(2, 2147483647, 1)` now returns `2147483647` at once; values for all other inputs are unchanged.
