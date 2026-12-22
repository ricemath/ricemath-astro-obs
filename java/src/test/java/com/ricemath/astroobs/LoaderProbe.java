package com.ricemath.astroobs;

/** A fresh JVM is needed for each native library loading choice. */
public final class LoaderProbe {
    private LoaderProbe() {}

    /** Print the version, or report the final loader failure.
     * @param args unused
     */
    public static void main(String[] args) {
        try {
            System.out.println("LOADED " + AstroObs.version());
        } catch (UnsatisfiedLinkError e) {
            System.err.println(e.getMessage());
            System.exit(7);
        }
    }
}
