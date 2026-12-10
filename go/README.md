# conjunction

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/conjunction.svg)](https://pkg.go.dev/ricemath.com/conjunction)

This package calculates conjunction geometry and collision probability for two space objects. It is a port of the Rust crate of the ricemath-conjunction repository.

## Install

```sh
go get ricemath.com/conjunction@latest
```

Use the Go version of the `go` line in [go.mod](go.mod). The package needs no cgo and no other module.

## Example

```go
package main

import (
	"fmt"

	conjunction "ricemath.com/conjunction"
)

func main() {
	p, err := conjunction.Principal2d(1.0, 0.0, 1.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("principal_2d: %.10g %.10g %.10g\n", p.VarMajor, p.VarMinor, p.Angle)
}
```

```text
principal_2d: 1 1 0
```

## Functions

| Name | Use |
|---|---|
| `ClosestApproach` | Find the time and distance of closest approach of two states. |
| `EncounterFrame` | Build the encounter frame from two states. |
| `RtnFrame` | Build the radial, transverse and normal frame of an object. |
| `CovRtnToInertial` | Rotate a covariance from RTN to inertial axes. |
| `CovInertialToRtn` | Rotate a covariance from inertial to RTN axes. |
| `EncounterPlaneRtn` | Find the encounter plane mean and covariance from RTN data. |
| `RelativeStateRtn` | Project the relative state into the RTN frame. |
| `MissVectorRtn` | Find the miss vector in the RTN frame. |
| `EncounterPlane` | Find the encounter plane mean and covariance. |
| `Principal2d` | Find the principal axes of a 2D covariance. |
| `Mahalanobis2d` | Find the Mahalanobis distance in 2D. |
| `PcSmallRadius` | Find the small-radius collision probability. |
| `PcFoster` | Find the Foster collision probability. |
| `PcChan` | Find the Chan collision probability. |
| `PcEqualAreaSquare` | Find the equal-area square collision probability. |
| `PcMaxSmallRadius` | Find the maximum small-radius probability. |
| `PcOrientationBounds` | Find the bounds over the orientation of the covariance. |
| `PcMaxMajorAxis` | Find the maximum probability over the major axis. |
| `PcMaxOrientationScale` | Find the maximum probability over orientation and scale. |
| `PcSmallRadiusScaled` | Find the small-radius probability for a scaled covariance. |
| `PcDilutionScales` | Find the scales of probability dilution. |
| `NormalInterval` | Find the normal probability mass of an interval. |
| `NormalCentred` | Find the normal probability mass of a centred interval. |
| `NormalUpperTail` | Find the normal upper-tail probability. |
| `NormalUpperQuantile` | Find the normal upper quantile. |
| `NormalQuantile` | Find the normal quantile. |
| `ApsisGap` | Find the gap between the apsis distances of two orbits. |
| `EncounterDuration` | Find the duration of an encounter. |
| `EllipsoidEntryExit` | Find the entry and exit times of an ellipsoid. |
| `EllipsoidDuration` | Find the time that an ellipsoid is entered. |

The types are `Float`, `State`, `Cov3`, `Approach`, `Frame`, `Encounter`, `Principal2` and `PcMax`. The constant `Version` is the version of the Rust crate.

## Errors

A computing function returns `(result, error)`. Check the error before you use the result. Use `errors.Is` with `ErrInvalidInput`, `ErrNoValue` or `ErrNoConvergence` to test a category. Use `errors.As` with `*InvalidInputError`, `*NoValueError` or `*NoConvergenceError` to read the details.

## Accuracy

The Go functions take the steps of the Rust code. The `math` functions of Go are not the Rust `libm` algorithms. Go results are not bit-identical to Rust results and can differ in the last bits. The Go tests hold every fixture result within the tolerance of its row. These checks cover the fixture cases. They are not an error bound for every input.

## Versions

Each release is the git tag `go/vX.Y.Z`. The version is the version of the Rust crate. Version v0 makes no stability promise. See [CHANGELOG.md](CHANGELOG.md).

## Documentation

- https://pkg.go.dev/ricemath.com/conjunction
- https://github.com/ricemath/ricemath-conjunction/blob/HEAD/docs/go.md

## Licence

MIT OR Apache-2.0. See [LICENSE-MIT](LICENSE-MIT) and [LICENSE-APACHE](LICENSE-APACHE).
