# Go library

`go/` ports every public Rust function to package `conjunction`, using only the standard library. It is not published.
See the [Rust guide](guide/index.md) for methods and input requirements.

## Status

| Go part | Status |
|---|---|
| 1 | Done |
| 2 | Done |
| 3 | Done |
| 4 | Done |
| 5 | Done |
| 6 | Done |
| 7 | Done |
| 8 (document and checked examples) | Done |
| 9 (cgo package) | Done |

## Use

Use Go 1.24 or newer. The module is `github.com/ricemath/ricemath-conjunction-rust/go`, package `conjunction`.
Until publication, use a local clone. Add these lines to your application's `go.mod`, replacing `/path/to/clone` with your local path:

```go
require github.com/ricemath/ricemath-conjunction-rust/go v0.0.0

replace github.com/ricemath/ricemath-conjunction-rust/go => /path/to/clone/go
```

Import it with:

```go
import conjunction "github.com/ricemath/ricemath-conjunction-rust/go"
```

## API

Functions are generic over `Float`, whose type set is `~float32 | ~float64`.
Use `NormalInterval[float32](-1, 1)`, or let Go infer `float64` from floating-point arguments.
All numeric structs below take `T Float`. Computing functions return `(result, error)`; check the error before using the result.
Plain structs perform no validation on assignment.

| Rust function | Go function |
|---|---|
| `closest_approach` | `ClosestApproach` |
| `encounter_frame` | `EncounterFrame` |
| `rtn_frame` | `RtnFrame` |
| `cov_rtn_to_inertial` | `CovRtnToInertial` |
| `cov_inertial_to_rtn` | `CovInertialToRtn` |
| `encounter_plane_rtn` | `EncounterPlaneRtn` |
| `relative_state_rtn` | `RelativeStateRtn` |
| `miss_vector_rtn` | `MissVectorRtn` |
| `encounter_plane` | `EncounterPlane` |
| `principal_2d` | `Principal2d` |
| `mahalanobis_2d` | `Mahalanobis2d` |
| `pc_small_radius` | `PcSmallRadius` |
| `pc_foster` | `PcFoster` |
| `pc_chan` | `PcChan` |
| `pc_equal_area_square` | `PcEqualAreaSquare` |
| `pc_max_small_radius` | `PcMaxSmallRadius` |
| `pc_orientation_bounds` | `PcOrientationBounds` |
| `pc_max_major_axis` | `PcMaxMajorAxis` |
| `pc_max_orientation_scale` | `PcMaxOrientationScale` |
| `pc_small_radius_scaled` | `PcSmallRadiusScaled` |
| `pc_dilution_scales` | `PcDilutionScales` |
| `normal_interval` | `NormalInterval` |
| `normal_centred` | `NormalCentred` |
| `normal_upper_tail` | `NormalUpperTail` |
| `normal_upper_quantile` | `NormalUpperQuantile` |
| `normal_quantile` | `NormalQuantile` |
| `apsis_gap` | `ApsisGap` |
| `encounter_duration` | `EncounterDuration` |
| `ellipsoid_entry_exit` | `EllipsoidEntryExit` |
| `ellipsoid_duration` | `EllipsoidDuration` |

| Rust type or constant | Go name | Fields or meaning |
|---|---|---|
| `Float` | `Float` | supported floating-point type set |
| `State<T>` | `State[T]` | `R, V [3]T`, position and velocity |
| `Cov3<T>` | `Cov3[T]` | `Xx, Xy, Xz, Yy, Yz, Zz T`, symmetric position covariance |
| `Approach<T>` | `Approach[T]` | `T, Miss, Speed T` |
| `Frame<T>` | `Frame[T]` | `X, Y, Z [3]T`, orthonormal axes |
| `Encounter<T>` | `Encounter[T]` | `Xm, Zm, Sxx, Sxz, Szz T`, plane mean and covariance |
| `Principal2<T>` | `Principal2[T]` | `VarMajor, VarMinor, Angle T` |
| `PcMax<T>` | `PcMax[T]` | `Pc, K T`, probability and standard-deviation scale |
| crate version | `Version` | version of the Rust crate being ported |
| `Error` | `error` | one of the concrete error pointers below |

Choose one length unit `L` and one time unit `t` throughout a call.
Positions, miss distances, radii, ellipsoid semi-axes, semimajor axes and apsis gaps use `L`; velocities and relative speeds use `L/t`.
Covariance entries and principal variances use `L²`; closest-approach times, entry/exit times and durations use `t`; angles use radians.
Probabilities, eccentricities, scale factors, Mahalanobis distance and unit axes are dimensionless. Normal coordinates use standard deviations.

`EncounterFrame` puts `Y` along relative velocity and spans the encounter plane
with `X, Z`. `RtnFrame` uses radial `X`, transverse `Y` and orbit-normal `Z`.
RTN covariance rotations use the object's inertial state. `RelativeStateRtn`
projects relative position and velocity at the epoch without a rotating-frame
velocity correction. The miss vector is evaluated at closest approach.
Chan and the equal-area square retain the Rust model approximations.
Small-radius probabilities and their maxima can exceed one.

## Errors

Use `errors.Is` to test a category, including through wrapped errors, and `errors.As` with a pointer target to read details.
The concrete errors retain the texts of the Rust `Display` implementation:

| Rust error variant | Go sentinel | Go concrete type and fields | Error text |
|---|---|---|---|
| `Error::InvalidInput` | `ErrInvalidInput` | `*InvalidInputError`, `Name, Reason string` | `invalid input {name}: {reason}` |
| `Error::NoValue` | `ErrNoValue` | `*NoValueError`, `Reason string` | `no value: {reason}` |
| `Error::NoConvergence` | `ErrNoConvergence` | `*NoConvergenceError`, `Reason string` | `no convergence: {reason}` |

Inputs are checked in argument order; invalid input identifies the first failed check.
Valid inputs can have no finite value, and iterative methods can fail to converge. The error example below shows equal velocities.

## Results and bits

The Go functions take the steps of the Rust code, but the transcendental
functions in Go's `math` are not the Rust `libm` algorithms. Go also computes
the `float32` transcendental functions in `float64` before rounding back.
Go results are therefore not bit-identical to Rust results and can differ in
the last bits. The Go tests hold every fixture result within the tolerance of
its row, using the same bounds as the Rust tests. These checks establish
agreement for the fixture cases, not an error bound for every possible input.

Products that feed a sum are written `T(x*y) + z`: the explicit conversion
rounds the product so no architecture fuses it into an FMA (fused multiply-add).

## Tests

Tests replay `tests/fixtures/values.tsv` and `values_f32.tsv`, plus the `.tsv` and `_f32.tsv` files for
`tests/data/quantile`, `pc_dilution`, `pc_shape`, `ellipsoid`, `rtn` and `encounter_rtn`.
They also check mathematical properties, input errors, and agreement between precisions. No third-party Go module is needed.

Run the full repository gate from the root:

```sh
nice -n 10 tools/gate.sh
```

The Go steps use the following commands from `go/`. The gate uses installed
lint tools and skips tools that are unavailable. `golangci-lint` reads
`go/.golangci.yml` (the current directory's `.golangci.yml` below).

```sh
go build ./...
go vet ./...
gofumpt -l .
goimports -l .
staticcheck ./...
golangci-lint run ./...
CGO_ENABLED=1 go test -race -count=1 ./...
CGO_ENABLED=1 go test -run '^$' -bench . -benchtime 1x ./...
for pair in linux/arm64 darwin/arm64 windows/amd64 js/wasm linux/s390x; do
  CGO_ENABLED=0 GOOS="${pair%/*}" GOARCH="${pair#*/}" go build ./...
done
CGO_ENABLED=0 GOOS=linux GOARCH=s390x go vet ./...
```

The gate disables network module fetching and uses the local Go toolchain.
The cross builds include big-endian `linux/s390x`. If a C compiler is absent,
the gate runs the tests without the race detector with `CGO_ENABLED=0`.
For the examples and their document checks alone:

```sh
go test -race -run 'Example|Docs' -v ./...
```

## Example

[`go/example_test.go`](../go/example_test.go) has five executable examples,
using the first successful fixture inputs for principal axes, maximum
small-radius Pc, normal interval mass and apsis gap, and the first
`closest_approach` `NoValue` row for errors. Numeric output uses 10 significant
digits. The marked principal-axis and error examples appear below; import
`fmt` and `errors` along with `conjunction` when using these snippets inside
a function. `TestDocsGoHoldsTheExample` checks their code and output against
this document. `TestDocsGoNamesEveryFunction` checks the 30-function table.

```go
p, err := conjunction.Principal2d(1.0, 0.0, 1.0)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("principal_2d: %.10g %.10g %.10g\n", p.VarMajor, p.VarMinor, p.Angle)
```

```go
s1 := conjunction.State[float64]{R: [3]float64{100.0, 200.0, 300.0}, V: [3]float64{1.0, 2.0, 3.0}}
s2 := conjunction.State[float64]{R: [3]float64{101.0, 199.0, 300.5}, V: [3]float64{1.0, 2.0, 3.0}}
_, err := conjunction.ClosestApproach(s1, s2)
fmt.Printf("no value: %t\n", errors.Is(err, conjunction.ErrNoValue))
var detail *conjunction.NoValueError
if errors.As(err, &detail) {
	fmt.Printf("reason: %s\n", detail.Reason)
}
```

<!-- expected output of go/example_test.go -->

```text
principal_2d: 1 1 0
no value: true
reason: the relative velocity is zero
```

## cgo package

The optional package `github.com/ricemath/ricemath-conjunction-rust/go/cgo`
(package name `conjunctioncgo`) returns the Rust results through the C library.
Build the static library from the repository root before building a cgo client:

```sh
cargo build --release -p ricemath-conjunction-capi
```

Then import the package:

```go
import conjunctioncgo "github.com/ricemath/ricemath-conjunction-rust/go/cgo"
```

It requires cgo and a C compiler, and links the static library at
`target/release/libricemath_conjunction_capi.a`. Inputs and results use the
pure Go package's types. For example, call `conjunctioncgo.ClosestApproach(s1, s2)`
with `conjunction.State[float64]` values. The 17 computing functions in the
C header are available with their pure Go names for `float64` and with an
`F32` suffix for `float32`. The 13 functions without a C entry point remain
pure Go only; the cgo package documentation lists them.

Each call owns its error detail record. Errors use the same concrete types,
input names, and `errors.Is` categories as the pure Go package. No error state
is shared between calls. With `CGO_ENABLED=0`, only the cgo package's
documentation is built; use the pure Go functions for those builds.

Agreement tests replay every applicable row of `values.tsv` and
`values_f32.tsv`, plus `data/rtn.tsv` and `data/rtn_f32.tsv` for the three RTN
functions. Both implementations must meet each oracle tolerance, and their
difference must be at most twice that bound. Tests report equal-bit row counts
and check concurrent valid and invalid calls with eight goroutines.

One benchmark run with `go test -run '^$' -bench . -benchtime 1s ./cgo/`
from `go/`, on Intel(R) Xeon(R) CPU @ 2.80GHz, gave:

| Benchmark | ns/op |
|---|---:|
| ClosestApproachGo | 135.9 |
| ClosestApproachCgo | 361.4 |
| Principal2dGo | 19.00 |
| Principal2dCgo | 209.3 |

The benchmarks use the first successful fixture inputs for each function and
exclude fixture loading from the measured time. These timings describe this
run, not a performance guarantee. Choose pure Go by default for portability,
a simpler build, and lower call overhead in these examples. Choose cgo when
you need the Rust results exactly and can build and link the static library.
