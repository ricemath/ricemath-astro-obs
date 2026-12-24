// The error of a failed call.

using System.Text;

namespace RiceMath.AstroObs;

/// <summary>The kind of an error of the C library.</summary>
public enum AstroObsErrorKind
{
    /// <summary>No error; only the decoding helper gives this.</summary>
    Ok = 0,

    /// <summary>An input is outside its allowed range.</summary>
    InvalidInput = 1,

    /// <summary>The inputs are valid, but no finite result exists.</summary>
    NoValue = 2,

    /// <summary>A pointer was null.</summary>
    NullPointer = 3,

    /// <summary>The library caught an internal panic.</summary>
    Panic = 4,

    /// <summary>An error that this version does not know.</summary>
    UnknownError = 5,

    /// <summary>An output of a call with measured inputs is unavailable: the step across a jump is too large.</summary>
    Unavailable = 6,

    /// <summary>An array of a call with measured inputs has the wrong length.</summary>
    InvalidLength = 7,
}

/// <summary>Thrown when the C library rejects a call. It carries the fields of the C error detail.</summary>
public sealed class AstroObsException : Exception
{
    internal AstroObsException(int code, in ErrorDetail detail)
        : base(Describe(code, in detail))
    {
        int full = detail.Code != 0 ? detail.Code : code;
        Kind = KindOf(full);
        Argument = (full / 256) - 1;
        Set = detail.Set;
        Expected = detail.Expected;
        Found = detail.Found;
        Index = detail.Index;
        ExpectedValue = detail.ExpectedValue;
        FoundValue = detail.FoundValue;
        Field = Text(detail.Field);
        Reason = Text(detail.Reason);
    }

    internal AstroObsException(AstroObsErrorKind kind, string field, string reason)
        : base(kind + ": " + field + ": " + reason)
    {
        Kind = kind;
        Argument = -1;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the error kind.</summary>
    public AstroObsErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the C argument, or -1 when none.</summary>
    public int Argument { get; }

    /// <summary>Gets the bits that tell which number fields are valid (1, 2, 4, 8, 16).</summary>
    public uint Set { get; }

    /// <summary>Gets an expected count; valid when bit 1 of <see cref="Set"/> is set.</summary>
    public ulong Expected { get; }

    /// <summary>Gets a found count; valid when bit 2 of <see cref="Set"/> is set.</summary>
    public ulong Found { get; }

    /// <summary>Gets an element index; valid when bit 4 of <see cref="Set"/> is set.</summary>
    public ulong Index { get; }

    /// <summary>Gets an expected value; valid when bit 8 of <see cref="Set"/> is set.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets a found value; valid when bit 16 of <see cref="Set"/> is set.</summary>
    public double FoundValue { get; }

    /// <summary>Gets the name of the input that failed; empty when none.</summary>
    public string Field { get; }

    /// <summary>Gets the reason, in plain words.</summary>
    public string Reason { get; }

    internal static AstroObsErrorKind KindOf(int code)
    {
        return (code & 255) switch
        {
            0 => AstroObsErrorKind.Ok,
            1 => AstroObsErrorKind.InvalidInput,
            2 => AstroObsErrorKind.NoValue,
            3 => AstroObsErrorKind.NullPointer,
            4 => AstroObsErrorKind.Panic,
            _ => AstroObsErrorKind.UnknownError,
        };
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Describe(int code, in ErrorDetail detail)
    {
        int full = detail.Code != 0 ? detail.Code : code;
        return KindOf(full) + ": " + Text(detail.Field) + ": " + Text(detail.Reason);
    }
}
