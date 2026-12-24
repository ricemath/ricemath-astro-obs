package com.ricemath.astroobs;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Tests of Measured, MeasuredResult and the uncertainty error kinds; no native library is loaded. */
public final class MeasuredTest {
    private MeasuredTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static void measuredAndExact() {
        var m = new Measured(1.5, 0.25);
        check(m.value() == 1.5 && m.stdDev() == 0.25, "retained numbers");
        var e = Measured.exact(-3.0);
        check(e.value() == -3.0 && e.stdDev() == 0.0, "exact has zero deviation");
    }

    private static void invalidStdDev() {
        for (double bad : new double[]{-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("accepted " + bad);
            } catch (AstroObsException e) {
                check(e.field().equals("std_dev"), "field std_dev");
                check(e.kind() == AstroObsException.Kind.INVALID_INPUT, "kind invalid input");
            }
        }
    }

    private static void visibleWarning() {
        var records = new ArrayList<LogRecord>();
        var logger = java.util.logging.Logger.getLogger("com.ricemath.astroobs");
        var handler = new Handler() {
            @Override public void publish(LogRecord r) { records.add(r); }
            @Override public void flush() {}
            @Override public void close() {}
        };
        logger.addHandler(handler);
        MeasuredResult r;
        try {
            r = MeasuredResult.fromNote("airmass_spherical", 2.0, 0.1, new double[]{0.5, 1.5},
                1 + 256 * 2, List.of("zenith", "radius_ratio"));
        } finally {
            logger.removeHandler(handler);
        }
        check(r.isAvailable() && r.gradient().length == 2, "available with gradient");
        check(r.warnings().size() == 1 && r.warnings().get(0).input().equals("radius_ratio"), "warning input");
        check(r.warnings().get(0).kind().equals("near_limit"), "warning kind");
        check(r.toString().contains("near_limit") && r.toString().contains("radius_ratio"), "toString names input");
        long warnings = records.stream().filter(x -> x.getLevel().equals(Level.WARNING)).count();
        check(warnings == 1, "exactly one WARNING, found " + warnings);
        check(MeasuredResult.fromNote("o", 1, 0, new double[0], 0, List.of("a")).warnings().isEmpty(), "no note");
    }

    private static void unavailable() {
        var r = MeasuredResult.fromNote("transmission", Double.NaN, Double.NaN, new double[0],
            2 + 256, List.of("optical_depth", "airmass"));
        check(!r.isAvailable(), "not available");
        try {
            r.value();
            throw new AssertionError("read succeeded");
        } catch (AstroObsException e) {
            check(e.kind() == AstroObsException.Kind.UNAVAILABLE, "kind unavailable");
            check(e.field().equals("transmission"), "names the output");
            check(e.reason().contains("optical_depth"), "names the reason");
        }
    }

    /** Run the checks.
     * @param args unused
     */
    public static void main(String[] args) {
        measuredAndExact();
        invalidStdDev();
        visibleWarning();
        unavailable();
        System.out.println("MEASURED OK");
    }
}
