package com.ricemath.astroobs;

/** A measured input: a value and its standard deviation in the unit of the value.
 * @param value the measured value
 * @param stdDev the standard deviation: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Check the standard deviation.
     * @throws AstroObsException of kind INVALID_INPUT with field std_dev if stdDev is negative, infinite or NaN
     */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new AstroObsException(AstroObsException.Kind.INVALID_INPUT, "std_dev",
                "standard deviation must be finite and not negative, found " + stdDev);
        }
    }

    /** Return an input with zero uncertainty.
     * @param x the exact value
     * @return the measured input with standard deviation zero
     */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
