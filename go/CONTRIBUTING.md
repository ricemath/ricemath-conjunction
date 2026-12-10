# Contributing

The Go code is a port. Behaviour comes from the Rust crate and from the `spec/` folder of this repository. A change starts there.

## Test

- In `go/`, run `go test ./...`.
- In the repository root, run `tools/gate.sh` for everything.

## Format and lint

`tools/gate.sh` runs `go build`, `go vet`, `gofumpt`, `goimports`, `staticcheck` and `golangci-lint`. The file [.golangci.yml](.golangci.yml) sets the lint rules.

## Fixtures

The files in `go/testdata/fixtures` are copies of `tests/fixtures`. The gate checks this. Do not edit them by hand.

## Problems

Report problems at https://github.com/ricemath/ricemath-conjunction/issues.
