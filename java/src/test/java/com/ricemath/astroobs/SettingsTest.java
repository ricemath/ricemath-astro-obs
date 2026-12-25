package com.ricemath.astroobs;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Map;

/** Settings: the config cases of the Rust test, the order of the sources and a changed setting. */
public final class SettingsTest {
    private SettingsTest() {}

    private static void check(boolean condition, String message) {
        if (!condition) throw new AssertionError(message);
    }

    private static final String[] GOOD = {
        "astroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n  dust_curve.r_v_sd: 0.80\n"
            + "  stellar_to_nebular: 0.44\n  velocity_convention: radio\n  ab_zero_point: 48.60\n",
        "astroobs:\r\n  dawes_coefficient: '1.2e2'\r\n",
        "",
        "astroobs:\n  air_index: edlen1953\n  seeing_fried_factor: 0.9\n",
    };

    /**
     * Run the tests.
     * @param args none
     * @throws Exception on a failed test
     */
    public static void main(String[] args) throws Exception {
        for (String text : GOOD) {
            Settings first = new Settings();
            first.applyYaml(text);
            first.validate();
            Settings again = new Settings();
            again.applyYaml(first.yaml());
            check(again.equals(first) && again.fingerprint() == first.fingerprint(), "round trip: " + text);
        }
        String[] bad = {"astroobs:\n  no_such_key: 1\n", "astroobs:\n  ab_zero_point: abc\n",
            "astroobs:\n  ab_zero_point: 70\n", "astroobs:\n  ab_zero_point: 1\n  ab_zero_point: 2\n"};
        long[] lines = {2, 2, 2, 3};
        for (int i = 0; i < bad.length; i++) {
            Settings s = new Settings();
            String before = s.yaml();
            try {
                s.applyYaml(bad[i]);
                throw new AssertionError("accepted: " + bad[i]);
            } catch (AstroObsException e) {
                check((e.set() & 4) != 0 && e.index() == lines[i], "line of " + bad[i]);
                check(!e.field().isEmpty(), "key of " + bad[i]);
            }
            check(s.yaml().equals(before), "an error changes nothing");
        }
        Path file = Files.createTempFile("ricemath", ".yml");
        Files.writeString(file, "astroobs:\n  dawes_coefficient: 100\n  seeing_fried_factor: 0.9\n");
        Settings s = Settings.fromFile(file);
        check((Double) s.get("dawes_coefficient") == 100.0, "file");
        check(s.applyEnvVar("RICEMATH_ASTROOBS_DAWES_COEFFICIENT", "110"), "variable");
        check((Double) s.get("dawes_coefficient") == 110.0, "environment over file");
        check((Double) s.get("seeing_fried_factor") == 0.9, "file value kept");
        s.set("dawes_coefficient", 120);
        check((Double) s.get("dawes_coefficient") == 120.0, "program over environment");
        Settings e = Settings.fromEnvironment(Map.of("RICEMATH_ASTROOBS_DAWES_COEFFICIENT", "105", "OTHER", "x"));
        check((Double) e.get("dawes_coefficient") == 105.0, "environment");
        check("environment".equals(e.describe().get("dawes_coefficient").source()), "source");
        e.setNamed("velocity_convention", "radio");
        check("radio".equals(e.get("velocity_convention")), "named");
        Settings d = new Settings();
        check(Double.doubleToLongBits(AstroObs.dawesLimit(100.0, d)) == Double.doubleToLongBits(AstroObs.dawesLimit(100.0)),
            "default settings give the old bits");
        double changed = AstroObs.dawesLimit(100.0, s);
        check(changed == AstroObs.dawesLimit(100.0) * 120.0 / (Double) d.get("dawes_coefficient"), "changed setting");
        try {
            AstroObs.dawesLimit(-1, s);
            throw new AssertionError("accepted a bad input");
        } catch (AstroObsException expected) {
            check(expected.kind() == AstroObsException.Kind.INVALID_INPUT, "kind");
        }
        System.out.println("SettingsTest ok");
    }
}
