package com.ricemath.astroobs;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;

/**
 * Compatibility of the plain calls. Arguments: the pinned plain table (tests/data/plain_api.txt) and
 * the scope page (docs/uncertainty-scope.md). Each in-scope method must keep its plain double and
 * float signature, its return type and its result bits, and plain calls must not need a cast.
 */
public final class PlainCompatTest {
    private PlainCompatTest() {}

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

    /** The names of the in-scope functions, read from the scope page. */
    private static List<String> scoped(Path page) throws Exception {
        return Files.readAllLines(page).stream()
            .filter(l -> l.startsWith("| `") && l.contains("| in scope |"))
            .map(l -> l.substring(3, l.indexOf('`', 3)))
            .toList();
    }

    /** Every scoped method has a plain double and a plain float form with the same return type. */
    private static void signatures(List<String> names) throws Exception {
        for (String name : names) {
            Method d = null;
            Method f = null;
            for (Method m : AstroObs.class.getMethods()) {
                if (!m.getName().equals(camel(name)) || !Modifier.isStatic(m.getModifiers())) continue;
                Class<?>[] t = m.getParameterTypes();
                if (t.length == 0) continue;
                if (Arrays.stream(t).allMatch(c -> c == double.class)) d = m;
                if (Arrays.stream(t).allMatch(c -> c == float.class)) f = m;
            }
            check(d != null && d.getReturnType() == double.class, name + ": plain double form");
            check(f != null && f.getReturnType() == float.class, name + ": plain float form");
            check(d.getParameterCount() == f.getParameterCount(), name + ": same inputs");
            check(d.getExceptionTypes().length == 0 && f.getExceptionTypes().length == 0,
                name + ": no checked exception");
        }
    }

    private static Object call(Method m, Object... args) throws ReflectiveOperationException {
        try {
            return m.invoke(null, args);
        } catch (java.lang.reflect.InvocationTargetException e) {
            if (e.getCause() instanceof RuntimeException re) throw re;
            throw e;
        }
    }

    /** Replay of the pinned rows: the result has the pinned bits. Returns the names replayed. */
    private static Set<String> replay(Path table) throws Exception {
        var seen = new HashSet<String>();
        int rows = 0;
        for (String line : Files.readAllLines(table)) {
            if (!line.startsWith("val ")) continue;
            String[] c = line.split(" ");
            boolean wide = c[1].equals("f64");
            int eq = Arrays.asList(c).indexOf("=");
            int n = eq - 3;
            Class<?>[] types = new Class<?>[n];
            Object[] args = new Object[n];
            for (int i = 0; i < n; i++) {
                long bits = Long.parseUnsignedLong(c[3 + i], 16);
                types[i] = wide ? double.class : float.class;
                args[i] = wide ? (Object) Double.longBitsToDouble(bits) : (Object) Float.intBitsToFloat((int) bits);
            }
            Method m = AstroObs.class.getMethod(camel(c[2]), types);
            Object got = call(m, args);
            long want = Long.parseUnsignedLong(c[eq + 1], 16);
            long have = wide ? Double.doubleToRawLongBits((Double) got) : Float.floatToRawIntBits((Float) got) & 0xffffffffL;
            check(have == want, c[2] + " " + c[1] + " bits " + Long.toHexString(have) + " vs " + c[eq + 1]);
            seen.add(c[2]);
            rows++;
        }
        check(rows >= 300, "replayed rows: " + rows);
        return seen;
    }

    /** Calls without a cast: literals and variables of both types choose the plain overload. */
    private static void noCast() {
        double z = 0.5;
        float zf = 0.5f;
        double a = AstroObs.airmassPlaneParallel(z);
        float b = AstroObs.airmassPlaneParallel(zf);
        double c = AstroObs.airmassSpherical(0.5, 750.0);
        float d = AstroObs.airmassSpherical(0.5f, 750.0f);
        double e = AstroObs.signalToNoise(1000.0, 10.0, 1.0, 5.0, 4.0, 30.0);
        float f = AstroObs.signalToNoise(1000.0f, 10.0f, 1.0f, 5.0f, 4.0f, 30.0f);
        double g = AstroObs.dawesLimit(100.0);
        float h = AstroObs.dawesLimit(100.0f);
        check(a > 1.0 && b > 1.0f && c > 1.0 && d > 1.0f && e > 0.0 && f > 0.0f && g > 0.0 && h > 0.0f,
            "plain results");
    }

    /** Invalid input keeps its exception class, kind, field and message. */
    private static void invalid() {
        try {
            AstroObs.airmassPlaneParallel(-1.0);
            throw new AssertionError("accepted -1");
        } catch (AstroObsException e) {
            check(e.kind() == AstroObsException.Kind.INVALID_INPUT, "kind");
            check(e.field().equals("zenith"), "field " + e.field());
            check(e.getClass() == AstroObsException.class, "class");
            check(e.getMessage() != null && !e.getMessage().isEmpty(), "message");
            check(!e.getMessage().toLowerCase(java.util.Locale.ROOT).contains("uncertain"), "no uncertainty text");
        }
        try {
            AstroObs.airmassPlaneParallel(Float.NaN);
            throw new AssertionError("accepted NaN");
        } catch (AstroObsException e) {
            check(e.field().equals("zenith"), "float field " + e.field());
        }
    }

    /** Entry point: table, scope page. */
    public static void main(String[] args) throws Exception {
        List<String> names = scoped(Path.of(args[1]));
        check(names.size() >= 50, "scoped names: " + names.size());
        signatures(names);
        Set<String> seen = replay(Path.of(args[0]));
        for (String name : names) check(seen.contains(name), name + ": no pinned row");
        noCast();
        invalid();
        System.out.println("plain compatibility ok: " + names.size() + " methods");
    }
}
