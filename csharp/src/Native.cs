// Library loader and shared native types.

using System.Reflection;
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.AstroObs;

[InlineArray(32)]
internal struct Name32
{
    private byte first;
}

[InlineArray(128)]
internal struct Name128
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
    public Name32 Field;
    public Name128 Reason;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeLineFit
{
    public double Slope;
    public double Intercept;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NativeLineFitF32
{
    public float Slope;
    public float Intercept;
}

internal static partial class Native
{
    internal const string Library = "ricemath_astro_obs_capi";
    internal const string EnvironmentVariable = "RICEMATH_ASTRO_OBS_LIB";

    private static readonly double[] DummyDouble = new double[1];
    private static readonly float[] DummyFloat = new float[1];

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    [LibraryImport(Library, EntryPoint = "rm_astroobs_error_kind")]
    internal static partial int rm_astroobs_error_kind(int code);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_error_kind_name")]
    internal static partial nint rm_astroobs_error_kind_name(int code);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_version")]
    internal static partial nint rm_astroobs_version();

    /// <summary>A reference to the first element; C needs a non-null pointer even for an empty slice.</summary>
    /// <param name="span">The slice.</param>
    /// <returns>A reference that is never null.</returns>
    internal static ref readonly double First(ReadOnlySpan<double> span)
    {
        if (span.IsEmpty)
        {
            return ref DummyDouble[0];
        }

        return ref MemoryMarshal.GetReference(span);
    }

    /// <summary>A reference to the first element; C needs a non-null pointer even for an empty slice.</summary>
    /// <param name="span">The slice.</param>
    /// <returns>A reference that is never null.</returns>
    internal static ref readonly float First(ReadOnlySpan<float> span)
    {
        if (span.IsEmpty)
        {
            return ref DummyFloat[0];
        }

        return ref MemoryMarshal.GetReference(span);
    }

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return "ricemath_astro_obs_capi.dll";
        }

        return OperatingSystem.IsMacOS() ? "libricemath_astro_obs_capi.dylib" : "libricemath_astro_obs_capi.so";
    }

    internal static string Runtime()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static nint Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Library)
        {
            return 0;
        }

        string file = FileName();
        string? fromEnvironment = Environment.GetEnvironmentVariable(EnvironmentVariable);
        if (!string.IsNullOrEmpty(fromEnvironment))
        {
            if (NativeLibrary.TryLoad(fromEnvironment, out nint handle))
            {
                return handle;
            }

            throw new DllNotFoundException(
                $"Cannot load {fromEnvironment} named by the environment variable {EnvironmentVariable}. "
                + $"Set it to the full path of {file}.");
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", Runtime(), "native", file);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out nint packagedHandle))
        {
            return packagedHandle;
        }

        string beside = Path.Combine(AppContext.BaseDirectory, file);
        if (File.Exists(beside) && NativeLibrary.TryLoad(beside, out nint besideHandle))
        {
            return besideHandle;
        }

        if (NativeLibrary.TryLoad(file, assembly, searchPath, out nint systemHandle))
        {
            return systemHandle;
        }

        throw new DllNotFoundException(
            $"Cannot find the C library {file}. Set the environment variable {EnvironmentVariable} "
            + $"to the full path of {file}, or put it where the system looks for libraries.");
    }
}
