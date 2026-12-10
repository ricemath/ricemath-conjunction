# Install

## Requirements

- Go 1.24 or later (the `go` line of [go.mod](go.mod)).
- No C compiler.

## Install the module

```sh
go get ricemath.com/conjunction@latest
```

To use a fixed version, use `@v0.1.1`:

```sh
go get ricemath.com/conjunction@v0.1.1
```

Import it with:

```go
import "ricemath.com/conjunction"
```

## Check the install

```go
package main

import (
	"fmt"

	"ricemath.com/conjunction"
)

func main() {
	fmt.Println(conjunction.Version)
}
```

## GOPROXY=direct

With GOPROXY=direct, use Go 1.25 or later. The ricemath.com go-import page names the go/ folder of the repository. Go reads this from version 1.25.

## Offline builds

Run `go mod vendor` while you have network access. Then build with `go build -mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-conjunction
cd ricemath-conjunction/go
go test ./...
```

The tests that need the repository run only in a clone.

## For maintainers

The folder `cgo` holds a package that calls the Rust C library. It needs a C compiler and the tag `ricemath_capi`.
