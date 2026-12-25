package com.ricemath.astroobs;

import java.nio.file.Files;
import java.nio.file.Path;

/** The six interpolative air mass formulas: the reference table (argument 0) and one invalid input. */
public final class AirmassFormulasTest {
    private AirmassFormulasTest() {}

    private static double call(String name, double z) {
        return switch (name) {
            case "airmass_young_irvine" -> AstroObs.airmassYoungIrvine(z);
            case "airmass_hardie" -> AstroObs.airmassHardie(z);
            case "airmass_rozenberg" -> AstroObs.airmassRozenberg(z);
            case "airmass_kasten_young" -> AstroObs.airmassKastenYoung(z);
            case "airmass_young" -> AstroObs.airmassYoung(z);
            case "airmass_pickering" -> AstroObs.airmassPickering(z);
            default -> throw new AssertionError("unknown function " + name);
        };
    }

    private static float callSingle(String name, float z) {
        return switch (name) {
            case "airmass_young_irvine" -> AstroObs.airmassYoungIrvine(z);
            case "airmass_hardie" -> AstroObs.airmassHardie(z);
            case "airmass_rozenberg" -> AstroObs.airmassRozenberg(z);
            case "airmass_kasten_young" -> AstroObs.airmassKastenYoung(z);
            case "airmass_young" -> AstroObs.airmassYoung(z);
            case "airmass_pickering" -> AstroObs.airmassPickering(z);
            default -> throw new AssertionError("unknown function " + name);
        };
    }

    public static void main(String[] args) throws Exception {
        int rows = 0;
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            if (line.startsWith("#")) continue;
            String[] p = line.split("\t");
            double z = Math.toRadians(Double.parseDouble(p[1]));
            double want = Double.parseDouble(p[2]);
            double tol = 1e-12 * Math.max(Math.abs(want), 1.0);
            if (Math.abs(call(p[0], z) - want) > tol) throw new AssertionError(line);
            if (Math.abs(callSingle(p[0], (float) z) - want) > 1e-4 * Math.max(Math.abs(want), 1.0)) {
                throw new AssertionError("single " + line);
            }
            rows++;
        }
        if (rows != 111) throw new AssertionError("rows " + rows);
        try {
            AstroObs.airmassHardie(Double.NaN);
            throw new AssertionError("no exception for NaN");
        } catch (AstroObsException expected) {
            if (!String.valueOf(expected.getMessage()).contains("zenith")) throw new AssertionError(expected);
        }
        System.out.println("java airmass formulas: all passed");
    }
}
