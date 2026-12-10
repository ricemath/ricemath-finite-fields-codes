# Contributing

The Go code is a port. Its behaviour comes from the Rust crate and spec/ of this repository.
A change starts in the Rust crate and spec/. Then port it to Go.

## Test

In go/, run:

```sh
go test ./...
```

For everything, run `tools/gate.sh` in the repository root. The last line must be `GATE GREEN`.

## Format and lint

The gate runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`.
The rules of golangci-lint are in `.golangci.yml` in this folder.
The code uses the standard library only. Do not add a `require` line or a go.sum file.

## Fixtures

The files in testdata/fixtures are copies of tests/fixtures in the repository root.
The gate checks that they are the same. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-finite-fields-codes/issues.
