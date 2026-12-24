// Shared code of the measured overloads. The methods themselves are in AstroObsLib.Uncertain.Generated.cs.

namespace RiceMath.AstroObs;

public static partial class AstroObsLib
{
    private static AstroObsException LengthError(string field, int expected, int found)
    {
        return new AstroObsException(
            AstroObsErrorKind.InvalidLength, field, "expected " + expected + " elements, found " + found);
    }

    private static unsafe MeasuredResult Propagate(
        string output,
        string[] names,
        ReadOnlySpan<double> values,
        ReadOnlySpan<double> stdDevs,
        ReadOnlySpan<double> correlation,
        delegate*<double*, double*, double*, double*, double*, int*, double*, ErrorDetail*, int> call)
    {
        int n = names.Length;
        if (values.Length != n)
        {
            throw LengthError("values", n, values.Length);
        }

        if (stdDevs.Length != n)
        {
            throw LengthError("stdDevs", n, stdDevs.Length);
        }

        if (!correlation.IsEmpty && correlation.Length != n * n)
        {
            throw LengthError("correlation", n * n, correlation.Length);
        }

        double outValue;
        double outStdDev;
        int note;
        double[] gradient = new double[n];
        var detail = default(ErrorDetail);
        int code;
        fixed (double* v = values)
        fixed (double* s = stdDevs)
        fixed (double* c = correlation)
        fixed (double* g = gradient)
        {
            code = call(v, s, correlation.IsEmpty ? null : c, &outValue, &outStdDev, &note, g, &detail);
        }

        Check(code, in detail);
        int kind = note & 255;
        int position = (note / 256) - 1;
        string input = position >= 0 && position < n ? names[position] : "unknown";
        MeasuredWarning[] warnings = kind switch
        {
            0 => [],
            1 => [new MeasuredWarning("near_limit", input)],
            2 => [],
            _ => [new MeasuredWarning("unknown", input)],
        };
        if (kind == 2)
        {
            // A function here has one output, so an unavailable output is an error.
            throw new AstroObsException(AstroObsErrorKind.Unavailable, output, "unavailable: input " + input);
        }

        return new MeasuredResult(output, outValue, outStdDev, gradient, warnings, null);
    }
}
