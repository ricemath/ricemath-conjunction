# ricemath-conjunction for C# and .NET

**Languages:** [Rust](https://github.com/ricemath/ricemath-conjunction/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-conjunction/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-conjunction/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-conjunction/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-conjunction/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-conjunction/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/ada.md) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran](https://github.com/ricemath/ricemath-conjunction/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-conjunction/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-conjunction/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/pages/under-construction.md#vb)

This library helps you study a close pass of two objects in space.
Give it their positions, velocities and position uncertainties.
It finds the closest pass and the chance of a collision.
You supply the states and covariances. The library does not propagate orbits.

## Install

Use .NET 10 or later. Add the package. It has no C library to install and no other package dependency:

```sh
dotnet add package RiceMath.Conjunction
```

The package holds the C library `ricemath_conjunction_capi` in `runtimes/<rid>/native/` for these platforms:
`linux-x64`, `linux-arm64`, `osx-x64`, `osx-arm64` and `win-x64`.
The platform `win-arm64` is not built, so the package has no library for it.
On `win-arm64` set `RICEMATH_CONJUNCTION_LIB` to a C library that you built.
The assembly calls the library through source-generated P/Invoke.

To build from the source instead, build the C library and reference the project:

```sh
cargo build --release -p ricemath-conjunction-capi
dotnet build csharp/src -c Release
```

```xml
<ItemGroup>
  <ProjectReference Include="csharp/src/RiceMath.Conjunction.csproj" />
</ItemGroup>
```

The library loads the C library in this order:

1. The file named by the environment variable `RICEMATH_CONJUNCTION_LIB`.
2. The library of the package, at `runtimes/<rid>/native/<file>` beside your program.
3. The system library path.

The file is `libricemath_conjunction_capi.so` on Linux, `libricemath_conjunction_capi.dylib` on macOS
and `ricemath_conjunction_capi.dll` on Windows.
If none works, the error message names `RICEMATH_CONJUNCTION_LIB` and the file name.

## Quick start

This complete program uses kilometres and seconds. Covariances use square kilometres.

```csharp
using System.Globalization;
using RiceMath.Conjunction;

State first = new(new Vec3(7000, 0, 0), new Vec3(0, 7.5, 0));
State second = new(new Vec3(7000.1, 0.5, -0.2), new Vec3(0, -7.4, 0.3));
Cov3 covariance = new(1, 0, 0, 1, 0, 1);
Approach approach = Conjunction.ClosestApproach(first, second);
Encounter plane = Conjunction.EncounterPlane(first, second, covariance, covariance);
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"time: {approach.T:G6} s"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"miss: {approach.Miss:G6} km"));
Console.WriteLine(string.Create(CultureInfo.InvariantCulture, $"Pc: {Conjunction.PcFoster(plane, 0.3):G6}"));
try
{
    Conjunction.NormalInterval(2.0, 1.0);
}
catch (ConjunctionException error)
{
    Console.WriteLine($"{error.Kind} {error.Field}");
}
```

Output:

```text
time: 0.0338136 s
miss: 0.214616 km
Pc: 0.0219969
InvalidInput hi
```

## F# and Visual Basic

Both languages call the same assembly.

```fsharp
open RiceMath.Conjunction

let s1 = State(Vec3(0.0, 0.0, 0.0), Vec3(0.0, 0.0, 0.0))
let s2 = State(Vec3(10.0, 3.0, 0.0), Vec3(-2.0, 0.0, 0.0))
let a = Conjunction.ClosestApproach(s1, s2)
printfn "t=%g miss=%g speed=%g" a.T a.Miss a.Speed
```

Output: `t=5 miss=3 speed=2`

```vb
Imports RiceMath.Conjunction

Module Example
    Sub Main()
        Dim s1 As New State(New Vec3(0, 0, 0), New Vec3(0, 0, 0))
        Dim s2 As New State(New Vec3(10, 3, 0), New Vec3(-2, 0, 0))
        Dim a As Approach = Conjunction.ClosestApproach(s1, s2)
        Console.WriteLine("t=" & a.T & " miss=" & a.Miss & " speed=" & a.Speed)
    End Sub
End Module
```

Output: `t=5 miss=3 speed=2`

## Errors

Catch `ConjunctionException`. `Kind` is an `ErrorKind`: `InvalidInput`, `NoValue`,
`NoConvergence`, `NullPointer`, `Panic` or `Unknown`. The message holds the kind, the input name and the reason.
`Field` and `Reason` give those texts. `ArgumentPosition` is the zero-based position of the input, or `null`.
`Expected`, `Found`, `Index`, `ExpectedValue` and `FoundValue` are set only when the C library gives them, and are `null` otherwise.
A method returns a value or throws. It never returns a status code, and the process continues after the error.
The example above catches an interval whose high bound is below its low bound.

## Number types and threads

Each numerical method has a `double` form and an overload with `float` and `...F32` records.
Use one precision in a call. Results are `readonly record struct` values.
Slices are `ReadOnlySpan<double>` or `ReadOnlySpan<float>`. Methods are safe to call from many threads.
Choose one unit of length L and one unit of time t. Velocities use L/t, covariance entries L squared. Angles use radians.

## Functions

All methods are static methods of `Conjunction`. The signatures show double precision.

### ClosestApproach

**In plain words:** Tells you when two objects come closest and how close they get. Use it first, to find out if a close pass is worth a deeper look. It also gives the speed of one object as seen from the other.

```csharp
Approach ClosestApproach(State s1, State s2)
```

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** An `Approach` with `t` (time of closest approach after the common time, in `t`; negative if the objects already move apart), `miss` (smallest distance, in `L`) and `speed` (relative speed, in `L / t`).

**It fails when:** a number in `s1` or `s2` is not finite (the error names `s1` or `s2`), or both velocities are equal, so there is no single closest time (`NoValue`).

### EncounterFrame

**In plain words:** Gives you three axes that fit the close pass: one along the relative velocity, one along the miss direction and one at right angles to both. Use it when you must look at the pass from the side of the encounter.

```csharp
Frame EncounterFrame(State s1, State s2)
```

**Inputs:**
- `s1`: a `State` (position in `L`, velocity in `L / t`). All six numbers must be finite.
- `s2`: a `State` at the same time and in the same frame as `s1`. All six numbers must be finite. The velocity must not equal the velocity of `s1`.

**Result:** A `Frame` with three unit vectors: `x` (along the miss vector), `y` (along the relative velocity) and `z` (`x` cross `y`). The plane of `x` and `z` is the encounter plane.

**It fails when:** a number in `s1` or `s2` is not finite, both velocities are equal, or a step gives a value that is not finite (`NoValue`).

### EncounterPlane

**In plain words:** Turns the states and the uncertainties of two objects into the flat picture that the probability functions need. Use it before any `pc_` function when you start with raw states and 3 x 3 covariances.

```csharp
Encounter EncounterPlane(State s1, State s2, Cov3 c1, Cov3 c2)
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

```csharp
Principal2 Principal2D(double sxx, double sxy, double syy)
```

**Inputs:**
- `sxx`: variance along the first axis, in `L^2`. It must be finite and at least 0.
- `sxy`: covariance of the two axes, in `L^2`. It must be finite, and `sxy^2` must not be more than `sxx * syy`.
- `syy`: variance along the second axis, in `L^2`. It must be finite and at least 0.

**Result:** A `Principal2` with `var_major` (the larger eigenvalue), `var_minor` (the smaller, at least 0) and `angle` (direction of the long axis, in radians, above -pi/2 and up to pi/2).

**It fails when:** `sxx` or `syy` is not finite or is less than 0, or `sxy` is not finite or `sxy^2` is more than `sxx * syy` (the error names the input), or a result is too large for the number type (`NoValue`). Zero and singular matrices are accepted.

### Mahalanobis2D

**In plain words:** Tells you how far the miss point is from the centre, counted in units of the uncertainty. Use it to judge if a miss is big or small, given how well the positions are known.

```csharp
double Mahalanobis2D(Encounter e)
```

**Inputs:**
- `e`: an `Encounter` (miss point in `L`, covariance in `L^2`). All fields must be finite, `sxx` and `szz` must be greater than 0, and `sxx * szz - sxz^2` must be greater than 0.

**Result:** A number without unit: the distance in standard deviations.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, or the covariance is not positive definite (the error names the field, and `sxz` for the determinant), or the result is not finite (`NoValue`).

### Mahalanobis3D

**In plain words:** Tells you how far apart two objects are, counted in units of their combined position uncertainty, in three dimensions. Use it to screen a pair when you have two positions and two 3 x 3 covariances.

```csharp
double Mahalanobis3D(Vec3 r1, Vec3 r2, Cov3 c1, Cov3 c2)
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

```csharp
double Mahalanobis3DCombined(Vec3 r, Cov3 c)
```

**Inputs:**
- `r`: Relative position, in `L`. Finite.
- `c`: Combined covariance, in `L²`. Parts finite. Positive definite.

**Result:** A number of type `T`, without unit: the distance in standard deviations.

**It fails when:** a part of `r` or `c` is not finite, or `c` is not positive definite (the name is `c`). the result is above the largest value of the type.

### Mahalanobis3DTail

**In plain words:** Tells you the chance that a normal error in three dimensions is at least a given number of standard deviations long. Use it to read a screening distance as a probability. It is not a collision probability.

```csharp
double Mahalanobis3DTail(double d)
```

**Inputs:**
- `d`: Distance in standard deviations, in `none`. Finite and at least 0.

**Result:** A number of type `T` from 0 to 1: the chance of a length of at least `d`.

**It fails when:** `d` is not finite or is less than 0 (the name is `d`).

### PcSmallRadius

**In plain words:** Gives a fast estimate of the chance of a hit when the hard body is small, compared to the uncertainty. Use it for a quick check of many conjunctions.

```csharp
double PcSmallRadius(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** a field of `e` is not finite, `sxx` or `szz` is 0 or less, the covariance is not positive definite (the error names `sxz`), or `r` is not finite and greater than 0 (the error names `r`). It also fails when the result is not finite (`NoValue`).

### PcFoster

**In plain words:** Gives the chance of a hit by adding up the uncertainty over the whole disk of the hard body. Use it when you need the most exact answer for one conjunction.

```csharp
double PcFoster(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number from 0 to 1, without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the smaller standard deviation is zero or a value is not finite (`NoValue`), or the numerical integration does not converge within 10 refinements (`NoConvergence`).

### PcChan

**In plain words:** Gives the chance of a hit with a series. Use it as a second answer to compare with `pc_foster`, or when the uncertainty is nearly round.

```csharp
double PcChan(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), a value is not finite (`NoValue`), or the series needs more than 100000 terms or the mixture needs more than 2^20 terms (`NoConvergence`).

### PcEqualAreaSquare

**In plain words:** Gives a quick estimate of the chance of a hit, with a square that has the same area as the hard-body disk. Use it when you need a cheap answer with a simple form.

```csharp
double PcEqualAreaSquare(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** The probability of collision, a number without unit.

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), or the smaller standard deviation is zero or a value is not finite (`NoValue`).

### PcMaxSmallRadius

**In plain words:** Tells you the worst chance of a hit that you can get when you do not trust the size of the uncertainty. Use it to see if a conjunction is safe for every plausible uncertainty.

```csharp
PcMax PcMaxSmallRadius(Encounter e, double r)
```

**Inputs:**
- `e`: an `Encounter`, as in the text above this list of functions.
- `r`: the hard-body radius, in `L`, finite and greater than 0.

**Result:** A `PcMax` with `pc` (the largest probability of the small-radius estimate) and `k` (the factor of the standard deviations where it happens).

**It fails when:** an input is not valid (the error names the field, `sxz` for the determinant, or `r`), the miss is zero, or the result is not finite (`NoValue`).

### NormalInterval

**In plain words:** Tells you how much of a bell curve lies between two values. Use it when you need the chance that a normal random value falls in a range.

```csharp
double NormalInterval(double lo, double hi)
```

**Inputs:**
- `lo`: lower bound, in standard deviations of the standard normal curve. It must not be NaN. It can be minus infinity.
- `hi`: upper bound, in the same units. It must not be NaN and must be at least `lo`. It can be plus infinity.

**Result:** The probability, from 0 to 1. Equal bounds give 0.

**It fails when:** `lo` or `hi` is NaN, or `hi` is less than `lo` (the error names the input).

### NormalCentred

**In plain words:** Tells you how much of a bell curve lies within a given distance of a centre. Use it when you know the middle and the half width of the range.

```csharp
double NormalCentred(double centre, double half)
```

**Inputs:**
- `centre`: the middle of the range, in standard deviations. It must be finite.
- `half`: the half width of the range, in standard deviations. It must be finite and at least 0.

**Result:** The probability, from 0 to 1.

**It fails when:** `centre` is not finite, or `half` is not finite or is less than 0 (the error names the input).

### ApsisGap

**In plain words:** Tells you if the orbits of two objects can be at the same height at all. Use it to drop pairs that can never meet, before you do more work.

```csharp
double ApsisGap(double a1, double e1, double a2, double e2)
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

```csharp
double EncounterDuration(double miss, double speed, double d)
```

**Inputs:**
- `miss`: the miss distance, in `L`. It must be finite and at least 0.
- `speed`: the relative speed, in `L / t`. It must be finite and greater than 0.
- `d`: the radius of the screening sphere (not the diameter), in `L`. It must be finite and greater than 0.

**Result:** The time inside the sphere, in `t`. It is 0 when `miss` is `d` or more.

**It fails when:** `miss` is not finite or is less than 0, or `speed` or `d` is not finite or not greater than 0 (the error names the input), or the result is not finite (`NoValue`).

### PcMonteCarlo

**In plain words:** Counts hits in the possible close passes that you supply. It gives the fraction of hits and a range for the chance of a hit.

```csharp
MonteCarlo PcMonteCarlo(State relative, ReadOnlySpan<double> covariance, double r, ReadOnlySpan<double> normals, double alpha)
```

**Inputs:** A mean relative `State` at one time, a symmetric 6 by 6 covariance in the order `rx ry rz vx vy vz`, a positive combined radius, a slice with six normal draws per sample, and `alpha`, the chance that the range misses the true probability. Use independent standard normal draws. All values must be finite. The covariance must permit Cholesky elimination with nonnegative pivots. Singular matrices are allowed when zero pivots have zero residuals. Use units `L` for position and radius, `L/t` for velocity, and `L^2`, `L^2/t`, `L^2/t^2` for the covariance blocks. The slice must be nonempty and its length a multiple of six. The sample count must be at most `2^24` for `f32` or `2^53` for `f64`. `alpha` must be greater than zero and less than one.

**Result:** `MonteCarlo { hits, samples, pc, interval }`. The two bounds are in `[0,1]`. A hit means the minimum distance over all real time is strictly less than the radius. The relative path is straight. The range is conservative; it uses a binomial tail bound and needs independent draws to have its stated coverage.

**Errors:** `InvalidInput` names the first invalid argument. `NoValue` means an intermediate result cannot be represented finitely. A matrix very close to singular may fail because of rounding; no extra noise is added.

## Numbers with an uncertainty

The calls above do not change. Use this section only when an input comes with an uncertainty.

To go from the plain call to the uncertain call, give one `Measured(value, stdDev)` for each input, in the order of the plain method.
`Measured.Exact(x)` is an exact input. The encounter of the plain call becomes a `MeasuredEncounter`.
The value of the result has the same bits as the plain result. Plain calls with `double` or `float` stay as they are.

| Plain | Uncertain |
|---|---|
| `PcFoster(Encounter e, double r)` | `PcFoster(MeasuredEncounter e, Measured r)` |
| `NormalQuantile(double p)` | `NormalQuantile(Measured p)` |

```csharp
using System.Globalization;
using RiceMath.Conjunction;

Encounter e = new(3.0, 0.0, 4.0, 0.0, 1.0);
double plain = Conjunction.PcFoster(e, 0.5);
MeasuredResult measured = Conjunction.PcFoster(
    new MeasuredEncounter(new Measured(3.0, 0.1), new Measured(0.0, 0.1), new Measured(4.0, 0.2), Measured.Exact(0.0), new Measured(1.0, 0.05)),
    new Measured(0.5, 0.01));
MeasuredResult edge = Conjunction.NormalQuantile(new Measured(0.999, 0.001));
Console.WriteLine("plain: " + plain.ToString("0.000000e+0", CultureInfo.InvariantCulture));
Console.WriteLine("measured: " + measured.Value.ToString("0.000000e+0", CultureInfo.InvariantCulture) + " +/- " + measured.StdDev.ToString("0.000e+0", CultureInfo.InvariantCulture));
Console.WriteLine("edge: " + edge.Warnings[0]);
```

Output:

```text
plain: 1.986792e-2
measured: 1.986792e-2 +/- 1.824e-3
edge: near_limit: input 1 (p)
```

A result has `Value`, `StdDev`, `Gradient` (one number for each input), `Warnings` and `IsAvailable`.
`ToString()` shows the value, the standard deviation and the warnings.
A warning `near_limit` means that the nominal value plus or minus 2 standard deviations leaves the range of an input.
The result is complete; the warning names the input. A function with several outputs returns a record (`PcMaxResult`, `PairResult`, `PrincipalResult`);
when an output is unavailable, reading its `Value` throws a `ConjunctionException` of kind `Unavailable` with the reason, and `IsAvailable` tests it. The other outputs stay normal.
A `StdDev` that is negative, infinite or NaN throws a `ConjunctionException` with the field `std_dev`.
For arrays and a correlation matrix, use the method with the ending `Propagate`, for example `PcFosterPropagate(values, stdDevs, correlation)`.

Plain calls do not change: same signature, same result bits and same errors.

## C coverage

Every function of the C header has a C# method, except two helpers for C callers.
A C# method throws an exception instead of returning a status code, so these have no use here:
`rm_conjunction_error_kind` `rm_conjunction_error_kind_name`

The Rust batch helpers are outside the C header and outside this binding:

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel, mahalanobis_3d_batch.

The batch form `mahalanobis_3d_batch` is not in this language: the C library has no export that takes a pointer and a length. Call the single form in a loop.

Use a C# loop for batch calculations.

## Release notes

Version 0.1.0: C# access to the numerical functions of the C library in double and single precision,
with immutable records, error details and the native library version.

## Help

Read the [C# source and tests](https://github.com/ricemath/ricemath-conjunction/tree/main/csharp)
and the [C library page](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md).

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-conjunction/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

## Uncertainty propagation

Plain calls do not change. A plain call keeps its name, its input order and its result, bit for bit. The
measured call is a second overload with the same name and the same input order, and it takes one
`Measured` (a value and a standard deviation) for each input. This program shows both calls side by side.

```java
import com.ricemath.conjunction.Conjunction;
import com.ricemath.conjunction.Measured;
import com.ricemath.conjunction.UncertainResult;
import java.util.Locale;

public final class Side {
    public static void main(String[] args) {
        double plain = Conjunction.normalQuantile(0.975);
        UncertainResult measured = Conjunction.normalQuantile(new Measured(0.975, 0.001));
        System.out.printf(Locale.ROOT, "plain: %.6g%n", plain);
        System.out.printf(Locale.ROOT, "measured value: %.6g%n", measured.value());
        System.out.printf(Locale.ROOT, "measured stdDev: %.6g%n", measured.stdDev());
        System.out.println("same bits: " + (Double.doubleToLongBits(plain) == Double.doubleToLongBits(measured.value())));
    }
}
```

Output:

```text
plain: 1.95996
measured value: 1.95996
measured stdDev: 0.0171101
same bits: true
```

Every function that takes real inputs has a same-name overload that takes one `Measured` per input, in the
order of the plain function, and a lower-level `...Propagate` method that takes `double[] value`,
`double[] stdDev` and an optional `double[][] correlation` (null means independent inputs). Both call the C
`_propagate` functions and return an `UncertainResult` (or `UncertainPcMax`, `UncertainPair`,
`UncertainPrincipal2` for functions with several outputs). `warnings()` and `toString()` name `near_limit`
and the affected input, and one `System.Logger` WARNING is written for each call with a warning. An output
with no single linear uncertainty is unavailable: its reads throw `ConjunctionException`; the call throws
when no output remains. The Java methods are made by `python3 -I tools/gen_java_uncertain.py`.
