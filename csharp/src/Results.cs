// Results that hold more than one number.

namespace RiceMath.AstroObs;

/// <summary>The line of a Langley fit, in double precision.</summary>
/// <param name="Slope">Magnitudes per airmass.</param>
/// <param name="Intercept">Magnitudes at airmass 0.</param>
public readonly record struct LineFit(double Slope, double Intercept);

/// <summary>The line of a Langley fit, in single precision.</summary>
/// <param name="Slope">Magnitudes per airmass.</param>
/// <param name="Intercept">Magnitudes at airmass 0.</param>
public readonly record struct LineFitF32(float Slope, float Intercept);
