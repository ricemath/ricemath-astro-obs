# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from `spec/` of this repository. A change starts there. Then change the Go code.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for all checks. The last line must be `GATE GREEN`.

## Format and lint

`tools/gate.sh` runs `gofumpt`, `goimports`, `go vet`, `staticcheck` and `golangci-lint`. The settings of `golangci-lint` are in [.golangci.yml](.golangci.yml). Use the standard library only. Do not add a `require` line or a `go.sum` file.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-astro-obs/issues.
