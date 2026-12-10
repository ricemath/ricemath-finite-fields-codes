# Install finitefieldscodes

## Requirements

- Go 1.24 or later (the `go` line of go.mod).
- No C compiler. The package does not use cgo.

## Install

```sh
go get ricemath.com/finite-fields-codes@latest
```

To use a fixed version, run:

```sh
go get ricemath.com/finite-fields-codes@v0.1.1
```

Import the package:

```go
import "ricemath.com/finite-fields-codes"
```

## Check

```go
package main

import (
	"fmt"

	finitefieldscodes "ricemath.com/finite-fields-codes"
)

func main() { fmt.Println(finitefieldscodes.Version, finitefieldscodes.IsPrime(7)) }
```

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later.
The ricemath.com go-import page names the go/ folder of the repository. Go reads this from 1.25.

## Offline builds

Run `go mod vendor` in your module. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-finite-fields-codes
cd ricemath-finite-fields-codes/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.
