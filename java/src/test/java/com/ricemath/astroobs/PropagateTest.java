package com.ricemath.astroobs;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Tests of the Measured overloads and the Propagate methods; the argument is the reference table. */
public final class PropagateTest {
    private PropagateTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static String camel(String name) {
        String[] parts = name.split("_");
        var text = new StringBuilder(parts[0]);
        for (int i = 1; i < parts.length; i++) {
            text.append(Character.toUpperCase(parts[i].charAt(0))).append(parts[i].substring(1));
        }
        return text.toString();
    }

    private static Object call(Method method, Object... args) throws ReflectiveOperationException {
        try {
            return method.invoke(null, args);
        } catch (InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException re) throw re;
            throw e;
        }
    }

    private static MeasuredResult propagate(String function, double[] v, double[] s, double[][] r)
            throws ReflectiveOperationException {
        Method m = AstroObs.class.getMethod(camel(function) + "Propagate", double[].class, double[].class, double[][].class);
        return (MeasuredResult) call(m, v, s, r);
    }

    private static double plain(String function, double[] v) throws ReflectiveOperationException {
        Class<?>[] types = new Class<?>[v.length];
        Object[] args = new Object[v.length];
        Arrays.fill(types, double.class);
        for (int i = 0; i < v.length; i++) args[i] = v[i];
        return (double) call(AstroObs.class.getMethod(camel(function), types), args);
    }

    private static MeasuredResult overload(String function, Measured... inputs) throws ReflectiveOperationException {
        Class<?>[] types = new Class<?>[inputs.length];
        Arrays.fill(types, Measured.class);
        return (MeasuredResult) call(AstroObs.class.getMethod(camel(function), types), (Object[]) inputs);
    }

    /** Replay of the reference rows: the gradient agrees and the value has the bits of the plain call. */
    private static List<String> replay(Path table) throws Exception {
        var names = new ArrayList<String>();
        for (String line : Files.readAllLines(table)) {
            if (line.startsWith("#") || line.isBlank()) continue;
            String[] c = line.split("\t", -1);
            int n = Integer.parseInt(c[1]);
            double[] v = new double[n];
            double[] want = new double[n];
            double tiny = 0.0;
            for (int i = 0; i < n; i++) {
                v[i] = Double.parseDouble(c[2 + i]);
                want[i] = Double.parseDouble(c[10 + i]);
                tiny = Math.max(tiny, Math.abs(want[i]));
            }
            tiny = tiny * 1e-14 + 1e-30;
            MeasuredResult r = propagate(c[0], v, new double[n], null);
            for (int i = 0; i < n; i++) {
                check(Math.abs(r.gradient()[i] - want[i]) <= 1e-9 * Math.abs(want[i]) + tiny,
                    c[0] + " g[" + i + "] " + r.gradient()[i] + " vs " + want[i]);
            }
            check(r.stdDev() == 0.0, c[0] + " wholly exact gives zero stdDev");
            check(Double.doubleToRawLongBits(r.value()) == Double.doubleToRawLongBits(plain(c[0], v)),
                c[0] + " value bits");
            if (!names.contains(c[0])) names.add(c[0]);
        }
        return names;
    }

    /** Every function of the table has an all-Measured overload and a Propagate method. */
    private static void coverage(Path header) throws Exception {
        var names = new ArrayList<String>();
        var pattern = java.util.regex.Pattern.compile("rm_astroobs_(\\w+?)_propagate\\(");
        var matcher = pattern.matcher(Files.readString(header));
        while (matcher.find()) if (!names.contains(matcher.group(1))) names.add(matcher.group(1));
        check(names.size() >= 55, "propagate functions " + names.size());
        for (String name : names) {
            if (name.endsWith("_with")) {
                // Settings forms take a Settings argument: they have a Measured-and-Settings overload.
                boolean has = false;
                for (Method m : AstroObs.class.getMethods()) {
                    if (m.getName().equals(camel(name.substring(0, name.length() - 5)))
                        && m.getParameterCount() > 1 && m.getReturnType() == MeasuredResult.class
                        && m.getParameterTypes()[m.getParameterCount() - 1] == Settings.class) has = true;
                }
                check(has, "Measured and Settings overload of " + name);
                continue;
            }
            boolean found = false;
            for (Method m : AstroObs.class.getMethods()) {
                if (m.getName().equals(camel(name)) && m.getParameterCount() > 0
                    && Arrays.stream(m.getParameterTypes()).allMatch(t -> t == Measured.class)) found = true;
            }
            check(found, "Measured overload of " + name);
            check(AstroObs.class.getMethod(camel(name) + "Propagate", double[].class, double[].class, double[][].class)
                != null, name);
        }
    }

    private static void correlation() throws Exception {
        double[] v = {0.4, 1.3, 0.2};
        double[] s = {0.01, 0.02, 0.03};
        double[][] r = {{1, 0.5, -0.25}, {0.5, 1, 0.1}, {-0.25, 0.1, 1}};
        MeasuredResult a = propagate("observed_magnitude", v, s, r);
        double sum = 0.0;
        for (int i = 0; i < 3; i++) {
            for (int j = 0; j < 3; j++) sum += a.gradient()[i] * a.gradient()[j] * s[i] * s[j] * r[i][j];
        }
        check(Math.abs(a.stdDev() - Math.sqrt(sum)) <= 1e-12 * a.stdDev(), "variance formula");
        double[][] identity = {{1, 0, 0}, {0, 1, 0}, {0, 0, 1}};
        MeasuredResult none = propagate("observed_magnitude", v, s, null);
        check(none.stdDev() == propagate("observed_magnitude", v, s, identity).stdDev(), "omitted is identity");
        MeasuredResult part = propagate("observed_magnitude", v, new double[]{0.01, 0.0, 0.0}, r);
        check(Math.abs(part.stdDev() - Math.abs(part.gradient()[0]) * 0.01) <= 1e-15, "exact inputs contribute zero");
        MeasuredResult exact = overload("observed_magnitude", Measured.exact(0.4), Measured.exact(1.3), Measured.exact(0.2));
        check(exact.stdDev() == 0.0 && exact.value() == a.value(), "wholly exact");
        MeasuredResult m = overload("observed_magnitude", new Measured(0.4, 0.01), new Measured(1.3, 0.02),
            new Measured(0.2, 0.03));
        check(m.stdDev() == none.stdDev(), "overload equals Propagate with no matrix");
    }

    private static void limitWarning() throws Exception {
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
            // The zenith limit is pi / 2; two standard deviations of 0.001 cross it.
            r = overload("airmass_plane_parallel", new Measured(Math.PI / 2 - 0.0015, 0.001));
        } finally {
            logger.removeHandler(handler);
        }
        check(r.warnings().size() == 1 && r.warnings().get(0).input().equals("zenith"), "near_limit names zenith: " + r);
        check(r.toString().contains("near_limit") && r.toString().contains("zenith"), "toString names input");
        check(records.stream().filter(x -> x.getLevel().equals(Level.WARNING)).count() == 1, "one WARNING");
        check(r.gradient().length == 1 && r.stdDev() > 0, "full result");
    }

    private static void errors() throws Exception {
        try {
            overload("airmass_plane_parallel", new Measured(-1.0, 0.01));
            throw new AssertionError("accepted a negative zenith");
        } catch (AstroObsException e) {
            check(e.kind() == AstroObsException.Kind.INVALID_INPUT, "kind " + e.kind());
            check(e.field().equals("zenith") && e.argument() == 0, "affected input " + e.field());
            check(!e.reason().isEmpty() && e.getMessage().contains(e.reason()), "native reason");
        }
        try {
            propagate("airmass_spherical", new double[]{0.1}, new double[]{0.0}, null);
            throw new AssertionError("accepted a short array");
        } catch (AstroObsException e) {
            check(e.kind() == AstroObsException.Kind.INVALID_INPUT, "short array kind");
        }
        try {
            propagate("airmass_spherical", new double[]{0.1, 5.0}, new double[]{0.0, 0.0}, new double[][]{{1, 0}});
            throw new AssertionError("accepted a short matrix");
        } catch (AstroObsException e) {
            check(e.field().equals("correlation"), "matrix field");
        }
        try {
            propagate("airmass_spherical", new double[]{0.1, 5.0}, new double[]{0.0, 0.0}, new double[][]{{1, 2}, {2, 1}});
            throw new AssertionError("accepted a bad matrix");
        } catch (AstroObsException e) {
            check(e.kind() == AstroObsException.Kind.INVALID_INPUT, "bad matrix kind " + e.kind());
        }
    }

    private static void jump() throws Exception {
        // A seam that C cannot treat as a corner at the opposite point of the zenith is a native error.
        try {
            overload("zenith_distance", new Measured(Math.PI, 1e-5), new Measured(0.3, 1e-5), new Measured(-0.3, 1e-5));
            throw new AssertionError("accepted a jump");
        } catch (AstroObsException e) {
            check(e.kind() == AstroObsException.Kind.NO_VALUE && e.reason().contains("slope"), "jump error " + e);
        }
        MeasuredResult r = MeasuredResult.fromNote("o", 1.0, 0.1, new double[]{1.0}, 2 + 256, List.of("a"));
        check(!r.isAvailable() && r.unavailableReason().contains("a"), "unavailable reason");
        try {
            r.value();
            throw new AssertionError("read an unavailable value");
        } catch (AstroObsException e) {
            check(e.kind() == AstroObsException.Kind.UNAVAILABLE, "unavailable kind");
        }
    }

    private static void corner() throws Exception {
        // magnitude_sum switches at equal magnitudes with equal slopes: a corner, not a jump.
        MeasuredResult r = overload("magnitude_sum", new Measured(10.0, 0.01), new Measured(10.0, 0.01));
        check(r.isAvailable() && r.stdDev() >= 0.0 && r.gradient().length == 2, "corner result " + r);
        MeasuredResult z = overload("magnitude_sum", Measured.exact(10.0), Measured.exact(10.0));
        check(z.stdDev() == 0.0, "exact corner has no division by zero");
    }

    /** Run all scenarios.
     * @param args the reference table and the C header of the uncertain calls
     * @throws Exception when a check fails
     */
    public static void main(String[] args) throws Exception {
        long start = System.nanoTime();
        List<String> names = replay(Path.of(args[0]));
        coverage(Path.of(args[1]));
        correlation();
        limitWarning();
        errors();
        corner();
        jump();
        check(System.nanoTime() - start < 60_000_000_000L, "under one minute");
        System.out.println("PropagateTest ok: " + names.size() + " functions");
    }
}
