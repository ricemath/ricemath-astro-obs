// Version and error helpers of the C library.

using System.Runtime.InteropServices;

namespace RiceMath.AstroObs;

public static partial class AstroObsLib
{
    private static void Check(int code, in ErrorDetail detail)
    {
        if (code != 0)
        {
            throw new AstroObsException(code, in detail);
        }
    }

    /// <summary>The version text of the C library.</summary>
    /// <returns>The version.</returns>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8(Native.rm_astroobs_version()) ?? string.Empty;
    }

    /// <summary>The error kind of an existing C status code.</summary>
    /// <param name="code">A status code.</param>
    /// <returns>The error kind.</returns>
    public static AstroObsErrorKind ErrorKind(int code)
    {
        return AstroObsException.KindOf(Native.rm_astroobs_error_kind(code));
    }

    /// <summary>The name that the C library gives to the error kind of a status code.</summary>
    /// <param name="code">A status code.</param>
    /// <returns>The name.</returns>
    public static string ErrorKindName(int code)
    {
        return Marshal.PtrToStringUTF8(Native.rm_astroobs_error_kind_name(code)) ?? string.Empty;
    }
}
