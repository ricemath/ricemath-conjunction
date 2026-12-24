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

Not in this language: apsis_gap_batch, encounter_duration_batch, batch_kernel.

Use a C# loop for batch calculations.

## Release notes

Version 0.1.0: C# access to the numerical functions of the C library in double and single precision,
with immutable records, error details and the native library version.

## Help

Read the [C# source and tests](https://github.com/ricemath/ricemath-conjunction/tree/main/csharp)
and the [C library page](https://github.com/ricemath/ricemath-conjunction/blob/main/docs/c-api.md).
