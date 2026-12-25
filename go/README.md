# conjunction, for Go

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

[![Go Reference](https://pkg.go.dev/badge/ricemath.com/conjunction.svg)](https://pkg.go.dev/ricemath.com/conjunction)

Two objects fly in space. Will they hit each other? This library helps you answer that question.
Satellites, rocket stages and pieces of debris move very fast.
A close pass of two of them is a "conjunction".
You give the library the position, the speed and the size of the uncertainty of each object.
The library tells you how close they come, when they come closest, and how likely a hit is.
Satellite operators and flight safety engineers use it to decide if a satellite must move away.
For example, two satellites pass 200 metres apart, and each position is only known to within 100 metres.
The library can tell you that the chance of a hit is small, for example 1 in 10 000. You then decide if that is too high.

This package, `conjunction`, is the Go version of the library. It is a port of the Rust crate `ricemath-conjunction`. It uses only the Go standard library. It needs no cgo and no other module.

## Install

Install the module with `go get ricemath.com/conjunction@v0.1.2`. It is on the module proxy, proxy.golang.org. To build from a checkout of the repository instead, put your program in a folder inside the module `go/` of the checkout, then run it:

```sh
git clone https://github.com/ricemath/ricemath-conjunction.git
cd ricemath-conjunction/go
mkdir myprogram
# put main.go (a copy of a program below) in myprogram/
go run ./myprogram
```

- **Go version:** Go 1.24 or newer (the `go` line of [go.mod](https://github.com/ricemath/ricemath-conjunction/blob/main/go/go.mod)).
- **Platforms:** all platforms that Go supports. The package is pure Go.
- **Import line:**

```go
import conjunction "ricemath.com/conjunction"
```

## Quick start

This program gets a result. It finds the principal axes of a 2D covariance:

```go
import conjunction "ricemath.com/conjunction"
```

## Quick start

This program gets a result. It finds the principal axes of a 2D covariance:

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

This program shows an error. A hard-body radius of 0 is not valid, so `PcFoster` returns an `*InvalidInputError`:

```go
package main

import (
	"errors"
	"fmt"

	conjunction "ricemath.com/conjunction"
)

func main() {
	e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
	_, err := conjunction.PcFoster(e, 0.0)
	var bad *conjunction.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Printf("input %s: %s\n", bad.Name, bad.Reason)
	}
	fmt.Println(errors.Is(err, conjunction.ErrInvalidInput))
	fmt.Println(errors.Is(err, conjunction.ErrNoValue))
}
```

```text
input r: must be finite and greater than 0
true
false
```

## Functions

Use one unit of length (L) and one unit of time (t) in all inputs. Speeds are in L/t, variances are in L², angles are in radians. Probabilities have no unit. Each function works for `float32` and `float64`. The words and the limits are the same as in the other languages.

| Name | Use |
|---|---|
| [`ClosestApproach`](#closestapproach) | Tells you when two objects come closest and how close they get. |
| [`EncounterFrame`](#encounterframe) | Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. |
| [`RtnFrame`](#rtnframe) | Gives you three axes that move with one object: one points away from the centre of the planet, one points along the track, and one is at right angles to the orbit plane. |
| [`CovRtnToInertial`](#covrtntoinertial) | Turns an uncertainty that is given on the radial, transverse and normal axes of one object into the fixed (inertial) axes. |
| [`CovInertialToRtn`](#covinertialtortn) | Turns an uncertainty in the fixed (inertial) axes into the radial, transverse and normal axes of one object. |
| [`EncounterPlaneRtn`](#encounterplanertn) | Does the same work as `EncounterPlane`, but the two covariances are given on the radial, transverse and normal axes of each object. |
| [`RelativeStateRtn`](#relativestatertn) | Shows where object 2 is, and how it moves, as seen from object 1 on the radial, transverse and normal axes. |
| [`MissVectorRtn`](#missvectorrtn) | Gives the vector from object 1 to object 2 at the moment of closest approach, on the radial, transverse and normal axes of object 1. |
| [`EncounterPlane`](#encounterplane) | Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. |
| [`Principal2d`](#principal2d) | Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. |
| [`Mahalanobis2d`](#mahalanobis2d) | Tells you how far the miss point is from the centre, counted in units of the uncertainty. |
| [`PcSmallRadius`](#pcsmallradius) | Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. |
| [`PcFoster`](#pcfoster) | Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. |
| [`PcChan`](#pcchan) | Gives the chance of a hit with a series. |
| [`PcEqualAreaSquare`](#pcequalareasquare) | Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. |
| [`PcMonteCarlo`](#pcmontecarlo) | Counts hits in the possible close passes that you supply, and gives the fraction of hits with a range for the chance of a hit. |
| [`PcMaxSmallRadius`](#pcmaxsmallradius) | Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. |
| [`PcOrientationBounds`](#pcorientationbounds) | Gives the lowest and the highest chance of a hit that you can get when the uncertainty turns in the plane and keeps its size. |
| [`PcMaxMajorAxis`](#pcmaxmajoraxis) | Finds the largest chance of a hit when only the long axis of the uncertainty grows or shrinks. |
| [`PcMaxOrientationScale`](#pcmaxorientationscale) | Finds the largest chance of a hit when the uncertainty can turn and can also grow or shrink. |
| [`PcSmallRadiusScaled`](#pcsmallradiusscaled) | Gives the small-radius chance of a hit when you make the standard deviations `k` times larger or smaller. |
| [`PcDilutionScales`](#pcdilutionscales) | Finds the range of uncertainty sizes for which the chance of a hit stays above a level. |
| [`NormalInterval`](#normalinterval) | Tells you how much of a bell curve lies between two values. |
| [`NormalCentred`](#normalcentred) | Tells you how much of a bell curve lies within a given distance of a centre. |
| [`NormalUpperTail`](#normaluppertail) | Gives the chance that a normal value is larger than `x`, counted in standard deviations. |
| [`NormalUpperQuantile`](#normalupperquantile) | Does the reverse of `NormalUpperTail`: you give a small probability, and it gives the distance in standard deviations that has this chance of being exceeded. |
| [`NormalQuantile`](#normalquantile) | Gives the distance in standard deviations that a normal value stays below with the chance `p`. |
| [`ApsisGap`](#apsisgap) | Tells you if the orbits of two objects can be at the same height at all. |
| [`EncounterDuration`](#encounterduration) | Tells you how long two objects stay inside a screening sphere around one of them. |
| [`EllipsoidEntryExit`](#ellipsoidentryexit) | Tells when one object enters and leaves an ellipsoid (a stretched sphere) around the other object. |
| [`EllipsoidDuration`](#ellipsoidduration) | Tells how long a moving object stays inside an ellipsoid (a stretched sphere) around the other object. |

The types are `Float`, `State`, `Cov3`, `Approach`, `Frame`, `Encounter`, `Principal2` and `PcMax`. The constant `Version` is the version of the Rust crate.

### `ClosestApproach`

- **In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.
- **Call:** `v, err := conjunction.ClosestApproach(s1, s2)`. Signature: `func ClosestApproach[T Float]` with parameters `(s1 State[T], s2 State[T])` that returns `(result, error)`. Write `ClosestApproach[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `V` must not equal the `V` of `s1`. |

- **Result:** `Approach[T]` with fields `T` (time of closest approach after the common time, in t; negative when the objects move apart), `Miss` (smallest distance, in L) and `Speed` (relative speed, in L/t).
- **Errors:** It fails when a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
v, err := conjunction.ClosestApproach(s1, s2)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g\n", v.T, v.Miss, v.Speed)
```

```text
0.06711409396 0.2 14.9
```

- **Method:** It treats both objects as moving on straight lines and finds the time where the distance between them is smallest.

### `EncounterFrame`

- **In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.
- **Call:** `v, err := conjunction.EncounterFrame(s1, s2)`. Signature: `func EncounterFrame[T Float]` with parameters `(s1 State[T], s2 State[T])` that returns `(result, error)`. Write `EncounterFrame[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `V` must not equal the `V` of `s1`. |

- **Result:** `Frame[T]` with three unit vectors `X` (along the miss vector), `Y` (along the relative velocity) and `Z` (`X` cross `Y`). Each is an array of 3 numbers, no unit.
- **Errors:** It fails when a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
v, err := conjunction.EncounterFrame(s1, s2)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g\n", v.X[0], v.X[1], v.X[2])
fmt.Printf("%.10g %.10g %.10g\n", v.Y[0], v.Y[1], v.Y[2])
fmt.Printf("%.10g %.10g %.10g\n", v.Z[0], v.Z[1], v.Z[2])
```

```text
0 0 1
0 -1 0
1 0 -0
```

- **Method:** It builds the axes from the relative velocity and the relative position at the closest time.

### `RtnFrame`

- **In plain words:** Gives you three axes that move with one object: one points away from the centre of the planet, one points along the track, and one is at right angles to the orbit plane. Use it to read an uncertainty in the terms that operators know: radial, transverse and normal (RTN).
- **Call:** `v, err := conjunction.RtnFrame(s)`. Signature: `func RtnFrame[T Float]` with parameters `(s State[T])` that returns `(result, error)`. Write `RtnFrame[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of one object. | All six numbers finite. The position and the velocity must not be parallel. |

- **Result:** `Frame[T]` with three unit vectors `X` (radial), `Y` (transverse) and `Z` (normal). Each is an array of 3 numbers, no unit.
- **Errors:** It fails when `s` has a number that is not finite (the error names `s`), or the position or the angular momentum is zero (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
s := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
v, err := conjunction.RtnFrame(s)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g\n", v.X[0], v.X[1], v.X[2])
fmt.Printf("%.10g %.10g %.10g\n", v.Y[0], v.Y[1], v.Y[2])
fmt.Printf("%.10g %.10g %.10g\n", v.Z[0], v.Z[1], v.Z[2])
```

```text
1 0 0
0 1 0
0 0 1
```

- **Method:** It builds the normal axis from the position and the velocity, then the other two axes from the position and the normal axis.

### `CovRtnToInertial`

- **In plain words:** Turns an uncertainty that is given on the radial, transverse and normal axes of one object into the fixed (inertial) axes. Use it when a covariance comes in RTN form and the rest of your data is inertial.
- **Call:** `v, err := conjunction.CovRtnToInertial(s, c)`. Signature: `func CovRtnToInertial[T Float]` with parameters `(s State[T], c Cov3[T])` that returns `(result, error)`. Write `CovRtnToInertial[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of one object. | All six numbers finite. The position and the velocity must not be parallel. |
| `c` | `Cov3[T]` | L² | Position covariance of the object, on the axes that the function names. | All parts finite. The diagonal is at least 0. |

- **Result:** `Cov3[T]` with fields `Xx`, `Xy`, `Xz`, `Yy`, `Yz` and `Zz`, in L².
- **Errors:** It fails when `s` or `c` is not valid (the error names it; `c` needs finite entries and variances of at least 0), or the frame of `s` has no value (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
s := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
c := conjunction.Cov3[float64]{Xx: 1, Xy: 0.1, Yy: 2, Zz: 3}
v, err := conjunction.CovRtnToInertial(s, c)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g %.10g %.10g %.10g\n", v.Xx, v.Xy, v.Xz, v.Yy, v.Yz, v.Zz)
```

```text
1 0.1 0 2 0 3
```

- **Method:** It builds the RTN frame of `s` and rotates the covariance with it.

### `CovInertialToRtn`

- **In plain words:** Turns an uncertainty in the fixed (inertial) axes into the radial, transverse and normal axes of one object. Use it to compare your covariance with a report in RTN form.
- **Call:** `v, err := conjunction.CovInertialToRtn(s, c)`. Signature: `func CovInertialToRtn[T Float]` with parameters `(s State[T], c Cov3[T])` that returns `(result, error)`. Write `CovInertialToRtn[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of one object. | All six numbers finite. The position and the velocity must not be parallel. |
| `c` | `Cov3[T]` | L² | Position covariance of the object, on the axes that the function names. | All parts finite. The diagonal is at least 0. |

- **Result:** `Cov3[T]` with fields `Xx`, `Xy`, `Xz`, `Yy`, `Yz` and `Zz`, in L².
- **Errors:** It fails when `s` or `c` is not valid (the error names it; `c` needs finite entries and variances of at least 0), or the frame of `s` has no value (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
s := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
c := conjunction.Cov3[float64]{Xx: 1, Xy: 0.1, Yy: 2, Zz: 3}
v, err := conjunction.CovInertialToRtn(s, c)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g %.10g %.10g %.10g\n", v.Xx, v.Xy, v.Xz, v.Yy, v.Yz, v.Zz)
```

```text
1 0.1 0 2 0 3
```

- **Method:** It builds the RTN frame of `s` and rotates the covariance into it.

### `EncounterPlaneRtn`

- **In plain words:** Does the same work as `EncounterPlane`, but the two covariances are given on the radial, transverse and normal axes of each object. Use it when your data come from RTN reports.
- **Call:** `v, err := conjunction.EncounterPlaneRtn(s1, s2, c1_rtn, c2_rtn)`. Signature: `func EncounterPlaneRtn[T Float]` with parameters `(s1 State[T], s2 State[T], c1_rtn Cov3[T], c2_rtn Cov3[T])` that returns `(result, error)`. Write `EncounterPlaneRtn[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `V` must not equal the `V` of `s1`. |
| `c1_rtn` | `Cov3[T]` | L² | Position covariance of object 1 on the RTN axes of its own state. | All parts finite. The diagonal is at least 0. |
| `c2_rtn` | `Cov3[T]` | L² | Position covariance of object 2 on the RTN axes of its own state. | All parts finite. The diagonal is at least 0. |

- **Result:** `Encounter[T]` with fields `Xm`, `Zm` (the miss point, in L) and `Sxx`, `Sxz`, `Szz` (the covariance in the encounter plane, in L²).
- **Errors:** It fails when a state or a covariance is not valid (the error names it), both velocities are equal, or a result is not finite (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
c1_rtn := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
c2_rtn := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
v, err := conjunction.EncounterPlaneRtn(s1, s2, c1_rtn, c2_rtn)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g %.10g %.10g\n", v.Xm, v.Zm, v.Sxx, v.Sxz, v.Szz)
```

```text
0.2 0 2 -3.388131789e-21 2
```

- **Method:** It rotates each covariance from its own RTN axes to the inertial axes, then does the steps of `EncounterPlane`.

### `RelativeStateRtn`

- **In plain words:** Shows where object 2 is, and how it moves, as seen from object 1 on the radial, transverse and normal axes. Use it to see on which side an object passes.
- **Call:** `v, err := conjunction.RelativeStateRtn(s1, s2)`. Signature: `func RelativeStateRtn[T Float]` with parameters `(s1 State[T], s2 State[T])` that returns `(result, error)`. Write `RelativeStateRtn[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `V` must not equal the `V` of `s1`. |

- **Result:** `State[T]`: `R` is the position of object 2 relative to object 1 (L). `V` is the relative velocity (L/t). Both are on the RTN axes of `s1`.
- **Errors:** It fails when `s1` or `s2` is not valid (the error names it), or the frame has no value (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
v, err := conjunction.RelativeStateRtn(s1, s2)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g\n", v.R[0], v.R[1], v.R[2])
fmt.Printf("%.10g %.10g %.10g\n", v.V[0], v.V[1], v.V[2])
```

```text
0 1 0.2
0 -14.9 0
```

- **Method:** It subtracts the two states and projects the difference on the RTN axes of `s1`.

### `MissVectorRtn`

- **In plain words:** Gives the vector from object 1 to object 2 at the moment of closest approach, on the radial, transverse and normal axes of object 1. Use it to see in which direction a miss happens.
- **Call:** `v, err := conjunction.MissVectorRtn(s1, s2)`. Signature: `func MissVectorRtn[T Float]` with parameters `(s1 State[T], s2 State[T])` that returns `(result, error)`. Write `MissVectorRtn[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `V` must not equal the `V` of `s1`. |

- **Result:** `[3]T`: the vector from object 1 to object 2 at the closest approach, on the RTN axes of `s1`, in L.
- **Errors:** It fails when `s1` or `s2` is not valid (the error names it), both velocities are equal, or the frame has no value (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
v, err := conjunction.MissVectorRtn(s1, s2)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g\n", v[0], v[1], v[2])
```

```text
0 0 0.2
```

- **Method:** It finds the closest approach, takes the relative position there, and projects it on the RTN axes of `s1`.

### `EncounterPlane`

- **In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.
- **Call:** `v, err := conjunction.EncounterPlane(s1, s2, c1, c2)`. Signature: `func EncounterPlane[T Float]` with parameters `(s1 State[T], s2 State[T], c1 Cov3[T], c2 Cov3[T])` that returns `(result, error)`. Write `EncounterPlane[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `s1` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 1. | All six numbers finite. |
| `s2` | `State[T]` | `R` in L, `V` in L/t | Position and velocity of object 2, at the same time and in the same frame as `s1`. | All six numbers finite. `V` must not equal the `V` of `s1`. |
| `c1` | `Cov3[T]` | L² | Position covariance of object 1, in the frame of its state. | All parts finite. The diagonal is at least 0. |
| `c2` | `Cov3[T]` | L² | Position covariance of object 2, in the frame of its state. | All parts finite. The diagonal is at least 0. |

- **Result:** `Encounter[T]` with fields `Xm`, `Zm` (the miss point, in L) and `Sxx`, `Sxz`, `Szz` (the covariance in the encounter plane, in L²).
- **Errors:** It fails when a state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`), both velocities are equal, or a result is not finite (`NoValue`). A covariance of zero is accepted here, but the probability functions then reject the result.
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
s1 := conjunction.State[float64]{R: [3]float64{7000, 0, 0}, V: [3]float64{0, 7.5, 0}}
s2 := conjunction.State[float64]{R: [3]float64{7000, 1, 0.2}, V: [3]float64{0, -7.4, 0}}
c1 := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
c2 := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
v, err := conjunction.EncounterPlane(s1, s2, c1, c2)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g %.10g %.10g\n", v.Xm, v.Zm, v.Sxx, v.Sxz, v.Szz)
```

```text
0.2 0 2 0 2
```

- **Method:** It adds the two covariances, projects them on the encounter plane, and reads the miss point in the axes of the encounter frame.

### `Principal2d`

- **In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.
- **Call:** `v, err := conjunction.Principal2d(sxx, sxy, syy)`. Signature: `func Principal2d[T Float]` with parameters `(sxx T, sxy T, syy T)` that returns `(result, error)`. Write `Principal2d[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `sxx` | `T` | L² | Variance on the first axis. | Finite and at least 0. |
| `sxy` | `T` | L² | Covariance of the two axes. | Finite. `sxy²` must not be more than `sxx * syy`. |
| `syy` | `T` | L² | Variance on the second axis. | Finite and at least 0. |

- **Result:** `Principal2[T]` with fields `VarMajor` (the larger eigenvalue, in L²), `VarMinor` (the smaller eigenvalue, at least 0, in L²) and `Angle` (direction of the long axis, in radians, above −π/2 and up to π/2).
- **Errors:** It fails when `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
sxx := 4.0
sxy := 1.0
syy := 2.0
v, err := conjunction.Principal2d(sxx, sxy, syy)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g %.10g\n", v.VarMajor, v.VarMinor, v.Angle)
```

```text
4.414213562 1.585786438 0.3926990817
```

- **Method:** It solves the eigenvalue problem of the 2 x 2 matrix with a stable closed form.

### `Mahalanobis2d`

- **In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.
- **Call:** `v, err := conjunction.Mahalanobis2d(e)`. Signature: `func Mahalanobis2d[T Float]` with parameters `(e Encounter[T])` that returns `(result, error)`. Write `Mahalanobis2d[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |

- **Result:** `T`: the distance in standard deviations, no unit.
- **Errors:** It fails when a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
v, err := conjunction.Mahalanobis2d(e)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.1414213562
```

- **Method:** It computes the square root of the miss vector times the inverse covariance times the miss vector.

### `Mahalanobis3d`

- **In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.
- **Call:** `d, err := conjunction.Mahalanobis3d(r1, r2, c1, c2)`. Signature: `func Mahalanobis3d[T Float]` with parameters `(r1, r2 [3]T, c1, c2 Cov3[T])` that returns `(T, error)`. Write `Mahalanobis3d[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1`, `r2` | `[3]T` | L | Positions of the two objects in one frame. | All parts finite. |
| `c1`, `c2` | `Cov3[T]` | L² | Position covariances in the same frame. | All parts finite. `c1 + c2` positive definite. |

- **Result:** `T`: the distance in standard deviations, no unit.
- **Errors:** It fails when a part of `r1`, `r2`, `c1` or `c2` is not finite (the error names the argument, in this order), or `c1 + c2` is not positive definite (the name is `c2`), or the result is above the largest value (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
c := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
d, err := conjunction.Mahalanobis3d([3]float64{0, 0, 0}, [3]float64{3, 4, 0}, c, c)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", d)
```

```text
3.535533906
```

- **Method:** It computes `sqrt(r^T C^-1 r)` with `r = r2 - r1` and `C = c1 + c2`, by a Cholesky factor and a forward solve. It forms no inverse.

### `Mahalanobis3dCombined`

- **In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.
- **Call:** `d, err := conjunction.Mahalanobis3dCombined(r, c)`. Signature: `func Mahalanobis3dCombined[T Float]` with parameters `(r [3]T, c Cov3[T])` that returns `(T, error)`. Write `Mahalanobis3dCombined[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r` | `[3]T` | L | Relative position. | All parts finite. |
| `c` | `Cov3[T]` | L² | Combined position covariance. | All parts finite. Positive definite. |

- **Result:** `T`: the distance in standard deviations, no unit.
- **Errors:** It fails when a part of `r` or `c` is not finite, or `c` is not positive definite (the name is `r` or `c`), or the result is above the largest value (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
c := conjunction.Cov3[float64]{Xx: 4, Yy: 1, Zz: 1}
d, err := conjunction.Mahalanobis3dCombined([3]float64{2, 0, 0}, c)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", d)
```

```text
1
```

- **Method:** It is `Mahalanobis3d` for one combined covariance: `sqrt(r^T C^-1 r)`.

### `Mahalanobis3dBatch`

- **In plain words:** Computes the three-dimensional distance in standard deviations for many pairs in one call. Use it to screen a catalogue.
- **Call:** `err := conjunction.Mahalanobis3dBatch(r1, r2, c1, c2, out)`. Signature: `func Mahalanobis3dBatch[T Float]` with parameters `(r1, r2 [][3]T, c1, c2 []Cov3[T], out []Result3[T])` that returns `error``. Write `Mahalanobis3dBatch[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `r1`, `r2` | `[][3]T` | L | Positions, one per pair. | Same length. |
| `c1`, `c2` | `[]Cov3[T]` | L² | Covariances, one per pair. | Same length as `r1`. |
| `out` | `[]Result3[T]` | | Written by the function: `Value` and `Err` for each pair. | Same length as `r1`. |

- **Result:** `error`: nil, and `out[i]` holds the value or the error of pair `i` (`Result3` has `Value` and `Err`).
- **Errors:** A `*BatchError` names the first slice with a wrong length (`Argument`, `Expected`, `Actual`) and nothing is written. Each pair has the errors of `Mahalanobis3d` in its `Err`.
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
c := conjunction.Cov3[float64]{Xx: 1, Yy: 1, Zz: 1}
out := make([]conjunction.Result3[float64], 1)
err := conjunction.Mahalanobis3dBatch([][3]float64{{0, 0, 0}}, [][3]float64{{0, 0, 2}},
	[]conjunction.Cov3[float64]{c}, []conjunction.Cov3[float64]{c}, out)
if err != nil || out[0].Err != nil {
	fmt.Println(err, out[0].Err)
	return
}
fmt.Printf("%.10g\n", out[0].Value)
```

```text
1.414213562
```

- **Method:** It calls `Mahalanobis3d` for each pair. It uses no SIMD.

### `Mahalanobis3dTail`

- **In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.
- **Call:** `p, err := conjunction.Mahalanobis3dTail(d)`. Signature: `func Mahalanobis3dTail[T Float]` with parameters `(d T)` that returns `(T, error)`. Write `Mahalanobis3dTail[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `d` | `T` | none | Distance in standard deviations. | Finite and at least 0. |

- **Result:** `T`: the chance, from 0 to 1, that a three-dimensional normal error is at least `d` long. It is not a collision probability; use `PcFoster` for that.
- **Errors:** It fails when `d` is not finite or is less than 0 (the name is `d`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
p, err := conjunction.Mahalanobis3dTail(2.0)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", p)
```

```text
0.2614641299
```

- **Method:** It computes `erfc(d / sqrt 2) + sqrt(2 / pi) d exp(-d^2 / 2)`.

### `PcSmallRadius`

- **In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.
- **Call:** `v, err := conjunction.PcSmallRadius(e, r)`. Signature: `func PcSmallRadius[T Float]` with parameters `(e Encounter[T], r T)` that returns `(result, error)`. Write `PcSmallRadius[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** `T`: the probability of collision, no unit.
- **Errors:** It fails when a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
v, err := conjunction.PcSmallRadius(e, r)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.002475124584
```

- **Method:** It multiplies the area of the disk by the Gaussian density at the miss point.

### `PcFoster`

- **In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.
- **Call:** `v, err := conjunction.PcFoster(e, r)`. Signature: `func PcFoster[T Float]` with parameters `(e Encounter[T], r T)` that returns `(result, error)`. Write `PcFoster[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** `T`: the probability of collision, from 0 to 1, no unit.
- **Errors:** It fails when an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
v, err := conjunction.PcFoster(e, r)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.002472064143
```

- **Method:** It integrates the Gaussian density over the disk with Gauss-Legendre quadrature, with breaks where the integrand changes fast.

### `PcChan`

- **In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.
- **Call:** `v, err := conjunction.PcChan(e, r)`. Signature: `func PcChan[T Float]` with parameters `(e Encounter[T], r T)` that returns `(result, error)`. Write `PcChan[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** `T`: the probability of collision, from 0 to 1, no unit.
- **Errors:** It fails when an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
v, err := conjunction.PcChan(e, r)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.002472064143
```

- **Method:** It replaces the disk by a disk of equal area in a round uncertainty and sums a series for the result.

### `PcEqualAreaSquare`

- **In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.
- **Call:** `v, err := conjunction.PcEqualAreaSquare(e, r)`. Signature: `func PcEqualAreaSquare[T Float]` with parameters `(e Encounter[T], r T)` that returns `(result, error)`. Write `PcEqualAreaSquare[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** `T`: the probability of collision, from 0 to 1, no unit.
- **Errors:** It fails when an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
v, err := conjunction.PcEqualAreaSquare(e, r)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.002471919961
```

- **Method:** It replaces the disk by a square of equal area and uses the exact normal mass on each side.

### `PcMonteCarlo`

- **In plain words:** Counts hits in the possible close passes that you supply. It gives the fraction of hits and a range for the chance of a hit. Use it to check the other `Pc` functions, or when the uncertainty is not a simple 2-D bell curve.
- **Call:** `v, err := conjunction.PcMonteCarlo(relative, covariance, r, normals, alpha)`. Signature: `func PcMonteCarlo[T Float]` with parameters `(relative State[T], covariance [6][6]T, r T, normals []T, alpha T)` that returns `(MonteCarlo[T], error)`. Write `PcMonteCarlo[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `relative` | `State[T]` | `R` in L, `V` in L/t | Mean relative state at one time. | All six values finite. |
| `covariance` | `[6][6]T` | L², L²/t, L²/t² | Symmetric covariance, ordered `rx ry rz vx vy vz`. | Finite, symmetric, and Cholesky elimination must give no negative pivot. A zero pivot needs zero residuals. |
| `r` | `T` | L | Combined hard-body radius. | Finite and greater than 0. |
| `normals` | `[]T` | none | Six independent standard normal draws for each sample. | Finite. The length is a nonzero multiple of 6. At most 2^53 samples (2^24 for `float32`). |
| `alpha` | `T` | none | Two-sided chance that the range misses the true probability. | Finite, greater than 0 and less than 1. |

- **Result:** `MonteCarlo[T]` with `Hits` and `Samples` (counts), `Pc` (`Hits / Samples`) and `Interval` (lower and upper bound, both from 0 to 1). A draw is a hit when the smallest distance on the straight relative path, over all time, is less than `r`.
- **Errors:** `InvalidInputError` names the first bad argument in call order: `relative`, `covariance`, `r`, `normals`, `alpha`. `NoValueError` means a value is not finite. The function adds no noise to a matrix that is nearly singular, so rounding can make it fail. Use `errors.Is` and `errors.As` (see [Errors](#errors)).
- **Example:**

```go
mean := conjunction.State[float64]{V: [3]float64{0, 1, 0}}
var covariance [6][6]float64
draws := make([]float64, 12) // two draws of zeros, not a random experiment
v, err := conjunction.PcMonteCarlo(mean, covariance, 1.0, draws, 0.05)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Println(v.Hits, v.Samples, v.Pc, v.Interval)
```

```text
2 2 1 [0.03967720868007929 1]
```

- **Method:** It makes each state as `m + L z` with the Cholesky factor `L`. The range is `Pc` plus or minus `sqrt(ln(2/alpha) / (2 n))`, cut to `[0, 1]`. It is a conservative binomial bound and needs independent draws. The function has no random generator.

### `PcMaxSmallRadius`

- **In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.
- **Call:** `v, err := conjunction.PcMaxSmallRadius(e, r)`. Signature: `func PcMaxSmallRadius[T Float]` with parameters `(e Encounter[T], r T)` that returns `(result, error)`. Write `PcMaxSmallRadius[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** `PcMax[T]` with fields `Pc` (the largest probability, no unit) and `K` (the scale of the standard deviations where it happens, no unit).
- **Errors:** It fails when an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
v, err := conjunction.PcMaxSmallRadius(e, r)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g\n", v.Pc, v.K)
```

```text
0.09196986029 0.1
```

- **Method:** It scales the covariance by `k^2` and finds the `k` that gives the largest small-radius probability.

### `PcOrientationBounds`

- **In plain words:** Gives the lowest and the highest chance of a hit that you can get when the uncertainty turns in the plane and keeps its size. Use it when the direction of the uncertainty is not well known.
- **Call:** `v, err := conjunction.PcOrientationBounds(e, r)`. Signature: `func PcOrientationBounds[T Float]` with parameters `(e Encounter[T], r T)` that returns `(result, error)`. Write `PcOrientationBounds[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** `[2]T`: the lowest probability (index 0) and the highest probability (index 1) over all turns of the covariance, no unit.
- **Errors:** It fails when `e` or `r` is not valid (the error names the field or `r`), or a value is not finite or an eigenvalue is zero (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
v, err := conjunction.PcOrientationBounds(e, r)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g\n", v[0], v[1])
```

```text
0.002475124584 0.002475124584
```

- **Method:** It keeps the two principal variances and finds the extreme probabilities when the covariance turns.

### `PcMaxMajorAxis`

- **In plain words:** Finds the largest chance of a hit when only the long axis of the uncertainty grows or shrinks. Use it to see the worst case for an error in the long axis.
- **Call:** `v, err := conjunction.PcMaxMajorAxis(e, r)`. Signature: `func PcMaxMajorAxis[T Float]` with parameters `(e Encounter[T], r T)` that returns `(result, error)`. Write `PcMaxMajorAxis[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** `PcMax[T]` with fields `Pc` (the largest probability, no unit) and `K` (the scale of the standard deviations where it happens, no unit).
- **Errors:** It fails when `e` or `r` is not valid (the error names the field or `r`), or the miss distance is zero so there is no maximum (`NoValue`), or the iteration does not converge (`NoConvergence`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
v, err := conjunction.PcMaxMajorAxis(e, r)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g\n", v.Pc, v.K)
```

```text
0.01072204856 0.1414213562
```

- **Method:** It scales the covariance along its major axis and finds the scale with the largest probability.

### `PcMaxOrientationScale`

- **In plain words:** Finds the largest chance of a hit when the uncertainty can turn and can also grow or shrink. Use it for the worst case when you doubt both the direction and the size of the uncertainty.
- **Call:** `v, err := conjunction.PcMaxOrientationScale(e, r)`. Signature: `func PcMaxOrientationScale[T Float]` with parameters `(e Encounter[T], r T)` that returns `(result, error)`. Write `PcMaxOrientationScale[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |

- **Result:** `PcMax[T]` with fields `Pc` (the largest probability, no unit) and `K` (the scale of the standard deviations where it happens, no unit).
- **Errors:** It fails when `e` or `r` is not valid (the error names the field or `r`), or the miss distance is zero so there is no maximum (`NoValue`), or the iteration does not converge (`NoConvergence`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
v, err := conjunction.PcMaxOrientationScale(e, r)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g\n", v.Pc, v.K)
```

```text
0.09196986029 0.1
```

- **Method:** It combines the search over the orientation with the search over the scale.

### `PcSmallRadiusScaled`

- **In plain words:** Gives the small-radius chance of a hit when you make the standard deviations `k` times larger or smaller. Use it to see how sensitive the answer is to the size of the uncertainty.
- **Call:** `v, err := conjunction.PcSmallRadiusScaled(e, r, k)`. Signature: `func PcSmallRadiusScaled[T Float]` with parameters `(e Encounter[T], r T, k T)` that returns `(result, error)`. Write `PcSmallRadiusScaled[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |
| `k` | `T` | none | Scale of the standard deviations. The covariance scales by `k²`. | Finite and greater than 0. |

- **Result:** `T`: the small-radius probability of collision for the scaled covariance, no unit.
- **Errors:** It fails when `e`, `r` or `k` is not valid (the error names it), or the result is not finite (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
k := 1.5
v, err := conjunction.PcSmallRadiusScaled(e, r, k)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.001106183797
```

- **Method:** It scales the covariance by `k²` and applies the small-radius formula.

### `PcDilutionScales`

- **In plain words:** Finds the range of uncertainty sizes for which the chance of a hit stays above a level. The chance of a hit falls when the uncertainty is very large (dilution). Use it to see if a low probability comes from a large uncertainty.
- **Call:** `v, err := conjunction.PcDilutionScales(e, r, threshold)`. Signature: `func PcDilutionScales[T Float]` with parameters `(e Encounter[T], r T, threshold T)` that returns `(result, error)`. Write `PcDilutionScales[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `e` | `Encounter[T]` | `Xm`, `Zm` in L; `Sxx`, `Sxz`, `Szz` in L² | Miss point and covariance in the encounter plane. | All fields finite. `Sxx` and `Szz` greater than 0. `Sxx * Szz - Sxz²` greater than 0. |
| `r` | `T` | L | Hard-body radius. | Finite and greater than 0. |
| `threshold` | `T` | none | Probability level. | Finite and greater than 0. It must not be more than the largest probability. |

- **Result:** `[2]T`: the lower scale (index 0) and the upper scale (index 1) of the standard deviations where the probability equals `threshold`.
- **Errors:** It fails when `e`, `r` or `threshold` is not valid (the error names it), `threshold` is more than the largest probability (`NoValue`), or the iteration does not converge (`NoConvergence`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
e := conjunction.Encounter[float64]{Xm: 0.2, Zm: 0, Sxx: 2, Sxz: 0, Szz: 2}
r := 0.1
threshold := 0.001
v, err := conjunction.PcDilutionScales(e, r, threshold)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g\n", v[0], v[1])
```

```text
0.03641316688 1.577967013
```

- **Method:** It finds the two scales where the small-radius probability crosses the level, one on each side of its maximum.

### `NormalInterval`

- **In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.
- **Call:** `v, err := conjunction.NormalInterval(lo, hi)`. Signature: `func NormalInterval[T Float]` with parameters `(lo T, hi T)` that returns `(result, error)`. Write `NormalInterval[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `lo` | `T` | standard deviations | Lower bound of the interval. | Not NaN. Can be `-Inf`. |
| `hi` | `T` | standard deviations | Upper bound of the interval. | Not NaN. Can be `+Inf`. Must not be less than `lo`. |

- **Result:** `T`: the probability mass of the standard normal curve between `lo` and `hi`, from 0 to 1.
- **Errors:** It fails when `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
lo := -1.0
hi := 1.0
v, err := conjunction.NormalInterval(lo, hi)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.6826894921
```

- **Method:** It uses the error function in a stable form, so tails and short intervals keep their digits.

### `NormalCentred`

- **In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.
- **Call:** `v, err := conjunction.NormalCentred(centre, half)`. Signature: `func NormalCentred[T Float]` with parameters `(centre T, half T)` that returns `(result, error)`. Write `NormalCentred[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `centre` | `T` | standard deviations | Centre of the interval. | Finite. |
| `half` | `T` | standard deviations | Half width of the interval. | At least 0. |

- **Result:** `T`: the probability mass of the standard normal curve between `centre - half` and `centre + half`, from 0 to 1.
- **Errors:** It fails when `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
centre := 0.5
half := 1.5
v, err := conjunction.NormalCentred(centre, half)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.8185946141
```

- **Method:** It uses the error function in a stable form with the centre and the half width, so it forms no two near-equal bounds.

### `NormalUpperTail`

- **In plain words:** Gives the chance that a normal value is larger than `x`, counted in standard deviations. Use it to turn a distance in standard deviations into a probability.
- **Call:** `v, err := conjunction.NormalUpperTail(x)`. Signature: `func NormalUpperTail[T Float]` with parameters `(x T)` that returns `(result, error)`. Write `NormalUpperTail[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `x` | `T` | standard deviations | Point on the standard normal curve. | Not NaN. |

- **Result:** `T`: the probability that a standard normal value is more than `x`, from 0 to 1.
- **Errors:** It fails when `x` is NaN (the error names `x`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
x := 1.96
v, err := conjunction.NormalUpperTail(x)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.02499789515
```

- **Method:** It uses the same stable series and tail function as `NormalInterval`, so small tails keep their digits.

### `NormalUpperQuantile`

- **In plain words:** Does the reverse of `NormalUpperTail`: you give a small probability, and it gives the distance in standard deviations that has this chance of being exceeded.
- **Call:** `v, err := conjunction.NormalUpperQuantile(q)`. Signature: `func NormalUpperQuantile[T Float]` with parameters `(q T)` that returns `(result, error)`. Write `NormalUpperQuantile[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `q` | `T` | none | Upper-tail probability. | Greater than 0 and less than 1. |

- **Result:** `T`: the value `x`, in standard deviations, for which the upper-tail probability is `q`.
- **Errors:** It fails when `q` is not greater than 0 and less than 1 (the error names `q`), or the refinement does not converge in eight steps (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
q := 0.025
v, err := conjunction.NormalUpperQuantile(q)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
1.959963985
```

- **Method:** It starts from an approximation of the inverse and refines it with a fixed number of steps.

### `NormalQuantile`

- **In plain words:** Gives the distance in standard deviations that a normal value stays below with the chance `p`. Use it to find the size of a confidence interval.
- **Call:** `v, err := conjunction.NormalQuantile(p)`. Signature: `func NormalQuantile[T Float]` with parameters `(p T)` that returns `(result, error)`. Write `NormalQuantile[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `p` | `T` | none | Cumulative probability. | Greater than 0 and less than 1. |

- **Result:** `T`: the value `x`, in standard deviations, for which the probability of a smaller value is `p`.
- **Errors:** It fails when `p` is not greater than 0 and less than 1 (the error names `p`), or the refinement does not converge (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
p := 0.975
v, err := conjunction.NormalQuantile(p)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
1.959963985
```

- **Method:** It uses the upper quantile of `1 - p`.

### `ApsisGap`

- **In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.
- **Call:** `v, err := conjunction.ApsisGap(a1, e1, a2, e2)`. Signature: `func ApsisGap[T Float]` with parameters `(a1 T, e1 T, a2 T, e2 T)` that returns `(result, error)`. Write `ApsisGap[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `a1` | `T` | L | Semi-major axis of orbit 1. | Finite and greater than 0. |
| `e1` | `T` | none | Eccentricity of orbit 1. | Finite, at least 0 and less than 1. |
| `a2` | `T` | L | Semi-major axis of orbit 2. | Finite and greater than 0. |
| `e2` | `T` | none | Eccentricity of orbit 2. | Finite, at least 0 and less than 1. |

- **Result:** `T`: the signed gap between the apsis distances of the two orbits, in L.
- **Errors:** It fails when an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input), or the gap is not finite (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
a1 := 7000.0
e1 := 0.001
a2 := 7100.0
e2 := 0.002
v, err := conjunction.ApsisGap(a1, e1, a2, e2)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
78.8
```

- **Method:** It subtracts the lowest of the two highest points from the highest of the two lowest points of the orbits.

### `EncounterDuration`

- **In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.
- **Call:** `v, err := conjunction.EncounterDuration(miss, speed, d)`. Signature: `func EncounterDuration[T Float]` with parameters `(miss T, speed T, d T)` that returns `(result, error)`. Write `EncounterDuration[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `miss` | `T` | L | Miss distance. | Finite and at least 0. |
| `speed` | `T` | L/t | Relative speed. | Finite and greater than 0. |
| `d` | `T` | L | Radius of the screening sphere. | Finite and greater than 0. |

- **Result:** `T`: the time that the path stays inside the sphere, in t. It is 0 when the path does not enter the sphere.
- **Errors:** It fails when `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
miss := 0.2
speed := 14.9
d := 1.0
v, err := conjunction.EncounterDuration(miss, speed, d)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.1315162278
```

- **Method:** It finds the length of the chord of the sphere on a straight path and divides it by the speed.

### `EllipsoidEntryExit`

- **In plain words:** Tells when one object enters and leaves an ellipsoid (a stretched sphere) around the other object. Use it for a screening volume that is longer in one direction.
- **Call:** `v, err := conjunction.EllipsoidEntryExit(dr, dv, axes)`. Signature: `func EllipsoidEntryExit[T Float]` with parameters `(dr [3]T, dv [3]T, axes [3]T)` that returns `(result, error)`. Write `EllipsoidEntryExit[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dr` | `[3]T` | L | Relative position of the two objects. | All three numbers finite. |
| `dv` | `[3]T` | L/t | Relative velocity of the two objects. | All three numbers finite. Not all 0. |
| `axes` | `[3]T` | L | Semi-axes of the ellipsoid. | All three finite and greater than 0. |

- **Result:** `[2]T`: the time of entry (index 0) and the time of exit (index 1), in t, counted from the common time.
- **Errors:** It fails when an input is not valid (the error names it), the relative velocity is 0, or the path misses the ellipsoid (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
dr := [3]float64{-10, 0.5, 0}
dv := [3]float64{10, 0, 0}
axes := [3]float64{1, 1, 1}
v, err := conjunction.EllipsoidEntryExit(dr, dv, axes)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g %.10g\n", v[0], v[1])
```

```text
0.9133974596 1.08660254
```

- **Method:** It solves the quadratic equation of a straight path and an ellipsoid.

### `EllipsoidDuration`

- **In plain words:** Tells how long a moving object stays inside an ellipsoid (a stretched sphere) around the other object. Use it to see how long a screening volume is in use.
- **Call:** `v, err := conjunction.EllipsoidDuration(dr, dv, axes)`. Signature: `func EllipsoidDuration[T Float]` with parameters `(dr [3]T, dv [3]T, axes [3]T)` that returns `(result, error)`. Write `EllipsoidDuration[float32]` for single precision.
- **Inputs:**

| Name | Type | Unit | Meaning | Limits |
|---|---|---|---|---|
| `dr` | `[3]T` | L | Relative position of the two objects. | All three numbers finite. |
| `dv` | `[3]T` | L/t | Relative velocity of the two objects. | All three numbers finite. Not all 0. |
| `axes` | `[3]T` | L | Semi-axes of the ellipsoid. | All three finite and greater than 0. |

- **Result:** `T`: the time inside the ellipsoid, in t. It is 0 for a miss or a tangent path.
- **Errors:** It fails when an input is not valid (the error names it), or the relative velocity is 0 (`NoValue`).
  Use `errors.Is` to test the category and `errors.As` to read the details (see [Errors](#errors)).
- **Example:**

```go
dr := [3]float64{-10, 0.5, 0}
dv := [3]float64{10, 0, 0}
axes := [3]float64{1, 1, 1}
v, err := conjunction.EllipsoidDuration(dr, dv, axes)
if err != nil {
	fmt.Println(err)
	return
}
fmt.Printf("%.10g\n", v)
```

```text
0.1732050808
```

- **Method:** It finds the entry and exit times and gives their difference.

## Errors

A computing function returns `(result, error)`. Check the error before you use the result. There are three categories:

| Category | Test with `errors.Is` | Type for `errors.As` | Fields | What to do |
|---|---|---|---|---|
| An input is wrong. | `ErrInvalidInput` | `*InvalidInputError` | `Name`, `Reason` | Correct the input that `Name` gives. |
| The inputs are valid, but the answer is not a finite number. | `ErrNoValue` | `*NoValueError` | `Reason` | Check the geometry. For example, the two velocities must not be equal. |
| An iteration did not finish. | `ErrNoConvergence` | `*NoConvergenceError` | `Reason` | Change the input a little, or use another method. |

```go
if errors.Is(err, conjunction.ErrInvalidInput) {
	var bad *conjunction.InvalidInputError
	if errors.As(err, &bad) {
		fmt.Println(bad.Name, bad.Reason)
	}
}
```

## Number types

- `Float` is the type set `~float32 | ~float64`. Every function is generic over it. Go finds `T` from the arguments. Write `PcFoster[float32]` with the same arguments to choose single precision.
- `State[T]` has `R` and `V`, each `[3]T`. `Cov3[T]` has `Xx`, `Xy`, `Xz`, `Yy`, `Yz`, `Zz`. `Encounter[T]` has `Xm`, `Zm`, `Sxx`, `Sxz`, `Szz`.
- `Approach[T]` has `T`, `Miss`, `Speed`. `Frame[T]` has `X`, `Y`, `Z`, each `[3]T`. `Principal2[T]` has `VarMajor`, `VarMinor`, `Angle`. `PcMax[T]` has `Pc`, `K`.
- A struct does no check when you fill it. The function checks the numbers when you call it.
- With `float32`, the calculation runs in `float64` steps and the result is rounded to `float32`. A `float32` result can differ from the `float64` result in the last digits.

## Accuracy

The library was compared with 1500 reference values. Independent software made them: mpmath at 60 digits, and numpy and scipy. The largest error is 0.81 times `EPSILON * scale`. `EPSILON` is the size of one rounding step of the number type, and `scale` grows when the input is hard to compute. This is not a relative error and not a count of last digits.

The Go functions take the same steps as the Rust code. The `math` functions of Go are not the Rust `libm` algorithms. Go results are not bit-identical to Rust results and can differ in the last bits. The Go tests hold each reference result within the tolerance of its case. These checks cover the cases that were tested. They are not an error bound for every input.

The batch functions `apsis_gap_batch`, `encounter_duration_batch` and `batch_kernel` are in the Rust library only. `Mahalanobis3dBatch` is in Go.

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, pc_equal_area_square_u, pc_equal_area_square_propagate

## Release notes

Newest first. Only what a Go user can see.

- **Go, version 0.1.2.** The module `ricemath.com/conjunction` v0.1.2 is on the module proxy, so `go get ricemath.com/conjunction@v0.1.2` works. It holds all functions of this page. Version 0 makes no promise that the interface stays the same.
- **Rust 0.1.1 (2026-12-08)** and **Rust 0.1.0 (2026-12-07)**: the crate on crates.io. The Go package follows its functions.

See the full [CHANGELOG.md](https://github.com/ricemath/ricemath-conjunction/blob/main/CHANGELOG.md).

## Help

Report a fault or ask a question on the [issues page](https://github.com/ricemath/ricemath-conjunction/issues).

## Technical notes

- Each release will be the git tag `go/vX.Y.Z`. The Go version file is [go/CHANGELOG.md](https://github.com/ricemath/ricemath-conjunction/blob/main/go/CHANGELOG.md). More notes for maintainers are in [docs/go.md](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/go.md).
- Reference pages: https://pkg.go.dev/ricemath.com/conjunction
- Licence: MIT OR Apache-2.0. See [LICENSE-MIT](https://github.com/ricemath/ricemath-conjunction/blob/main/go/LICENSE-MIT) and [LICENSE-APACHE](https://github.com/ricemath/ricemath-conjunction/blob/main/go/LICENSE-APACHE).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
