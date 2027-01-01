package com.ricemath.astroobs;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.HashSet;
import java.util.List;
import java.util.Set;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Plain Java acceptance tests; no test framework or downloads. */
public final class BindingTest {
    private BindingTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    static String camel(String name) {
        var result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { result.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return result.toString();
    }

    private static Method method(String name, boolean single) {
        return Arrays.stream(AstroObs.class.getDeclaredMethods())
            .filter(m -> m.getName().equals(camel(name)))
            .filter(m -> m.getParameterCount() > 0)
            .filter(m -> !m.getParameterTypes()[m.getParameterCount() - 1].getSimpleName().equals("Settings"))
            .filter(m -> m.getParameterTypes()[0] == (single ? float.class : double.class)
                || (!single && m.getParameterTypes()[0] == int.class)
                || m.getParameterTypes()[0] == (single ? float[].class : double[].class))
            .findFirst().orElseThrow(() -> new AssertionError("missing overload: " + name + " " + single));
    }

    private static double parse(String value) {
        return switch (value) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(value);
        };
    }

    private static Object array(double[] values, boolean single) {
        if (!single) return values;
        var result = new float[values.length];
        for (int i = 0; i < values.length; i++) result[i] = (float) values[i];
        return result;
    }

    static Object invoke(String name, double[] values, boolean single, boolean wire) throws Exception {
        Method m = method(name, single);
        Object[] args;
        if (name.equals("langley_fit")) {
            int length = wire ? (int) values[0] : values.length / 2;
            int start = wire ? 1 : 0;
            args = new Object[]{array(Arrays.copyOfRange(values, start, start + length), single),
                array(Arrays.copyOfRange(values, start + length, values.length), single)};
        } else if (name.equals("ozone_cross_section_interpolated") || name.equals("ozone_optical_depth_from_table")) {
            int nx = (int) values[0];
            int ny = (int) values[1];
            args = new Object[m.getParameterCount()];
            args[0] = array(Arrays.copyOfRange(values, 2, 2 + nx), single);
            args[1] = array(Arrays.copyOfRange(values, 2 + nx, 2 + nx + ny), single);
            for (int i = 2; i < args.length; i++) {
                double v = values[nx + ny + i];
                if (single) args[i] = Float.valueOf((float) v);
                else args[i] = Double.valueOf(v);
            }
        } else if (name.equals("magnitude_total")) {
            args = new Object[]{array(values, single)};
        } else {
            args = new Object[values.length];
            for (int i = 0; i < values.length; i++) {
                if (single) args[i] = Float.valueOf((float) values[i]);
                else args[i] = Double.valueOf(values[i]);
            }
        }
        try { return m.invoke(null, args); }
        catch (InvocationTargetException e) {
            if (e.getCause() instanceof Exception cause) throw cause;
            throw e;
        }
    }

    private static double[] result(Object value) {
        if (value instanceof AstroObs.LineFit fit) return new double[]{fit.slope(), fit.intercept()};
        if (value instanceof AstroObs.LineFitF32 fit) return new double[]{fit.slope(), fit.intercept()};
        return new double[]{((Number) value).doubleValue()};
    }

    private static Set<String> declaredNames(String header) {
        var names = new HashSet<String>();
        var matcher = Pattern.compile("rm_astroobs_(\\w+)\\(").matcher(header);
        while (matcher.find()) names.add(matcher.group(1));
        return names;
    }

    private static boolean deferredNumberForm(String name, Set<String> names, Set<String> generated) {
        int end = name.lastIndexOf('_');
        return end > 0 && generated.contains(name)
            && Set.of("f32", "ratio", "i64").contains(name.substring(end + 1))
            && names.contains(name.substring(0, end));
    }

    // Given generated number forms, when coverage filters them, then existing bindings stay checked.
    private static void numberFormCoverage() {
        var names = Set.of("airmass", "airmass_f32", "airmass_ratio", "airmass_i64",
            "dust_extinction_ratio", "stellar", "stellar_f32", "orphan_i64");
        var generated = Set.of("airmass_ratio", "airmass_i64", "stellar_f32", "orphan_i64");
        for (String name : List.of("airmass_ratio", "airmass_i64", "stellar_f32")) {
            check(deferredNumberForm(name, names, generated), "number form not deferred: " + name);
        }
        for (String name : List.of("airmass", "airmass_f32", "dust_extinction_ratio", "orphan_i64")) {
            check(!deferredNumberForm(name, names, generated), "binding hidden: " + name);
        }
    }

    // Given the header, when coverage runs, then every C function is bound or explicitly deferred.
    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_astroobs.h"));
        var names = declaredNames(header + Files.readString(Path.of("capi/include/ricemath_astro_obs_settings.h")));
        var generated = declaredNames(Files.readString(Path.of("capi/include/number_forms.inc")));
        var matcher = Pattern.compile("rm_astroobs_(\\w+)\\(([^;]*)\\);").matcher(header);
        int count = 0;
        String page = Files.readString(Path.of("java/README.md"));
        while (matcher.find()) {
            String name = matcher.group(1);
            // The forms of this language come with its own task.
            if (deferredNumberForm(name, names, generated)) {
                check(page.contains("the forms of this language come with its own task"),
                    "undocumented number forms deferral");
                continue;
            }
            if (Set.of("version", "error_kind", "error_kind_name").contains(name)) {
                AstroObs.class.getMethod(camel(name), name.equals("version") ? new Class<?>[0] : new Class<?>[]{int.class});
            } else {
                boolean single = name.endsWith("_f32");
                String base = single ? name.substring(0, name.length() - 4) : name;
                Method bound = method(base, single);
                String[] params = matcher.group(2).split(", ");
                var types = new ArrayList<Class<?>>();
                for (String param : Arrays.copyOf(params, params.length - 2)) {
                    if (param.startsWith("size_t ")) continue;
                    if (param.startsWith("int32_t ")) { types.add(int.class); continue; }
                    types.add(param.contains("*") ? (single ? float[].class : double[].class)
                        : (single ? float.class : double.class));
                }
                check(Arrays.equals(bound.getParameterTypes(), types.toArray(Class<?>[]::new)),
                    "signature mismatch: " + name);
                Class<?> result = base.equals("langley_fit")
                    ? (single ? AstroObs.LineFitF32.class : AstroObs.LineFit.class)
                    : (single ? float.class : double.class);
                check(bound.getReturnType() == result, "result mismatch: " + name);
                check(page.contains("### " + camel(base) + "\n"), "undocumented: " + name);
            }
            count++;
        }
        check(count > 100, "empty or incomplete header");
        System.out.println("coverage: " + count + " C functions");
    }

    // Given generated fixtures, when both lanes replay, then O and X bounds and errors match.
    private static void fixtures() throws Exception {
        int count = 0;
        for (String file : List.of("values.tsv", "values_f32.tsv", "seeing.tsv", "seeing_f32.tsv")) {
            boolean single = file.contains("f32");
            for (String line : Files.readAllLines(Path.of("tests/fixtures", file))) {
                if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
                String[] c = line.split("\t");
                var args = new ArrayList<Double>();
                for (int i = 2; i < 10; i++) if (!c[i].equals("-")) args.add(parse(c[i]));
                double[] a = args.stream().mapToDouble(Double::doubleValue).toArray();
                try {
                    double[] values = result(invoke(c[0], a, single, false));
                    check(c[10].equals("-"), "expected error: " + line);
                    double got = values[c[1].equals("intercept") ? 1 : 0];
                    double expected = Double.parseDouble(c[11]);
                    double bound = Double.parseDouble(c[13]) * Math.scalb(1.0, single ? -23 : -52)
                        * Double.parseDouble(c[12]);
                    check(Math.abs(got - expected) <= bound, "O bound: " + line + " got " + got);
                    if (!c[14].equals("-")) {
                        double x = Double.parseDouble(c[14]);
                        check(Math.abs(got - x) <= bound + Math.abs(x - expected), "X bound: " + line);
                    }
                } catch (AstroObsException e) {
                    check(!c[10].equals("-"), "unexpected error: " + line + ": " + e);
                    String[] error = c[10].split(":");
                    check(e.kind() == (error[0].equals("InvalidInput")
                        ? AstroObsException.Kind.INVALID_INPUT : AstroObsException.Kind.NO_VALUE), line);
                    if (error.length == 2) check(e.field().equals(error[1]), line);
                }
                count++;
            }
        }
        check(count > 3000, "missing fixtures");
        System.out.println("fixture replay: " + count + " rows");
    }

    // Given native outcomes, when replayed, then status kind, argument, field and bits agree.
    private static void nativeReplay(Path path) throws Exception {
        String source = Files.readString(Path.of("wasm/src/lib.rs"));
        String registry = source.split("pub const FUNCTION_NAMES:", 2)[1].split("\\];", 2)[0];
        List<String> names = Pattern.compile("\"([a-z_0-9]+)\"").matcher(registry).results()
            .map(m -> m.group(1)).toList();
        List<String> lines = Files.readAllLines(path);
        check(lines.getLast().equals("END " + (lines.size() - 1)), "native stream incomplete");
        Set<String> covered = new HashSet<>();
        for (String line : lines.subList(0, lines.size() - 1)) {
            String[] c = line.split("\t");
            String name = names.get(Integer.parseInt(c[2]));
            boolean single = c[1].equals("f32");
            double[] args = c[4].equals("-") ? new double[0] : Arrays.stream(c[4].split(","))
                .mapToDouble(h -> Double.longBitsToDouble(Long.parseUnsignedLong(h, 16))).toArray();
            int status = Integer.parseInt(c[6]);
            try {
                double[] values = result(invoke(name, args, single, true));
                check(status == 0, "expected native error: " + line);
                String[] bits = c[5].split(",");
                check(values.length == bits.length, line);
                for (int i = 0; i < values.length; i++) check(Double.doubleToLongBits(values[i])
                    == Long.parseUnsignedLong(bits[i], 16), "native bits: " + line);
            } catch (AstroObsException e) {
                check(status != 0 && e.kind() == AstroObs.errorKind(status), "native kind: " + line);
                check(e.argument() == (status / 256 - 1), "native argument: " + line);
                check((e.field().isEmpty() ? "-" : e.field()).equals(c[7]), "native field: " + line);
            }
            covered.add(name + c[1]);
        }
        check(covered.size() == names.size() * 2, "native coverage incomplete");
        System.out.println("native replay: " + (lines.size() - 1) + " rows, equal bits");
    }

    // Given rejected inputs, when Java calls C, then errors retain all detail fields and recover.
    private static void errors() {
        try {
            AstroObs.airmassPlaneParallel(-1.0);
            throw new AssertionError("accepted negative zenith");
        } catch (AstroObsException e) {
            check(e.kind() == AstroObsException.Kind.INVALID_INPUT && e.argument() == 0, e.toString());
            check(e.field().equals("zenith") && !e.reason().isBlank(), e.toString());
            check(e.getMessage().contains("INVALID_INPUT") && e.getMessage().contains("zenith"), e.toString());
        }
        try {
            AstroObs.langleyFit(new double[]{1, 2}, new double[]{3});
            throw new AssertionError("accepted length mismatch");
        } catch (AstroObsException e) {
            check(e.field().equals("magnitude") && e.argument() == 2, e.toString());
            check(e.set() == 0 && e.expected() == 0 && e.found() == 0 && e.index() == 0
                && e.expectedValue() == 0.0 && e.foundValue() == 0.0, e.toString());
        }
        try {
            AstroObs.magnitudeTotal((float[]) null);
            throw new AssertionError("accepted null");
        } catch (NullPointerException expected) { /* Java rejects null before entering C. */ }
        check(AstroObs.airmassPlaneParallel(0.0) == 1.0, "cannot recover after error");
        check(!AstroObs.version().isBlank(), "empty version");
        check(AstroObs.errorKind(257) == AstroObsException.Kind.INVALID_INPUT, "kind helper");
        check(!AstroObs.errorKindName(257).isBlank(), "kind name helper");
    }

    // Given populated detail fields, when the arena closes, then the exception owns every value.
    private static void copiedDetails() {
        AstroObsException error;
        try (var arena = java.lang.foreign.Arena.ofConfined()) {
            var detail = arena.allocate(Native.DETAIL);
            detail.set(java.lang.foreign.ValueLayout.JAVA_INT, 0, 513);
            detail.set(java.lang.foreign.ValueLayout.JAVA_INT, 4, 31);
            detail.set(java.lang.foreign.ValueLayout.JAVA_LONG, 8, 17L);
            detail.set(java.lang.foreign.ValueLayout.JAVA_LONG, 16, 9L);
            detail.set(java.lang.foreign.ValueLayout.JAVA_LONG, 24, 3L);
            detail.set(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 32, 1.25);
            detail.set(java.lang.foreign.ValueLayout.JAVA_DOUBLE, 40, 2.5);
            detail.setString(48, "magnitudes");
            detail.setString(80, "test detail");
            error = new AstroObsException(detail);
        }
        check(error.kind() == AstroObsException.Kind.INVALID_INPUT && error.argument() == 1, "detail code");
        check(error.set() == 31 && error.expected() == 17 && error.found() == 9 && error.index() == 3,
            "detail integer fields");
        check(error.expectedValue() == 1.25 && error.foundValue() == 2.5, "detail number fields");
        check(error.field().equals("magnitudes") && error.reason().equals("test detail"), "detail text");
        System.out.println("errors: populated details survive arena closure");
    }

    // Given four callers, when they overlap, then independent outputs and errors remain correct.
    private static void threads() throws Exception {
        try (var pool = Executors.newFixedThreadPool(4)) {
            var tasks = new ArrayList<java.util.concurrent.Callable<Boolean>>();
            var barrier = new java.util.concurrent.CyclicBarrier(4);
            for (int t = 0; t < 4; t++) {
                double zenith = (t + 1) * 0.2;
                long expected = Double.doubleToLongBits(AstroObs.airmassSpherical(zenith, 758.0));
                tasks.add(() -> {
                barrier.await(5, java.util.concurrent.TimeUnit.SECONDS);
                for (int i = 0; i < 100; i++) {
                    check(Double.doubleToLongBits(AstroObs.airmassSpherical(zenith, 758.0))
                        == expected, "thread result");
                    check(AstroObs.magnitudeTotal(new float[]{1, 2})
                        == AstroObs.magnitudeSum(1f, 2f), "thread slice result");
                    errors();
                }
                return true;
                });
            }
            for (var future : pool.invokeAll(tasks)) check(future.get(), "thread failed");
        }
        System.out.println("threads: four concurrent callers passed");
    }

    // Given loader locations, when fresh JVMs start, then precedence, fallbacks and errors work.
    private static void loaders() throws Exception {
        if (System.getProperty("ricemath.astro-obs.lib") == null) {
            System.out.println("loader: skipped, the jar replay supplies no library property");
            return;
        }
        Path nativeFile = Path.of(System.getProperty("ricemath.astro-obs.lib")).toAbsolutePath();
        String filename = System.mapLibraryName("ricemath_astro_obs_capi");
        Path empty = Files.createTempDirectory(Path.of("target/java"), "empty-");
        Path classes = Path.of("target/java/classes").toAbsolutePath();
        Path bad = empty.resolve("missing-library");
        loaderProcess(classes, nativeFile, bad, empty, true);
        loaderProcess(classes, bad, nativeFile, empty, true);
        loaderProcess(classes, null, nativeFile, empty, true);
        loaderProcess(classes, null, null, nativeFile.getParent(), true);
        loaderProcess(classes, bad, bad, empty, false);
        for (boolean platformResource : new boolean[]{true}) {
            Path jar = empty.resolve(platformResource ? "platform.jar" : "root.jar");
            try (var output = new java.util.jar.JarOutputStream(Files.newOutputStream(jar));
                 var files = Files.walk(classes)) {
                for (Path file : files.filter(Files::isRegularFile).toList()) {
                    output.putNextEntry(new java.util.jar.JarEntry(classes.relativize(file)
                        .toString().replace(java.io.File.separatorChar, '/')));
                    Files.copy(file, output);
                    output.closeEntry();
                }
                String platform = "testos-testarch";
                output.putNextEntry(new java.util.jar.JarEntry(
                    platformResource ? "native/" + platform + "/" + filename : filename));
                Files.copy(nativeFile, output);
                output.closeEntry();
            }
            loaderProcess(jar.toAbsolutePath(), null, null, empty, true, "testos-testarch");
            String message = loaderProcess(jar.toAbsolutePath(), null, null, empty, false, "otheros-otherarch");
            check(message.contains("otheros-otherarch") && message.contains("ricemath.astro-obs.platform"),
                "platform error message: " + message);
        }
        System.out.println("loader: property, environment, system path, jar, platform error and failure passed");
    }

    private static void loaderProcess(Path classpath, Path property, Path environment,
                                      Path systemPath, boolean success) throws Exception {
        loaderProcess(classpath, property, environment, systemPath, success, null);
    }

    private static String loaderProcess(Path classpath, Path property, Path environment,
                                      Path systemPath, boolean success, String platform) throws Exception {
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("--enable-native-access=ALL-UNNAMED");
        command.add("-Djava.library.path=" + systemPath);
        if (platform != null) command.add("-Dricemath.astro-obs.platform=" + platform);
        if (property != null) command.add("-Dricemath.astro-obs.lib=" + property);
        command.addAll(List.of("-cp", classpath.toString(), LoaderProbe.class.getName()));
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_ASTRO_OBS_LIB");
        builder.environment().remove("LD_LIBRARY_PATH");
        builder.environment().remove("JAVA_TOOL_OPTIONS");
        builder.environment().remove("JDK_JAVA_OPTIONS");
        if (environment != null) builder.environment().put("RICEMATH_ASTRO_OBS_LIB", environment.toString());
        Process process = builder.start();
        boolean finished = process.waitFor(10, java.util.concurrent.TimeUnit.SECONDS);
        if (!finished) process.destroyForcibly();
        check(finished, "loader child timed out");
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        check(process.exitValue() == (success ? 0 : 7), "loader process: " + output);
        check(success ? output.contains("LOADED " + AstroObs.version())
            : output.contains("ricemath.astro-obs.lib") && output.contains(System.mapLibraryName("ricemath_astro_obs_capi")),
            "loader message: " + output);
        return output;
    }


    private static double[] numbers(String list) {
        return Arrays.stream(list.split(",")).mapToDouble(BindingTest::parse).toArray();
    }

    private static float[] floats(double[] values) {
        var result = new float[values.length];
        for (int i = 0; i < values.length; i++) result[i] = (float) values[i];
        return result;
    }

    // Given the ozone reference files, when each row runs, then the value is inside k * eps * scale
    // or the error is InvalidInput; the examples of the user page give their printed values.
    private static void ozone() throws Exception {
        int rows = 0;
        int errors = 0;
        for (String file : List.of("ozone.tsv", "ozone_f32.tsv")) {
            boolean single = file.contains("f32");
            double eps = single ? Math.ulp(1.0f) : Math.ulp(1.0);
            for (String line : Files.readAllLines(Path.of("tests/data", file))) {
                if (line.startsWith("#") || line.startsWith("function") || line.isBlank()) continue;
                String[] c = line.split("\t");
                var a = new ArrayList<String>();
                for (int i = 1; i < 5; i++) if (!c[i].equals("-")) a.add(c[i]);
                double got;
                try {
                    got = switch (c[0]) {
                        case "ozone_column_from_dobson" -> single
                            ? AstroObs.ozoneColumnFromDobson((float) parse(a.get(0)))
                            : AstroObs.ozoneColumnFromDobson(parse(a.get(0)));
                        case "ozone_optical_depth" -> single
                            ? AstroObs.ozoneOpticalDepth((float) parse(a.get(0)), (float) parse(a.get(1)))
                            : AstroObs.ozoneOpticalDepth(parse(a.get(0)), parse(a.get(1)));
                        case "ozone_extinction_magnitude" -> single
                            ? AstroObs.ozoneExtinctionMagnitude((float) parse(a.get(0)), (float) parse(a.get(1)))
                            : AstroObs.ozoneExtinctionMagnitude(parse(a.get(0)), parse(a.get(1)));
                        case "ozone_cross_section_interpolated" -> single
                            ? AstroObs.ozoneCrossSectionInterpolated(floats(numbers(a.get(0))),
                                floats(numbers(a.get(1))), (float) parse(a.get(2)))
                            : AstroObs.ozoneCrossSectionInterpolated(numbers(a.get(0)), numbers(a.get(1)),
                                parse(a.get(2)));
                        default -> single
                            ? AstroObs.ozoneOpticalDepthFromTable(floats(numbers(a.get(0))),
                                floats(numbers(a.get(1))), (float) parse(a.get(2)), (float) parse(a.get(3)))
                            : AstroObs.ozoneOpticalDepthFromTable(numbers(a.get(0)), numbers(a.get(1)),
                                parse(a.get(2)), parse(a.get(3)));
                    };
                } catch (AstroObsException e) {
                    check(!c[5].equals("-"), "unexpected error: " + line);
                    errors++;
                    rows++;
                    continue;
                }
                check(c[5].equals("-"), "missing error: " + line);
                double want = parse(c[6]);
                double scale = parse(c[7]);
                check(Math.abs(got - want) <= 16 * eps * Math.max(scale, Math.abs(want)) + Double.MIN_NORMAL,
                    "ozone mismatch: " + line);
                rows++;
            }
        }
        check(rows > 40 && errors > 0, "ozone rows");
        check(Math.abs(AstroObs.ozoneCrossSectionInterpolated(new double[]{500, 600}, new double[]{2e-21, 4e-21}, 550)
            - 3e-21) <= Math.ulp(3e-21), "page example: interpolation");
        check(Math.abs(AstroObs.ozoneExtinctionMagnitude(0.1, 2.0) - 0.2171472409516259)
            <= Math.ulp(0.2171472409516259), "page example: magnitude");
        double tau = AstroObs.ozoneOpticalDepth(3.0e-21, 300.0);
        check(Math.abs(tau / 0.02418 - 1) < 1e-3, "page example: depth");
        System.out.println("ozone: " + rows + " rows");
    }

    /** Run the acceptance tests.
     * @param args native result stream path
     * @throws Exception when a test fails
     */
    // Given the dust and spectrum functions, when called, then identities hold and a bad selector is an error.
    private static void dustAndSpectra() {
        double ratio = AstroObs.dustExtinctionRatio(0, 1.0 / 1.82, 3.1);
        check(Math.abs(ratio - 1.0) < 1e-12, "CCM ratio at x = 1.82");
        double coefficient = AstroObs.dustExtinctionCoefficient(0, 0.55, 3.1);
        check(Math.abs(AstroObs.dustExtinctionMagnitude(0, 0.55, 3.1, 0.3) - coefficient * 0.3) < 1e-12,
            "magnitude is coefficient times excess");
        double z = AstroObs.redshiftFromVelocity(2, 1000.0);
        check(Math.abs(AstroObs.velocityFromRedshift(2, z) - 1000.0) < 1e-9, "velocity round trip");
        double air = AstroObs.airWavelengthFromVacuum(0, 5500.0);
        check(Math.abs(AstroObs.vacuumWavelengthFromAir(0, air) - 5500.0) < 1e-3, "air round trip");
        try {
            AstroObs.dustExtinctionRatio(99, 0.55, 3.1);
            check(false, "unknown curve accepted");
        } catch (AstroObsException e) {
            check(e.kind() == AstroObsException.Kind.INVALID_INPUT, "unknown curve kind");
        }
    }

    public static void main(String[] args) throws Exception {
        numberFormCoverage();
        coverage();
        dustAndSpectra();
        fixtures();
        ozone();
        nativeReplay(Path.of(args[0]));
        errors();
        copiedDetails();
        threads();
        loaders();
        System.out.println("Java binding: PASS");
    }
}
