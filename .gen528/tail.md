## Release notes

The Go package has no release yet. It ports the Rust crate, so the notes of the library are below, newest first. They are the notes that matter for Go. The full list is in [CHANGELOG.md](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/CHANGELOG.md).

- **Unreleased:** the Go package waits for its first tag.
- **0.1.1 (2026-12-08):** a small fix release of the Rust crate.
- **0.1.0 (2026-12-08):** the first release of the library. It has exact finite-field and coding-theory functions that use whole numbers only: prime and extension fields, polynomials, factoring, irreducible and primitive polynomials, Hamming, BCH, Reed-Solomon and Reed-Muller codes, bounds and weight distributions. It has no dependency.

## Help

If something does not work, or a page is unclear, open an issue: https://github.com/ricemath/ricemath-finite-fields-codes/issues

## Technical notes

- Module `ricemath.com/finite-fields-codes`, package `finitefieldscodes`. Each release is a git tag of the form `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [the Go changelog](https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/go/CHANGELOG.md).
- The tests replay the same fixture rows as the Rust crate. They compare the result text exactly.
- The examples on this page are tested: `go/docs_test.go` runs each example block and compares its output with the text block after it.
- More documents: https://pkg.go.dev/ricemath.com/finite-fields-codes and https://github.com/ricemath/ricemath-finite-fields-codes/blob/main/docs/go.md

@@FOOTER@@
