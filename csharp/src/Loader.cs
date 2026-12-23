using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Conjunction;

internal static class Loader
{
    internal const string Variable = "RICEMATH_CONJUNCTION_LIB";

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_conjunction_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_conjunction_capi.dylib"
        : "libricemath_conjunction_capi.so";

    internal static string PortableRid =>
        (OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux")
        + "-" + RuntimeInformation.OSArchitecture.ToString().ToLowerInvariant();

    internal static void Register() =>
        NativeLibrary.SetDllImportResolver(typeof(Loader).Assembly, Resolve);

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Native.Lib)
        {
            return 0;
        }

        string? path = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(path))
        {
            if (NativeLibrary.TryLoad(path, out nint fromVariable))
            {
                return fromVariable;
            }

            throw new DllNotFoundException($"The file named by {Variable} cannot be loaded: {path}. Expected file name: {FileName}.");
        }

        foreach (string rid in new[] { PortableRid, RuntimeInformation.RuntimeIdentifier })
        {
            string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", rid, "native", FileName);
            if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out nint fromPackage))
            {
                return fromPackage;
            }
        }

        if (NativeLibrary.TryLoad(FileName, assembly, searchPath, out nint fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException($"The C library is not found. Set {Variable} to the full path of {FileName}, or put {FileName} where the system looks for libraries.");
    }
}
