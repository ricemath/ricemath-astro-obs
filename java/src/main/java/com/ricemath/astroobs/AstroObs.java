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

    /** Airmass plane parallel with a measured input.
     * @param zenith measured zenith
     * @return the result with its uncertainty and warnings
     * @throws AstroObsException if the C library rejects the input
     */
    public static MeasuredResult airmassPlaneParallel(Measured zenith) {
        return Native.callMeasured("airmass_plane_parallel_u", "airmass_plane_parallel",
            java.util.List.of("zenith"), zenith);
    }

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
}
