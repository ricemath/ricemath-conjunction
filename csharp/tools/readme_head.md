# ricemath-conjunction for C# and .NET

@@LANGUAGES@@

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

