package com.ricemath.astroobs;

import java.util.ArrayList;
import java.util.List;

/** Result of a call with measured inputs.
 * @param output name of the output
 * @param rawValue the value, valid only when the output is available
 * @param rawStdDev the propagated standard deviation, valid only when the output is available
 * @param gradient partial derivatives of the value by each input; empty when not reported
 * @param warnings the warnings of the call
 * @param unavailableReason the native reason when the output is unavailable, else null
 */
public record MeasuredResult(String output, double rawValue, double rawStdDev, double[] gradient,
        List<Warning> warnings, String unavailableReason) {
    private static final System.Logger LOG = System.getLogger("com.ricemath.astroobs");

    /** A warning about one input.
     * @param kind the warning kind, for example near_limit
     * @param input name of the affected input
     */
    public record Warning(String kind, String input) {
        @Override public String toString() { return kind + " (" + input + ")"; }
    }

    /** Copy the mutable parts. */
    public MeasuredResult {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /** Decode a native note and log one WARNING when a warning exists.
     * @param output name of the output
     * @param value native value
     * @param stdDev native standard deviation
     * @param gradient partial derivatives, may be empty
     * @param note native note: 0, or kind + 256 * (input position + 1)
     * @param inputNames names of the measured inputs in call order
     * @return the result
     */
    static MeasuredResult fromNote(String output, double value, double stdDev, double[] gradient,
            int note, List<String> inputNames) {
        var warnings = new ArrayList<Warning>();
        String reason = null;
        int kind = note & 255;
        int position = note / 256 - 1;
        String input = position >= 0 && position < inputNames.size() ? inputNames.get(position) : "unknown";
        if (kind == 1) warnings.add(new Warning("near_limit", input));
        else if (kind == 2) reason = "unavailable: input " + input;
        else if (note != 0) warnings.add(new Warning("unknown", input));
        var result = new MeasuredResult(output, value, stdDev, gradient, warnings, reason);
        if (!warnings.isEmpty()) {
            LOG.log(System.Logger.Level.WARNING, "{0}: {1}", output, warnings);
        }
        return result;
    }

    /** Tell whether the output can be read.
     * @return true when available
     */
    public boolean isAvailable() { return unavailableReason == null; }

    /** Return the value.
     * @return the value
     * @throws AstroObsException of kind UNAVAILABLE naming the output and the reason
     */
    public double value() { return require(rawValue); }

    /** Return the propagated standard deviation.
     * @return the standard deviation
     * @throws AstroObsException of kind UNAVAILABLE naming the output and the reason
     */
    public double stdDev() { return require(rawStdDev); }

    private double require(double number) {
        if (unavailableReason != null) {
            throw new AstroObsException(AstroObsException.Kind.UNAVAILABLE, output, unavailableReason);
        }
        return number;
    }

    @Override public String toString() {
        if (!isAvailable()) return output + " unavailable: " + unavailableReason;
        return output + " = " + rawValue + " +- " + rawStdDev
            + (warnings.isEmpty() ? "" : " warnings " + warnings);
    }
}
