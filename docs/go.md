# Go library

`go/` ports every public Rust function to package `conjunction`, using only the standard library. The module path is `ricemath.com/conjunction`.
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

Use Go 1.24 or newer. The module is `ricemath.com/conjunction`, package `conjunction`.
Install it from the module proxy:

```sh
go get ricemath.com/conjunction@latest
```

See [go/README.md](../go/README.md) for the package guide.

Import it with:

```go
import conjunction "ricemath.com/conjunction"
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
| `pc_monte_carlo` | `PcMonteCarlo` |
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
| `normal_interval_u` | `NormalIntervalU` |
| `normal_interval_propagate` | `NormalIntervalPropagate` |
| `normal_centred_u` | `NormalCentredU` |
| `normal_centred_propagate` | `NormalCentredPropagate` |
| `normal_upper_tail_u` | `NormalUpperTailU` |
| `normal_upper_tail_propagate` | `NormalUpperTailPropagate` |
| `normal_upper_quantile_u` | `NormalUpperQuantileU` |
| `normal_upper_quantile_propagate` | `NormalUpperQuantilePropagate` |
| `normal_quantile_u` | `NormalQuantileU` |
| `normal_quantile_propagate` | `NormalQuantilePropagate` |
| `apsis_gap_u` | `ApsisGapU` |
| `apsis_gap_propagate` | `ApsisGapPropagate` |
| `encounter_duration_u` | `EncounterDurationU` |
| `encounter_duration_propagate` | `EncounterDurationPropagate` |
| `pc_chan_u` | `PcChanU` |
| `pc_chan_propagate` | `PcChanPropagate` |
| `pc_foster_u` | `PcFosterU` |
| `pc_foster_propagate` | `PcFosterPropagate` |
| `pc_equal_area_square_u` | `PcEqualAreaSquareU` |
| `pc_equal_area_square_propagate` | `PcEqualAreaSquarePropagate` |
| `pc_small_radius_u` | `PcSmallRadiusU` |
| `pc_small_radius_propagate` | `PcSmallRadiusPropagate` |
| `principal_2d_u` | `Principal2dU` |
| `principal_2d_propagate` | `Principal2dPropagate` |
| `pc_max_small_radius_u` | `PcMaxSmallRadiusU` |
| `pc_max_small_radius_propagate` | `PcMaxSmallRadiusPropagate` |
| `pc_orientation_bounds_u` | `PcOrientationBoundsU` |
| `pc_orientation_bounds_propagate` | `PcOrientationBoundsPropagate` |
| `pc_max_major_axis_u` | `PcMaxMajorAxisU` |
| `pc_max_major_axis_propagate` | `PcMaxMajorAxisPropagate` |
| `pc_max_orientation_scale_u` | `PcMaxOrientationScaleU` |
| `pc_max_orientation_scale_propagate` | `PcMaxOrientationScalePropagate` |
| `pc_small_radius_scaled_u` | `PcSmallRadiusScaledU` |
| `pc_small_radius_scaled_propagate` | `PcSmallRadiusScaledPropagate` |
| `pc_dilution_scales_u` | `PcDilutionScalesU` |
| `pc_dilution_scales_propagate` | `PcDilutionScalesPropagate` |
| `closest_approach_u` | `ClosestApproachU` |
| `closest_approach_propagate` | `ClosestApproachPropagate` |
| `encounter_frame_u` | `EncounterFrameU` |
| `encounter_frame_propagate` | `EncounterFramePropagate` |
| `rtn_frame_u` | `RtnFrameU` |
| `rtn_frame_propagate` | `RtnFramePropagate` |
| `cov_rtn_to_inertial_u` | `CovRtnToInertialU` |
| `cov_rtn_to_inertial_propagate` | `CovRtnToInertialPropagate` |
| `cov_inertial_to_rtn_u` | `CovInertialToRtnU` |
| `cov_inertial_to_rtn_propagate` | `CovInertialToRtnPropagate` |
| `encounter_plane_rtn_u` | `EncounterPlaneRtnU` |
| `encounter_plane_rtn_propagate` | `EncounterPlaneRtnPropagate` |
| `encounter_plane_u` | `EncounterPlaneU` |
| `encounter_plane_propagate` | `EncounterPlanePropagate` |
| `relative_state_rtn_u` | `RelativeStateRtnU` |
| `relative_state_rtn_propagate` | `RelativeStateRtnPropagate` |
| `miss_vector_rtn_u` | `MissVectorRtnU` |
| `miss_vector_rtn_propagate` | `MissVectorRtnPropagate` |
| `mahalanobis_2d_u` | `Mahalanobis2dU` |
| `mahalanobis_2d_propagate` | `Mahalanobis2dPropagate` |
| `ellipsoid_entry_exit_u` | `EllipsoidEntryExitU` |
| `ellipsoid_entry_exit_propagate` | `EllipsoidEntryExitPropagate` |
| `ellipsoid_duration_u` | `EllipsoidDurationU` |
| `ellipsoid_duration_propagate` | `EllipsoidDurationPropagate` |
| `pc_max_orientation_scale_propagate` | `PcMaxOrientationScalePropagate` |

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

## Uncertainty calls

Each plain function above has a `U` call and a `Propagate` call that also report a first-order uncertainty. The plain call is unchanged: same name, signature and result.
The table shows the pairs for `NormalCentred`:

| Plain call | Uncertainty call |
|---|---|
| `NormalCentred(centre, half)` | `NormalCentredU(centre, half)` with `Measured` arguments |
| `NormalCentred(centre, half)` | `NormalCentredPropagate(values, stdDevs, corr)` with slices in plain-call order |

A `Measured[T]` holds `Value` and `StdDev`. `StdDev` is a standard deviation in the unit of `Value`. Use `Exact(v)` for an input with no uncertainty.
`NewMeasured` rejects a standard deviation that is negative, infinite or NaN with an `InvalidInput` error named `std_dev`.
The nominal `Value` of the result has the same bits as the plain call on the same values. `Gradient` lists the partial derivatives of the result in argument order.

A result of type `Uncertain[T]` can carry two further signals:

- `Warning` is nonfatal. Its `Kind` is `near_limit` and its `Input` names the input concerned. The `Value` and `StdDev` are still usable; treat the linear estimate with care.
- `Err` is set when the output has no linear uncertainty. `Value` and `StdDev` are then NaN. The error satisfies `errors.Is(err, conjunction.ErrUnavailable)` and its `Reason` says why. `Unusable` builds such a result.

A call also returns an `error` for invalid input, with the same categories as the plain call.

```go
plain, err := conjunction.NormalCentred(0.5, 2.0)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
centre := conjunction.Measured[float64]{Value: 0.5, StdDev: 0.1}
half := conjunction.Exact(2.0)
u, err := conjunction.NormalCentredU(centre, half)
if err != nil {
	fmt.Printf("error: %v\n", err)
	return
}
fmt.Printf("plain: %.10g\n", plain)
fmt.Printf("value: %.10g\n", u.Value)
fmt.Printf("std_dev: %.10g\n", u.StdDev)
fmt.Printf("warning: %v\n", u.Warning)
bad := conjunction.Unusable[float64]("no linear uncertainty")
fmt.Printf("unavailable: %t\n", errors.Is(bad.Err, conjunction.ErrUnavailable))
```

<!-- expected output of the uncertainty example -->

```text
plain: 0.9269831334
value: 0.9269831334
std_dev: 0.01119892952
warning: near_limit: half
unavailable: true
```

## cgo package

Import `ricemath.com/conjunction/cgo` as `conjunctioncgo`.
It requires cgo and a C compiler. Build the static library from the repository root first:

```sh
cargo build --release -p ricemath-conjunction-capi
```

The package links `target/release/libricemath_conjunction_capi.a` and returns Rust results
through the C library. Its callable bindings cover all 17 C computing functions in float64
and with the suffix `F32` in float32, using the pure Go structs and error types.
The package doc lists the 13 pure Go only functions. Exported functions marshal fields
into typed C structs. Every call owns its output and error record;
`CGO_ENABLED=0` builds only package documentation. Agreement tests replay both precisions'
value and RTN fixtures against their oracles and check eight concurrent callers.

One run of `go test -run '^$' -bench . -benchtime 1s ./cgo/` from `go/`,
on Intel(R) Xeon(R) CPU @ 2.80GHz:

| Benchmark | ns/op |
|---|---:|
| ClosestApproachGo | 258.7 |
| ClosestApproachCgo | 683.4 |
| Principal2dGo | 35.27 |
| Principal2dCgo | 606.3 |

Benchmarks use each function's first good fixture row and exclude fixture loading.
Choose pure Go by default for portability and lower call overhead; choose cgo for exact
Rust results when you can build and link the static library. Timings describe this run only.
