using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;
using System.Text;

namespace RiceMath.Conjunction;

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    /// <summary>An input failed its check.</summary>
    InvalidInput = 1,

    /// <summary>The result has no value.</summary>
    NoValue = 2,

    /// <summary>The method did not converge.</summary>
    NoConvergence = 3,

    /// <summary>A null pointer reached the C library.</summary>
    NullPointer = 4,

    /// <summary>The C library caught an internal failure.</summary>
    Panic = 5,

    /// <summary>Any other error.</summary>
    Unknown = 6,

    /// <summary>An output of a call with numbers that have an uncertainty is unavailable.</summary>
    Unavailable = 7,
}

[InlineArray(32)]
internal struct FieldBuffer
{
    private byte first;
}

[InlineArray(128)]
internal struct ReasonBuffer
{
    private byte first;
}

[StructLayout(LayoutKind.Sequential)]
internal struct ErrorDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public FieldBuffer Field;
    public ReasonBuffer Reason;
}

/// <summary>The one exception of the library. It carries the error kind and the fields of the C error detail.</summary>
public sealed class ConjunctionException : Exception
{
    internal ConjunctionException(ErrorKind kind, int? argumentPosition, string field, string reason, ulong? expected, ulong? found, ulong? index, double? expectedValue, double? foundValue)
        : base(Describe(kind, argumentPosition, field, reason))
    {
        Kind = kind;
        ArgumentPosition = argumentPosition;
        Field = field;
        Reason = reason;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>The kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>The zero-based position of the argument in the C call, or null when none is named.</summary>
    public int? ArgumentPosition { get; }

    /// <summary>The name of the input that failed, or an empty string.</summary>
    public string Field { get; }

    /// <summary>The reason, or an empty string.</summary>
    public string Reason { get; }

    /// <summary>The expected count, when the library gives one.</summary>
    public ulong? Expected { get; }

    /// <summary>The count found, when the library gives one.</summary>
    public ulong? Found { get; }

    /// <summary>The index of the failing element, when the library gives one.</summary>
    public ulong? Index { get; }

    /// <summary>The expected value, when the library gives one.</summary>
    public double? ExpectedValue { get; }

    /// <summary>The value found, when the library gives one.</summary>
    public double? FoundValue { get; }

    internal static ConjunctionException From(int code, in ErrorDetail detail)
    {
        int rawKind = Native.ErrorKind(code);
        ErrorKind kind = rawKind is (>= 1 and <= 5) or 7 ? (ErrorKind)rawKind : ErrorKind.Unknown;
        int position = (int)((uint)code >> 8);
        int? argument = position > 0 ? position - 1 : null;
        ErrorDetail copy = detail;
        string field = Text(copy.Field);
        string reason = Text(copy.Reason);
        uint set = copy.Set;
        return new ConjunctionException(
            kind,
            argument,
            field,
            reason,
            (set & 1) != 0 ? copy.Expected : null,
            (set & 2) != 0 ? copy.Found : null,
            (set & 4) != 0 ? copy.Index : null,
            (set & 8) != 0 ? copy.ExpectedValue : null,
            (set & 16) != 0 ? copy.FoundValue : null);
    }

    private static string Text<T>(in T buffer)
        where T : struct
    {
        ReadOnlySpan<byte> bytes = MemoryMarshal.AsBytes(new ReadOnlySpan<T>(in buffer));
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Describe(ErrorKind kind, int? argument, string field, string reason)
    {
        StringBuilder text = new(kind.ToString());
        if (field.Length > 0)
        {
            text.Append(": ").Append(field);
        }

        if (argument is not null)
        {
            text.Append(" (argument ").Append(argument.Value).Append(')');
        }

        if (reason.Length > 0)
        {
            text.Append(": ").Append(reason);
        }

        return text.ToString();
    }
}
