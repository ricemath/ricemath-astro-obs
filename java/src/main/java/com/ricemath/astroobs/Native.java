package com.ricemath.astroobs;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.Map;
import java.util.concurrent.ConcurrentHashMap;

/** C ABI implementation; only native library handles live beyond a call. */
final class Native {
    private Native() {}
    static final Linker LINKER = Linker.nativeLinker();
    static final MemoryLayout SIZE_T = LINKER.canonicalLayouts().get("size_t");
    static final MemoryLayout DETAIL = MemoryLayout.structLayout(
        ValueLayout.JAVA_INT, ValueLayout.JAVA_INT,
        ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG, ValueLayout.JAVA_LONG,
        ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE,
        MemoryLayout.sequenceLayout(32, ValueLayout.JAVA_BYTE),
        MemoryLayout.sequenceLayout(128, ValueLayout.JAVA_BYTE));
    private static final SymbolLookup LIBRARY = load();
    private static final Map<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    // Loading native code requires the explicit native-access flag at runtime.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_astro_obs_capi");
        var failure = new UnsatisfiedLinkError("Cannot load " + filename
            + " for platform " + platform() + " (property ricemath.astro-obs.platform); set -Dricemath.astro-obs.lib=/absolute/path/" + filename
            + " or RICEMATH_ASTRO_OBS_LIB");
        String property = System.getProperty("ricemath.astro-obs.lib");
        String environment = System.getenv("RICEMATH_ASTRO_OBS_LIB");
        for (String candidate : new String[]{property, environment}) {
            if (candidate == null || candidate.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(candidate), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failure.addSuppressed(e); }
        }
        String platform = platform();
        String resource = "/native/" + platform + "/" + filename;
        try (var input = Native.class.getResourceAsStream(resource)) {
            if (input != null) {
                Path folder = Files.createTempDirectory("ricemath-astroobs-");
                Path extracted = folder.resolve(filename);
                folder.toFile().deleteOnExit();
                extracted.toFile().deleteOnExit();
                Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
                return SymbolLookup.libraryLookup(extracted, Arena.global());
            }
            failure.addSuppressed(new UnsatisfiedLinkError("The jar holds no library for platform "
                + platform + " (property ricemath.astro-obs.platform) at " + resource));
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError e) { failure.addSuppressed(e); }
        for (String folder : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            if (folder.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(folder, filename), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError e) { failure.addSuppressed(e); }
        }
        try { return SymbolLookup.libraryLookup(filename, Arena.global()); }
        catch (IllegalArgumentException | UnsatisfiedLinkError e) { failure.addSuppressed(e); }
        throw failure;
    }

    /** The platform name of the jar folder; the property ricemath.astro-obs.platform sets it. */
    private static String platform() {
        String given = System.getProperty("ricemath.astro-obs.platform");
        if (given != null && !given.isBlank()) return given;
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        String arch = System.getProperty("os.arch").toLowerCase(java.util.Locale.ROOT);
        if (os.startsWith("mac") || os.startsWith("darwin")) os = "macos";
        else if (os.startsWith("win")) os = "windows";
        else if (os.startsWith("linux")) os = "linux";
        if (arch.equals("amd64") || arch.equals("x86_64")) arch = "x86_64";
        else if (arch.equals("arm64") || arch.equals("aarch64")) arch = "aarch64";
        return os + "-" + arch;
    }

    // Descriptors are derived from the checked C ABI.
    @SuppressWarnings("restricted")
    static Object invoke(String name, FunctionDescriptor descriptor, Object... args) {
        MethodHandle handle = HANDLES.computeIfAbsent(name, n -> LINKER.downcallHandle(
            LIBRARY.find("rm_astroobs_" + n).orElseThrow(() -> new UnsatisfiedLinkError(n)), descriptor));
        try { return handle.invokeWithArguments(args); }
        catch (RuntimeException | Error e) { throw e; }
        catch (Throwable e) { throw new IllegalStateException("C invocation failed: " + name, e); }
    }

    /** Call a function of the settings form: the settings block first, then numbers. */
    static double callWith(String name, Settings settings, double... inputs) {
        java.util.Objects.requireNonNull(settings, "settings");
        try (Arena arena = Arena.ofConfined()) {
            var layouts = new ArrayList<MemoryLayout>();
            var args = new ArrayList<Object>();
            layouts.add(ValueLayout.ADDRESS); args.add(settings.block());
            for (double input : inputs) { layouts.add(ValueLayout.JAVA_DOUBLE); args.add(input); }
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            layouts.add(ValueLayout.ADDRESS); args.add(out);
            layouts.add(ValueLayout.ADDRESS); args.add(detail);
            int status = (Integer) invoke(name, FunctionDescriptor.of(ValueLayout.JAVA_INT,
                layouts.toArray(MemoryLayout[]::new)), args.toArray());
            if (status != 0) throw new AstroObsException(detail);
            return out.get(ValueLayout.JAVA_DOUBLE, 0);
        }
    }

    static Object call(String name, boolean single, boolean fit, Object... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            ValueLayout lane = single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
            var layouts = new ArrayList<MemoryLayout>();
            var args = new ArrayList<Object>();
            for (Object input : inputs) {
                java.util.Objects.requireNonNull(input, "array input");
                if (input instanceof double[] values) {
                    MemorySegment data = arena.allocate(Math.max(1, values.length) * 8L, 8);
                    MemorySegment.copy(values, 0, data, ValueLayout.JAVA_DOUBLE, 0, values.length);
                    layouts.add(ValueLayout.ADDRESS); args.add(data);
                    layouts.add(SIZE_T); args.add(size(values.length));
                } else if (input instanceof float[] values) {
                    MemorySegment data = arena.allocate(Math.max(1, values.length) * 4L, 4);
                    MemorySegment.copy(values, 0, data, ValueLayout.JAVA_FLOAT, 0, values.length);
                    layouts.add(ValueLayout.ADDRESS); args.add(data);
                    layouts.add(SIZE_T); args.add(size(values.length));
                } else if (input instanceof Integer) {
                    layouts.add(ValueLayout.JAVA_INT); args.add(input);
                } else { layouts.add(lane); args.add(input); }
            }
            MemorySegment out = arena.allocate(lane.byteSize() * (fit ? 2 : 1), lane.byteAlignment());
            MemorySegment detail = arena.allocate(DETAIL);
            layouts.add(ValueLayout.ADDRESS); args.add(out);
            layouts.add(ValueLayout.ADDRESS); args.add(detail);
            int status = (Integer) invoke(name, FunctionDescriptor.of(ValueLayout.JAVA_INT,
                layouts.toArray(MemoryLayout[]::new)), args.toArray());
            if (status != 0) throw new AstroObsException(detail);
            if (single) {
                float first = out.get(ValueLayout.JAVA_FLOAT, 0);
                if (fit) return new AstroObs.LineFitF32(first, out.get(ValueLayout.JAVA_FLOAT, 4));
                return first;
            }
            double first = out.get(ValueLayout.JAVA_DOUBLE, 0);
            if (fit) return new AstroObs.LineFit(first, out.get(ValueLayout.JAVA_DOUBLE, 8));
            return first;
        }
    }

    /** Call a measured function: each input is a value and deviation pair; the output is value, deviation, note. */
    static MeasuredResult callMeasured(String name, String output, java.util.List<String> inputNames,
            Measured... inputs) {
        try (Arena arena = Arena.ofConfined()) {
            var layouts = new ArrayList<MemoryLayout>();
            var args = new ArrayList<Object>();
            MemoryLayout pair = MemoryLayout.structLayout(ValueLayout.JAVA_DOUBLE, ValueLayout.JAVA_DOUBLE);
            for (Measured input : inputs) {
                java.util.Objects.requireNonNull(input, "measured input");
                MemorySegment in = arena.allocate(pair);
                in.set(ValueLayout.JAVA_DOUBLE, 0, input.value());
                in.set(ValueLayout.JAVA_DOUBLE, 8, input.stdDev());
                layouts.add(pair); args.add(in);
            }
            MemorySegment out = arena.allocate(24, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            layouts.add(ValueLayout.ADDRESS); args.add(out);
            layouts.add(ValueLayout.ADDRESS); args.add(detail);
            int status = (Integer) invoke(name, FunctionDescriptor.of(ValueLayout.JAVA_INT,
                layouts.toArray(MemoryLayout[]::new)), args.toArray());
            if (status != 0) throw new AstroObsException(detail);
            return MeasuredResult.fromNote(output, out.get(ValueLayout.JAVA_DOUBLE, 0),
                out.get(ValueLayout.JAVA_DOUBLE, 8), new double[0],
                out.get(ValueLayout.JAVA_INT, 16), inputNames);
        }
    }

    /** Call a C _propagate function: arrays in, value, deviation, note and gradient out.
     * An unavailable output throws, as every function here has one output. */
    static MeasuredResult callPropagate(String name, String output, java.util.List<String> inputNames,
            double[] values, double[] stdDevs, double[][] correlation) {
        return callPropagateWith(name, output, inputNames, null, new double[0], values, stdDevs, correlation);
    }

    /** As callPropagate, for a settings form: the settings block, then plain numbers, then the arrays. */
    static MeasuredResult callPropagateWith(String name, String output, java.util.List<String> inputNames,
            Settings settings, double[] lead, double[] values, double[] stdDevs, double[][] correlation) {
        int n = inputNames.size();
        java.util.Objects.requireNonNull(values, "values");
        java.util.Objects.requireNonNull(stdDevs, "stdDevs");
        if (values.length != n) throw sizeError("values", n, values.length);
        if (stdDevs.length != n) throw sizeError("std_devs", n, stdDevs.length);
        if (correlation != null) {
            if (correlation.length != n) throw sizeError("correlation", n, correlation.length);
            for (double[] row : correlation) {
                if (row == null || row.length != n) throw sizeError("correlation", n, row == null ? 0 : row.length);
            }
        }
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment v = arena.allocate(8L * n, 8);
            MemorySegment s = arena.allocate(8L * n, 8);
            MemorySegment.copy(values, 0, v, ValueLayout.JAVA_DOUBLE, 0, n);
            MemorySegment.copy(stdDevs, 0, s, ValueLayout.JAVA_DOUBLE, 0, n);
            MemorySegment corr = MemorySegment.NULL;
            if (correlation != null) {
                corr = arena.allocate(8L * n * n, 8);
                for (int i = 0; i < n; i++) {
                    MemorySegment.copy(correlation[i], 0, corr, ValueLayout.JAVA_DOUBLE, 8L * n * i, n);
                }
            }
            MemorySegment outValue = arena.allocate(8, 8);
            MemorySegment outStd = arena.allocate(8, 8);
            MemorySegment outNote = arena.allocate(4, 4);
            MemorySegment grad = arena.allocate(8L * n, 8);
            MemorySegment detail = arena.allocate(DETAIL);
            var layouts = new ArrayList<MemoryLayout>();
            var args = new ArrayList<Object>();
            if (settings != null) { layouts.add(ValueLayout.ADDRESS); args.add(settings.block()); }
            for (double x : lead) { layouts.add(ValueLayout.JAVA_DOUBLE); args.add(x); }
            for (MemorySegment seg : new MemorySegment[]{v, s, corr, outValue, outStd, outNote, grad, detail}) {
                layouts.add(ValueLayout.ADDRESS); args.add(seg);
            }
            int status = (Integer) invoke(name, FunctionDescriptor.of(ValueLayout.JAVA_INT,
                layouts.toArray(MemoryLayout[]::new)), args.toArray());
            if (status != 0) throw new AstroObsException(detail);
            double[] gradient = new double[n];
            MemorySegment.copy(grad, ValueLayout.JAVA_DOUBLE, 0, gradient, 0, n);
            MeasuredResult result = MeasuredResult.fromNote(output, outValue.get(ValueLayout.JAVA_DOUBLE, 0),
                outStd.get(ValueLayout.JAVA_DOUBLE, 0), gradient, outNote.get(ValueLayout.JAVA_INT, 0), inputNames);
            if (!result.isAvailable()) {
                throw new AstroObsException(AstroObsException.Kind.UNAVAILABLE, output, result.unavailableReason());
            }
            return result;
        }
    }

    private static AstroObsException sizeError(String field, int expected, int found) {
        return new AstroObsException(AstroObsException.Kind.INVALID_INPUT, field,
            "expected " + expected + " elements, found " + found);
    }

    private static Object size(int count) {
        if (SIZE_T.byteSize() == 8) return Long.valueOf(count);
        return Integer.valueOf(count);
    }

    // C returns static NUL-terminated strings; copy before returning to callers.
    @SuppressWarnings("restricted")
    static String string(String name, Object... args) {
        var descriptor = args.length == 0 ? FunctionDescriptor.of(ValueLayout.ADDRESS)
            : FunctionDescriptor.of(ValueLayout.ADDRESS, ValueLayout.JAVA_INT);
        return ((MemorySegment) invoke(name, descriptor, args)).reinterpret(128).getString(0);
    }
}
