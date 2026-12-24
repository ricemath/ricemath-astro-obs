// Numbers with an uncertainty: the input type, the result type and the warning type.

using System.Globalization;

namespace RiceMath.AstroObs;

/// <summary>A measured input: a value and its standard deviation, in the unit of the value.</summary>
/// <param name="Value">The measured value.</param>
/// <param name="StdDev">The standard deviation: finite and not negative. Zero means an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Gets the standard deviation, checked when the value is made.</summary>
    /// <exception cref="AstroObsException">Kind InvalidInput with the field std_dev, when negative, infinite or NaN.</exception>
    public double StdDev { get; } = Verify(StdDev);

    /// <summary>An input with a standard deviation of zero.</summary>
    /// <param name="x">The exact value.</param>
    /// <returns>The measured input.</returns>
    public static Measured Exact(double x)
    {
        return new Measured(x, 0.0);
    }

    private static double Verify(double stdDev)
    {
        if (!(stdDev >= 0.0) || double.IsInfinity(stdDev))
        {
            throw new AstroObsException(
                AstroObsErrorKind.InvalidInput,
                "std_dev",
                "std_dev must be finite and not negative, found " + stdDev.ToString("R", CultureInfo.InvariantCulture));
        }

        return stdDev;
    }
}

/// <summary>A warning about one input of a call with measured inputs.</summary>
/// <param name="Kind">The kind, for example near_limit.</param>
/// <param name="Input">The name of the input.</param>
public readonly record struct MeasuredWarning(string Kind, string Input)
{
    /// <inheritdoc/>
    public override string ToString()
    {
        return Kind + " (" + Input + ")";
    }
}

/// <summary>The result of a call with measured inputs.</summary>
public sealed record MeasuredResult
{
    private readonly double value;
    private readonly double stdDev;
    private readonly string? unavailableReason;

    internal MeasuredResult(
        string output, double value, double stdDev, double[] gradient, MeasuredWarning[] warnings, string? unavailableReason)
    {
        Output = output;
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        Warnings = warnings;
        this.unavailableReason = unavailableReason;
    }

    /// <summary>Gets the name of the output.</summary>
    public string Output { get; }

    /// <summary>Gets the partial derivatives of the value by each input, in the plain order.</summary>
    public IReadOnlyList<double> Gradient { get; }

    /// <summary>Gets the warnings of the call; empty when none.</summary>
    public IReadOnlyList<MeasuredWarning> Warnings { get; }

    /// <summary>Gets a value that tells whether the output can be read.</summary>
    public bool IsAvailable => unavailableReason is null;

    /// <summary>Gets the value; it has the bits of the plain result.</summary>
    /// <exception cref="AstroObsException">Kind Unavailable, when the output is unavailable.</exception>
    public double Value => Require(value);

    /// <summary>Gets the propagated standard deviation, in the unit of the value.</summary>
    /// <exception cref="AstroObsException">Kind Unavailable, when the output is unavailable.</exception>
    public double StdDev => Require(stdDev);

    /// <inheritdoc/>
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return Output + " unavailable: " + unavailableReason;
        }

        string text = Output + " = " + value.ToString("R", CultureInfo.InvariantCulture) + " +- "
            + stdDev.ToString("R", CultureInfo.InvariantCulture);
        return Warnings.Count == 0 ? text : text + " warnings " + string.Join(", ", Warnings);
    }

    private double Require(double number)
    {
        if (unavailableReason is not null)
        {
            throw new AstroObsException(AstroObsErrorKind.Unavailable, Output, unavailableReason);
        }

        return number;
    }
}
