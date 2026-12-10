# Install astroobs

## Requirements

- Go version of the `go` line in [go.mod](go.mod).
- No C compiler.

## Install

```sh
go get ricemath.com/astro-obs@latest
```

For a fixed version, use `@v<version>`, for example `@v0.1.1`.

## Import

```go
import "ricemath.com/astro-obs"
```

## Check

```go
package main

import (
	"fmt"

	astroobs "ricemath.com/astro-obs"
)

func main() {
	airmass, err := astroobs.AirmassPlaneParallel(0.0)
	fmt.Println(airmass, err)
}
```

The program prints `1 <nil>`.

## GOPROXY=direct

With `GOPROXY=direct`, use Go 1.25 or later. The `ricemath.com` go-import page names the `go/` folder of the repository. Go reads it from version 1.25.

## Offline builds

Run `go mod vendor` in your module. Then build with `-mod=vendor`.

## Work from a clone

```sh
git clone https://github.com/ricemath/ricemath-astro-obs
cd ricemath-astro-obs/go
go test ./...
```

Some tests read files of the repository. They run only in a clone.

## For maintainers

The folder `cgo` holds a second package. It calls the Rust C library. Build it with the build tag `ricemath_capi`. It needs a C compiler and the static library of the repository.
