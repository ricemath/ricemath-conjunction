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
    foreach (IGrouping<string, MethodInfo> g in typeof(Conjunction).GetMethods(BindingFlags.Public | BindingFlags.Static).Where(m => m.DeclaringType == typeof(Conjunction) && !m.Name.EndsWith("Propagate", StringComparison.Ordinal) && !m.GetParameters().Any(p => p.ParameterType == typeof(Measured) || p.ParameterType == typeof(MeasuredEncounter))).GroupBy(m => m.Name))
    {
        if (g.Key != "Version" && g.Count() != 2)
        {
            throw new Exception(g.Key + " has " + g.Count() + " overloads");
        }
    }
});

Test("replay f64 fixtures", () => { string? bad = Replay(f64, run64, Math.Pow(2, -52)); if (bad is not null) { throw new Exception(bad); } });
Test("replay f32 fixtures", () => { string? bad = Replay(f32, run32, Math.Pow(2, -23)); if (bad is not null) { throw new Exception(bad); } });

// Given the reference rows of tests/data, when each is called, then the result is in the bound of the Rust test.
static string? Distance3Rows(string file, bool single, double eps, double tiny)
{
    int seen = 0;
    foreach (string line in File.ReadLines(file).Where(l => !l.StartsWith('#')))
    {
        string[] cells = line.Split('\t');
        if (cells[0] != "mahalanobis_3d" && cells[0] != "mahalanobis_3d_tail")
        {
            continue;
        }

        foreach (string cell in cells.Skip(1))
        {
            string[] parts = cell.Split('|');
            double[] a = parts[0].Split(' ').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();
            string[] res = parts[1].Split(' ');
            seen++;
            double y = double.NaN;
            ConjunctionException? raised = null;
            try
            {
                if (cells[0] == "mahalanobis_3d_tail")
                {
                    y = single ? Conjunction.Mahalanobis3DTail((float)a[0]) : Conjunction.Mahalanobis3DTail(a[0]);
                }
                else if (single)
                {
                    y = Conjunction.Mahalanobis3D(new Vec3F32((float)a[0], (float)a[1], (float)a[2]), new Vec3F32((float)a[3], (float)a[4], (float)a[5]),
                        new Cov3F32((float)a[6], (float)a[7], (float)a[8], (float)a[9], (float)a[10], (float)a[11]),
                        new Cov3F32((float)a[12], (float)a[13], (float)a[14], (float)a[15], (float)a[16], (float)a[17]));
                }
                else
                {
                    y = Conjunction.Mahalanobis3D(new Vec3(a[0], a[1], a[2]), new Vec3(a[3], a[4], a[5]),
                        new Cov3(a[6], a[7], a[8], a[9], a[10], a[11]), new Cov3(a[12], a[13], a[14], a[15], a[16], a[17]));
                }
            }
            catch (ConjunctionException ex)
            {
                raised = ex;
            }

            if (res[0] != "-")
            {
                if (raised?.Kind != ErrorKind.InvalidInput || raised.Field != res[0]["InvalidInput:".Length..])
                {
                    return cell + ": expected " + res[0];
                }

                continue;
            }

            double o = double.Parse(res[1], CultureInfo.InvariantCulture);
            double scale = double.Parse(res[2], CultureInfo.InvariantCulture);
            if (raised is not null || !(Math.Abs(y - o) <= (64 * eps * scale * Math.Abs(o)) + tiny))
            {
                return cell + ": got " + y.ToString("R", CultureInfo.InvariantCulture);
            }
        }
    }

    return seen >= 100 ? null : "too few rows in " + file;
}

string distance3 = Path.Combine(root, "tests", "data");
Test("distance3 f64 reference rows", () => { string? bad = Distance3Rows(Path.Combine(distance3, "distance3.tsv"), false, Math.Pow(2, -52), double.Epsilon); if (bad is not null) { throw new Exception(bad); } });
Test("distance3 f32 reference rows", () => { string? bad = Distance3Rows(Path.Combine(distance3, "distance3_f32.tsv"), true, Math.Pow(2, -23), Math.Pow(2, -126)); if (bad is not null) { throw new Exception(bad); } });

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

Test("replay uncertain reference: Measured overloads and Propagate agree with the table", () =>
{
    int rows = 0;
    string[] columns = ["function", "variant", "values", "std_dev", "gradient", "output_std_dev", "value"];
    foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")).Where(l => l.Length > 0 && !l.StartsWith('#')))
    {
        Dictionary<string, string> row = columns.Zip(line.Split('\t')).ToDictionary(p => p.First, p => p.Second);
        string function = row["function"];
        bool measured = function.EndsWith("_u", StringComparison.Ordinal);
        string name = function[..function.LastIndexOf('_')];
        if (name.EndsWith("_propagate", StringComparison.Ordinal))
        {
            name = name[..name.LastIndexOf('_')];
        }

        string variant = row["variant"];
        string[] parts = variant.Split('/');
        double[] v = row["values"].Split(' ').Select(ParseNumber).ToArray();
        double[] s = row["std_dev"].Split(' ').Select(ParseNumber).ToArray();
        double[]? corr = parts[0] == "linked" ? Enumerable.Repeat(1.0, v.Length * v.Length).ToArray() : null;
        IReadOnlyList<MeasuredResult> outs = UncertainReplay.Call(name, measured, v, s, corr);
        int index = parts.Length > 1 && (parts[1] == "k" || parts[1] == "hi" || parts[1] == "var_minor") ? 1 : 0;
        if (parts.Length > 1 && parts[1] == "angle")
        {
            index = 2;
        }

        MeasuredResult o = outs[index];
        string at = function + " " + variant;
        Near(o.Value, ParseNumber(row["value"]), at + " value");
        Near(o.StdDev, ParseNumber(row["output_std_dev"]), at + " std_dev");
        double[] g = row["gradient"].Split(' ').Select(ParseNumber).ToArray();
        for (int j = 0; j < g.Length; j++)
        {
            Near(o.Gradient[j], g[j], at + " gradient " + j);
        }

        rows++;
    }

    Check(rows > 50, "rows " + rows);
});

static void Near(double got, double want, string what)
{
    Check(Math.Abs(got - want) <= 1e-9 * Math.Abs(want) + (want == 0 ? 1e-300 : 0), what + ": got " + got.ToString("R", CultureInfo.InvariantCulture) + " want " + want.ToString("R", CultureInfo.InvariantCulture));
}

Test("value of an uncertain result has the bits of the plain result", () =>
{
    Encounter e = new(1, 0.5, 4, 0.5, 2);
    double plain = Conjunction.PcFoster(e, 0.3);
    MeasuredResult m = Conjunction.PcFoster(MeasuredEncounter.Exact(e), Measured.Exact(0.3));
    Check(BitConverter.DoubleToInt64Bits(plain) == BitConverter.DoubleToInt64Bits(m.Value), "bits");
    Check(m.StdDev == 0 && m.Warnings.Count == 0 && m.IsAvailable, "exact inputs");
    Check(BitConverter.DoubleToInt64Bits(Conjunction.NormalQuantile(0.3)) == BitConverter.DoubleToInt64Bits(Conjunction.NormalQuantile(new Measured(0.3, 0.01)).Value), "quantile bits");
});

Test("plain calls with double and float arguments compile without a cast and stay unambiguous", () =>
{
    double a = Conjunction.NormalQuantile(0.5);
    float b = Conjunction.NormalQuantile(0.5f);
    double c = Conjunction.NormalUpperTail(1.0);
    float d = Conjunction.NormalUpperTail(1.0f);
    double f = Conjunction.PcFoster(new Encounter(1, 0.5, 4, 0.5, 2), 0.3);
    float h = Conjunction.PcFoster(new EncounterF32(1, 0.5f, 4, 0.5f, 2), 0.3f);
    Check(a == 0 && b == 0 && c > 0 && d > 0 && f > 0 && h > 0, "plain values");
});

Test("near_limit warning names the input and ToString shows it; a negative std_dev names std_dev", () =>
{
    MeasuredResult r = Conjunction.NormalQuantile(new Measured(0.999, 0.001));
    Check(r.Warnings.Count == 1 && r.Warnings[0].Contains("(p)") && r.ToString().Contains("warning"), "warning " + r);
    ConjunctionException e = Assert.Throws<ConjunctionException>(() => Conjunction.NormalQuantile(new Measured(0.5, -1)));
    Check(e.Field == "std_dev", "field " + e.Field);
    Assert.Throws<ConjunctionException>(() => Conjunction.NormalQuantile(new Measured(0.5, double.NaN)));
    Assert.Throws<ConjunctionException>(() => Conjunction.NormalQuantile(new Measured(1.5, 0.1)));
});

// The two examples of the README section "Numbers with an uncertainty": the code is repeated here and its output must equal the page.
static string[] ReadmeExample()
{
    Encounter e = new(3.0, 0.0, 4.0, 0.0, 1.0);
    double plain = Conjunction.PcFoster(e, 0.5);
    MeasuredResult measured = Conjunction.PcFoster(
        new MeasuredEncounter(new Measured(3.0, 0.1), new Measured(0.0, 0.1), new Measured(4.0, 0.2), Measured.Exact(0.0), new Measured(1.0, 0.05)),
        new Measured(0.5, 0.01));
    MeasuredResult edge = Conjunction.NormalQuantile(new Measured(0.999, 0.001));
    return
    [
        "plain: " + plain.ToString("0.000000e+0", CultureInfo.InvariantCulture),
        "measured: " + measured.Value.ToString("0.000000e+0", CultureInfo.InvariantCulture) + " +/- " + measured.StdDev.ToString("0.000e+0", CultureInfo.InvariantCulture),
        "edge: " + edge.Warnings[0],
    ];
}

Test("README example output equals the page", () =>
{
    string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
    Match m = Regex.Match(readme, @"## Numbers with an uncertainty.*?Output:\s*```text\r?\n(.*?)```", RegexOptions.Singleline);
    Check(m.Success, "no output block in the section; code gives " + string.Join(" / ", ReadmeExample()));
    string[] page = m.Groups[1].Value.Split('\n', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
    Check(page.SequenceEqual(ReadmeExample()), "page: " + string.Join(" | ", page) + " code: " + string.Join(" | ", ReadmeExample()));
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
