package com.ricemath.astroobs;

/** Observing calculations through the C library. Angles are radians.
 * Each call owns a confined arena and is safe to use concurrently.
 * Invalid inputs and unavailable results throw {@link AstroObsException}.
 */
public final class AstroObs {
    private AstroObs() {}

    /** Least-squares line in double precision.
     * @param slope magnitudes per airmass
     * @param intercept magnitude outside the atmosphere
     */
    public record LineFit(double slope, double intercept) {}

    /** Least-squares line in single precision.
     * @param slope magnitudes per airmass
     * @param intercept magnitude outside the atmosphere
     */
    public record LineFitF32(float slope, float intercept) {}

    /** Airmass plane parallel. See the user page for units and input ranges.
     * @param zenith zenith input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airmassPlaneParallel(double zenith) {
        return (double) Native.call("airmass_plane_parallel", false, false, zenith);
    }

    /** Airmass plane parallel. See the user page for units and input ranges.
     * @param zenith zenith input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float airmassPlaneParallel(float zenith) {
        return (float) Native.call("airmass_plane_parallel_f32", true, false, zenith);
    }

    /** Airmass spherical. See the user page for units and input ranges.
     * @param zenith zenith input
     * @param radiusRatio radius ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airmassSpherical(double zenith, double radiusRatio) {
        return (double) Native.call("airmass_spherical", false, false, zenith, radiusRatio);
    }

    /** Airmass spherical. See the user page for units and input ranges.
     * @param zenith zenith input
     * @param radiusRatio radius ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float airmassSpherical(float zenith, float radiusRatio) {
        return (float) Native.call("airmass_spherical_f32", true, false, zenith, radiusRatio);
    }

    /** Airmass exponential. See the user page for units and input ranges.
     * @param zenith zenith input
     * @param radiusRatio radius ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airmassExponential(double zenith, double radiusRatio) {
        return (double) Native.call("airmass_exponential", false, false, zenith, radiusRatio);
    }

    /** Airmass exponential. See the user page for units and input ranges.
     * @param zenith zenith input
     * @param radiusRatio radius ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float airmassExponential(float zenith, float radiusRatio) {
        return (float) Native.call("airmass_exponential_f32", true, false, zenith, radiusRatio);
    }

    /** Airmass by the Young and Irvine formula. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airmassYoungIrvine(double zenith) {
        return (double) Native.call("airmass_young_irvine", false, false, zenith);
    }

    /** Airmass by the Young and Irvine formula, single precision. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float airmassYoungIrvine(float zenith) {
        return (float) Native.call("airmass_young_irvine_f32", true, false, zenith);
    }

    /** Airmass by the Hardie formula. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airmassHardie(double zenith) {
        return (double) Native.call("airmass_hardie", false, false, zenith);
    }

    /** Airmass by the Hardie formula, single precision. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float airmassHardie(float zenith) {
        return (float) Native.call("airmass_hardie_f32", true, false, zenith);
    }

    /** Airmass by the Rozenberg formula. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airmassRozenberg(double zenith) {
        return (double) Native.call("airmass_rozenberg", false, false, zenith);
    }

    /** Airmass by the Rozenberg formula, single precision. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float airmassRozenberg(float zenith) {
        return (float) Native.call("airmass_rozenberg_f32", true, false, zenith);
    }

    /** Airmass by the Kasten and Young formula. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airmassKastenYoung(double zenith) {
        return (double) Native.call("airmass_kasten_young", false, false, zenith);
    }

    /** Airmass by the Kasten and Young formula, single precision. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float airmassKastenYoung(float zenith) {
        return (float) Native.call("airmass_kasten_young_f32", true, false, zenith);
    }

    /** Airmass by the Young formula. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airmassYoung(double zenith) {
        return (double) Native.call("airmass_young", false, false, zenith);
    }

    /** Airmass by the Young formula, single precision. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float airmassYoung(float zenith) {
        return (float) Native.call("airmass_young_f32", true, false, zenith);
    }

    /** Airmass by the Pickering formula. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airmassPickering(double zenith) {
        return (double) Native.call("airmass_pickering", false, false, zenith);
    }

    /** Airmass by the Pickering formula, single precision. See the user page for units and input ranges.
     * @param zenith zenith angle in radians
     * @return the airmass
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float airmassPickering(float zenith) {
        return (float) Native.call("airmass_pickering_f32", true, false, zenith);
    }

    /** Refraction from apparent. See the user page for units and input ranges.
     * @param apparentZenith apparent zenith input
     * @param index index input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double refractionFromApparent(double apparentZenith, double index) {
        return (double) Native.call("refraction_from_apparent", false, false, apparentZenith, index);
    }

    /** Refraction from apparent. See the user page for units and input ranges.
     * @param apparentZenith apparent zenith input
     * @param index index input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float refractionFromApparent(float apparentZenith, float index) {
        return (float) Native.call("refraction_from_apparent_f32", true, false, apparentZenith, index);
    }

    /** Refraction from true. See the user page for units and input ranges.
     * @param trueZenith true zenith input
     * @param index index input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double refractionFromTrue(double trueZenith, double index) {
        return (double) Native.call("refraction_from_true", false, false, trueZenith, index);
    }

    /** Refraction from true. See the user page for units and input ranges.
     * @param trueZenith true zenith input
     * @param index index input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float refractionFromTrue(float trueZenith, float index) {
        return (float) Native.call("refraction_from_true_f32", true, false, trueZenith, index);
    }

    /** Differential refraction. See the user page for units and input ranges.
     * @param trueZenith true zenith input
     * @param index1 index 1 input
     * @param index2 index 2 input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double differentialRefraction(double trueZenith, double index1, double index2) {
        return (double) Native.call("differential_refraction", false, false, trueZenith, index1, index2);
    }

    /** Differential refraction. See the user page for units and input ranges.
     * @param trueZenith true zenith input
     * @param index1 index 1 input
     * @param index2 index 2 input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float differentialRefraction(float trueZenith, float index1, float index2) {
        return (float) Native.call("differential_refraction_f32", true, false, trueZenith, index1, index2);
    }

    /** Refraction tan series. See the user page for units and input ranges.
     * @param apparentZenith apparent zenith input
     * @param a a input
     * @param b b input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double refractionTanSeries(double apparentZenith, double a, double b) {
        return (double) Native.call("refraction_tan_series", false, false, apparentZenith, a, b);
    }

    /** Refraction tan series. See the user page for units and input ranges.
     * @param apparentZenith apparent zenith input
     * @param a a input
     * @param b b input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float refractionTanSeries(float apparentZenith, float a, float b) {
        return (float) Native.call("refraction_tan_series_f32", true, false, apparentZenith, a, b);
    }

    /** Zenith distance. See the user page for units and input ranges.
     * @param hourAngle hour angle input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double zenithDistance(double hourAngle, double declination, double latitude) {
        return (double) Native.call("zenith_distance", false, false, hourAngle, declination, latitude);
    }

    /** Zenith distance. See the user page for units and input ranges.
     * @param hourAngle hour angle input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float zenithDistance(float hourAngle, float declination, float latitude) {
        return (float) Native.call("zenith_distance_f32", true, false, hourAngle, declination, latitude);
    }

    /** Parallactic angle. See the user page for units and input ranges.
     * @param hourAngle hour angle input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double parallacticAngle(double hourAngle, double declination, double latitude) {
        return (double) Native.call("parallactic_angle", false, false, hourAngle, declination, latitude);
    }

    /** Parallactic angle. See the user page for units and input ranges.
     * @param hourAngle hour angle input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float parallacticAngle(float hourAngle, float declination, float latitude) {
        return (float) Native.call("parallactic_angle_f32", true, false, hourAngle, declination, latitude);
    }

    /** Hour angle at zenith distance. See the user page for units and input ranges.
     * @param zenith zenith input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double hourAngleAtZenithDistance(double zenith, double declination, double latitude) {
        return (double) Native.call("hour_angle_at_zenith_distance", false, false, zenith, declination, latitude);
    }

    /** Hour angle at zenith distance. See the user page for units and input ranges.
     * @param zenith zenith input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float hourAngleAtZenithDistance(float zenith, float declination, float latitude) {
        return (float) Native.call("hour_angle_at_zenith_distance_f32", true, false, zenith, declination, latitude);
    }

    /** Observed magnitude. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param coefficient coefficient input
     * @param airmass airmass input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double observedMagnitude(double magnitude, double coefficient, double airmass) {
        return (double) Native.call("observed_magnitude", false, false, magnitude, coefficient, airmass);
    }

    /** Observed magnitude. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param coefficient coefficient input
     * @param airmass airmass input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float observedMagnitude(float magnitude, float coefficient, float airmass) {
        return (float) Native.call("observed_magnitude_f32", true, false, magnitude, coefficient, airmass);
    }

    /** Extra atmospheric magnitude. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param coefficient coefficient input
     * @param airmass airmass input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double extraAtmosphericMagnitude(double magnitude, double coefficient, double airmass) {
        return (double) Native.call("extra_atmospheric_magnitude", false, false, magnitude, coefficient, airmass);
    }

    /** Extra atmospheric magnitude. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param coefficient coefficient input
     * @param airmass airmass input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float extraAtmosphericMagnitude(float magnitude, float coefficient, float airmass) {
        return (float) Native.call("extra_atmospheric_magnitude_f32", true, false, magnitude, coefficient, airmass);
    }

    /** Transmission. See the user page for units and input ranges.
     * @param opticalDepth optical depth input
     * @param airmass airmass input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double transmission(double opticalDepth, double airmass) {
        return (double) Native.call("transmission", false, false, opticalDepth, airmass);
    }

    /** Transmission. See the user page for units and input ranges.
     * @param opticalDepth optical depth input
     * @param airmass airmass input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float transmission(float opticalDepth, float airmass) {
        return (float) Native.call("transmission_f32", true, false, opticalDepth, airmass);
    }

    /** Extinction from optical depth. See the user page for units and input ranges.
     * @param opticalDepth optical depth input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double extinctionFromOpticalDepth(double opticalDepth) {
        return (double) Native.call("extinction_from_optical_depth", false, false, opticalDepth);
    }

    /** Extinction from optical depth. See the user page for units and input ranges.
     * @param opticalDepth optical depth input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float extinctionFromOpticalDepth(float opticalDepth) {
        return (float) Native.call("extinction_from_optical_depth_f32", true, false, opticalDepth);
    }

    /** Optical depth from extinction. See the user page for units and input ranges.
     * @param coefficient coefficient input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double opticalDepthFromExtinction(double coefficient) {
        return (double) Native.call("optical_depth_from_extinction", false, false, coefficient);
    }

    /** Optical depth from extinction. See the user page for units and input ranges.
     * @param coefficient coefficient input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float opticalDepthFromExtinction(float coefficient) {
        return (float) Native.call("optical_depth_from_extinction_f32", true, false, coefficient);
    }

    /** Magnitude from flux ratio. See the user page for units and input ranges.
     * @param ratio ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double magnitudeFromFluxRatio(double ratio) {
        return (double) Native.call("magnitude_from_flux_ratio", false, false, ratio);
    }

    /** Magnitude from flux ratio. See the user page for units and input ranges.
     * @param ratio ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float magnitudeFromFluxRatio(float ratio) {
        return (float) Native.call("magnitude_from_flux_ratio_f32", true, false, ratio);
    }

    /** Flux ratio from magnitude. See the user page for units and input ranges.
     * @param magnitudeDifference magnitude difference input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double fluxRatioFromMagnitude(double magnitudeDifference) {
        return (double) Native.call("flux_ratio_from_magnitude", false, false, magnitudeDifference);
    }

    /** Flux ratio from magnitude. See the user page for units and input ranges.
     * @param magnitudeDifference magnitude difference input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float fluxRatioFromMagnitude(float magnitudeDifference) {
        return (float) Native.call("flux_ratio_from_magnitude_f32", true, false, magnitudeDifference);
    }

    /** Magnitude sum. See the user page for units and input ranges.
     * @param magnitude1 magnitude 1 input
     * @param magnitude2 magnitude 2 input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double magnitudeSum(double magnitude1, double magnitude2) {
        return (double) Native.call("magnitude_sum", false, false, magnitude1, magnitude2);
    }

    /** Magnitude sum. See the user page for units and input ranges.
     * @param magnitude1 magnitude 1 input
     * @param magnitude2 magnitude 2 input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float magnitudeSum(float magnitude1, float magnitude2) {
        return (float) Native.call("magnitude_sum_f32", true, false, magnitude1, magnitude2);
    }

    /** Distance modulus. See the user page for units and input ranges.
     * @param distancePc distance pc input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double distanceModulus(double distancePc) {
        return (double) Native.call("distance_modulus", false, false, distancePc);
    }

    /** Distance modulus. See the user page for units and input ranges.
     * @param distancePc distance pc input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float distanceModulus(float distancePc) {
        return (float) Native.call("distance_modulus_f32", true, false, distancePc);
    }

    /** Distance from modulus. See the user page for units and input ranges.
     * @param modulus modulus input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double distanceFromModulus(double modulus) {
        return (double) Native.call("distance_from_modulus", false, false, modulus);
    }

    /** Distance from modulus. See the user page for units and input ranges.
     * @param modulus modulus input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float distanceFromModulus(float modulus) {
        return (float) Native.call("distance_from_modulus_f32", true, false, modulus);
    }

    /** Absolute magnitude. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param distancePc distance pc input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double absoluteMagnitude(double magnitude, double distancePc) {
        return (double) Native.call("absolute_magnitude", false, false, magnitude, distancePc);
    }

    /** Absolute magnitude. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param distancePc distance pc input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float absoluteMagnitude(float magnitude, float distancePc) {
        return (float) Native.call("absolute_magnitude_f32", true, false, magnitude, distancePc);
    }

    /** Magnitude per pixel. See the user page for units and input ranges.
     * @param surfaceBrightness surface brightness input
     * @param pixelArea pixel area input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double magnitudePerPixel(double surfaceBrightness, double pixelArea) {
        return (double) Native.call("magnitude_per_pixel", false, false, surfaceBrightness, pixelArea);
    }

    /** Magnitude per pixel. See the user page for units and input ranges.
     * @param surfaceBrightness surface brightness input
     * @param pixelArea pixel area input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float magnitudePerPixel(float surfaceBrightness, float pixelArea) {
        return (float) Native.call("magnitude_per_pixel_f32", true, false, surfaceBrightness, pixelArea);
    }

    /** Count rate. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param zeroPoint zero point input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double countRate(double magnitude, double zeroPoint) {
        return (double) Native.call("count_rate", false, false, magnitude, zeroPoint);
    }

    /** Count rate. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param zeroPoint zero point input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float countRate(float magnitude, float zeroPoint) {
        return (float) Native.call("count_rate_f32", true, false, magnitude, zeroPoint);
    }

    /** Ab magnitude. See the user page for units and input ranges.
     * @param fluxDensity flux density input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double abMagnitude(double fluxDensity) {
        return (double) Native.call("ab_magnitude", false, false, fluxDensity);
    }

    /** Ab magnitude. See the user page for units and input ranges.
     * @param fluxDensity flux density input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float abMagnitude(float fluxDensity) {
        return (float) Native.call("ab_magnitude_f32", true, false, fluxDensity);
    }

    /** Flux density from ab. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double fluxDensityFromAb(double magnitude) {
        return (double) Native.call("flux_density_from_ab", false, false, magnitude);
    }

    /** Flux density from ab. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float fluxDensityFromAb(float magnitude) {
        return (float) Native.call("flux_density_from_ab_f32", true, false, magnitude);
    }

    /** St magnitude. See the user page for units and input ranges.
     * @param fluxDensity flux density input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double stMagnitude(double fluxDensity) {
        return (double) Native.call("st_magnitude", false, false, fluxDensity);
    }

    /** St magnitude. See the user page for units and input ranges.
     * @param fluxDensity flux density input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float stMagnitude(float fluxDensity) {
        return (float) Native.call("st_magnitude_f32", true, false, fluxDensity);
    }

    /** Flux density from st. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double fluxDensityFromSt(double magnitude) {
        return (double) Native.call("flux_density_from_st", false, false, magnitude);
    }

    /** Flux density from st. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float fluxDensityFromSt(float magnitude) {
        return (float) Native.call("flux_density_from_st_f32", true, false, magnitude);
    }

    /** Flux nu from lambda. See the user page for units and input ranges.
     * @param fluxDensity flux density input
     * @param wavelength wavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double fluxNuFromLambda(double fluxDensity, double wavelength) {
        return (double) Native.call("flux_nu_from_lambda", false, false, fluxDensity, wavelength);
    }

    /** Flux nu from lambda. See the user page for units and input ranges.
     * @param fluxDensity flux density input
     * @param wavelength wavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float fluxNuFromLambda(float fluxDensity, float wavelength) {
        return (float) Native.call("flux_nu_from_lambda_f32", true, false, fluxDensity, wavelength);
    }

    /** Flux lambda from nu. See the user page for units and input ranges.
     * @param fluxDensity flux density input
     * @param wavelength wavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double fluxLambdaFromNu(double fluxDensity, double wavelength) {
        return (double) Native.call("flux_lambda_from_nu", false, false, fluxDensity, wavelength);
    }

    /** Flux lambda from nu. See the user page for units and input ranges.
     * @param fluxDensity flux density input
     * @param wavelength wavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float fluxLambdaFromNu(float fluxDensity, float wavelength) {
        return (float) Native.call("flux_lambda_from_nu_f32", true, false, fluxDensity, wavelength);
    }

    /** Plate scale. See the user page for units and input ranges.
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double plateScale(double focalLength) {
        return (double) Native.call("plate_scale", false, false, focalLength);
    }

    /** Plate scale. See the user page for units and input ranges.
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float plateScale(float focalLength) {
        return (float) Native.call("plate_scale_f32", true, false, focalLength);
    }

    /** Angular size. See the user page for units and input ranges.
     * @param size size input
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double angularSize(double size, double focalLength) {
        return (double) Native.call("angular_size", false, false, size, focalLength);
    }

    /** Angular size. See the user page for units and input ranges.
     * @param size size input
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float angularSize(float size, float focalLength) {
        return (float) Native.call("angular_size_f32", true, false, size, focalLength);
    }

    /** Size from angle. See the user page for units and input ranges.
     * @param angle angle input
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double sizeFromAngle(double angle, double focalLength) {
        return (double) Native.call("size_from_angle", false, false, angle, focalLength);
    }

    /** Size from angle. See the user page for units and input ranges.
     * @param angle angle input
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float sizeFromAngle(float angle, float focalLength) {
        return (float) Native.call("size_from_angle_f32", true, false, angle, focalLength);
    }

    /** Focal plane angle. See the user page for units and input ranges.
     * @param offset offset input
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double focalPlaneAngle(double offset, double focalLength) {
        return (double) Native.call("focal_plane_angle", false, false, offset, focalLength);
    }

    /** Focal plane angle. See the user page for units and input ranges.
     * @param offset offset input
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float focalPlaneAngle(float offset, float focalLength) {
        return (float) Native.call("focal_plane_angle_f32", true, false, offset, focalLength);
    }

    /** Focal plane offset. See the user page for units and input ranges.
     * @param angle angle input
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double focalPlaneOffset(double angle, double focalLength) {
        return (double) Native.call("focal_plane_offset", false, false, angle, focalLength);
    }

    /** Focal plane offset. See the user page for units and input ranges.
     * @param angle angle input
     * @param focalLength focal length input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float focalPlaneOffset(float angle, float focalLength) {
        return (float) Native.call("focal_plane_offset_f32", true, false, angle, focalLength);
    }

    /** Diffraction limit. See the user page for units and input ranges.
     * @param wavelength wavelength input
     * @param aperture aperture input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double diffractionLimit(double wavelength, double aperture) {
        return (double) Native.call("diffraction_limit", false, false, wavelength, aperture);
    }

    /** Diffraction limit. See the user page for units and input ranges.
     * @param wavelength wavelength input
     * @param aperture aperture input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float diffractionLimit(float wavelength, float aperture) {
        return (float) Native.call("diffraction_limit_f32", true, false, wavelength, aperture);
    }

    /** Dawes limit. See the user page for units and input ranges.
     * @param aperture aperture input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double dawesLimit(double aperture) {
        return (double) Native.call("dawes_limit", false, false, aperture);
    }

    /** Dawes limit. See the user page for units and input ranges.
     * @param aperture aperture input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float dawesLimit(float aperture) {
        return (float) Native.call("dawes_limit_f32", true, false, aperture);
    }

    /** Seeing fwhm fried. See the user page for units and input ranges.
     * @param wavelength wavelength input
     * @param r0 r0 input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double seeingFwhmFried(double wavelength, double r0) {
        return (double) Native.call("seeing_fwhm_fried", false, false, wavelength, r0);
    }

    /** Seeing fwhm fried. See the user page for units and input ranges.
     * @param wavelength wavelength input
     * @param r0 r0 input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float seeingFwhmFried(float wavelength, float r0) {
        return (float) Native.call("seeing_fwhm_fried_f32", true, false, wavelength, r0);
    }

    /** Seeing fwhm power. See the user page for units and input ranges.
     * @param fwhmRef fwhm ref input
     * @param wavelength wavelength input
     * @param referenceWavelength reference wavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double seeingFwhmPower(double fwhmRef, double wavelength, double referenceWavelength) {
        return (double) Native.call("seeing_fwhm_power", false, false, fwhmRef, wavelength, referenceWavelength);
    }

    /** Seeing fwhm power. See the user page for units and input ranges.
     * @param fwhmRef fwhm ref input
     * @param wavelength wavelength input
     * @param referenceWavelength reference wavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float seeingFwhmPower(float fwhmRef, float wavelength, float referenceWavelength) {
        return (float) Native.call("seeing_fwhm_power_f32", true, false, fwhmRef, wavelength, referenceWavelength);
    }

    /** Signal to noise. See the user page for units and input ranges.
     * @param sourceRate source rate input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param pixels pixels input
     * @param exposure exposure input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double signalToNoise(double sourceRate, double skyRate, double darkRate, double readNoise, double pixels, double exposure) {
        return (double) Native.call("signal_to_noise", false, false, sourceRate, skyRate, darkRate, readNoise, pixels, exposure);
    }

    /** Signal to noise. See the user page for units and input ranges.
     * @param sourceRate source rate input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param pixels pixels input
     * @param exposure exposure input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float signalToNoise(float sourceRate, float skyRate, float darkRate, float readNoise, float pixels, float exposure) {
        return (float) Native.call("signal_to_noise_f32", true, false, sourceRate, skyRate, darkRate, readNoise, pixels, exposure);
    }

    /** Exposure time. See the user page for units and input ranges.
     * @param snr snr input
     * @param sourceRate source rate input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param pixels pixels input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double exposureTime(double snr, double sourceRate, double skyRate, double darkRate, double readNoise, double pixels) {
        return (double) Native.call("exposure_time", false, false, snr, sourceRate, skyRate, darkRate, readNoise, pixels);
    }

    /** Exposure time. See the user page for units and input ranges.
     * @param snr snr input
     * @param sourceRate source rate input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param pixels pixels input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float exposureTime(float snr, float sourceRate, float skyRate, float darkRate, float readNoise, float pixels) {
        return (float) Native.call("exposure_time_f32", true, false, snr, sourceRate, skyRate, darkRate, readNoise, pixels);
    }

    /** Limiting source rate. See the user page for units and input ranges.
     * @param snr snr input
     * @param exposure exposure input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param pixels pixels input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double limitingSourceRate(double snr, double exposure, double skyRate, double darkRate, double readNoise, double pixels) {
        return (double) Native.call("limiting_source_rate", false, false, snr, exposure, skyRate, darkRate, readNoise, pixels);
    }

    /** Limiting source rate. See the user page for units and input ranges.
     * @param snr snr input
     * @param exposure exposure input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param pixels pixels input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float limitingSourceRate(float snr, float exposure, float skyRate, float darkRate, float readNoise, float pixels) {
        return (float) Native.call("limiting_source_rate_f32", true, false, snr, exposure, skyRate, darkRate, readNoise, pixels);
    }

    /** Langley fit. See the user page for units and input ranges.
     * @param airmass airmass values; copied for this call
     * @param magnitude magnitude values; copied for this call
     * @return slope and intercept
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static LineFit langleyFit(double[] airmass, double[] magnitude) {
        return (LineFit) Native.call("langley_fit", false, true, airmass, magnitude);
    }

    /** Langley fit. See the user page for units and input ranges.
     * @param airmass airmass values; copied for this call
     * @param magnitude magnitude values; copied for this call
     * @return slope and intercept
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static LineFitF32 langleyFit(float[] airmass, float[] magnitude) {
        return (LineFitF32) Native.call("langley_fit_f32", true, true, airmass, magnitude);
    }

    /** Optical depth power law. See the user page for units and input ranges.
     * @param tauRef tau ref input
     * @param wavelength wavelength input
     * @param wavelengthRef wavelength ref input
     * @param exponent exponent input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double opticalDepthPowerLaw(double tauRef, double wavelength, double wavelengthRef, double exponent) {
        return (double) Native.call("optical_depth_power_law", false, false, tauRef, wavelength, wavelengthRef, exponent);
    }

    /** Optical depth power law. See the user page for units and input ranges.
     * @param tauRef tau ref input
     * @param wavelength wavelength input
     * @param wavelengthRef wavelength ref input
     * @param exponent exponent input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float opticalDepthPowerLaw(float tauRef, float wavelength, float wavelengthRef, float exponent) {
        return (float) Native.call("optical_depth_power_law_f32", true, false, tauRef, wavelength, wavelengthRef, exponent);
    }

    /** Angstrom exponent. See the user page for units and input ranges.
     * @param tau1 tau 1 input
     * @param wavelength1 wavelength 1 input
     * @param tau2 tau 2 input
     * @param wavelength2 wavelength 2 input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double angstromExponent(double tau1, double wavelength1, double tau2, double wavelength2) {
        return (double) Native.call("angstrom_exponent", false, false, tau1, wavelength1, tau2, wavelength2);
    }

    /** Angstrom exponent. See the user page for units and input ranges.
     * @param tau1 tau 1 input
     * @param wavelength1 wavelength 1 input
     * @param tau2 tau 2 input
     * @param wavelength2 wavelength 2 input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float angstromExponent(float tau1, float wavelength1, float tau2, float wavelength2) {
        return (float) Native.call("angstrom_exponent_f32", true, false, tau1, wavelength1, tau2, wavelength2);
    }

    /** Rayleigh optical depth. See the user page for units and input ranges.
     * @param tauRef tau ref input
     * @param wavelength wavelength input
     * @param wavelengthRef wavelength ref input
     * @param pressure pressure input
     * @param pressureRef pressure ref input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double rayleighOpticalDepth(double tauRef, double wavelength, double wavelengthRef, double pressure, double pressureRef) {
        return (double) Native.call("rayleigh_optical_depth", false, false, tauRef, wavelength, wavelengthRef, pressure, pressureRef);
    }

    /** Rayleigh optical depth. See the user page for units and input ranges.
     * @param tauRef tau ref input
     * @param wavelength wavelength input
     * @param wavelengthRef wavelength ref input
     * @param pressure pressure input
     * @param pressureRef pressure ref input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float rayleighOpticalDepth(float tauRef, float wavelength, float wavelengthRef, float pressure, float pressureRef) {
        return (float) Native.call("rayleigh_optical_depth_f32", true, false, tauRef, wavelength, wavelengthRef, pressure, pressureRef);
    }

    /** Zenith distance rate. See the user page for units and input ranges.
     * @param hourAngle hour angle input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double zenithDistanceRate(double hourAngle, double declination, double latitude) {
        return (double) Native.call("zenith_distance_rate", false, false, hourAngle, declination, latitude);
    }

    /** Zenith distance rate. See the user page for units and input ranges.
     * @param hourAngle hour angle input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float zenithDistanceRate(float hourAngle, float declination, float latitude) {
        return (float) Native.call("zenith_distance_rate_f32", true, false, hourAngle, declination, latitude);
    }

    /** Parallactic angle rate. See the user page for units and input ranges.
     * @param hourAngle hour angle input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double parallacticAngleRate(double hourAngle, double declination, double latitude) {
        return (double) Native.call("parallactic_angle_rate", false, false, hourAngle, declination, latitude);
    }

    /** Parallactic angle rate. See the user page for units and input ranges.
     * @param hourAngle hour angle input
     * @param declination declination input
     * @param latitude latitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float parallacticAngleRate(float hourAngle, float declination, float latitude) {
        return (float) Native.call("parallactic_angle_rate_f32", true, false, hourAngle, declination, latitude);
    }

    /** Surface brightness. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param pixelArea pixel area input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double surfaceBrightness(double magnitude, double pixelArea) {
        return (double) Native.call("surface_brightness", false, false, magnitude, pixelArea);
    }

    /** Surface brightness. See the user page for units and input ranges.
     * @param magnitude magnitude input
     * @param pixelArea pixel area input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float surfaceBrightness(float magnitude, float pixelArea) {
        return (float) Native.call("surface_brightness_f32", true, false, magnitude, pixelArea);
    }

    /** Apparent magnitude. See the user page for units and input ranges.
     * @param absolute absolute input
     * @param distancePc distance pc input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double apparentMagnitude(double absolute, double distancePc) {
        return (double) Native.call("apparent_magnitude", false, false, absolute, distancePc);
    }

    /** Apparent magnitude. See the user page for units and input ranges.
     * @param absolute absolute input
     * @param distancePc distance pc input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float apparentMagnitude(float absolute, float distancePc) {
        return (float) Native.call("apparent_magnitude_f32", true, false, absolute, distancePc);
    }

    /** Magnitude error from snr. See the user page for units and input ranges.
     * @param snr snr input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double magnitudeErrorFromSnr(double snr) {
        return (double) Native.call("magnitude_error_from_snr", false, false, snr);
    }

    /** Magnitude error from snr. See the user page for units and input ranges.
     * @param snr snr input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float magnitudeErrorFromSnr(float snr) {
        return (float) Native.call("magnitude_error_from_snr_f32", true, false, snr);
    }

    /** Refraction shell from apparent. See the user page for units and input ranges.
     * @param apparentZenith apparent zenith input
     * @param index index input
     * @param radiusRatio radius ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double refractionShellFromApparent(double apparentZenith, double index, double radiusRatio) {
        return (double) Native.call("refraction_shell_from_apparent", false, false, apparentZenith, index, radiusRatio);
    }

    /** Refraction shell from apparent. See the user page for units and input ranges.
     * @param apparentZenith apparent zenith input
     * @param index index input
     * @param radiusRatio radius ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float refractionShellFromApparent(float apparentZenith, float index, float radiusRatio) {
        return (float) Native.call("refraction_shell_from_apparent_f32", true, false, apparentZenith, index, radiusRatio);
    }

    /** Refraction shell from true. See the user page for units and input ranges.
     * @param trueZenith true zenith input
     * @param index index input
     * @param radiusRatio radius ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double refractionShellFromTrue(double trueZenith, double index, double radiusRatio) {
        return (double) Native.call("refraction_shell_from_true", false, false, trueZenith, index, radiusRatio);
    }

    /** Refraction shell from true. See the user page for units and input ranges.
     * @param trueZenith true zenith input
     * @param index index input
     * @param radiusRatio radius ratio input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float refractionShellFromTrue(float trueZenith, float index, float radiusRatio) {
        return (float) Native.call("refraction_shell_from_true_f32", true, false, trueZenith, index, radiusRatio);
    }

    /** Signal to noise ccd. See the user page for units and input ranges.
     * @param sourceRate source rate input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param digitizationNoise digitization noise input
     * @param pixels pixels input
     * @param skyPixels sky pixels input
     * @param exposure exposure input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double signalToNoiseCcd(double sourceRate, double skyRate, double darkRate, double readNoise, double digitizationNoise, double pixels, double skyPixels, double exposure) {
        return (double) Native.call("signal_to_noise_ccd", false, false, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure);
    }

    /** Signal to noise ccd. See the user page for units and input ranges.
     * @param sourceRate source rate input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param digitizationNoise digitization noise input
     * @param pixels pixels input
     * @param skyPixels sky pixels input
     * @param exposure exposure input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float signalToNoiseCcd(float sourceRate, float skyRate, float darkRate, float readNoise, float digitizationNoise, float pixels, float skyPixels, float exposure) {
        return (float) Native.call("signal_to_noise_ccd_f32", true, false, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure);
    }

    /** Exposure time ccd. See the user page for units and input ranges.
     * @param snr snr input
     * @param sourceRate source rate input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param digitizationNoise digitization noise input
     * @param pixels pixels input
     * @param skyPixels sky pixels input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double exposureTimeCcd(double snr, double sourceRate, double skyRate, double darkRate, double readNoise, double digitizationNoise, double pixels, double skyPixels) {
        return (double) Native.call("exposure_time_ccd", false, false, snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels);
    }

    /** Exposure time ccd. See the user page for units and input ranges.
     * @param snr snr input
     * @param sourceRate source rate input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param digitizationNoise digitization noise input
     * @param pixels pixels input
     * @param skyPixels sky pixels input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float exposureTimeCcd(float snr, float sourceRate, float skyRate, float darkRate, float readNoise, float digitizationNoise, float pixels, float skyPixels) {
        return (float) Native.call("exposure_time_ccd_f32", true, false, snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels);
    }

    /** Limiting source rate ccd. See the user page for units and input ranges.
     * @param snr snr input
     * @param exposure exposure input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param digitizationNoise digitization noise input
     * @param pixels pixels input
     * @param skyPixels sky pixels input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double limitingSourceRateCcd(double snr, double exposure, double skyRate, double darkRate, double readNoise, double digitizationNoise, double pixels, double skyPixels) {
        return (double) Native.call("limiting_source_rate_ccd", false, false, snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels);
    }

    /** Limiting source rate ccd. See the user page for units and input ranges.
     * @param snr snr input
     * @param exposure exposure input
     * @param skyRate sky rate input
     * @param darkRate dark rate input
     * @param readNoise read noise input
     * @param digitizationNoise digitization noise input
     * @param pixels pixels input
     * @param skyPixels sky pixels input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float limitingSourceRateCcd(float snr, float exposure, float skyRate, float darkRate, float readNoise, float digitizationNoise, float pixels, float skyPixels) {
        return (float) Native.call("limiting_source_rate_ccd_f32", true, false, snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels);
    }

    /** Magnitude total. See the user page for units and input ranges.
     * @param magnitudes magnitudes values; copied for this call
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double magnitudeTotal(double[] magnitudes) {
        return (double) Native.call("magnitude_total", false, false, magnitudes);
    }

    /** Magnitude total. See the user page for units and input ranges.
     * @param magnitudes magnitudes values; copied for this call
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float magnitudeTotal(float[] magnitudes) {
        return (float) Native.call("magnitude_total_f32", true, false, magnitudes);
    }

    /** Return the C library version.
     * @return version text
     */
    public static String version() { return Native.string("version"); }

    /** Decode a C status as an enum.
     * @param code C status, used only when interoperating with C
     * @return error kind
     */
    public static AstroObsException.Kind errorKind(int code) {
        return AstroObsException.Kind.fromCode((Integer) Native.invoke("error_kind",
            java.lang.foreign.FunctionDescriptor.of(java.lang.foreign.ValueLayout.JAVA_INT,
                java.lang.foreign.ValueLayout.JAVA_INT), code));
    }

    /** Return the C name of an error kind.
     * @param code C status, used only when interoperating with C
     * @return error kind text
     */
    public static String errorKindName(int code) { return Native.string("error_kind_name", code); }

    /** Ozone column from Dobson units. See the user page for units and input ranges.
     * @param dobson dobson input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double ozoneColumnFromDobson(double dobson) {
        return (double) Native.call("ozone_column_from_dobson", false, false, dobson);
    }

    /** Ozone column from Dobson units. See the user page for units and input ranges.
     * @param dobson dobson input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float ozoneColumnFromDobson(float dobson) {
        return (float) Native.call("ozone_column_from_dobson_f32", true, false, dobson);
    }

    /** Ozone optical depth. See the user page for units and input ranges.
     * @param crossSection crossSection input
     * @param dobson dobson input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double ozoneOpticalDepth(double crossSection, double dobson) {
        return (double) Native.call("ozone_optical_depth", false, false, crossSection, dobson);
    }

    /** Ozone optical depth. See the user page for units and input ranges.
     * @param crossSection crossSection input
     * @param dobson dobson input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float ozoneOpticalDepth(float crossSection, float dobson) {
        return (float) Native.call("ozone_optical_depth_f32", true, false, crossSection, dobson);
    }

    /** Cross section from a table. See the user page for units and input ranges.
     * @param wavelengths wavelengths input
     * @param crossSections crossSections input
     * @param wavelength wavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double ozoneCrossSectionInterpolated(double[] wavelengths, double[] crossSections, double wavelength) {
        return (double) Native.call("ozone_cross_section_interpolated", false, false, wavelengths, crossSections, wavelength);
    }

    /** Cross section from a table. See the user page for units and input ranges.
     * @param wavelengths wavelengths input
     * @param crossSections crossSections input
     * @param wavelength wavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float ozoneCrossSectionInterpolated(float[] wavelengths, float[] crossSections, float wavelength) {
        return (float) Native.call("ozone_cross_section_interpolated_f32", true, false, wavelengths, crossSections, wavelength);
    }

    /** Ozone optical depth from a table. See the user page for units and input ranges.
     * @param wavelengths wavelengths input
     * @param crossSections crossSections input
     * @param wavelength wavelength input
     * @param dobson dobson input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double ozoneOpticalDepthFromTable(double[] wavelengths, double[] crossSections, double wavelength, double dobson) {
        return (double) Native.call("ozone_optical_depth_from_table", false, false, wavelengths, crossSections, wavelength, dobson);
    }

    /** Ozone optical depth from a table. See the user page for units and input ranges.
     * @param wavelengths wavelengths input
     * @param crossSections crossSections input
     * @param wavelength wavelength input
     * @param dobson dobson input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float ozoneOpticalDepthFromTable(float[] wavelengths, float[] crossSections, float wavelength, float dobson) {
        return (float) Native.call("ozone_optical_depth_from_table_f32", true, false, wavelengths, crossSections, wavelength, dobson);
    }

    /** Ozone extinction. See the user page for units and input ranges.
     * @param opticalDepth opticalDepth input
     * @param airmass airmass input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double ozoneExtinctionMagnitude(double opticalDepth, double airmass) {
        return (double) Native.call("ozone_extinction_magnitude", false, false, opticalDepth, airmass);
    }

    /** Ozone extinction. See the user page for units and input ranges.
     * @param opticalDepth opticalDepth input
     * @param airmass airmass input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static float ozoneExtinctionMagnitude(float opticalDepth, float airmass) {
        return (float) Native.call("ozone_extinction_magnitude_f32", true, false, opticalDepth, airmass);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param curve input
     * @param wavelengthUm input
     * @param rV input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double dustExtinctionRatio(int curve, double wavelengthUm, double rV) {
        return (double) Native.call("dust_extinction_ratio", false, false, curve, wavelengthUm, rV);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param curve input
     * @param wavelengthUm input
     * @param rV input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double dustExtinctionCoefficient(int curve, double wavelengthUm, double rV) {
        return (double) Native.call("dust_extinction_coefficient", false, false, curve, wavelengthUm, rV);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param curve input
     * @param wavelengthUm input
     * @param rV input
     * @param colourExcess input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double dustExtinctionMagnitude(int curve, double wavelengthUm, double rV, double colourExcess) {
        return (double) Native.call("dust_extinction_magnitude", false, false, curve, wavelengthUm, rV, colourExcess);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param flux input
     * @param extinctionMagnitude input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double fluxCorrectedForExtinction(double flux, double extinctionMagnitude) {
        return (double) Native.call("flux_corrected_for_extinction", false, false, flux, extinctionMagnitude);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param observedRatio input
     * @param intrinsicRatio input
     * @param kNumerator input
     * @param kDenominator input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double colourExcessFromLineRatio(double observedRatio, double intrinsicRatio, double kNumerator, double kDenominator) {
        return (double) Native.call("colour_excess_from_line_ratio", false, false, observedRatio, intrinsicRatio, kNumerator, kDenominator);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param nebularColourExcess input
     * @param stellarToNebular input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double stellarColourExcess(double nebularColourExcess, double stellarToNebular) {
        return (double) Native.call("stellar_colour_excess", false, false, nebularColourExcess, stellarToNebular);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param set input
     * @param vacuumWavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airRefractivity(int set, double vacuumWavelength) {
        return (double) Native.call("air_refractivity", false, false, set, vacuumWavelength);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param set input
     * @param vacuumWavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double airWavelengthFromVacuum(int set, double vacuumWavelength) {
        return (double) Native.call("air_wavelength_from_vacuum", false, false, set, vacuumWavelength);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param set input
     * @param airWavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double vacuumWavelengthFromAir(int set, double airWavelength) {
        return (double) Native.call("vacuum_wavelength_from_air", false, false, set, airWavelength);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param convention input
     * @param redshift input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double velocityFromRedshift(int convention, double redshift) {
        return (double) Native.call("velocity_from_redshift", false, false, convention, redshift);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param convention input
     * @param velocityKmS input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double redshiftFromVelocity(int convention, double velocityKmS) {
        return (double) Native.call("redshift_from_velocity", false, false, convention, velocityKmS);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param convention input
     * @param wavelength input
     * @param restWavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double velocityFromWavelength(int convention, double wavelength, double restWavelength) {
        return (double) Native.call("velocity_from_wavelength", false, false, convention, wavelength, restWavelength);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param width input
     * @param wavelength input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double lineWidthKmS(double width, double wavelength) {
        return (double) Native.call("line_width_km_s", false, false, width, wavelength);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param observedWidth input
     * @param instrumentalWidth input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double lineWidthIntrinsic(double observedWidth, double instrumentalWidth) {
        return (double) Native.call("line_width_intrinsic", false, false, observedWidth, instrumentalWidth);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param redshift input
     * @param spectralIndex input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double kCorrectionPowerLaw(double redshift, double spectralIndex) {
        return (double) Native.call("k_correction_power_law", false, false, redshift, spectralIndex);
    }

    /** Dust and spectrum convention function. See the user page for units, selectors and input ranges.
     * @param fluxDensityJy input
     * @param wavelength input
     * @param luminosityDistancePc input
     * @return the calculated value
     * @throws AstroObsException if the C library rejects the input or has no result
     */
    public static double log10NuLNu(double fluxDensityJy, double wavelength, double luminosityDistancePc) {
        return (double) Native.call("log10_nu_l_nu", false, false, fluxDensityJy, wavelength, luminosityDistancePc);
    }

    // BEGIN GENERATED PROPAGATE (python3 -I tools/gen_java_propagate.py)
    /** Airmass plane parallel with measured inputs, independent.
     * @param zenith measured zenith
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult airmassPlaneParallel(Measured zenith) {
        return airmassPlaneParallelPropagate(new double[]{zenith.value()}, new double[]{zenith.stdDev()}, null);
    }

    /** Airmass plane parallel through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult airmassPlaneParallelPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("airmass_plane_parallel_propagate", "airmass_plane_parallel",
            java.util.List.of("zenith"), values, stdDevs, correlation);
    }

    /** Airmass spherical with measured inputs, independent.
     * @param zenith measured zenith
     * @param radiusRatio measured radius ratio
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult airmassSpherical(Measured zenith, Measured radiusRatio) {
        return airmassSphericalPropagate(new double[]{zenith.value(), radiusRatio.value()}, new double[]{zenith.stdDev(), radiusRatio.stdDev()}, null);
    }

    /** Airmass spherical through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult airmassSphericalPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("airmass_spherical_propagate", "airmass_spherical",
            java.util.List.of("zenith", "radius_ratio"), values, stdDevs, correlation);
    }

    /** Airmass exponential with measured inputs, independent.
     * @param zenith measured zenith
     * @param radiusRatio measured radius ratio
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult airmassExponential(Measured zenith, Measured radiusRatio) {
        return airmassExponentialPropagate(new double[]{zenith.value(), radiusRatio.value()}, new double[]{zenith.stdDev(), radiusRatio.stdDev()}, null);
    }

    /** Airmass exponential through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult airmassExponentialPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("airmass_exponential_propagate", "airmass_exponential",
            java.util.List.of("zenith", "radius_ratio"), values, stdDevs, correlation);
    }

    /** Observed magnitude with measured inputs, independent.
     * @param magnitude measured magnitude
     * @param coefficient measured coefficient
     * @param airmass measured airmass
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult observedMagnitude(Measured magnitude, Measured coefficient, Measured airmass) {
        return observedMagnitudePropagate(new double[]{magnitude.value(), coefficient.value(), airmass.value()}, new double[]{magnitude.stdDev(), coefficient.stdDev(), airmass.stdDev()}, null);
    }

    /** Observed magnitude through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult observedMagnitudePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("observed_magnitude_propagate", "observed_magnitude",
            java.util.List.of("magnitude", "coefficient", "airmass"), values, stdDevs, correlation);
    }

    /** Extra atmospheric magnitude with measured inputs, independent.
     * @param magnitude measured magnitude
     * @param coefficient measured coefficient
     * @param airmass measured airmass
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult extraAtmosphericMagnitude(Measured magnitude, Measured coefficient, Measured airmass) {
        return extraAtmosphericMagnitudePropagate(new double[]{magnitude.value(), coefficient.value(), airmass.value()}, new double[]{magnitude.stdDev(), coefficient.stdDev(), airmass.stdDev()}, null);
    }

    /** Extra atmospheric magnitude through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult extraAtmosphericMagnitudePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("extra_atmospheric_magnitude_propagate", "extra_atmospheric_magnitude",
            java.util.List.of("magnitude", "coefficient", "airmass"), values, stdDevs, correlation);
    }

    /** Transmission with measured inputs, independent.
     * @param opticalDepth measured optical depth
     * @param airmass measured airmass
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult transmission(Measured opticalDepth, Measured airmass) {
        return transmissionPropagate(new double[]{opticalDepth.value(), airmass.value()}, new double[]{opticalDepth.stdDev(), airmass.stdDev()}, null);
    }

    /** Transmission through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult transmissionPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("transmission_propagate", "transmission",
            java.util.List.of("optical_depth", "airmass"), values, stdDevs, correlation);
    }

    /** Extinction from optical depth with measured inputs, independent.
     * @param opticalDepth measured optical depth
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult extinctionFromOpticalDepth(Measured opticalDepth) {
        return extinctionFromOpticalDepthPropagate(new double[]{opticalDepth.value()}, new double[]{opticalDepth.stdDev()}, null);
    }

    /** Extinction from optical depth through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult extinctionFromOpticalDepthPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("extinction_from_optical_depth_propagate", "extinction_from_optical_depth",
            java.util.List.of("optical_depth"), values, stdDevs, correlation);
    }

    /** Optical depth from extinction with measured inputs, independent.
     * @param coefficient measured coefficient
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult opticalDepthFromExtinction(Measured coefficient) {
        return opticalDepthFromExtinctionPropagate(new double[]{coefficient.value()}, new double[]{coefficient.stdDev()}, null);
    }

    /** Optical depth from extinction through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult opticalDepthFromExtinctionPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("optical_depth_from_extinction_propagate", "optical_depth_from_extinction",
            java.util.List.of("coefficient"), values, stdDevs, correlation);
    }

    /** Optical depth power law with measured inputs, independent.
     * @param tauRef measured tau ref
     * @param wavelength measured wavelength
     * @param wavelengthRef measured wavelength ref
     * @param exponent measured exponent
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult opticalDepthPowerLaw(Measured tauRef, Measured wavelength, Measured wavelengthRef, Measured exponent) {
        return opticalDepthPowerLawPropagate(new double[]{tauRef.value(), wavelength.value(), wavelengthRef.value(), exponent.value()}, new double[]{tauRef.stdDev(), wavelength.stdDev(), wavelengthRef.stdDev(), exponent.stdDev()}, null);
    }

    /** Optical depth power law through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult opticalDepthPowerLawPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("optical_depth_power_law_propagate", "optical_depth_power_law",
            java.util.List.of("tau_ref", "wavelength", "wavelength_ref", "exponent"), values, stdDevs, correlation);
    }

    /** Angstrom exponent with measured inputs, independent.
     * @param tau1 measured tau 1
     * @param wavelength1 measured wavelength 1
     * @param tau2 measured tau 2
     * @param wavelength2 measured wavelength 2
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult angstromExponent(Measured tau1, Measured wavelength1, Measured tau2, Measured wavelength2) {
        return angstromExponentPropagate(new double[]{tau1.value(), wavelength1.value(), tau2.value(), wavelength2.value()}, new double[]{tau1.stdDev(), wavelength1.stdDev(), tau2.stdDev(), wavelength2.stdDev()}, null);
    }

    /** Angstrom exponent through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult angstromExponentPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("angstrom_exponent_propagate", "angstrom_exponent",
            java.util.List.of("tau_1", "wavelength_1", "tau_2", "wavelength_2"), values, stdDevs, correlation);
    }

    /** Rayleigh optical depth with measured inputs, independent.
     * @param tauRef measured tau ref
     * @param wavelength measured wavelength
     * @param wavelengthRef measured wavelength ref
     * @param pressure measured pressure
     * @param pressureRef measured pressure ref
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult rayleighOpticalDepth(Measured tauRef, Measured wavelength, Measured wavelengthRef, Measured pressure, Measured pressureRef) {
        return rayleighOpticalDepthPropagate(new double[]{tauRef.value(), wavelength.value(), wavelengthRef.value(), pressure.value(), pressureRef.value()}, new double[]{tauRef.stdDev(), wavelength.stdDev(), wavelengthRef.stdDev(), pressure.stdDev(), pressureRef.stdDev()}, null);
    }

    /** Rayleigh optical depth through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult rayleighOpticalDepthPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("rayleigh_optical_depth_propagate", "rayleigh_optical_depth",
            java.util.List.of("tau_ref", "wavelength", "wavelength_ref", "pressure", "pressure_ref"), values, stdDevs, correlation);
    }

    /** Ab magnitude with measured inputs, independent.
     * @param fluxDensity measured flux density
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult abMagnitude(Measured fluxDensity) {
        return abMagnitudePropagate(new double[]{fluxDensity.value()}, new double[]{fluxDensity.stdDev()}, null);
    }

    /** Ab magnitude through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult abMagnitudePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("ab_magnitude_propagate", "ab_magnitude",
            java.util.List.of("flux_density"), values, stdDevs, correlation);
    }

    /** Flux density from ab with measured inputs, independent.
     * @param magnitude measured magnitude
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fluxDensityFromAb(Measured magnitude) {
        return fluxDensityFromAbPropagate(new double[]{magnitude.value()}, new double[]{magnitude.stdDev()}, null);
    }

    /** Flux density from ab through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult fluxDensityFromAbPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("flux_density_from_ab_propagate", "flux_density_from_ab",
            java.util.List.of("magnitude"), values, stdDevs, correlation);
    }

    /** St magnitude with measured inputs, independent.
     * @param fluxDensity measured flux density
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult stMagnitude(Measured fluxDensity) {
        return stMagnitudePropagate(new double[]{fluxDensity.value()}, new double[]{fluxDensity.stdDev()}, null);
    }

    /** St magnitude through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult stMagnitudePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("st_magnitude_propagate", "st_magnitude",
            java.util.List.of("flux_density"), values, stdDevs, correlation);
    }

    /** Flux density from st with measured inputs, independent.
     * @param magnitude measured magnitude
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fluxDensityFromSt(Measured magnitude) {
        return fluxDensityFromStPropagate(new double[]{magnitude.value()}, new double[]{magnitude.stdDev()}, null);
    }

    /** Flux density from st through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult fluxDensityFromStPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("flux_density_from_st_propagate", "flux_density_from_st",
            java.util.List.of("magnitude"), values, stdDevs, correlation);
    }

    /** Flux nu from lambda with measured inputs, independent.
     * @param fluxDensity measured flux density
     * @param wavelength measured wavelength
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fluxNuFromLambda(Measured fluxDensity, Measured wavelength) {
        return fluxNuFromLambdaPropagate(new double[]{fluxDensity.value(), wavelength.value()}, new double[]{fluxDensity.stdDev(), wavelength.stdDev()}, null);
    }

    /** Flux nu from lambda through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult fluxNuFromLambdaPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("flux_nu_from_lambda_propagate", "flux_nu_from_lambda",
            java.util.List.of("flux_density", "wavelength"), values, stdDevs, correlation);
    }

    /** Flux lambda from nu with measured inputs, independent.
     * @param fluxDensity measured flux density
     * @param wavelength measured wavelength
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fluxLambdaFromNu(Measured fluxDensity, Measured wavelength) {
        return fluxLambdaFromNuPropagate(new double[]{fluxDensity.value(), wavelength.value()}, new double[]{fluxDensity.stdDev(), wavelength.stdDev()}, null);
    }

    /** Flux lambda from nu through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult fluxLambdaFromNuPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("flux_lambda_from_nu_propagate", "flux_lambda_from_nu",
            java.util.List.of("flux_density", "wavelength"), values, stdDevs, correlation);
    }

    /** Zenith distance with measured inputs, independent.
     * @param hourAngle measured hour angle
     * @param declination measured declination
     * @param latitude measured latitude
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult zenithDistance(Measured hourAngle, Measured declination, Measured latitude) {
        return zenithDistancePropagate(new double[]{hourAngle.value(), declination.value(), latitude.value()}, new double[]{hourAngle.stdDev(), declination.stdDev(), latitude.stdDev()}, null);
    }

    /** Zenith distance through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult zenithDistancePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("zenith_distance_propagate", "zenith_distance",
            java.util.List.of("hour_angle", "declination", "latitude"), values, stdDevs, correlation);
    }

    /** Parallactic angle with measured inputs, independent.
     * @param hourAngle measured hour angle
     * @param declination measured declination
     * @param latitude measured latitude
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult parallacticAngle(Measured hourAngle, Measured declination, Measured latitude) {
        return parallacticAnglePropagate(new double[]{hourAngle.value(), declination.value(), latitude.value()}, new double[]{hourAngle.stdDev(), declination.stdDev(), latitude.stdDev()}, null);
    }

    /** Parallactic angle through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult parallacticAnglePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("parallactic_angle_propagate", "parallactic_angle",
            java.util.List.of("hour_angle", "declination", "latitude"), values, stdDevs, correlation);
    }

    /** Hour angle at zenith distance with measured inputs, independent.
     * @param zenith measured zenith
     * @param declination measured declination
     * @param latitude measured latitude
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult hourAngleAtZenithDistance(Measured zenith, Measured declination, Measured latitude) {
        return hourAngleAtZenithDistancePropagate(new double[]{zenith.value(), declination.value(), latitude.value()}, new double[]{zenith.stdDev(), declination.stdDev(), latitude.stdDev()}, null);
    }

    /** Hour angle at zenith distance through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult hourAngleAtZenithDistancePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("hour_angle_at_zenith_distance_propagate", "hour_angle_at_zenith_distance",
            java.util.List.of("zenith", "declination", "latitude"), values, stdDevs, correlation);
    }

    /** Zenith distance rate with measured inputs, independent.
     * @param hourAngle measured hour angle
     * @param declination measured declination
     * @param latitude measured latitude
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult zenithDistanceRate(Measured hourAngle, Measured declination, Measured latitude) {
        return zenithDistanceRatePropagate(new double[]{hourAngle.value(), declination.value(), latitude.value()}, new double[]{hourAngle.stdDev(), declination.stdDev(), latitude.stdDev()}, null);
    }

    /** Zenith distance rate through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult zenithDistanceRatePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("zenith_distance_rate_propagate", "zenith_distance_rate",
            java.util.List.of("hour_angle", "declination", "latitude"), values, stdDevs, correlation);
    }

    /** Parallactic angle rate with measured inputs, independent.
     * @param hourAngle measured hour angle
     * @param declination measured declination
     * @param latitude measured latitude
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult parallacticAngleRate(Measured hourAngle, Measured declination, Measured latitude) {
        return parallacticAngleRatePropagate(new double[]{hourAngle.value(), declination.value(), latitude.value()}, new double[]{hourAngle.stdDev(), declination.stdDev(), latitude.stdDev()}, null);
    }

    /** Parallactic angle rate through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult parallacticAngleRatePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("parallactic_angle_rate_propagate", "parallactic_angle_rate",
            java.util.List.of("hour_angle", "declination", "latitude"), values, stdDevs, correlation);
    }

    /** Magnitude from flux ratio with measured inputs, independent.
     * @param ratio measured ratio
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult magnitudeFromFluxRatio(Measured ratio) {
        return magnitudeFromFluxRatioPropagate(new double[]{ratio.value()}, new double[]{ratio.stdDev()}, null);
    }

    /** Magnitude from flux ratio through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult magnitudeFromFluxRatioPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("magnitude_from_flux_ratio_propagate", "magnitude_from_flux_ratio",
            java.util.List.of("ratio"), values, stdDevs, correlation);
    }

    /** Flux ratio from magnitude with measured inputs, independent.
     * @param magnitudeDifference measured magnitude difference
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult fluxRatioFromMagnitude(Measured magnitudeDifference) {
        return fluxRatioFromMagnitudePropagate(new double[]{magnitudeDifference.value()}, new double[]{magnitudeDifference.stdDev()}, null);
    }

    /** Flux ratio from magnitude through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult fluxRatioFromMagnitudePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("flux_ratio_from_magnitude_propagate", "flux_ratio_from_magnitude",
            java.util.List.of("magnitude_difference"), values, stdDevs, correlation);
    }

    /** Magnitude sum with measured inputs, independent.
     * @param magnitude1 measured magnitude 1
     * @param magnitude2 measured magnitude 2
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult magnitudeSum(Measured magnitude1, Measured magnitude2) {
        return magnitudeSumPropagate(new double[]{magnitude1.value(), magnitude2.value()}, new double[]{magnitude1.stdDev(), magnitude2.stdDev()}, null);
    }

    /** Magnitude sum through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult magnitudeSumPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("magnitude_sum_propagate", "magnitude_sum",
            java.util.List.of("magnitude_1", "magnitude_2"), values, stdDevs, correlation);
    }

    /** Distance modulus with measured inputs, independent.
     * @param distancePc measured distance pc
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult distanceModulus(Measured distancePc) {
        return distanceModulusPropagate(new double[]{distancePc.value()}, new double[]{distancePc.stdDev()}, null);
    }

    /** Distance modulus through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult distanceModulusPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("distance_modulus_propagate", "distance_modulus",
            java.util.List.of("distance_pc"), values, stdDevs, correlation);
    }

    /** Distance from modulus with measured inputs, independent.
     * @param modulus measured modulus
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult distanceFromModulus(Measured modulus) {
        return distanceFromModulusPropagate(new double[]{modulus.value()}, new double[]{modulus.stdDev()}, null);
    }

    /** Distance from modulus through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult distanceFromModulusPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("distance_from_modulus_propagate", "distance_from_modulus",
            java.util.List.of("modulus"), values, stdDevs, correlation);
    }

    /** Absolute magnitude with measured inputs, independent.
     * @param magnitude measured magnitude
     * @param distancePc measured distance pc
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult absoluteMagnitude(Measured magnitude, Measured distancePc) {
        return absoluteMagnitudePropagate(new double[]{magnitude.value(), distancePc.value()}, new double[]{magnitude.stdDev(), distancePc.stdDev()}, null);
    }

    /** Absolute magnitude through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult absoluteMagnitudePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("absolute_magnitude_propagate", "absolute_magnitude",
            java.util.List.of("magnitude", "distance_pc"), values, stdDevs, correlation);
    }

    /** Magnitude per pixel with measured inputs, independent.
     * @param surfaceBrightness measured surface brightness
     * @param pixelArea measured pixel area
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult magnitudePerPixel(Measured surfaceBrightness, Measured pixelArea) {
        return magnitudePerPixelPropagate(new double[]{surfaceBrightness.value(), pixelArea.value()}, new double[]{surfaceBrightness.stdDev(), pixelArea.stdDev()}, null);
    }

    /** Magnitude per pixel through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult magnitudePerPixelPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("magnitude_per_pixel_propagate", "magnitude_per_pixel",
            java.util.List.of("surface_brightness", "pixel_area"), values, stdDevs, correlation);
    }

    /** Count rate with measured inputs, independent.
     * @param magnitude measured magnitude
     * @param zeroPoint measured zero point
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult countRate(Measured magnitude, Measured zeroPoint) {
        return countRatePropagate(new double[]{magnitude.value(), zeroPoint.value()}, new double[]{magnitude.stdDev(), zeroPoint.stdDev()}, null);
    }

    /** Count rate through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult countRatePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("count_rate_propagate", "count_rate",
            java.util.List.of("magnitude", "zero_point"), values, stdDevs, correlation);
    }

    /** Surface brightness with measured inputs, independent.
     * @param magnitude measured magnitude
     * @param pixelArea measured pixel area
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult surfaceBrightness(Measured magnitude, Measured pixelArea) {
        return surfaceBrightnessPropagate(new double[]{magnitude.value(), pixelArea.value()}, new double[]{magnitude.stdDev(), pixelArea.stdDev()}, null);
    }

    /** Surface brightness through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult surfaceBrightnessPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("surface_brightness_propagate", "surface_brightness",
            java.util.List.of("magnitude", "pixel_area"), values, stdDevs, correlation);
    }

    /** Apparent magnitude with measured inputs, independent.
     * @param absolute measured absolute
     * @param distancePc measured distance pc
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult apparentMagnitude(Measured absolute, Measured distancePc) {
        return apparentMagnitudePropagate(new double[]{absolute.value(), distancePc.value()}, new double[]{absolute.stdDev(), distancePc.stdDev()}, null);
    }

    /** Apparent magnitude through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult apparentMagnitudePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("apparent_magnitude_propagate", "apparent_magnitude",
            java.util.List.of("absolute", "distance_pc"), values, stdDevs, correlation);
    }

    /** Magnitude error from snr with measured inputs, independent.
     * @param snr measured snr
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult magnitudeErrorFromSnr(Measured snr) {
        return magnitudeErrorFromSnrPropagate(new double[]{snr.value()}, new double[]{snr.stdDev()}, null);
    }

    /** Magnitude error from snr through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult magnitudeErrorFromSnrPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("magnitude_error_from_snr_propagate", "magnitude_error_from_snr",
            java.util.List.of("snr"), values, stdDevs, correlation);
    }

    /** Ozone column from dobson with measured inputs, independent.
     * @param dobson measured dobson
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult ozoneColumnFromDobson(Measured dobson) {
        return ozoneColumnFromDobsonPropagate(new double[]{dobson.value()}, new double[]{dobson.stdDev()}, null);
    }

    /** Ozone column from dobson through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult ozoneColumnFromDobsonPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("ozone_column_from_dobson_propagate", "ozone_column_from_dobson",
            java.util.List.of("dobson"), values, stdDevs, correlation);
    }

    /** Ozone optical depth with measured inputs, independent.
     * @param crossSection measured cross section
     * @param dobson measured dobson
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult ozoneOpticalDepth(Measured crossSection, Measured dobson) {
        return ozoneOpticalDepthPropagate(new double[]{crossSection.value(), dobson.value()}, new double[]{crossSection.stdDev(), dobson.stdDev()}, null);
    }

    /** Ozone optical depth through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult ozoneOpticalDepthPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("ozone_optical_depth_propagate", "ozone_optical_depth",
            java.util.List.of("cross_section", "dobson"), values, stdDevs, correlation);
    }

    /** Ozone extinction magnitude with measured inputs, independent.
     * @param opticalDepth measured optical depth
     * @param airmass measured airmass
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult ozoneExtinctionMagnitude(Measured opticalDepth, Measured airmass) {
        return ozoneExtinctionMagnitudePropagate(new double[]{opticalDepth.value(), airmass.value()}, new double[]{opticalDepth.stdDev(), airmass.stdDev()}, null);
    }

    /** Ozone extinction magnitude through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult ozoneExtinctionMagnitudePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("ozone_extinction_magnitude_propagate", "ozone_extinction_magnitude",
            java.util.List.of("optical_depth", "airmass"), values, stdDevs, correlation);
    }

    /** Plate scale with measured inputs, independent.
     * @param focalLength measured focal length
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult plateScale(Measured focalLength) {
        return plateScalePropagate(new double[]{focalLength.value()}, new double[]{focalLength.stdDev()}, null);
    }

    /** Plate scale through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult plateScalePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("plate_scale_propagate", "plate_scale",
            java.util.List.of("focal_length"), values, stdDevs, correlation);
    }

    /** Angular size with measured inputs, independent.
     * @param size measured size
     * @param focalLength measured focal length
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult angularSize(Measured size, Measured focalLength) {
        return angularSizePropagate(new double[]{size.value(), focalLength.value()}, new double[]{size.stdDev(), focalLength.stdDev()}, null);
    }

    /** Angular size through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult angularSizePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("angular_size_propagate", "angular_size",
            java.util.List.of("size", "focal_length"), values, stdDevs, correlation);
    }

    /** Size from angle with measured inputs, independent.
     * @param angle measured angle
     * @param focalLength measured focal length
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult sizeFromAngle(Measured angle, Measured focalLength) {
        return sizeFromAnglePropagate(new double[]{angle.value(), focalLength.value()}, new double[]{angle.stdDev(), focalLength.stdDev()}, null);
    }

    /** Size from angle through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult sizeFromAnglePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("size_from_angle_propagate", "size_from_angle",
            java.util.List.of("angle", "focal_length"), values, stdDevs, correlation);
    }

    /** Focal plane angle with measured inputs, independent.
     * @param offset measured offset
     * @param focalLength measured focal length
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult focalPlaneAngle(Measured offset, Measured focalLength) {
        return focalPlaneAnglePropagate(new double[]{offset.value(), focalLength.value()}, new double[]{offset.stdDev(), focalLength.stdDev()}, null);
    }

    /** Focal plane angle through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult focalPlaneAnglePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("focal_plane_angle_propagate", "focal_plane_angle",
            java.util.List.of("offset", "focal_length"), values, stdDevs, correlation);
    }

    /** Focal plane offset with measured inputs, independent.
     * @param angle measured angle
     * @param focalLength measured focal length
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult focalPlaneOffset(Measured angle, Measured focalLength) {
        return focalPlaneOffsetPropagate(new double[]{angle.value(), focalLength.value()}, new double[]{angle.stdDev(), focalLength.stdDev()}, null);
    }

    /** Focal plane offset through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult focalPlaneOffsetPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("focal_plane_offset_propagate", "focal_plane_offset",
            java.util.List.of("angle", "focal_length"), values, stdDevs, correlation);
    }

    /** Diffraction limit with measured inputs, independent.
     * @param wavelength measured wavelength
     * @param aperture measured aperture
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult diffractionLimit(Measured wavelength, Measured aperture) {
        return diffractionLimitPropagate(new double[]{wavelength.value(), aperture.value()}, new double[]{wavelength.stdDev(), aperture.stdDev()}, null);
    }

    /** Diffraction limit through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult diffractionLimitPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("diffraction_limit_propagate", "diffraction_limit",
            java.util.List.of("wavelength", "aperture"), values, stdDevs, correlation);
    }

    /** Refraction from apparent with measured inputs, independent.
     * @param apparentZenith measured apparent zenith
     * @param index measured index
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult refractionFromApparent(Measured apparentZenith, Measured index) {
        return refractionFromApparentPropagate(new double[]{apparentZenith.value(), index.value()}, new double[]{apparentZenith.stdDev(), index.stdDev()}, null);
    }

    /** Refraction from apparent through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult refractionFromApparentPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("refraction_from_apparent_propagate", "refraction_from_apparent",
            java.util.List.of("apparent_zenith", "index"), values, stdDevs, correlation);
    }

    /** Refraction from true with measured inputs, independent.
     * @param trueZenith measured true zenith
     * @param index measured index
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult refractionFromTrue(Measured trueZenith, Measured index) {
        return refractionFromTruePropagate(new double[]{trueZenith.value(), index.value()}, new double[]{trueZenith.stdDev(), index.stdDev()}, null);
    }

    /** Refraction from true through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult refractionFromTruePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("refraction_from_true_propagate", "refraction_from_true",
            java.util.List.of("true_zenith", "index"), values, stdDevs, correlation);
    }

    /** Differential refraction with measured inputs, independent.
     * @param trueZenith measured true zenith
     * @param index1 measured index 1
     * @param index2 measured index 2
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult differentialRefraction(Measured trueZenith, Measured index1, Measured index2) {
        return differentialRefractionPropagate(new double[]{trueZenith.value(), index1.value(), index2.value()}, new double[]{trueZenith.stdDev(), index1.stdDev(), index2.stdDev()}, null);
    }

    /** Differential refraction through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult differentialRefractionPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("differential_refraction_propagate", "differential_refraction",
            java.util.List.of("true_zenith", "index_1", "index_2"), values, stdDevs, correlation);
    }

    /** Refraction tan series with measured inputs, independent.
     * @param apparentZenith measured apparent zenith
     * @param a measured a
     * @param b measured b
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult refractionTanSeries(Measured apparentZenith, Measured a, Measured b) {
        return refractionTanSeriesPropagate(new double[]{apparentZenith.value(), a.value(), b.value()}, new double[]{apparentZenith.stdDev(), a.stdDev(), b.stdDev()}, null);
    }

    /** Refraction tan series through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult refractionTanSeriesPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("refraction_tan_series_propagate", "refraction_tan_series",
            java.util.List.of("apparent_zenith", "a", "b"), values, stdDevs, correlation);
    }

    /** Refraction shell from apparent with measured inputs, independent.
     * @param apparentZenith measured apparent zenith
     * @param index measured index
     * @param radiusRatio measured radius ratio
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult refractionShellFromApparent(Measured apparentZenith, Measured index, Measured radiusRatio) {
        return refractionShellFromApparentPropagate(new double[]{apparentZenith.value(), index.value(), radiusRatio.value()}, new double[]{apparentZenith.stdDev(), index.stdDev(), radiusRatio.stdDev()}, null);
    }

    /** Refraction shell from apparent through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult refractionShellFromApparentPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("refraction_shell_from_apparent_propagate", "refraction_shell_from_apparent",
            java.util.List.of("apparent_zenith", "index", "radius_ratio"), values, stdDevs, correlation);
    }

    /** Refraction shell from true with measured inputs, independent.
     * @param trueZenith measured true zenith
     * @param index measured index
     * @param radiusRatio measured radius ratio
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult refractionShellFromTrue(Measured trueZenith, Measured index, Measured radiusRatio) {
        return refractionShellFromTruePropagate(new double[]{trueZenith.value(), index.value(), radiusRatio.value()}, new double[]{trueZenith.stdDev(), index.stdDev(), radiusRatio.stdDev()}, null);
    }

    /** Refraction shell from true through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult refractionShellFromTruePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("refraction_shell_from_true_propagate", "refraction_shell_from_true",
            java.util.List.of("true_zenith", "index", "radius_ratio"), values, stdDevs, correlation);
    }

    /** Dawes limit with measured inputs, independent.
     * @param aperture measured aperture
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult dawesLimit(Measured aperture) {
        return dawesLimitPropagate(new double[]{aperture.value()}, new double[]{aperture.stdDev()}, null);
    }

    /** Dawes limit through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult dawesLimitPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("dawes_limit_propagate", "dawes_limit",
            java.util.List.of("aperture"), values, stdDevs, correlation);
    }

    /** Seeing fwhm fried with measured inputs, independent.
     * @param wavelength measured wavelength
     * @param r0 measured r0
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult seeingFwhmFried(Measured wavelength, Measured r0) {
        return seeingFwhmFriedPropagate(new double[]{wavelength.value(), r0.value()}, new double[]{wavelength.stdDev(), r0.stdDev()}, null);
    }

    /** Seeing fwhm fried through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult seeingFwhmFriedPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("seeing_fwhm_fried_propagate", "seeing_fwhm_fried",
            java.util.List.of("wavelength", "r0"), values, stdDevs, correlation);
    }

    /** Seeing fwhm power with measured inputs, independent.
     * @param fwhmRef measured fwhm ref
     * @param wavelength measured wavelength
     * @param referenceWavelength measured reference wavelength
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult seeingFwhmPower(Measured fwhmRef, Measured wavelength, Measured referenceWavelength) {
        return seeingFwhmPowerPropagate(new double[]{fwhmRef.value(), wavelength.value(), referenceWavelength.value()}, new double[]{fwhmRef.stdDev(), wavelength.stdDev(), referenceWavelength.stdDev()}, null);
    }

    /** Seeing fwhm power through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult seeingFwhmPowerPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("seeing_fwhm_power_propagate", "seeing_fwhm_power",
            java.util.List.of("fwhm_ref", "wavelength", "reference_wavelength"), values, stdDevs, correlation);
    }

    /** Signal to noise with measured inputs, independent.
     * @param sourceRate measured source rate
     * @param skyRate measured sky rate
     * @param darkRate measured dark rate
     * @param readNoise measured read noise
     * @param pixels measured pixels
     * @param exposure measured exposure
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult signalToNoise(Measured sourceRate, Measured skyRate, Measured darkRate, Measured readNoise, Measured pixels, Measured exposure) {
        return signalToNoisePropagate(new double[]{sourceRate.value(), skyRate.value(), darkRate.value(), readNoise.value(), pixels.value(), exposure.value()}, new double[]{sourceRate.stdDev(), skyRate.stdDev(), darkRate.stdDev(), readNoise.stdDev(), pixels.stdDev(), exposure.stdDev()}, null);
    }

    /** Signal to noise through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult signalToNoisePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("signal_to_noise_propagate", "signal_to_noise",
            java.util.List.of("source_rate", "sky_rate", "dark_rate", "read_noise", "pixels", "exposure"), values, stdDevs, correlation);
    }

    /** Exposure time with measured inputs, independent.
     * @param snr measured snr
     * @param sourceRate measured source rate
     * @param skyRate measured sky rate
     * @param darkRate measured dark rate
     * @param readNoise measured read noise
     * @param pixels measured pixels
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult exposureTime(Measured snr, Measured sourceRate, Measured skyRate, Measured darkRate, Measured readNoise, Measured pixels) {
        return exposureTimePropagate(new double[]{snr.value(), sourceRate.value(), skyRate.value(), darkRate.value(), readNoise.value(), pixels.value()}, new double[]{snr.stdDev(), sourceRate.stdDev(), skyRate.stdDev(), darkRate.stdDev(), readNoise.stdDev(), pixels.stdDev()}, null);
    }

    /** Exposure time through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult exposureTimePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("exposure_time_propagate", "exposure_time",
            java.util.List.of("snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "pixels"), values, stdDevs, correlation);
    }

    /** Limiting source rate with measured inputs, independent.
     * @param snr measured snr
     * @param exposure measured exposure
     * @param skyRate measured sky rate
     * @param darkRate measured dark rate
     * @param readNoise measured read noise
     * @param pixels measured pixels
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult limitingSourceRate(Measured snr, Measured exposure, Measured skyRate, Measured darkRate, Measured readNoise, Measured pixels) {
        return limitingSourceRatePropagate(new double[]{snr.value(), exposure.value(), skyRate.value(), darkRate.value(), readNoise.value(), pixels.value()}, new double[]{snr.stdDev(), exposure.stdDev(), skyRate.stdDev(), darkRate.stdDev(), readNoise.stdDev(), pixels.stdDev()}, null);
    }

    /** Limiting source rate through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult limitingSourceRatePropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("limiting_source_rate_propagate", "limiting_source_rate",
            java.util.List.of("snr", "exposure", "sky_rate", "dark_rate", "read_noise", "pixels"), values, stdDevs, correlation);
    }

    /** Signal to noise ccd with measured inputs, independent.
     * @param sourceRate measured source rate
     * @param skyRate measured sky rate
     * @param darkRate measured dark rate
     * @param readNoise measured read noise
     * @param digitizationNoise measured digitization noise
     * @param pixels measured pixels
     * @param skyPixels measured sky pixels
     * @param exposure measured exposure
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult signalToNoiseCcd(Measured sourceRate, Measured skyRate, Measured darkRate, Measured readNoise, Measured digitizationNoise, Measured pixels, Measured skyPixels, Measured exposure) {
        return signalToNoiseCcdPropagate(new double[]{sourceRate.value(), skyRate.value(), darkRate.value(), readNoise.value(), digitizationNoise.value(), pixels.value(), skyPixels.value(), exposure.value()}, new double[]{sourceRate.stdDev(), skyRate.stdDev(), darkRate.stdDev(), readNoise.stdDev(), digitizationNoise.stdDev(), pixels.stdDev(), skyPixels.stdDev(), exposure.stdDev()}, null);
    }

    /** Signal to noise ccd through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult signalToNoiseCcdPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("signal_to_noise_ccd_propagate", "signal_to_noise_ccd",
            java.util.List.of("source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels", "exposure"), values, stdDevs, correlation);
    }

    /** Exposure time ccd with measured inputs, independent.
     * @param snr measured snr
     * @param sourceRate measured source rate
     * @param skyRate measured sky rate
     * @param darkRate measured dark rate
     * @param readNoise measured read noise
     * @param digitizationNoise measured digitization noise
     * @param pixels measured pixels
     * @param skyPixels measured sky pixels
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult exposureTimeCcd(Measured snr, Measured sourceRate, Measured skyRate, Measured darkRate, Measured readNoise, Measured digitizationNoise, Measured pixels, Measured skyPixels) {
        return exposureTimeCcdPropagate(new double[]{snr.value(), sourceRate.value(), skyRate.value(), darkRate.value(), readNoise.value(), digitizationNoise.value(), pixels.value(), skyPixels.value()}, new double[]{snr.stdDev(), sourceRate.stdDev(), skyRate.stdDev(), darkRate.stdDev(), readNoise.stdDev(), digitizationNoise.stdDev(), pixels.stdDev(), skyPixels.stdDev()}, null);
    }

    /** Exposure time ccd through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult exposureTimeCcdPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("exposure_time_ccd_propagate", "exposure_time_ccd",
            java.util.List.of("snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels"), values, stdDevs, correlation);
    }

    /** Limiting source rate ccd with measured inputs, independent.
     * @param snr measured snr
     * @param exposure measured exposure
     * @param skyRate measured sky rate
     * @param darkRate measured dark rate
     * @param readNoise measured read noise
     * @param digitizationNoise measured digitization noise
     * @param pixels measured pixels
     * @param skyPixels measured sky pixels
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable
     */
    public static MeasuredResult limitingSourceRateCcd(Measured snr, Measured exposure, Measured skyRate, Measured darkRate, Measured readNoise, Measured digitizationNoise, Measured pixels, Measured skyPixels) {
        return limitingSourceRateCcdPropagate(new double[]{snr.value(), exposure.value(), skyRate.value(), darkRate.value(), readNoise.value(), digitizationNoise.value(), pixels.value(), skyPixels.value()}, new double[]{snr.stdDev(), exposure.stdDev(), skyRate.stdDev(), darkRate.stdDev(), readNoise.stdDev(), digitizationNoise.stdDev(), pixels.stdDev(), skyPixels.stdDev()}, null);
    }

    /** Limiting source rate ccd through the C propagation call.
     * @param values input values in the plain argument order
     * @param stdDevs input standard deviations in the same order
     * @param correlation row-major correlation matrix as rows, or null for independent inputs
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable
     */
    public static MeasuredResult limitingSourceRateCcdPropagate(
            double[] values, double[] stdDevs, double[][] correlation) {
        return Native.callPropagate("limiting_source_rate_ccd_propagate", "limiting_source_rate_ccd",
            java.util.List.of("snr", "exposure", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels"), values, stdDevs, correlation);
    }
    // END GENERATED PROPAGATE

    // Settings argument: the _with form of the C library. The selector (curve, air set, convention) comes from the settings.
    /** The ab_magnitude function with the settings of the library.
     * @param settings the settings
     * @param fluxDensity input of the C function
     * @return the result */
    public static double abMagnitude(double fluxDensity, Settings settings) {
        return Native.callWith("ab_magnitude_with", settings, fluxDensity);
    }
    /** The flux_density_from_ab function with the settings of the library.
     * @param settings the settings
     * @param magnitude input of the C function
     * @return the result */
    public static double fluxDensityFromAb(double magnitude, Settings settings) {
        return Native.callWith("flux_density_from_ab_with", settings, magnitude);
    }
    /** The st_magnitude function with the settings of the library.
     * @param settings the settings
     * @param fluxDensity input of the C function
     * @return the result */
    public static double stMagnitude(double fluxDensity, Settings settings) {
        return Native.callWith("st_magnitude_with", settings, fluxDensity);
    }
    /** The flux_density_from_st function with the settings of the library.
     * @param settings the settings
     * @param magnitude input of the C function
     * @return the result */
    public static double fluxDensityFromSt(double magnitude, Settings settings) {
        return Native.callWith("flux_density_from_st_with", settings, magnitude);
    }
    /** The air_refractivity function with the settings of the library.
     * @param settings the settings
     * @param vacuumWavelength input of the C function
     * @return the result */
    public static double airRefractivity(double vacuumWavelength, Settings settings) {
        return Native.callWith("air_refractivity_with", settings, vacuumWavelength);
    }
    /** The air_wavelength_from_vacuum function with the settings of the library.
     * @param settings the settings
     * @param vacuumWavelength input of the C function
     * @return the result */
    public static double airWavelengthFromVacuum(double vacuumWavelength, Settings settings) {
        return Native.callWith("air_wavelength_from_vacuum_with", settings, vacuumWavelength);
    }
    /** The vacuum_wavelength_from_air function with the settings of the library.
     * @param settings the settings
     * @param airWavelength input of the C function
     * @return the result */
    public static double vacuumWavelengthFromAir(double airWavelength, Settings settings) {
        return Native.callWith("vacuum_wavelength_from_air_with", settings, airWavelength);
    }
    /** The velocity_from_redshift function with the settings of the library.
     * @param settings the settings
     * @param redshift input of the C function
     * @return the result */
    public static double velocityFromRedshift(double redshift, Settings settings) {
        return Native.callWith("velocity_from_redshift_with", settings, redshift);
    }
    /** The redshift_from_velocity function with the settings of the library.
     * @param settings the settings
     * @param velocityKmS input of the C function
     * @return the result */
    public static double redshiftFromVelocity(double velocityKmS, Settings settings) {
        return Native.callWith("redshift_from_velocity_with", settings, velocityKmS);
    }
    /** The velocity_from_wavelength function with the settings of the library.
     * @param settings the settings
     * @param wavelength input of the C function
     * @param restWavelength input of the C function
     * @return the result */
    public static double velocityFromWavelength(double wavelength, double restWavelength, Settings settings) {
        return Native.callWith("velocity_from_wavelength_with", settings, wavelength, restWavelength);
    }
    /** The dust_extinction_ratio function with the settings of the library.
     * @param settings the settings
     * @param wavelengthUm input of the C function
     * @return the result */
    public static double dustExtinctionRatio(double wavelengthUm, Settings settings) {
        return Native.callWith("dust_extinction_ratio_with", settings, wavelengthUm);
    }
    /** The dust_extinction_coefficient function with the settings of the library.
     * @param settings the settings
     * @param wavelengthUm input of the C function
     * @return the result */
    public static double dustExtinctionCoefficient(double wavelengthUm, Settings settings) {
        return Native.callWith("dust_extinction_coefficient_with", settings, wavelengthUm);
    }
    /** The dust_extinction_magnitude function with the settings of the library.
     * @param settings the settings
     * @param wavelengthUm input of the C function
     * @param colourExcess input of the C function
     * @return the result */
    public static double dustExtinctionMagnitude(double wavelengthUm, double colourExcess, Settings settings) {
        return Native.callWith("dust_extinction_magnitude_with", settings, wavelengthUm, colourExcess);
    }
    /** Dust extinction magnitude with the settings and a measured colour excess.
     * @param wavelengthUm wavelength, exact
     * @param colourExcess measured colour excess
     * @param settings the settings
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable */
    public static MeasuredResult dustExtinctionMagnitude(double wavelengthUm, Measured colourExcess, Settings settings) {
        return dustExtinctionMagnitudePropagate(wavelengthUm, new double[]{colourExcess.value()},
            new double[]{colourExcess.stdDev()}, null, settings);
    }

    /** Dust extinction magnitude with the settings through the C propagation call.
     * @param wavelengthUm wavelength, exact
     * @param values colour excess value
     * @param stdDevs colour excess standard deviation
     * @param correlation correlation matrix as rows, or null
     * @param settings the settings
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable */
    public static MeasuredResult dustExtinctionMagnitudePropagate(double wavelengthUm, double[] values,
            double[] stdDevs, double[][] correlation, Settings settings) {
        java.util.Objects.requireNonNull(settings, "settings");
        return Native.callPropagateWith("dust_extinction_magnitude_with_propagate", "dust_extinction_magnitude",
            java.util.List.of("colour_excess"), settings, new double[]{wavelengthUm}, values, stdDevs, correlation);
    }

    /** Stellar colour excess with the settings and a measured nebular colour excess.
     * @param nebularColourExcess measured nebular colour excess
     * @param settings the settings
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if the C library rejects an input or the output is unavailable */
    public static MeasuredResult stellarColourExcess(Measured nebularColourExcess, Settings settings) {
        return stellarColourExcessPropagate(new double[]{nebularColourExcess.value()},
            new double[]{nebularColourExcess.stdDev()}, null, settings);
    }

    /** Stellar colour excess with the settings through the C propagation call.
     * @param values nebular colour excess value
     * @param stdDevs nebular colour excess standard deviation
     * @param correlation correlation matrix as rows, or null
     * @param settings the settings
     * @return value, uncertainty, gradient and warnings
     * @throws AstroObsException if an array size is wrong, the C library rejects an input
     *     or the output is unavailable */
    public static MeasuredResult stellarColourExcessPropagate(double[] values, double[] stdDevs,
            double[][] correlation, Settings settings) {
        java.util.Objects.requireNonNull(settings, "settings");
        return Native.callPropagateWith("stellar_colour_excess_with_propagate", "stellar_colour_excess",
            java.util.List.of("nebular_colour_excess"), settings, new double[0], values, stdDevs, correlation);
    }

    /** The stellar_colour_excess function with the settings of the library.
     * @param settings the settings
     * @param nebularColourExcess input of the C function
     * @return the result */
    public static double stellarColourExcess(double nebularColourExcess, Settings settings) {
        return Native.callWith("stellar_colour_excess_with", settings, nebularColourExcess);
    }
    /** The rayleigh_optical_depth function with the settings of the library.
     * @param settings the settings
     * @param tauRef input of the C function
     * @param wavelength input of the C function
     * @param wavelengthRef input of the C function
     * @param pressure input of the C function
     * @param pressureRef input of the C function
     * @return the result */
    public static double rayleighOpticalDepth(double tauRef, double wavelength, double wavelengthRef, double pressure, double pressureRef, Settings settings) {
        return Native.callWith("rayleigh_optical_depth_with", settings, tauRef, wavelength, wavelengthRef, pressure, pressureRef);
    }
    /** The dawes_limit function with the settings of the library.
     * @param settings the settings
     * @param aperture input of the C function
     * @return the result */
    public static double dawesLimit(double aperture, Settings settings) {
        return Native.callWith("dawes_limit_with", settings, aperture);
    }
    /** The seeing_fwhm_fried function with the settings of the library.
     * @param settings the settings
     * @param wavelength input of the C function
     * @param r0 input of the C function
     * @return the result */
    public static double seeingFwhmFried(double wavelength, double r0, Settings settings) {
        return Native.callWith("seeing_fwhm_fried_with", settings, wavelength, r0);
    }
    /** The seeing_fwhm_power function with the settings of the library.
     * @param settings the settings
     * @param fwhmRef input of the C function
     * @param wavelength input of the C function
     * @param referenceWavelength input of the C function
     * @return the result */
    public static double seeingFwhmPower(double fwhmRef, double wavelength, double referenceWavelength, Settings settings) {
        return Native.callWith("seeing_fwhm_power_with", settings, fwhmRef, wavelength, referenceWavelength);
    }
}
