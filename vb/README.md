# ricemath-conjunction for Visual Basic

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-conjunction/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP](https://github.com/ricemath/ricemath-conjunction/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-conjunction/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-conjunction/blob/main/vb/README.md)

This library helps you study a close pass of two objects in space.
Give it their positions, velocities and position uncertainties.
It finds the closest pass and the chance of a collision.
You supply the states and covariances. The library does not propagate orbits.

This page is for Visual Basic (VB.NET) on .NET 10 or later.
It calls the assembly `RiceMath.Conjunction`, which is the C# package of this library.
VBA in Office (macros in Excel and other Office programs) is not covered here.
For Excel, read the [Excel page](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md).

## Install

Install the C# package with `dotnet add package RiceMath.Conjunction --version 0.1.2`. If the registry does not have this version, build it from the source. Build the C library, then add a project reference to the C# assembly:

```sh
cargo build --release -p ricemath-conjunction-capi
```

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Conjunction.csproj" />
</ItemGroup>
```

Set the environment variable `RICEMATH_CONJUNCTION_LIB` to the file of the built C library.
The file is `libricemath_conjunction_capi.so` on Linux, `libricemath_conjunction_capi.dylib` on macOS
and `ricemath_conjunction_capi.dll` on Windows. The folder is `target/release/`.
Use `Option Strict On` and `Option Explicit On` in your project.

## Quick start

This complete program uses kilometres and seconds. Covariances use square kilometres.
It also reads a result with a standard deviation, and it catches one rejected input.

```vb
Imports System.Globalization
Imports RiceMath.Conjunction

Module Example
    Sub Main()
        Dim first As New State(New Vec3(7000, 0, 0), New Vec3(0, 7.5, 0))
        Dim second As New State(New Vec3(7000.1, 0.5, -0.2), New Vec3(0, -7.4, 0.3))
        Dim covariance As New Cov3(1, 0, 0, 1, 0, 1)
        Dim approach As Approach = Conjunction.ClosestApproach(first, second)
        Dim plane As Encounter = Conjunction.EncounterPlane(first, second, covariance, covariance)
        Console.WriteLine("time: " & approach.T.ToString("G6", CultureInfo.InvariantCulture) & " s")
        Console.WriteLine("miss: " & approach.Miss.ToString("G6", CultureInfo.InvariantCulture) & " km")
        Console.WriteLine("Pc: " & Conjunction.PcFoster(plane, 0.3).ToString("G6", CultureInfo.InvariantCulture))
        Dim reading As MeasuredResult = Conjunction.PcFoster(
            New MeasuredEncounter(New Measured(3.0, 0.1), New Measured(0.0, 0.1), New Measured(4.0, 0.2), Measured.Exact(0.0), New Measured(1.0, 0.05)),
            New Measured(0.5, 0.01))
        Console.WriteLine("Pc with deviation: " & reading.Value.ToString("G6", CultureInfo.InvariantCulture) & " +/- " & reading.StdDev.ToString("G3", CultureInfo.InvariantCulture))
        Try
            Conjunction.NormalInterval(2.0, 1.0)
        Catch ex As ConjunctionException
            Console.WriteLine(ex.Kind.ToString() & " " & ex.Field)
        End Try
    End Sub
End Module
```

Output:

```text
time: 0.0338136 s
miss: 0.214616 km
Pc: 0.0219969
Pc with deviation: 0.0198679 +/- 0.00182
InvalidInput hi
```

## Errors

Catch `ConjunctionException`. `Kind` is an `ErrorKind`: `InvalidInput`, `NoValue`,
`NoConvergence`, `NullPointer`, `Panic` or `Unknown`. The message holds the kind, the input name and the reason.
`Field` and `Reason` give those texts. `ArgumentPosition` is the zero-based position of the input, or `Nothing`.
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` are set only when the C library gives them.
A function returns a value or throws. It never returns a status code, and the process continues after the error.
The example above catches an interval whose high bound is below its low bound.

## Numbers with a standard deviation

A call with `Measured` inputs gives a `MeasuredResult`. Make an input with `New Measured(value, stdDev)`.
`Measured.Exact(x)` is an input with no uncertainty. The encounter of the plain call becomes a `MeasuredEncounter`.
`Value` is the same number as the plain call gives. `StdDev` is the standard deviation of that value.
`Gradient` lists the partial derivatives for each input, in the order of the plain function.
`Warnings` lists notes. A note such as `near_limit` names the input that is close to the edge of its valid range.
If `IsAvailable` is `False`, the output has no value and `Reason` says why. `Value` and `StdDev` then throw.
A call with the name ending `Propagate` takes arrays: the values, the standard deviations and, if you want, a correlation matrix.

## Number types and threads

Each numerical function has a `Double` form and an overload with `Single` and the `...F32` records.
Use one precision in a call. Results are structures (`readonly record struct` in C#).
Functions are safe to call from many threads.
Choose one unit of length L and one unit of time t. Velocities use L/t, covariance entries L squared. Angles use radians.

## Function table

All functions are shared methods of `Conjunction`. Each line has the name and what it does.

| Function | What it does |
| --- | --- |
| `ClosestApproach` | Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other. |
| `EncounterFrame` | Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter. |
| `EncounterPlane` | Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances. |
| `Principal2D` | Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty. |
| `Mahalanobis2D` | Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known. |
| `Mahalanobis3D` | Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances. |
| `Mahalanobis3DCombined` | Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances. |
| `Mahalanobis3DTail` | Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability. |
| `PcSmallRadius` | Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions. |
| `PcFoster` | Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction. |
| `PcChan` | Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round. |
| `PcEqualAreaSquare` | Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form. |
| `PcMaxSmallRadius` | Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty. |
| `NormalInterval` | Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range. |
| `NormalCentred` | Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range. |
| `ApsisGap` | Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work. |
| `EncounterDuration` | Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts. |
| `PcMonteCarlo` | Counts hits in the possible close passes that you supply. It gives the fraction of hits and a range for the chance of a hit. |

## Functions

All functions are shared methods of `Conjunction`. The signatures show double precision.
Each section has the inputs, the result and the cases where the function fails.

### ClosestApproach

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

```vb
Function ClosestApproach(s1 As State, s2 As State) As Approach
```

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).

**It fails when:** a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).

### EncounterFrame

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

```vb
Function EncounterFrame(s1 As State, s2 As State) As Frame
```

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** A `Frame` with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.

**It fails when:** a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).

### EncounterPlane

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

```vb
Function EncounterPlane(s1 As State, s2 As State, c1 As Cov3, c2 As Cov3) As Encounter
```

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. The velocity must not equal the velocity of `s1`.
- `c1`: a `Cov3` for object 1, in `L^2`, in the frame of its state. Each part must be finite, the diagonal must be at least 0, and each 2 x 2 principal minor must be at least 0.
- `c2`: a `Cov3` for object 2, with the same rules as `c1`.

**Result:** An `Encounter`: the miss point `xm`, `zm` and the combined covariance `sxx`, `sxz`, `szz` in the encounter plane.

**It fails when:** a state or a covariance is not valid (the error names `s1`, `s2`, `c1` or `c2`), both velocities are equal, or a result is not finite (`NoValue`). A covariance of zero is accepted here, but the probability functions then reject the result.

### Principal2D

**In plain words:** Finds the longest and the shortest direction of an uncertainty in a plane, and how large the uncertainty is in each. Use it when you want to see the shape of the uncertainty.

```vb
Function Principal2D(sxx As Double, sxy As Double, syy As Double) As Principal2
```

**Inputs:**
- `sxx`: variance along the first axis, in `L^2`. It must be finite and at least 0.
- `sxy`: covariance of the two axes, in `L^2`. It must be finite, and `sxy^2` must not be more than `sxx * syy`.
- `syy`: variance along the second axis, in `L^2`. It must be finite and at least 0.

**Result:** A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).

**It fails when:** `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.

### Mahalanobis2D

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

```vb
Function Mahalanobis2D(e As Encounter) As Double
```

**Inputs:**
- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).

### Mahalanobis3D

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

```vb
Function Mahalanobis3D(r1 As Vec3, r2 As Vec3, c1 As Cov3, c2 As Cov3) As Double
```

**Inputs:**
- `r1`: Position of object 1, in `L`. Finite.
- `r2`: Position of object 2, in `L`. Finite.
- `c1`: Position covariance of object 1, in `L²`. Parts finite.
- `c2`: Position covariance of object 2, in `L²`. Parts finite. `c1 + c2` positive definite.

**Result:** A number of type `T`, without unit: the distance in standard deviations.

**It fails when:** a part of `r1`, `r2`, `c1` or `c2` is not finite (the name is the argument), or `c1 + c2` is not positive definite (the name is `c2`). Correct the input. the result is above the largest value of the type. Scale the inputs.

### Mahalanobis3DCombined

**In plain words:** Tells you the distance of one relative position in units of one combined 3 x 3 uncertainty. Use it when you already added the two covariances.

```vb
Function Mahalanobis3DCombined(r As Vec3, c As Cov3) As Double
```

**Inputs:**
- `r`: Relative position, in `L`. Finite.
- `c`: Combined covariance, in `L²`. Parts finite. Positive definite.

**Result:** A number of type `T`, without unit: the distance in standard deviations.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the name is `c`). the result is above the largest value of the type.

### Mahalanobis3DTail

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

```vb
Function Mahalanobis3DTail(d As Double) As Double
```

**Inputs:**
- `d`: Distance in standard deviations, in `none`. Finite and at least 0.

**Result:** A number of type `T` from 0 to 1: the chance of a length of at least `d`.

**It fails when:** `d` is not finite or is less than 0 (the name is `d`).

### PcSmallRadius

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

```vb
Function PcSmallRadius(e As Encounter, r As Double) As Double
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).

### PcFoster

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

```vb
Function PcFoster(e As Encounter, r As Double) As Double
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number from 0 to 1, without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).

### PcChan

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

```vb
Function PcChan(e As Encounter, r As Double) As Double
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).

### PcEqualAreaSquare

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

```vb
Function PcEqualAreaSquare(e As Encounter, r As Double) As Double
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).

### PcMaxSmallRadius

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

```vb
Function PcMaxSmallRadius(e As Encounter, r As Double) As PcMax
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** A `PcMax` with `pc` (the largest probability of the small-radius estimate) and `k` (the factor of the standard deviations where it happens).

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).

### NormalInterval

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

```vb
Function NormalInterval(lo As Double, hi As Double) As Double
```

**Inputs:**
- `lo`: lower bound, in standard deviations of the standard normal curve. It must not be NaN. It can be minus infinity.
- `hi`: upper bound, in the same units. It must not be NaN and must be at least `lo`. It can be plus infinity.

**Result:** The probability, from 0 to 1. Equal bounds give 0.

**It fails when:** `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).

### NormalCentred

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

```vb
Function NormalCentred(centre As Double, half As Double) As Double
```

**Inputs:**
- `centre`: the middle of the range, in standard deviations. It must be finite.
- `half`: the half width of the range, in standard deviations. It must be finite and at least 0.

**Result:** The probability, from 0 to 1.

**It fails when:** `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).

### ApsisGap

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

```vb
Function ApsisGap(a1 As Double, e1 As Double, a2 As Double, e2 As Double) As Double
```

**Inputs:**
- `a1`: semi-major axis of orbit 1 (half the length of the long axis), in `L`. It must be finite and greater than 0.
- `e1`: eccentricity of orbit 1, without unit. It must be at least 0 and less than 1.
- `a2`: semi-major axis of orbit 2, in `L`, with the same rule as `a1`.
- `e2`: eccentricity of orbit 2, with the same rule as `e1`.

**Result:** The gap between the two height ranges of the orbits, in `L`. A positive gap means the orbits never share a height. A gap of 0 or less does not prove a collision.

**It fails when:** an axis is not finite or not greater than 0, or an eccentricity is not finite, is less than 0 or is 1 or more (the error names the input), or the gap is not finite (`NoValue`).

### EncounterDuration

**In plain words:** Tells you how long two objects stay inside a screening sphere around one of them. Use it to see how long a close pass lasts.

```vb
Function EncounterDuration(miss As Double, speed As Double, d As Double) As Double
```

**Inputs:**
- `miss`: the miss distance, in `L`. It must be finite and at least 0.
- `speed`: the relative speed, in `L / t`. It must be finite and greater than 0.
- `d`: the radius of the screening sphere (not the diameter), in `L`. It must be finite and greater than 0.

**Result:** The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.

**It fails when:** `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).

### PcMonteCarlo

**In plain words:** Counts hits in the possible close passes that you supply. It gives the fraction of hits and a range for the chance of a hit.

```vb
Function PcMonteCarlo(relative As State, covariance As ReadOnlySpan(Of Double), r As Double, normals As ReadOnlySpan(Of Double), alpha As Double) As MonteCarlo
```

**Inputs:** A mean relative `State` at one time, a symmetric 6 by 6 covariance in the order `rx ry rz vx vy vz`, a positive combined radius, a slice with six normal draws per sample, and `alpha`, the chance that the range misses the true probability. Use independent standard normal draws. All values must be finite. The covariance must permit Cholesky elimination with nonnegative pivots. Singular matrices are allowed when zero pivots have zero residuals. Use units `L` for position and radius, `L/t` for velocity, and `L^2`, `L^2/t`, `L^2/t^2` for the covariance blocks. The slice must be nonempty and its length a multiple of six. The sample count must be at most `2^24` for `f32` or `2^53` for `f64`. `alpha` must be greater than zero and less than one.

**Result:** `MonteCarlo { hits, samples, pc, interval }`. The two bounds are in `[0,1]`. A hit means the minimum distance over all real time is strictly less than the radius. The relative path is straight. The range is conservative; it uses a binomial tail bound and needs independent draws to have its stated coverage.

**Errors:** `InvalidInput` names the first invalid argument. `NoValue` means an intermediate result cannot be represented finitely. A matrix very close to singular may fail because of rounding; no extra noise is added.

## Not in this language

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch.

Use a Visual Basic loop for batch calculations.

## Release notes

No release yet.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
