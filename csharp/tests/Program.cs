using System.Diagnostics;
using System.Globalization;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Conjunction;

// A console test program: exit code 0 when every test passes, 1 otherwise. No test package is used.
if (args.Length == 1 && args[0] == "--load")
{
    // Child process of the loader test: the first call loads the library.
    Console.WriteLine(Conjunction.Version());
    return 0;
}

string root = FindRoot();
List<string> failures = [];

void Test(string name, Action body)
{
    try
    {
        body();
        Console.WriteLine("ok   " + name);
    }
    catch (Exception e)
    {
        failures.Add(name + ": " + e.Message);
        Console.WriteLine("FAIL " + name + ": " + e.Message);
    }
}

static string FindRoot()
{
    DirectoryInfo? dir = new(AppContext.BaseDirectory);
    while (dir is not null && !File.Exists(Path.Combine(dir.FullName, "capi", "include", "ricemath_conjunction.h")))
    {
        dir = dir.Parent;
    }

    return dir?.FullName ?? throw new InvalidOperationException("repository root not found");
}

static string Pascal(string c)
{
    string[] parts = c.Split('_');
    return Regex.Replace(string.Concat(parts.Select(p => char.ToUpperInvariant(p[0]) + p[1..])), @"(?<=\d)[a-z]", m => m.Value.ToUpperInvariant());
}

static double ParseNumber(string text) => text switch
{
    "inf" or "+inf" => double.PositiveInfinity,
    "-inf" => double.NegativeInfinity,
    "nan" => double.NaN,
    _ => double.Parse(text, CultureInfo.InvariantCulture),
};

// Rows of one fixture file as column name to text.
static List<Dictionary<string, string>> Rows(string path)
{
    List<Dictionary<string, string>> rows = [];
    string[]? header = null;
    foreach (string line in File.ReadAllLines(path))
    {
        if (line.StartsWith('#') || line.Length == 0)
        {
            continue;
        }

        string[] cells = line.Split('\t');
        if (header is null)
        {
            header = cells;
            continue;
        }

        rows.Add(header.Zip(cells).ToDictionary(p => p.First, p => p.Second));
    }

    return rows;
}

// Route O: |y - o| <= k*eps*scale; route X adds |y - x| <= k*eps*scale + |x - o|. An error row must raise the named kind.
static string? CheckRow(Dictionary<string, string> row, Func<string, string, double[], double> run, double eps)
{
    double[] args = row["args"].Split(' ').Select(ParseNumber).ToArray();
    string want = row["error"];
    double y = double.NaN;
    ConjunctionException? raised = null;
    try
    {
        y = run(row["function"], row["variant"], args);
    }
    catch (ConjunctionException e)
    {
        raised = e;
    }

    string at = row["function"] + " " + row["variant"] + " " + row["args"];
    if (want != "-")
    {
        bool ok = want == "NoValue"
            ? raised?.Kind == ErrorKind.NoValue
            : raised?.Kind == ErrorKind.InvalidInput && raised.Field == want["InvalidInput:".Length..];
        return ok ? null : at + ": expected " + want + ", got " + (raised?.Message ?? y.ToString(CultureInfo.InvariantCulture));
    }

    if (raised is not null)
    {
        return at + ": unexpected " + raised.Message;
    }

    double o = ParseNumber(row["o"]);
    double bound = ParseNumber(row["k"]) * eps * ParseNumber(row["scale"]);
    if (!(Math.Abs(y - o) <= bound))
    {
        return at + ": got " + y.ToString("R", CultureInfo.InvariantCulture) + ", oracle " + row["o"];
    }

    if (row["x"] != "-" && !(Math.Abs(y - ParseNumber(row["x"])) <= bound + Math.Abs(ParseNumber(row["x"]) - o)))
    {
        return at + ": route X mismatch";
    }

    return null;
}

static string? Replay(string file, Func<string, string, double[], double> run, double eps, int part = 0, int parts = 1)
{
    List<Dictionary<string, string>> rows = Rows(file);
    for (int i = part; i < rows.Count; i += parts)
    {
        string? bad = CheckRow(rows[i], run, eps);
        if (bad is not null)
        {
            return bad;
        }
    }

    return rows.Count == 0 ? "no rows in " + file : null;
}

string fixtures = Path.Combine(root, "tests", "fixtures");
string f64 = Path.Combine(fixtures, "values.tsv");
string f32 = Path.Combine(fixtures, "values_f32.tsv");
Func<string, string, double[], double> run64 = (f, v, a) => Dispatch64.Run(f, v, a);
Func<string, string, double[], double> run32 = (f, v, a) => Dispatch32.Run(f, v, a.Select(x => (float)x).ToArray());

Test("header coverage: each function has a method or a named reason", () =>
{
    string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_conjunction.h"));
    string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
    HashSet<string> methods = typeof(Conjunction).GetMethods(BindingFlags.Public | BindingFlags.Static).Select(m => m.Name).ToHashSet();
    List<string> missing = [];
    int count = 0;
    foreach (Match m in Regex.Matches(header, @"rm_conjunction_(\w+)\s*\("))
    {
        count++;
        string name = Regex.Replace(m.Groups[1].Value, "_f32$", string.Empty);
        if (!methods.Contains(Pascal(name)) && !readme.Contains("`rm_conjunction_" + m.Groups[1].Value + "`"))
        {
            missing.Add(m.Groups[1].Value);
        }
    }

    if (count < 60 || missing.Count > 0)
    {
        throw new Exception("count " + count + ", no method and no named reason: " + string.Join(", ", missing));
    }
});

Test("f32 overloads exist for every f64 method", () =>
{
    foreach (IGrouping<string, MethodInfo> g in typeof(Conjunction).GetMethods(BindingFlags.Public | BindingFlags.Static).Where(m => m.DeclaringType == typeof(Conjunction)).GroupBy(m => m.Name))
    {
        if (g.Key != "Version" && g.Count() != 2)
        {
            throw new Exception(g.Key + " has " + g.Count() + " overloads");
        }
    }
});

Test("replay f64 fixtures", () => { string? bad = Replay(f64, run64, Math.Pow(2, -52)); if (bad is not null) { throw new Exception(bad); } });
Test("replay f32 fixtures", () => { string? bad = Replay(f32, run32, Math.Pow(2, -23)); if (bad is not null) { throw new Exception(bad); } });

Test("replay on 4 threads", () =>
{
    string?[] results = new string?[4];
    Thread[] threads = Enumerable.Range(0, 4).Select(i => new Thread(() =>
    {
        results[i] = Replay(f64, run64, Math.Pow(2, -52), i, 4) ?? Replay(f32, run32, Math.Pow(2, -23), i, 4);
    })).ToArray();
    foreach (Thread t in threads)
    {
        t.Start();
    }

    foreach (Thread t in threads)
    {
        t.Join();
    }

    string? bad = results.FirstOrDefault(r => r is not null);
    if (bad is not null)
    {
        throw new Exception(bad);
    }
});

Test("rejected input raises ConjunctionException with kind and fields", () =>
{
    State bad = new(new Vec3(double.NaN, 0, 0), new Vec3(0, 0, 0));
    State good = new(new Vec3(1, 0, 0), new Vec3(0, 1, 0));
    ConjunctionException e = Assert.Throws<ConjunctionException>(() => Conjunction.ClosestApproach(bad, good));
    if (e.Kind != ErrorKind.InvalidInput || e.Field != "s1" || e.ArgumentPosition != 0 || e.Reason.Length == 0)
    {
        throw new Exception("detail: " + e.Kind + " " + e.Field + " " + e.ArgumentPosition + " " + e.Reason);
    }

    ConjunctionException f = Assert.Throws<ConjunctionException>(() => Conjunction.NormalQuantile(2.0));
    if (f.Kind != ErrorKind.InvalidInput)
    {
        throw new Exception("kind " + f.Kind);
    }

    // The process goes on after an error.
    if (Conjunction.NormalQuantile(0.5) != 0.0)
    {
        throw new Exception("median");
    }
});

Test("functions outside the fixtures give consistent results", () =>
{
    double x = 1.3;
    double back = Conjunction.NormalUpperQuantile(Conjunction.NormalUpperTail(x));
    Check(Math.Abs(back - x) < 1e-9, "quantile of tail " + back);
    Check(Conjunction.Version().Length > 0, "version");
    Pair p = Conjunction.NormalQuantile(0.975) > 1.9 ? new Pair(0, 0) : throw new Exception("quantile");
    Check(p.Lo == 0, "pair");
    Frame rtn = Conjunction.RtnFrame(new State(new Vec3(7000, 0, 0), new Vec3(0, 7.5, 0)));
    Check(Math.Abs(rtn.X.X - 1) < 1e-12 && Math.Abs(rtn.Y.Y - 1) < 1e-12, "rtn frame");
    Vec3 axes = new(10, 10, 10);
    double d = Conjunction.EllipsoidDuration(new Vec3(-20, 0, 0), new Vec3(1, 0, 0), axes);
    Pair io = Conjunction.EllipsoidEntryExit(new Vec3(-20, 0, 0), new Vec3(1, 0, 0), axes);
    Check(Math.Abs(d - (io.Hi - io.Lo)) < 1e-9 && Math.Abs(d - 20) < 1e-9, "ellipsoid " + d);
    Encounter e = new(0.1, 0.1, 0.04, 0.0, 0.04);
    PcMax m = Conjunction.PcMaxSmallRadius(e, 0.01);
    Check(m.Pc > 0 && Conjunction.PcSmallRadius(e, 0.01) <= m.Pc * (1 + 1e-9), "pc max");
    float f = Conjunction.PcFoster(new EncounterF32(0.1f, 0.1f, 0.04f, 0f, 0.04f), 0.01f);
    Check(f > 0f, "f32 foster");
    MonteCarlo mc = Conjunction.PcMonteCarlo(new State(new Vec3(0, 0, 0), new Vec3(0, 0, 0)), Enumerable.Range(0, 36).Select(i => i % 7 == 0 ? 1.0 : 0.0).ToArray(), 1.0, new double[] { 0, 0, 0, 0, 0, 0, 5, 5, 5, 5, 5, 5 }, 0.05);
    Check(mc.Samples > 0, "monte carlo samples");
});

Test("loader names the variable and the file when the library is missing", () =>
{
    string self = Environment.ProcessPath ?? "dotnet";
    ProcessStartInfo info = new(self, Environment.ProcessPath is not null && Path.GetFileNameWithoutExtension(self) == "dotnet" ? "\"" + Assembly.GetEntryAssembly()!.Location + "\" --load" : "--load")
    {
        RedirectStandardOutput = true,
        RedirectStandardError = true,
    };
    info.Environment["RICEMATH_CONJUNCTION_LIB"] = Path.Combine(root, "target", "no-such-dir", "nothing.so");
    using Process p = Process.Start(info)!;
    string err = p.StandardError.ReadToEnd();
    p.WaitForExit();
    Check(p.ExitCode != 0 && err.Contains("RICEMATH_CONJUNCTION_LIB") && err.Contains("ricemath_conjunction_capi"), "message: " + err);
});

Console.WriteLine(failures.Count == 0 ? "ALL TESTS PASSED" : failures.Count + " TESTS FAILED");
return failures.Count == 0 ? 0 : 1;

static void Check(bool ok, string what)
{
    if (!ok)
    {
        throw new Exception(what);
    }
}

internal static class Assert
{
    internal static T Throws<T>(Action body)
        where T : Exception
    {
        try
        {
            body();
        }
        catch (T e)
        {
            return e;
        }

        throw new Exception("no " + typeof(T).Name);
    }
}
