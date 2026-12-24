using System.Globalization;
using System.Runtime.InteropServices;

namespace RiceMath.Conjunction;

/// <summary>A measured number: a value and its standard deviation, in the unit of the value. A standard deviation of 0 is an exact input.</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard deviation: finite and not negative.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An exact input: the standard deviation is 0.</summary>
    /// <param name="value">The value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value) => new(value, 0);

    /// <summary>Throws the exception of the library when the standard deviation is negative, infinite or NaN.</summary>
    /// <returns>This number.</returns>
    public Measured Check()
    {
        if (!(StdDev >= 0 && double.IsFinite(StdDev)))
        {
            throw new ConjunctionException(ErrorKind.InvalidInput, null, "std_dev", "std_dev must be finite and not negative", null, null, null, null, StdDev);
        }

        return this;
    }
}

/// <summary>The five fields of an encounter plane, each a measured number.</summary>
public readonly record struct MeasuredEncounter(Measured Xm, Measured Zm, Measured Sxx, Measured Sxz, Measured Szz)
{
    /// <summary>An encounter in which every field is exact.</summary>
    /// <param name="e">The plain encounter.</param>
    /// <returns>The measured encounter.</returns>
    public static MeasuredEncounter Exact(Encounter e) => new(Measured.Exact(e.Xm), Measured.Exact(e.Zm), Measured.Exact(e.Sxx), Measured.Exact(e.Sxz), Measured.Exact(e.Szz));
}

/// <summary>One output of a call with numbers that have an uncertainty.</summary>
public sealed record MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;

    internal MeasuredResult(double value, double stdDev, double[] gradient, IReadOnlyList<string> warnings, string? reason)
    {
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        Reason = reason;
    }

    /// <summary>False when this output is unavailable; the other outputs of the call are normal.</summary>
    public bool IsAvailable => Reason is null;

    /// <summary>The reason when the output is unavailable, otherwise null.</summary>
    public string? Reason { get; }

    /// <summary>The value; it has the bits of the plain result. Throws when the output is unavailable.</summary>
    public double Value => IsAvailable ? value : throw Unavailable();

    /// <summary>The standard deviation of the value. Throws when the output is unavailable.</summary>
    public double StdDev => IsAvailable ? stdDev : throw Unavailable();

    /// <summary>The partial derivatives with respect to each input, in the order of the plain method.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>The warnings (near_limit), each naming the input. Empty when there is none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>The value, the standard deviation and the warnings as text.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        string text = IsAvailable
            ? string.Create(CultureInfo.InvariantCulture, $"{value:R} +/- {stdDev:R}")
            : "unavailable: " + Reason;
        return Warnings.Count == 0 ? text : text + " [warning: " + string.Join("; ", Warnings) + "]";
    }

    private ConjunctionException Unavailable() => new(ErrorKind.Unavailable, null, string.Empty, Reason ?? string.Empty, null, null, null, null, null);
}

/// <summary>Maximum probability and its scale, each with an uncertainty.</summary>
public sealed record PcMaxResult(MeasuredResult Pc, MeasuredResult K)
{
    /// <summary>The outputs in order.</summary>
    public IReadOnlyList<MeasuredResult> Outputs => [Pc, K];

    /// <summary>The warnings of all outputs.</summary>
    public IReadOnlyList<string> Warnings => Uncertain.Join(Outputs);
}

/// <summary>A low and a high value, each with an uncertainty.</summary>
public sealed record PairResult(MeasuredResult Lo, MeasuredResult Hi)
{
    /// <summary>The outputs in order.</summary>
    public IReadOnlyList<MeasuredResult> Outputs => [Lo, Hi];

    /// <summary>The warnings of all outputs.</summary>
    public IReadOnlyList<string> Warnings => Uncertain.Join(Outputs);
}

/// <summary>Principal variances and angle, each with an uncertainty.</summary>
public sealed record PrincipalResult(MeasuredResult VarMajor, MeasuredResult VarMinor, MeasuredResult Angle)
{
    /// <summary>The outputs in order.</summary>
    public IReadOnlyList<MeasuredResult> Outputs => [VarMajor, VarMinor, Angle];

    /// <summary>The warnings of all outputs.</summary>
    public IReadOnlyList<string> Warnings => Uncertain.Join(Outputs);
}

internal static unsafe class Uncertain
{
    internal static IReadOnlyList<string> Join(IReadOnlyList<MeasuredResult> outputs) =>
        outputs.SelectMany(o => o.Warnings).Distinct().ToArray();

    internal static MeasuredResult[] Run(
        delegate*<double*, double*, double*, double*, double*, double*, int*, ErrorDetail*, int> function,
        string[] names,
        int outputs,
        ReadOnlySpan<Measured> inputs)
    {
        Span<double> value = stackalloc double[inputs.Length];
        Span<double> stdDev = stackalloc double[inputs.Length];
        for (int i = 0; i < inputs.Length; i++)
        {
            inputs[i].Check();
            value[i] = inputs[i].Value;
            stdDev[i] = inputs[i].StdDev;
        }

        return Run(function, names, outputs, value, stdDev, default);
    }

    internal static MeasuredResult[] Run(
        delegate*<double*, double*, double*, double*, double*, double*, int*, ErrorDetail*, int> function,
        string[] names,
        int outputs,
        ReadOnlySpan<double> value,
        ReadOnlySpan<double> stdDev,
        ReadOnlySpan<double> correlation)
    {
        int n = names.Length;
        Require("value", value.Length, n);
        Require("std_dev", stdDev.Length, n);
        if (correlation.Length != 0)
        {
            Require("correlation", correlation.Length, n * n);
        }

        double[] outValue = new double[outputs];
        double[] outStdDev = new double[outputs];
        double[] gradient = new double[outputs * n];
        int[] note = new int[outputs];
        ErrorDetail detail = default;
        int code;
        fixed (double* v = value)
        fixed (double* s = stdDev)
        fixed (double* c = correlation)
        fixed (double* ov = outValue)
        fixed (double* os = outStdDev)
        fixed (double* g = gradient)
        fixed (int* nt = note)
        {
            double spare = 0;
            code = function(v == null ? &spare : v, s == null ? &spare : s, correlation.Length == 0 ? null : c, ov, os, g, nt, &detail);
        }

        if (code != 0)
        {
            throw ConjunctionException.From(code, in detail);
        }

        MeasuredResult[] results = new MeasuredResult[outputs];
        for (int k = 0; k < outputs; k++)
        {
            string text = Marshal.PtrToStringUTF8(Native.NoteText(note[k])) ?? string.Empty;
            bool gone = (note[k] & 255) == 2;
            int at = note[k] >> 8;
            if (text.Length > 0 && at >= 1 && at <= n)
            {
                text += " (" + names[at - 1] + ")";
            }

            results[k] = new MeasuredResult(
                outValue[k],
                outStdDev[k],
                gradient[(k * n)..((k + 1) * n)],
                text.Length == 0 || gone ? [] : [text],
                gone ? text : null);
        }

        return results;
    }

    private static void Require(string field, int found, int expected)
    {
        if (found != expected)
        {
            throw new ConjunctionException(ErrorKind.InvalidInput, null, field, "wrong length", (ulong)expected, (ulong)found, null, null, null);
        }
    }
}
