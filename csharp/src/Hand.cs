using System.Runtime.InteropServices;

namespace RiceMath.Conjunction;

internal static partial class Native
{
    static Native() => Loader.Register();
}

public static partial class Conjunction
{
    /// <summary>The version of the C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version() => Marshal.PtrToStringUTF8(Native.Version()) ?? string.Empty;

    /// <summary>Monte Carlo collision probability from standard normal draws.</summary>
    /// <param name="relative">The relative state.</param>
    /// <param name="covariance">The covariance, as the C library reads it.</param>
    /// <param name="r">The combined radius.</param>
    /// <param name="normals">The standard normal draws.</param>
    /// <param name="alpha">The significance of the interval.</param>
    /// <returns>The hit count, sample count, probability and interval.</returns>
    public static unsafe MonteCarlo PcMonteCarlo(State relative, ReadOnlySpan<double> covariance, double r, ReadOnlySpan<double> normals, double alpha)
    {
        double spare = 0;
        fixed (double* c = covariance)
        fixed (double* n = normals)
        {
            int code = Native.PcMonteCarlo(in relative, c == null ? &spare : c, r, n == null ? &spare : n, (ulong)normals.Length, alpha, out MonteCarlo result, out ErrorDetail detail);
            if (code != 0)
            {
                throw ConjunctionException.From(code, in detail);
            }

            return result;
        }
    }

    /// <summary>Single precision form of the Monte Carlo collision probability.</summary>
    /// <param name="relative">The relative state.</param>
    /// <param name="covariance">The covariance, as the C library reads it.</param>
    /// <param name="r">The combined radius.</param>
    /// <param name="normals">The standard normal draws.</param>
    /// <param name="alpha">The significance of the interval.</param>
    /// <returns>The hit count, sample count, probability and interval.</returns>
    public static unsafe MonteCarloF32 PcMonteCarlo(StateF32 relative, ReadOnlySpan<float> covariance, float r, ReadOnlySpan<float> normals, float alpha)
    {
        float spare = 0;
        fixed (float* c = covariance)
        fixed (float* n = normals)
        {
            int code = Native.PcMonteCarloF32(in relative, c == null ? &spare : c, r, n == null ? &spare : n, (ulong)normals.Length, alpha, out MonteCarloF32 result, out ErrorDetail detail);
            if (code != 0)
            {
                throw ConjunctionException.From(code, in detail);
            }

            return result;
        }
    }
}
