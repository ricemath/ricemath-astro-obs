package com.ricemath.astroobs;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.nio.charset.StandardCharsets;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.HashMap;
import java.util.Map;
import java.util.TreeMap;

/**
 * The settings record of the C library with its config text. The C library parses the text; Java
 * reads files and environment variables only. Order of the layers: defaults, file
 * ({@code RICEMATH_CONFIG}), environment ({@code RICEMATH_ASTROOBS_*}), program calls, and the
 * settings argument of a function. No search for a file. An error is an {@link AstroObsException}:
 * {@code field()} is the key and {@code index()} is the line (when {@code set()} has bit 4).
 */
public final class Settings {
    private static final String PREFIX = "RICEMATH_ASTROOBS_";
    private static final long SIZE = (Long) Native.invoke("settings_size",
        FunctionDescriptor.of(Native.SIZE_T));
    private static final long ALIGN = (Long) Native.invoke("settings_align",
        FunctionDescriptor.of(Native.SIZE_T));

    /** One key of {@link #describe()}.
     * @param value the written value
     * @param stdDev the standard deviation, or null
     * @param source default, file, environment or program */
    public record Entry(String value, String stdDev, String source) {}

    private final MemorySegment block = Arena.ofAuto().allocate(SIZE, ALIGN);
    private final Map<String, String> source = new HashMap<>();

    /** Settings with the default values. */
    public Settings() {
        call("settings_default", new Object[0]);
    }

    MemorySegment block() { return block; }

    // Layouts are derived from the checked C ABI.
    private Object call(String name, Object[] extra, java.lang.foreign.MemoryLayout... layouts) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment detail = arena.allocate(Native.DETAIL);
            var all = new java.util.ArrayList<java.lang.foreign.MemoryLayout>();
            var args = new java.util.ArrayList<Object>();
            all.add(ValueLayout.ADDRESS); args.add(block);
            for (int i = 0; i < extra.length; i++) {
                Object x = extra[i];
                if (x instanceof String text) {
                    x = arena.allocateFrom(text, StandardCharsets.UTF_8);
                }
                args.add(x);
            }
            for (var layout : layouts) all.add(layout);
            all.add(ValueLayout.ADDRESS); args.add(detail);
            int status = (Integer) Native.invoke(name, FunctionDescriptor.of(ValueLayout.JAVA_INT,
                all.toArray(java.lang.foreign.MemoryLayout[]::new)), args.toArray());
            if (status != 0) throw new AstroObsException(detail);
            return null;
        }
    }

    private static final java.lang.foreign.MemoryLayout A = ValueLayout.ADDRESS;

    /**
     * Value of a key: a number, or the name for a set key.
     * @param key the key; a key ending in {@code _sd} gives the standard deviation
     * @return a {@link Double} or a {@link String}
     */
    public Object get(String key) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = (Integer) Native.invoke("settings_get", FunctionDescriptor.of(ValueLayout.JAVA_INT,
                A, A, A, A), block, arena.allocateFrom(key, StandardCharsets.UTF_8), out, detail);
            if (status == 0) return out.get(ValueLayout.JAVA_DOUBLE, 0);
            AstroObsException number = new AstroObsException(detail);
            MemorySegment buffer = arena.allocate(64, 1);
            MemorySegment length = arena.allocate(8, 8);
            MemorySegment detail2 = arena.allocate(Native.DETAIL);
            status = (Integer) Native.invoke("settings_get_named", FunctionDescriptor.of(ValueLayout.JAVA_INT,
                A, A, A, Native.SIZE_T, A, A), block, arena.allocateFrom(key, StandardCharsets.UTF_8),
                buffer, 63L, length, detail2);
            if (status != 0) throw number;
            return buffer.getString(0);
        }
    }

    /**
     * Set a number.
     * @param key the key
     * @param value the value
     */
    public void set(String key, double value) { set(key, value, "program"); }

    void set(String key, double value, String layer) {
        String before = yaml();
        call("settings_set", new Object[]{key, value}, A, ValueLayout.JAVA_DOUBLE);
        mark(before, layer);
    }

    /**
     * Set a name of a set key.
     * @param key the key
     * @param name the name
     */
    public void setNamed(String key, String name) {
        String before = yaml();
        call("settings_set_named", new Object[]{key, name}, A, A);
        mark(before, "program");
    }

    /**
     * Apply {@code .yml} text. A refused text changes nothing.
     * @param text the text
     * @return the number of entries
     */
    public long applyYaml(String text) { return apply("settings_apply_yaml", text, "program"); }

    /**
     * Apply {@code .env} text (lines {@code RICEMATH_ASTROOBS_KEY=value}).
     * @param text the text
     * @return the number of entries
     */
    public long applyEnvText(String text) { return apply("settings_apply_env_text", text, "program"); }

    private long apply(String name, String text, String layer) {
        String before = yaml();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment count = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = (Integer) Native.invoke(name, FunctionDescriptor.of(ValueLayout.JAVA_INT, A, A, A, A),
                block, arena.allocateFrom(text, StandardCharsets.UTF_8), count, detail);
            if (status != 0) throw new AstroObsException(detail);
            mark(before, layer);
            return count.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /**
     * Apply one variable.
     * @param name the variable name
     * @param value the value
     * @return false when the name has no prefix {@code RICEMATH_ASTROOBS_}
     */
    public boolean applyEnvVar(String name, String value) { return applyVar(name, value, "program"); }

    private boolean applyVar(String name, String value, String layer) {
        String before = yaml();
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment hit = arena.allocate(4, 4);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = (Integer) Native.invoke("settings_apply_env_var",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, A, A, A, A, A), block,
                arena.allocateFrom(name, StandardCharsets.UTF_8),
                arena.allocateFrom(value, StandardCharsets.UTF_8), hit, detail);
            if (status != 0) throw new AstroObsException(detail);
            mark(before, layer);
            return hit.get(ValueLayout.JAVA_INT, 0) != 0;
        }
    }

    /**
     * The settings as {@code .yml} text; the same text applied gives equal settings.
     * @return the text
     */
    public String yaml() {
        long capacity = 4096;
        while (true) {
            try (Arena arena = Arena.ofConfined()) {
                MemorySegment buffer = arena.allocate(capacity, 1);
                MemorySegment length = arena.allocate(8, 8);
                MemorySegment detail = arena.allocate(Native.DETAIL);
                int status = (Integer) Native.invoke("settings_write_yaml",
                    FunctionDescriptor.of(ValueLayout.JAVA_INT, A, A, Native.SIZE_T, A, A),
                    block, buffer, capacity, length, detail);
                if (status == 0) {
                    long n = length.get(ValueLayout.JAVA_LONG, 0);
                    return new String(buffer.asSlice(0, n).toArray(ValueLayout.JAVA_BYTE), StandardCharsets.UTF_8);
                }
                AstroObsException error = new AstroObsException(detail);
                if ((error.set() & 1) == 0 || error.expected() <= capacity) throw error;
                capacity = error.expected();
            }
        }
    }

    /**
     * A 64 bit number of the {@code .yml} text; equal settings have the same number.
     * @return the number
     */
    public long fingerprint() {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(8, 8);
            MemorySegment detail = arena.allocate(Native.DETAIL);
            int status = (Integer) Native.invoke("settings_fingerprint",
                FunctionDescriptor.of(ValueLayout.JAVA_INT, A, A, A), block, out, detail);
            if (status != 0) throw new AstroObsException(detail);
            return out.get(ValueLayout.JAVA_LONG, 0);
        }
    }

    /** Throw {@link AstroObsException} when a value is outside its range. */
    public void validate() { call("settings_validate", new Object[0]); }

    private static Map<String, String> lines(String text) {
        Map<String, String> out = new TreeMap<>();
        for (String line : text.split("\n")) {
            String t = line.stripTrailing();
            int colon = t.indexOf(':');
            if (t.startsWith(" ") && colon > 0) out.put(t.substring(0, colon).strip(), t.substring(colon + 1).strip());
        }
        return out;
    }

    private void mark(String before, String layer) {
        Map<String, String> was = lines(before);
        for (var e : lines(yaml()).entrySet()) {
            if (!e.getValue().equals(was.get(e.getKey()))) source.put(e.getKey().replaceFirst("_sd$", ""), layer);
        }
    }

    /**
     * For each key: value, standard deviation (or null) and the layer that last changed it.
     * @return the table
     */
    public Map<String, Entry> describe() {
        Map<String, String> now = lines(yaml());
        Map<String, Entry> out = new TreeMap<>();
        for (var e : now.entrySet()) {
            if (e.getKey().endsWith("_sd")) continue;
            out.put(e.getKey(), new Entry(e.getValue(), now.get(e.getKey() + "_sd"),
                source.getOrDefault(e.getKey(), "default")));
        }
        return out;
    }

    /**
     * An independent copy with the same values and sources.
     * @return the copy
     */
    public Settings copy() {
        Settings other = new Settings();
        other.applyYaml(yaml());
        other.source.putAll(source);
        return other;
    }

    /**
     * Defaults, then the file: {@code .yml} text, or {@code .env} text for a name that ends in {@code .env}.
     * @param path the file
     * @return the settings
     * @throws IOException when the file cannot be read
     */
    public static Settings fromFile(Path path) throws IOException {
        Settings s = new Settings();
        s.applyFile(path);
        return s;
    }

    private void applyFile(Path path) throws IOException {
        String text = Files.readString(path, StandardCharsets.UTF_8);
        String name = path.getFileName().toString();
        if (name.equals(".env") || name.endsWith(".env") || name.startsWith(".env.")) {
            apply("settings_apply_env_text", text, "file");
        } else {
            apply("settings_apply_yaml", text, "file");
        }
    }

    /**
     * Defaults, then each variable {@code RICEMATH_ASTROOBS_*} of the map.
     * @param environment the variables
     * @return the settings
     */
    public static Settings fromEnvironment(Map<String, String> environment) {
        Settings s = new Settings();
        s.applyEnvironment(environment);
        return s;
    }

    private void applyEnvironment(Map<String, String> environment) {
        for (String name : new TreeMap<>(environment).keySet()) {
            if (name.startsWith(PREFIX)) applyVar(name, environment.get(name), "environment");
        }
    }

    /**
     * Defaults, then the file named by {@code RICEMATH_CONFIG}, then the environment. No search for a file.
     * @return the settings
     * @throws IOException when the named file cannot be read
     */
    public static Settings fromProcess() throws IOException {
        Settings s = new Settings();
        String named = System.getenv("RICEMATH_CONFIG");
        if (named != null && !named.isEmpty()) s.applyFile(Path.of(named));
        s.applyEnvironment(System.getenv());
        return s;
    }

    @Override public boolean equals(Object other) {
        return other instanceof Settings s && yaml().equals(s.yaml());
    }

    @Override public int hashCode() { return Long.hashCode(fingerprint()); }

    @Override public String toString() { return "Settings(fingerprint=" + Long.toHexString(fingerprint()) + ")"; }
}
