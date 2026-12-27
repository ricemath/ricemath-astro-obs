// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources and the C headers.
package com.ricemath.astroobs.kotlin

import com.ricemath.astroobs.AstroObs

/**
 * Airmass plane parallel. See the user page for units and input ranges.
 * @param zenith zenith input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_plane_parallel
 */
fun airmassPlaneParallel(zenith: Double): Double =
    AstroObs.airmassPlaneParallel(zenith)

/**
 * Airmass plane parallel. See the user page for units and input ranges.
 * @param zenith zenith input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_plane_parallel_f32
 */
fun airmassPlaneParallel(zenith: Float): Float =
    AstroObs.airmassPlaneParallel(zenith)

/**
 * Airmass spherical. See the user page for units and input ranges.
 * @param zenith zenith input
 * @param radiusRatio radius ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_spherical
 */
fun airmassSpherical(zenith: Double, radiusRatio: Double): Double =
    AstroObs.airmassSpherical(zenith, radiusRatio)

/**
 * Airmass spherical. See the user page for units and input ranges.
 * @param zenith zenith input
 * @param radiusRatio radius ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_spherical_f32
 */
fun airmassSpherical(zenith: Float, radiusRatio: Float): Float =
    AstroObs.airmassSpherical(zenith, radiusRatio)

/**
 * Airmass exponential. See the user page for units and input ranges.
 * @param zenith zenith input
 * @param radiusRatio radius ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_exponential
 */
fun airmassExponential(zenith: Double, radiusRatio: Double): Double =
    AstroObs.airmassExponential(zenith, radiusRatio)

/**
 * Airmass exponential. See the user page for units and input ranges.
 * @param zenith zenith input
 * @param radiusRatio radius ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_exponential_f32
 */
fun airmassExponential(zenith: Float, radiusRatio: Float): Float =
    AstroObs.airmassExponential(zenith, radiusRatio)

/**
 * Airmass by the Young and Irvine formula. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_young_irvine
 */
fun airmassYoungIrvine(zenith: Double): Double =
    AstroObs.airmassYoungIrvine(zenith)

/**
 * Airmass by the Young and Irvine formula, single precision. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_young_irvine_f32
 */
fun airmassYoungIrvine(zenith: Float): Float =
    AstroObs.airmassYoungIrvine(zenith)

/**
 * Airmass by the Hardie formula. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_hardie
 */
fun airmassHardie(zenith: Double): Double =
    AstroObs.airmassHardie(zenith)

/**
 * Airmass by the Hardie formula, single precision. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_hardie_f32
 */
fun airmassHardie(zenith: Float): Float =
    AstroObs.airmassHardie(zenith)

/**
 * Airmass by the Rozenberg formula. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_rozenberg
 */
fun airmassRozenberg(zenith: Double): Double =
    AstroObs.airmassRozenberg(zenith)

/**
 * Airmass by the Rozenberg formula, single precision. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_rozenberg_f32
 */
fun airmassRozenberg(zenith: Float): Float =
    AstroObs.airmassRozenberg(zenith)

/**
 * Airmass by the Kasten and Young formula. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_kasten_young
 */
fun airmassKastenYoung(zenith: Double): Double =
    AstroObs.airmassKastenYoung(zenith)

/**
 * Airmass by the Kasten and Young formula, single precision. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_kasten_young_f32
 */
fun airmassKastenYoung(zenith: Float): Float =
    AstroObs.airmassKastenYoung(zenith)

/**
 * Airmass by the Young formula. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_young
 */
fun airmassYoung(zenith: Double): Double =
    AstroObs.airmassYoung(zenith)

/**
 * Airmass by the Young formula, single precision. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_young_f32
 */
fun airmassYoung(zenith: Float): Float =
    AstroObs.airmassYoung(zenith)

/**
 * Airmass by the Pickering formula. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_pickering
 */
fun airmassPickering(zenith: Double): Double =
    AstroObs.airmassPickering(zenith)

/**
 * Airmass by the Pickering formula, single precision. See the user page for units and input ranges.
 * @param zenith zenith angle in radians
 * @return the airmass
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_pickering_f32
 */
fun airmassPickering(zenith: Float): Float =
    AstroObs.airmassPickering(zenith)

/**
 * Refraction from apparent. See the user page for units and input ranges.
 * @param apparentZenith apparent zenith input
 * @param index index input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_from_apparent
 */
fun refractionFromApparent(apparentZenith: Double, index: Double): Double =
    AstroObs.refractionFromApparent(apparentZenith, index)

/**
 * Refraction from apparent. See the user page for units and input ranges.
 * @param apparentZenith apparent zenith input
 * @param index index input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_from_apparent_f32
 */
fun refractionFromApparent(apparentZenith: Float, index: Float): Float =
    AstroObs.refractionFromApparent(apparentZenith, index)

/**
 * Refraction from true. See the user page for units and input ranges.
 * @param trueZenith true zenith input
 * @param index index input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_from_true
 */
fun refractionFromTrue(trueZenith: Double, index: Double): Double =
    AstroObs.refractionFromTrue(trueZenith, index)

/**
 * Refraction from true. See the user page for units and input ranges.
 * @param trueZenith true zenith input
 * @param index index input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_from_true_f32
 */
fun refractionFromTrue(trueZenith: Float, index: Float): Float =
    AstroObs.refractionFromTrue(trueZenith, index)

/**
 * Differential refraction. See the user page for units and input ranges.
 * @param trueZenith true zenith input
 * @param index1 index 1 input
 * @param index2 index 2 input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_differential_refraction
 */
fun differentialRefraction(trueZenith: Double, index1: Double, index2: Double): Double =
    AstroObs.differentialRefraction(trueZenith, index1, index2)

/**
 * Differential refraction. See the user page for units and input ranges.
 * @param trueZenith true zenith input
 * @param index1 index 1 input
 * @param index2 index 2 input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_differential_refraction_f32
 */
fun differentialRefraction(trueZenith: Float, index1: Float, index2: Float): Float =
    AstroObs.differentialRefraction(trueZenith, index1, index2)

/**
 * Refraction tan series. See the user page for units and input ranges.
 * @param apparentZenith apparent zenith input
 * @param a a input
 * @param b b input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_tan_series
 */
fun refractionTanSeries(apparentZenith: Double, a: Double, b: Double): Double =
    AstroObs.refractionTanSeries(apparentZenith, a, b)

/**
 * Refraction tan series. See the user page for units and input ranges.
 * @param apparentZenith apparent zenith input
 * @param a a input
 * @param b b input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_tan_series_f32
 */
fun refractionTanSeries(apparentZenith: Float, a: Float, b: Float): Float =
    AstroObs.refractionTanSeries(apparentZenith, a, b)

/**
 * Zenith distance. See the user page for units and input ranges.
 * @param hourAngle hour angle input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_zenith_distance
 */
fun zenithDistance(hourAngle: Double, declination: Double, latitude: Double): Double =
    AstroObs.zenithDistance(hourAngle, declination, latitude)

/**
 * Zenith distance. See the user page for units and input ranges.
 * @param hourAngle hour angle input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_zenith_distance_f32
 */
fun zenithDistance(hourAngle: Float, declination: Float, latitude: Float): Float =
    AstroObs.zenithDistance(hourAngle, declination, latitude)

/**
 * Parallactic angle. See the user page for units and input ranges.
 * @param hourAngle hour angle input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_parallactic_angle
 */
fun parallacticAngle(hourAngle: Double, declination: Double, latitude: Double): Double =
    AstroObs.parallacticAngle(hourAngle, declination, latitude)

/**
 * Parallactic angle. See the user page for units and input ranges.
 * @param hourAngle hour angle input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_parallactic_angle_f32
 */
fun parallacticAngle(hourAngle: Float, declination: Float, latitude: Float): Float =
    AstroObs.parallacticAngle(hourAngle, declination, latitude)

/**
 * Hour angle at zenith distance. See the user page for units and input ranges.
 * @param zenith zenith input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_hour_angle_at_zenith_distance
 */
fun hourAngleAtZenithDistance(zenith: Double, declination: Double, latitude: Double): Double =
    AstroObs.hourAngleAtZenithDistance(zenith, declination, latitude)

/**
 * Hour angle at zenith distance. See the user page for units and input ranges.
 * @param zenith zenith input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_hour_angle_at_zenith_distance_f32
 */
fun hourAngleAtZenithDistance(zenith: Float, declination: Float, latitude: Float): Float =
    AstroObs.hourAngleAtZenithDistance(zenith, declination, latitude)

/**
 * Observed magnitude. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param coefficient coefficient input
 * @param airmass airmass input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_observed_magnitude
 */
fun observedMagnitude(magnitude: Double, coefficient: Double, airmass: Double): Double =
    AstroObs.observedMagnitude(magnitude, coefficient, airmass)

/**
 * Observed magnitude. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param coefficient coefficient input
 * @param airmass airmass input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_observed_magnitude_f32
 */
fun observedMagnitude(magnitude: Float, coefficient: Float, airmass: Float): Float =
    AstroObs.observedMagnitude(magnitude, coefficient, airmass)

/**
 * Extra atmospheric magnitude. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param coefficient coefficient input
 * @param airmass airmass input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_extra_atmospheric_magnitude
 */
fun extraAtmosphericMagnitude(magnitude: Double, coefficient: Double, airmass: Double): Double =
    AstroObs.extraAtmosphericMagnitude(magnitude, coefficient, airmass)

/**
 * Extra atmospheric magnitude. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param coefficient coefficient input
 * @param airmass airmass input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_extra_atmospheric_magnitude_f32
 */
fun extraAtmosphericMagnitude(magnitude: Float, coefficient: Float, airmass: Float): Float =
    AstroObs.extraAtmosphericMagnitude(magnitude, coefficient, airmass)

/**
 * Transmission. See the user page for units and input ranges.
 * @param opticalDepth optical depth input
 * @param airmass airmass input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_transmission
 */
fun transmission(opticalDepth: Double, airmass: Double): Double =
    AstroObs.transmission(opticalDepth, airmass)

/**
 * Transmission. See the user page for units and input ranges.
 * @param opticalDepth optical depth input
 * @param airmass airmass input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_transmission_f32
 */
fun transmission(opticalDepth: Float, airmass: Float): Float =
    AstroObs.transmission(opticalDepth, airmass)

/**
 * Extinction from optical depth. See the user page for units and input ranges.
 * @param opticalDepth optical depth input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_extinction_from_optical_depth
 */
fun extinctionFromOpticalDepth(opticalDepth: Double): Double =
    AstroObs.extinctionFromOpticalDepth(opticalDepth)

/**
 * Extinction from optical depth. See the user page for units and input ranges.
 * @param opticalDepth optical depth input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_extinction_from_optical_depth_f32
 */
fun extinctionFromOpticalDepth(opticalDepth: Float): Float =
    AstroObs.extinctionFromOpticalDepth(opticalDepth)

/**
 * Optical depth from extinction. See the user page for units and input ranges.
 * @param coefficient coefficient input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_optical_depth_from_extinction
 */
fun opticalDepthFromExtinction(coefficient: Double): Double =
    AstroObs.opticalDepthFromExtinction(coefficient)

/**
 * Optical depth from extinction. See the user page for units and input ranges.
 * @param coefficient coefficient input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_optical_depth_from_extinction_f32
 */
fun opticalDepthFromExtinction(coefficient: Float): Float =
    AstroObs.opticalDepthFromExtinction(coefficient)

/**
 * Magnitude from flux ratio. See the user page for units and input ranges.
 * @param ratio ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_from_flux_ratio
 */
fun magnitudeFromFluxRatio(ratio: Double): Double =
    AstroObs.magnitudeFromFluxRatio(ratio)

/**
 * Magnitude from flux ratio. See the user page for units and input ranges.
 * @param ratio ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_from_flux_ratio_f32
 */
fun magnitudeFromFluxRatio(ratio: Float): Float =
    AstroObs.magnitudeFromFluxRatio(ratio)

/**
 * Flux ratio from magnitude. See the user page for units and input ranges.
 * @param magnitudeDifference magnitude difference input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_ratio_from_magnitude
 */
fun fluxRatioFromMagnitude(magnitudeDifference: Double): Double =
    AstroObs.fluxRatioFromMagnitude(magnitudeDifference)

/**
 * Flux ratio from magnitude. See the user page for units and input ranges.
 * @param magnitudeDifference magnitude difference input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_ratio_from_magnitude_f32
 */
fun fluxRatioFromMagnitude(magnitudeDifference: Float): Float =
    AstroObs.fluxRatioFromMagnitude(magnitudeDifference)

/**
 * Magnitude sum. See the user page for units and input ranges.
 * @param magnitude1 magnitude 1 input
 * @param magnitude2 magnitude 2 input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_sum
 */
fun magnitudeSum(magnitude1: Double, magnitude2: Double): Double =
    AstroObs.magnitudeSum(magnitude1, magnitude2)

/**
 * Magnitude sum. See the user page for units and input ranges.
 * @param magnitude1 magnitude 1 input
 * @param magnitude2 magnitude 2 input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_sum_f32
 */
fun magnitudeSum(magnitude1: Float, magnitude2: Float): Float =
    AstroObs.magnitudeSum(magnitude1, magnitude2)

/**
 * Distance modulus. See the user page for units and input ranges.
 * @param distancePc distance pc input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_distance_modulus
 */
fun distanceModulus(distancePc: Double): Double =
    AstroObs.distanceModulus(distancePc)

/**
 * Distance modulus. See the user page for units and input ranges.
 * @param distancePc distance pc input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_distance_modulus_f32
 */
fun distanceModulus(distancePc: Float): Float =
    AstroObs.distanceModulus(distancePc)

/**
 * Distance from modulus. See the user page for units and input ranges.
 * @param modulus modulus input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_distance_from_modulus
 */
fun distanceFromModulus(modulus: Double): Double =
    AstroObs.distanceFromModulus(modulus)

/**
 * Distance from modulus. See the user page for units and input ranges.
 * @param modulus modulus input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_distance_from_modulus_f32
 */
fun distanceFromModulus(modulus: Float): Float =
    AstroObs.distanceFromModulus(modulus)

/**
 * Absolute magnitude. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param distancePc distance pc input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_absolute_magnitude
 */
fun absoluteMagnitude(magnitude: Double, distancePc: Double): Double =
    AstroObs.absoluteMagnitude(magnitude, distancePc)

/**
 * Absolute magnitude. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param distancePc distance pc input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_absolute_magnitude_f32
 */
fun absoluteMagnitude(magnitude: Float, distancePc: Float): Float =
    AstroObs.absoluteMagnitude(magnitude, distancePc)

/**
 * Magnitude per pixel. See the user page for units and input ranges.
 * @param surfaceBrightness surface brightness input
 * @param pixelArea pixel area input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_per_pixel
 */
fun magnitudePerPixel(surfaceBrightness: Double, pixelArea: Double): Double =
    AstroObs.magnitudePerPixel(surfaceBrightness, pixelArea)

/**
 * Magnitude per pixel. See the user page for units and input ranges.
 * @param surfaceBrightness surface brightness input
 * @param pixelArea pixel area input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_per_pixel_f32
 */
fun magnitudePerPixel(surfaceBrightness: Float, pixelArea: Float): Float =
    AstroObs.magnitudePerPixel(surfaceBrightness, pixelArea)

/**
 * Count rate. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param zeroPoint zero point input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_count_rate
 */
fun countRate(magnitude: Double, zeroPoint: Double): Double =
    AstroObs.countRate(magnitude, zeroPoint)

/**
 * Count rate. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param zeroPoint zero point input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_count_rate_f32
 */
fun countRate(magnitude: Float, zeroPoint: Float): Float =
    AstroObs.countRate(magnitude, zeroPoint)

/**
 * Ab magnitude. See the user page for units and input ranges.
 * @param fluxDensity flux density input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ab_magnitude
 */
fun abMagnitude(fluxDensity: Double): Double =
    AstroObs.abMagnitude(fluxDensity)

/**
 * Ab magnitude. See the user page for units and input ranges.
 * @param fluxDensity flux density input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ab_magnitude_f32
 */
fun abMagnitude(fluxDensity: Float): Float =
    AstroObs.abMagnitude(fluxDensity)

/**
 * Flux density from ab. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_density_from_ab
 */
fun fluxDensityFromAb(magnitude: Double): Double =
    AstroObs.fluxDensityFromAb(magnitude)

/**
 * Flux density from ab. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_density_from_ab_f32
 */
fun fluxDensityFromAb(magnitude: Float): Float =
    AstroObs.fluxDensityFromAb(magnitude)

/**
 * St magnitude. See the user page for units and input ranges.
 * @param fluxDensity flux density input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_st_magnitude
 */
fun stMagnitude(fluxDensity: Double): Double =
    AstroObs.stMagnitude(fluxDensity)

/**
 * St magnitude. See the user page for units and input ranges.
 * @param fluxDensity flux density input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_st_magnitude_f32
 */
fun stMagnitude(fluxDensity: Float): Float =
    AstroObs.stMagnitude(fluxDensity)

/**
 * Flux density from st. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_density_from_st
 */
fun fluxDensityFromSt(magnitude: Double): Double =
    AstroObs.fluxDensityFromSt(magnitude)

/**
 * Flux density from st. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_density_from_st_f32
 */
fun fluxDensityFromSt(magnitude: Float): Float =
    AstroObs.fluxDensityFromSt(magnitude)

/**
 * Flux nu from lambda. See the user page for units and input ranges.
 * @param fluxDensity flux density input
 * @param wavelength wavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_nu_from_lambda
 */
fun fluxNuFromLambda(fluxDensity: Double, wavelength: Double): Double =
    AstroObs.fluxNuFromLambda(fluxDensity, wavelength)

/**
 * Flux nu from lambda. See the user page for units and input ranges.
 * @param fluxDensity flux density input
 * @param wavelength wavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_nu_from_lambda_f32
 */
fun fluxNuFromLambda(fluxDensity: Float, wavelength: Float): Float =
    AstroObs.fluxNuFromLambda(fluxDensity, wavelength)

/**
 * Flux lambda from nu. See the user page for units and input ranges.
 * @param fluxDensity flux density input
 * @param wavelength wavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_lambda_from_nu
 */
fun fluxLambdaFromNu(fluxDensity: Double, wavelength: Double): Double =
    AstroObs.fluxLambdaFromNu(fluxDensity, wavelength)

/**
 * Flux lambda from nu. See the user page for units and input ranges.
 * @param fluxDensity flux density input
 * @param wavelength wavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_lambda_from_nu_f32
 */
fun fluxLambdaFromNu(fluxDensity: Float, wavelength: Float): Float =
    AstroObs.fluxLambdaFromNu(fluxDensity, wavelength)

/**
 * Plate scale. See the user page for units and input ranges.
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_plate_scale
 */
fun plateScale(focalLength: Double): Double =
    AstroObs.plateScale(focalLength)

/**
 * Plate scale. See the user page for units and input ranges.
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_plate_scale_f32
 */
fun plateScale(focalLength: Float): Float =
    AstroObs.plateScale(focalLength)

/**
 * Angular size. See the user page for units and input ranges.
 * @param size size input
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_angular_size
 */
fun angularSize(size: Double, focalLength: Double): Double =
    AstroObs.angularSize(size, focalLength)

/**
 * Angular size. See the user page for units and input ranges.
 * @param size size input
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_angular_size_f32
 */
fun angularSize(size: Float, focalLength: Float): Float =
    AstroObs.angularSize(size, focalLength)

/**
 * Size from angle. See the user page for units and input ranges.
 * @param angle angle input
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_size_from_angle
 */
fun sizeFromAngle(angle: Double, focalLength: Double): Double =
    AstroObs.sizeFromAngle(angle, focalLength)

/**
 * Size from angle. See the user page for units and input ranges.
 * @param angle angle input
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_size_from_angle_f32
 */
fun sizeFromAngle(angle: Float, focalLength: Float): Float =
    AstroObs.sizeFromAngle(angle, focalLength)

/**
 * Focal plane angle. See the user page for units and input ranges.
 * @param offset offset input
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_focal_plane_angle
 */
fun focalPlaneAngle(offset: Double, focalLength: Double): Double =
    AstroObs.focalPlaneAngle(offset, focalLength)

/**
 * Focal plane angle. See the user page for units and input ranges.
 * @param offset offset input
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_focal_plane_angle_f32
 */
fun focalPlaneAngle(offset: Float, focalLength: Float): Float =
    AstroObs.focalPlaneAngle(offset, focalLength)

/**
 * Focal plane offset. See the user page for units and input ranges.
 * @param angle angle input
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_focal_plane_offset
 */
fun focalPlaneOffset(angle: Double, focalLength: Double): Double =
    AstroObs.focalPlaneOffset(angle, focalLength)

/**
 * Focal plane offset. See the user page for units and input ranges.
 * @param angle angle input
 * @param focalLength focal length input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_focal_plane_offset_f32
 */
fun focalPlaneOffset(angle: Float, focalLength: Float): Float =
    AstroObs.focalPlaneOffset(angle, focalLength)

/**
 * Diffraction limit. See the user page for units and input ranges.
 * @param wavelength wavelength input
 * @param aperture aperture input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_diffraction_limit
 */
fun diffractionLimit(wavelength: Double, aperture: Double): Double =
    AstroObs.diffractionLimit(wavelength, aperture)

/**
 * Diffraction limit. See the user page for units and input ranges.
 * @param wavelength wavelength input
 * @param aperture aperture input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_diffraction_limit_f32
 */
fun diffractionLimit(wavelength: Float, aperture: Float): Float =
    AstroObs.diffractionLimit(wavelength, aperture)

/**
 * Dawes limit. See the user page for units and input ranges.
 * @param aperture aperture input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dawes_limit
 */
fun dawesLimit(aperture: Double): Double =
    AstroObs.dawesLimit(aperture)

/**
 * Dawes limit. See the user page for units and input ranges.
 * @param aperture aperture input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dawes_limit_f32
 */
fun dawesLimit(aperture: Float): Float =
    AstroObs.dawesLimit(aperture)

/**
 * Seeing fwhm fried. See the user page for units and input ranges.
 * @param wavelength wavelength input
 * @param r0 r0 input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_seeing_fwhm_fried
 */
fun seeingFwhmFried(wavelength: Double, r0: Double): Double =
    AstroObs.seeingFwhmFried(wavelength, r0)

/**
 * Seeing fwhm fried. See the user page for units and input ranges.
 * @param wavelength wavelength input
 * @param r0 r0 input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_seeing_fwhm_fried_f32
 */
fun seeingFwhmFried(wavelength: Float, r0: Float): Float =
    AstroObs.seeingFwhmFried(wavelength, r0)

/**
 * Seeing fwhm power. See the user page for units and input ranges.
 * @param fwhmRef fwhm ref input
 * @param wavelength wavelength input
 * @param referenceWavelength reference wavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_seeing_fwhm_power
 */
fun seeingFwhmPower(fwhmRef: Double, wavelength: Double, referenceWavelength: Double): Double =
    AstroObs.seeingFwhmPower(fwhmRef, wavelength, referenceWavelength)

/**
 * Seeing fwhm power. See the user page for units and input ranges.
 * @param fwhmRef fwhm ref input
 * @param wavelength wavelength input
 * @param referenceWavelength reference wavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_seeing_fwhm_power_f32
 */
fun seeingFwhmPower(fwhmRef: Float, wavelength: Float, referenceWavelength: Float): Float =
    AstroObs.seeingFwhmPower(fwhmRef, wavelength, referenceWavelength)

/**
 * Signal to noise. See the user page for units and input ranges.
 * @param sourceRate source rate input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param pixels pixels input
 * @param exposure exposure input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_signal_to_noise
 */
fun signalToNoise(
    sourceRate: Double,
    skyRate: Double,
    darkRate: Double,
    readNoise: Double,
    pixels: Double,
    exposure: Double,
): Double =
    AstroObs.signalToNoise(sourceRate, skyRate, darkRate, readNoise, pixels, exposure)

/**
 * Signal to noise. See the user page for units and input ranges.
 * @param sourceRate source rate input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param pixels pixels input
 * @param exposure exposure input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_signal_to_noise_f32
 */
fun signalToNoise(
    sourceRate: Float,
    skyRate: Float,
    darkRate: Float,
    readNoise: Float,
    pixels: Float,
    exposure: Float,
): Float =
    AstroObs.signalToNoise(sourceRate, skyRate, darkRate, readNoise, pixels, exposure)

/**
 * Exposure time. See the user page for units and input ranges.
 * @param snr snr input
 * @param sourceRate source rate input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param pixels pixels input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_exposure_time
 */
fun exposureTime(
    snr: Double,
    sourceRate: Double,
    skyRate: Double,
    darkRate: Double,
    readNoise: Double,
    pixels: Double,
): Double =
    AstroObs.exposureTime(snr, sourceRate, skyRate, darkRate, readNoise, pixels)

/**
 * Exposure time. See the user page for units and input ranges.
 * @param snr snr input
 * @param sourceRate source rate input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param pixels pixels input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_exposure_time_f32
 */
fun exposureTime(
    snr: Float,
    sourceRate: Float,
    skyRate: Float,
    darkRate: Float,
    readNoise: Float,
    pixels: Float,
): Float =
    AstroObs.exposureTime(snr, sourceRate, skyRate, darkRate, readNoise, pixels)

/**
 * Limiting source rate. See the user page for units and input ranges.
 * @param snr snr input
 * @param exposure exposure input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param pixels pixels input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_limiting_source_rate
 */
fun limitingSourceRate(
    snr: Double,
    exposure: Double,
    skyRate: Double,
    darkRate: Double,
    readNoise: Double,
    pixels: Double,
): Double =
    AstroObs.limitingSourceRate(snr, exposure, skyRate, darkRate, readNoise, pixels)

/**
 * Limiting source rate. See the user page for units and input ranges.
 * @param snr snr input
 * @param exposure exposure input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param pixels pixels input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_limiting_source_rate_f32
 */
fun limitingSourceRate(
    snr: Float,
    exposure: Float,
    skyRate: Float,
    darkRate: Float,
    readNoise: Float,
    pixels: Float,
): Float =
    AstroObs.limitingSourceRate(snr, exposure, skyRate, darkRate, readNoise, pixels)

/**
 * Langley fit. See the user page for units and input ranges.
 * @param airmass airmass values; copied for this call
 * @param magnitude magnitude values; copied for this call
 * @return slope and intercept
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_langley_fit
 */
fun langleyFit(airmass: DoubleArray, magnitude: DoubleArray): LineFit =
    AstroObs.langleyFit(airmass, magnitude)

/**
 * Langley fit. See the user page for units and input ranges.
 * @param airmass airmass values; copied for this call
 * @param magnitude magnitude values; copied for this call
 * @return slope and intercept
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_langley_fit_f32
 */
fun langleyFit(airmass: FloatArray, magnitude: FloatArray): LineFitF32 =
    AstroObs.langleyFit(airmass, magnitude)

/**
 * Optical depth power law. See the user page for units and input ranges.
 * @param tauRef tau ref input
 * @param wavelength wavelength input
 * @param wavelengthRef wavelength ref input
 * @param exponent exponent input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_optical_depth_power_law
 */
fun opticalDepthPowerLaw(
    tauRef: Double,
    wavelength: Double,
    wavelengthRef: Double,
    exponent: Double,
): Double =
    AstroObs.opticalDepthPowerLaw(tauRef, wavelength, wavelengthRef, exponent)

/**
 * Optical depth power law. See the user page for units and input ranges.
 * @param tauRef tau ref input
 * @param wavelength wavelength input
 * @param wavelengthRef wavelength ref input
 * @param exponent exponent input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_optical_depth_power_law_f32
 */
fun opticalDepthPowerLaw(
    tauRef: Float,
    wavelength: Float,
    wavelengthRef: Float,
    exponent: Float,
): Float =
    AstroObs.opticalDepthPowerLaw(tauRef, wavelength, wavelengthRef, exponent)

/**
 * Angstrom exponent. See the user page for units and input ranges.
 * @param tau1 tau 1 input
 * @param wavelength1 wavelength 1 input
 * @param tau2 tau 2 input
 * @param wavelength2 wavelength 2 input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_angstrom_exponent
 */
fun angstromExponent(
    tau1: Double,
    wavelength1: Double,
    tau2: Double,
    wavelength2: Double,
): Double =
    AstroObs.angstromExponent(tau1, wavelength1, tau2, wavelength2)

/**
 * Angstrom exponent. See the user page for units and input ranges.
 * @param tau1 tau 1 input
 * @param wavelength1 wavelength 1 input
 * @param tau2 tau 2 input
 * @param wavelength2 wavelength 2 input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_angstrom_exponent_f32
 */
fun angstromExponent(tau1: Float, wavelength1: Float, tau2: Float, wavelength2: Float): Float =
    AstroObs.angstromExponent(tau1, wavelength1, tau2, wavelength2)

/**
 * Rayleigh optical depth. See the user page for units and input ranges.
 * @param tauRef tau ref input
 * @param wavelength wavelength input
 * @param wavelengthRef wavelength ref input
 * @param pressure pressure input
 * @param pressureRef pressure ref input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_rayleigh_optical_depth
 */
fun rayleighOpticalDepth(
    tauRef: Double,
    wavelength: Double,
    wavelengthRef: Double,
    pressure: Double,
    pressureRef: Double,
): Double =
    AstroObs.rayleighOpticalDepth(tauRef, wavelength, wavelengthRef, pressure, pressureRef)

/**
 * Rayleigh optical depth. See the user page for units and input ranges.
 * @param tauRef tau ref input
 * @param wavelength wavelength input
 * @param wavelengthRef wavelength ref input
 * @param pressure pressure input
 * @param pressureRef pressure ref input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_rayleigh_optical_depth_f32
 */
fun rayleighOpticalDepth(
    tauRef: Float,
    wavelength: Float,
    wavelengthRef: Float,
    pressure: Float,
    pressureRef: Float,
): Float =
    AstroObs.rayleighOpticalDepth(tauRef, wavelength, wavelengthRef, pressure, pressureRef)

/**
 * Zenith distance rate. See the user page for units and input ranges.
 * @param hourAngle hour angle input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_zenith_distance_rate
 */
fun zenithDistanceRate(hourAngle: Double, declination: Double, latitude: Double): Double =
    AstroObs.zenithDistanceRate(hourAngle, declination, latitude)

/**
 * Zenith distance rate. See the user page for units and input ranges.
 * @param hourAngle hour angle input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_zenith_distance_rate_f32
 */
fun zenithDistanceRate(hourAngle: Float, declination: Float, latitude: Float): Float =
    AstroObs.zenithDistanceRate(hourAngle, declination, latitude)

/**
 * Parallactic angle rate. See the user page for units and input ranges.
 * @param hourAngle hour angle input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_parallactic_angle_rate
 */
fun parallacticAngleRate(hourAngle: Double, declination: Double, latitude: Double): Double =
    AstroObs.parallacticAngleRate(hourAngle, declination, latitude)

/**
 * Parallactic angle rate. See the user page for units and input ranges.
 * @param hourAngle hour angle input
 * @param declination declination input
 * @param latitude latitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_parallactic_angle_rate_f32
 */
fun parallacticAngleRate(hourAngle: Float, declination: Float, latitude: Float): Float =
    AstroObs.parallacticAngleRate(hourAngle, declination, latitude)

/**
 * Surface brightness. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param pixelArea pixel area input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_surface_brightness
 */
fun surfaceBrightness(magnitude: Double, pixelArea: Double): Double =
    AstroObs.surfaceBrightness(magnitude, pixelArea)

/**
 * Surface brightness. See the user page for units and input ranges.
 * @param magnitude magnitude input
 * @param pixelArea pixel area input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_surface_brightness_f32
 */
fun surfaceBrightness(magnitude: Float, pixelArea: Float): Float =
    AstroObs.surfaceBrightness(magnitude, pixelArea)

/**
 * Apparent magnitude. See the user page for units and input ranges.
 * @param absolute absolute input
 * @param distancePc distance pc input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_apparent_magnitude
 */
fun apparentMagnitude(absolute: Double, distancePc: Double): Double =
    AstroObs.apparentMagnitude(absolute, distancePc)

/**
 * Apparent magnitude. See the user page for units and input ranges.
 * @param absolute absolute input
 * @param distancePc distance pc input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_apparent_magnitude_f32
 */
fun apparentMagnitude(absolute: Float, distancePc: Float): Float =
    AstroObs.apparentMagnitude(absolute, distancePc)

/**
 * Magnitude error from snr. See the user page for units and input ranges.
 * @param snr snr input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_error_from_snr
 */
fun magnitudeErrorFromSnr(snr: Double): Double =
    AstroObs.magnitudeErrorFromSnr(snr)

/**
 * Magnitude error from snr. See the user page for units and input ranges.
 * @param snr snr input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_error_from_snr_f32
 */
fun magnitudeErrorFromSnr(snr: Float): Float =
    AstroObs.magnitudeErrorFromSnr(snr)

/**
 * Refraction shell from apparent. See the user page for units and input ranges.
 * @param apparentZenith apparent zenith input
 * @param index index input
 * @param radiusRatio radius ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_shell_from_apparent
 */
fun refractionShellFromApparent(
    apparentZenith: Double,
    index: Double,
    radiusRatio: Double,
): Double =
    AstroObs.refractionShellFromApparent(apparentZenith, index, radiusRatio)

/**
 * Refraction shell from apparent. See the user page for units and input ranges.
 * @param apparentZenith apparent zenith input
 * @param index index input
 * @param radiusRatio radius ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_shell_from_apparent_f32
 */
fun refractionShellFromApparent(apparentZenith: Float, index: Float, radiusRatio: Float): Float =
    AstroObs.refractionShellFromApparent(apparentZenith, index, radiusRatio)

/**
 * Refraction shell from true. See the user page for units and input ranges.
 * @param trueZenith true zenith input
 * @param index index input
 * @param radiusRatio radius ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_shell_from_true
 */
fun refractionShellFromTrue(trueZenith: Double, index: Double, radiusRatio: Double): Double =
    AstroObs.refractionShellFromTrue(trueZenith, index, radiusRatio)

/**
 * Refraction shell from true. See the user page for units and input ranges.
 * @param trueZenith true zenith input
 * @param index index input
 * @param radiusRatio radius ratio input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_shell_from_true_f32
 */
fun refractionShellFromTrue(trueZenith: Float, index: Float, radiusRatio: Float): Float =
    AstroObs.refractionShellFromTrue(trueZenith, index, radiusRatio)

/**
 * Signal to noise ccd. See the user page for units and input ranges.
 * @param sourceRate source rate input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param digitizationNoise digitization noise input
 * @param pixels pixels input
 * @param skyPixels sky pixels input
 * @param exposure exposure input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_signal_to_noise_ccd
 */
fun signalToNoiseCcd(
    sourceRate: Double,
    skyRate: Double,
    darkRate: Double,
    readNoise: Double,
    digitizationNoise: Double,
    pixels: Double,
    skyPixels: Double,
    exposure: Double,
): Double =
    AstroObs.signalToNoiseCcd(sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure)

/**
 * Signal to noise ccd. See the user page for units and input ranges.
 * @param sourceRate source rate input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param digitizationNoise digitization noise input
 * @param pixels pixels input
 * @param skyPixels sky pixels input
 * @param exposure exposure input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_signal_to_noise_ccd_f32
 */
fun signalToNoiseCcd(
    sourceRate: Float,
    skyRate: Float,
    darkRate: Float,
    readNoise: Float,
    digitizationNoise: Float,
    pixels: Float,
    skyPixels: Float,
    exposure: Float,
): Float =
    AstroObs.signalToNoiseCcd(sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure)

/**
 * Exposure time ccd. See the user page for units and input ranges.
 * @param snr snr input
 * @param sourceRate source rate input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param digitizationNoise digitization noise input
 * @param pixels pixels input
 * @param skyPixels sky pixels input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_exposure_time_ccd
 */
fun exposureTimeCcd(
    snr: Double,
    sourceRate: Double,
    skyRate: Double,
    darkRate: Double,
    readNoise: Double,
    digitizationNoise: Double,
    pixels: Double,
    skyPixels: Double,
): Double =
    AstroObs.exposureTimeCcd(snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)

/**
 * Exposure time ccd. See the user page for units and input ranges.
 * @param snr snr input
 * @param sourceRate source rate input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param digitizationNoise digitization noise input
 * @param pixels pixels input
 * @param skyPixels sky pixels input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_exposure_time_ccd_f32
 */
fun exposureTimeCcd(
    snr: Float,
    sourceRate: Float,
    skyRate: Float,
    darkRate: Float,
    readNoise: Float,
    digitizationNoise: Float,
    pixels: Float,
    skyPixels: Float,
): Float =
    AstroObs.exposureTimeCcd(snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)

/**
 * Limiting source rate ccd. See the user page for units and input ranges.
 * @param snr snr input
 * @param exposure exposure input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param digitizationNoise digitization noise input
 * @param pixels pixels input
 * @param skyPixels sky pixels input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_limiting_source_rate_ccd
 */
fun limitingSourceRateCcd(
    snr: Double,
    exposure: Double,
    skyRate: Double,
    darkRate: Double,
    readNoise: Double,
    digitizationNoise: Double,
    pixels: Double,
    skyPixels: Double,
): Double =
    AstroObs.limitingSourceRateCcd(snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)

/**
 * Limiting source rate ccd. See the user page for units and input ranges.
 * @param snr snr input
 * @param exposure exposure input
 * @param skyRate sky rate input
 * @param darkRate dark rate input
 * @param readNoise read noise input
 * @param digitizationNoise digitization noise input
 * @param pixels pixels input
 * @param skyPixels sky pixels input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_limiting_source_rate_ccd_f32
 */
fun limitingSourceRateCcd(
    snr: Float,
    exposure: Float,
    skyRate: Float,
    darkRate: Float,
    readNoise: Float,
    digitizationNoise: Float,
    pixels: Float,
    skyPixels: Float,
): Float =
    AstroObs.limitingSourceRateCcd(snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)

/**
 * Magnitude total. See the user page for units and input ranges.
 * @param magnitudes magnitudes values; copied for this call
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_total
 */
fun magnitudeTotal(magnitudes: DoubleArray): Double =
    AstroObs.magnitudeTotal(magnitudes)

/**
 * Magnitude total. See the user page for units and input ranges.
 * @param magnitudes magnitudes values; copied for this call
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_total_f32
 */
fun magnitudeTotal(magnitudes: FloatArray): Float =
    AstroObs.magnitudeTotal(magnitudes)

/**
 * Return the C library version.
 * @return version text
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_version
 */
fun version(): String =
    AstroObs.version()

/**
 * Decode a C status as an enum.
 * @param code C status, used only when interoperating with C
 * @return error kind
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_error_kind
 */
fun errorKind(code: Int): ErrorKind =
    AstroObs.errorKind(code)

/**
 * Return the C name of an error kind.
 * @param code C status, used only when interoperating with C
 * @return error kind text
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_error_kind_name
 */
fun errorKindName(code: Int): String =
    AstroObs.errorKindName(code)

/**
 * Ozone column from Dobson units. See the user page for units and input ranges.
 * @param dobson dobson input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_column_from_dobson
 */
fun ozoneColumnFromDobson(dobson: Double): Double =
    AstroObs.ozoneColumnFromDobson(dobson)

/**
 * Ozone column from Dobson units. See the user page for units and input ranges.
 * @param dobson dobson input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_column_from_dobson_f32
 */
fun ozoneColumnFromDobson(dobson: Float): Float =
    AstroObs.ozoneColumnFromDobson(dobson)

/**
 * Ozone optical depth. See the user page for units and input ranges.
 * @param crossSection crossSection input
 * @param dobson dobson input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_optical_depth
 */
fun ozoneOpticalDepth(crossSection: Double, dobson: Double): Double =
    AstroObs.ozoneOpticalDepth(crossSection, dobson)

/**
 * Ozone optical depth. See the user page for units and input ranges.
 * @param crossSection crossSection input
 * @param dobson dobson input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_optical_depth_f32
 */
fun ozoneOpticalDepth(crossSection: Float, dobson: Float): Float =
    AstroObs.ozoneOpticalDepth(crossSection, dobson)

/**
 * Cross section from a table. See the user page for units and input ranges.
 * @param wavelengths wavelengths input
 * @param crossSections crossSections input
 * @param wavelength wavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_cross_section_interpolated
 */
fun ozoneCrossSectionInterpolated(
    wavelengths: DoubleArray,
    crossSections: DoubleArray,
    wavelength: Double,
): Double =
    AstroObs.ozoneCrossSectionInterpolated(wavelengths, crossSections, wavelength)

/**
 * Cross section from a table. See the user page for units and input ranges.
 * @param wavelengths wavelengths input
 * @param crossSections crossSections input
 * @param wavelength wavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_cross_section_interpolated_f32
 */
fun ozoneCrossSectionInterpolated(
    wavelengths: FloatArray,
    crossSections: FloatArray,
    wavelength: Float,
): Float =
    AstroObs.ozoneCrossSectionInterpolated(wavelengths, crossSections, wavelength)

/**
 * Ozone optical depth from a table. See the user page for units and input ranges.
 * @param wavelengths wavelengths input
 * @param crossSections crossSections input
 * @param wavelength wavelength input
 * @param dobson dobson input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_optical_depth_from_table
 */
fun ozoneOpticalDepthFromTable(
    wavelengths: DoubleArray,
    crossSections: DoubleArray,
    wavelength: Double,
    dobson: Double,
): Double =
    AstroObs.ozoneOpticalDepthFromTable(wavelengths, crossSections, wavelength, dobson)

/**
 * Ozone optical depth from a table. See the user page for units and input ranges.
 * @param wavelengths wavelengths input
 * @param crossSections crossSections input
 * @param wavelength wavelength input
 * @param dobson dobson input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_optical_depth_from_table_f32
 */
fun ozoneOpticalDepthFromTable(
    wavelengths: FloatArray,
    crossSections: FloatArray,
    wavelength: Float,
    dobson: Float,
): Float =
    AstroObs.ozoneOpticalDepthFromTable(wavelengths, crossSections, wavelength, dobson)

/**
 * Ozone extinction. See the user page for units and input ranges.
 * @param opticalDepth opticalDepth input
 * @param airmass airmass input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_extinction_magnitude
 */
fun ozoneExtinctionMagnitude(opticalDepth: Double, airmass: Double): Double =
    AstroObs.ozoneExtinctionMagnitude(opticalDepth, airmass)

/**
 * Ozone extinction. See the user page for units and input ranges.
 * @param opticalDepth opticalDepth input
 * @param airmass airmass input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_extinction_magnitude_f32
 */
fun ozoneExtinctionMagnitude(opticalDepth: Float, airmass: Float): Float =
    AstroObs.ozoneExtinctionMagnitude(opticalDepth, airmass)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param curve input
 * @param wavelengthUm input
 * @param rV input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dust_extinction_ratio
 */
fun dustExtinctionRatio(curve: Int, wavelengthUm: Double, rV: Double): Double =
    AstroObs.dustExtinctionRatio(curve, wavelengthUm, rV)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param curve input
 * @param wavelengthUm input
 * @param rV input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dust_extinction_coefficient
 */
fun dustExtinctionCoefficient(curve: Int, wavelengthUm: Double, rV: Double): Double =
    AstroObs.dustExtinctionCoefficient(curve, wavelengthUm, rV)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param curve input
 * @param wavelengthUm input
 * @param rV input
 * @param colourExcess input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dust_extinction_magnitude
 */
fun dustExtinctionMagnitude(
    curve: Int,
    wavelengthUm: Double,
    rV: Double,
    colourExcess: Double,
): Double =
    AstroObs.dustExtinctionMagnitude(curve, wavelengthUm, rV, colourExcess)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param flux input
 * @param extinctionMagnitude input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_corrected_for_extinction
 */
fun fluxCorrectedForExtinction(flux: Double, extinctionMagnitude: Double): Double =
    AstroObs.fluxCorrectedForExtinction(flux, extinctionMagnitude)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param observedRatio input
 * @param intrinsicRatio input
 * @param kNumerator input
 * @param kDenominator input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_colour_excess_from_line_ratio
 */
fun colourExcessFromLineRatio(
    observedRatio: Double,
    intrinsicRatio: Double,
    kNumerator: Double,
    kDenominator: Double,
): Double =
    AstroObs.colourExcessFromLineRatio(observedRatio, intrinsicRatio, kNumerator, kDenominator)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param nebularColourExcess input
 * @param stellarToNebular input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_stellar_colour_excess
 */
fun stellarColourExcess(nebularColourExcess: Double, stellarToNebular: Double): Double =
    AstroObs.stellarColourExcess(nebularColourExcess, stellarToNebular)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param set input
 * @param vacuumWavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_air_refractivity
 */
fun airRefractivity(set: Int, vacuumWavelength: Double): Double =
    AstroObs.airRefractivity(set, vacuumWavelength)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param set input
 * @param vacuumWavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_air_wavelength_from_vacuum
 */
fun airWavelengthFromVacuum(set: Int, vacuumWavelength: Double): Double =
    AstroObs.airWavelengthFromVacuum(set, vacuumWavelength)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param set input
 * @param airWavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_vacuum_wavelength_from_air
 */
fun vacuumWavelengthFromAir(set: Int, airWavelength: Double): Double =
    AstroObs.vacuumWavelengthFromAir(set, airWavelength)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param convention input
 * @param redshift input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_velocity_from_redshift
 */
fun velocityFromRedshift(convention: Int, redshift: Double): Double =
    AstroObs.velocityFromRedshift(convention, redshift)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param convention input
 * @param velocityKmS input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_redshift_from_velocity
 */
fun redshiftFromVelocity(convention: Int, velocityKmS: Double): Double =
    AstroObs.redshiftFromVelocity(convention, velocityKmS)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param convention input
 * @param wavelength input
 * @param restWavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_velocity_from_wavelength
 */
fun velocityFromWavelength(convention: Int, wavelength: Double, restWavelength: Double): Double =
    AstroObs.velocityFromWavelength(convention, wavelength, restWavelength)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param width input
 * @param wavelength input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_line_width_km_s
 */
fun lineWidthKmS(width: Double, wavelength: Double): Double =
    AstroObs.lineWidthKmS(width, wavelength)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param observedWidth input
 * @param instrumentalWidth input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_line_width_intrinsic
 */
fun lineWidthIntrinsic(observedWidth: Double, instrumentalWidth: Double): Double =
    AstroObs.lineWidthIntrinsic(observedWidth, instrumentalWidth)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param redshift input
 * @param spectralIndex input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_k_correction_power_law
 */
fun kCorrectionPowerLaw(redshift: Double, spectralIndex: Double): Double =
    AstroObs.kCorrectionPowerLaw(redshift, spectralIndex)

/**
 * Dust and spectrum convention function. See the user page for units, selectors and input ranges.
 * @param fluxDensityJy input
 * @param wavelength input
 * @param luminosityDistancePc input
 * @return the calculated value
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_log10_nu_l_nu
 */
fun log10NuLNu(fluxDensityJy: Double, wavelength: Double, luminosityDistancePc: Double): Double =
    AstroObs.log10NuLNu(fluxDensityJy, wavelength, luminosityDistancePc)

/**
 * Airmass plane parallel with measured inputs, independent.
 * @param zenith measured zenith
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun airmassPlaneParallel(zenith: Measured): MeasuredResult =
    AstroObs.airmassPlaneParallel(zenith)

/**
 * Airmass plane parallel through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_plane_parallel_propagate
 */
fun airmassPlaneParallelPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.airmassPlaneParallelPropagate(values, stdDevs, correlation)

/**
 * Airmass spherical with measured inputs, independent.
 * @param zenith measured zenith
 * @param radiusRatio measured radius ratio
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun airmassSpherical(zenith: Measured, radiusRatio: Measured): MeasuredResult =
    AstroObs.airmassSpherical(zenith, radiusRatio)

/**
 * Airmass spherical through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_spherical_propagate
 */
fun airmassSphericalPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.airmassSphericalPropagate(values, stdDevs, correlation)

/**
 * Airmass exponential with measured inputs, independent.
 * @param zenith measured zenith
 * @param radiusRatio measured radius ratio
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun airmassExponential(zenith: Measured, radiusRatio: Measured): MeasuredResult =
    AstroObs.airmassExponential(zenith, radiusRatio)

/**
 * Airmass exponential through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_airmass_exponential_propagate
 */
fun airmassExponentialPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.airmassExponentialPropagate(values, stdDevs, correlation)

/**
 * Observed magnitude with measured inputs, independent.
 * @param magnitude measured magnitude
 * @param coefficient measured coefficient
 * @param airmass measured airmass
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun observedMagnitude(
    magnitude: Measured,
    coefficient: Measured,
    airmass: Measured,
): MeasuredResult =
    AstroObs.observedMagnitude(magnitude, coefficient, airmass)

/**
 * Observed magnitude through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_observed_magnitude_propagate
 */
fun observedMagnitudePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.observedMagnitudePropagate(values, stdDevs, correlation)

/**
 * Extra atmospheric magnitude with measured inputs, independent.
 * @param magnitude measured magnitude
 * @param coefficient measured coefficient
 * @param airmass measured airmass
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun extraAtmosphericMagnitude(
    magnitude: Measured,
    coefficient: Measured,
    airmass: Measured,
): MeasuredResult =
    AstroObs.extraAtmosphericMagnitude(magnitude, coefficient, airmass)

/**
 * Extra atmospheric magnitude through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_extra_atmospheric_magnitude_propagate
 */
fun extraAtmosphericMagnitudePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.extraAtmosphericMagnitudePropagate(values, stdDevs, correlation)

/**
 * Transmission with measured inputs, independent.
 * @param opticalDepth measured optical depth
 * @param airmass measured airmass
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun transmission(opticalDepth: Measured, airmass: Measured): MeasuredResult =
    AstroObs.transmission(opticalDepth, airmass)

/**
 * Transmission through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_transmission_propagate
 */
fun transmissionPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.transmissionPropagate(values, stdDevs, correlation)

/**
 * Extinction from optical depth with measured inputs, independent.
 * @param opticalDepth measured optical depth
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun extinctionFromOpticalDepth(opticalDepth: Measured): MeasuredResult =
    AstroObs.extinctionFromOpticalDepth(opticalDepth)

/**
 * Extinction from optical depth through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_extinction_from_optical_depth_propagate
 */
fun extinctionFromOpticalDepthPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.extinctionFromOpticalDepthPropagate(values, stdDevs, correlation)

/**
 * Optical depth from extinction with measured inputs, independent.
 * @param coefficient measured coefficient
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun opticalDepthFromExtinction(coefficient: Measured): MeasuredResult =
    AstroObs.opticalDepthFromExtinction(coefficient)

/**
 * Optical depth from extinction through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_optical_depth_from_extinction_propagate
 */
fun opticalDepthFromExtinctionPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.opticalDepthFromExtinctionPropagate(values, stdDevs, correlation)

/**
 * Optical depth power law with measured inputs, independent.
 * @param tauRef measured tau ref
 * @param wavelength measured wavelength
 * @param wavelengthRef measured wavelength ref
 * @param exponent measured exponent
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun opticalDepthPowerLaw(
    tauRef: Measured,
    wavelength: Measured,
    wavelengthRef: Measured,
    exponent: Measured,
): MeasuredResult =
    AstroObs.opticalDepthPowerLaw(tauRef, wavelength, wavelengthRef, exponent)

/**
 * Optical depth power law through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_optical_depth_power_law_propagate
 */
fun opticalDepthPowerLawPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.opticalDepthPowerLawPropagate(values, stdDevs, correlation)

/**
 * Angstrom exponent with measured inputs, independent.
 * @param tau1 measured tau 1
 * @param wavelength1 measured wavelength 1
 * @param tau2 measured tau 2
 * @param wavelength2 measured wavelength 2
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun angstromExponent(
    tau1: Measured,
    wavelength1: Measured,
    tau2: Measured,
    wavelength2: Measured,
): MeasuredResult =
    AstroObs.angstromExponent(tau1, wavelength1, tau2, wavelength2)

/**
 * Angstrom exponent through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_angstrom_exponent_propagate
 */
fun angstromExponentPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.angstromExponentPropagate(values, stdDevs, correlation)

/**
 * Rayleigh optical depth with measured inputs, independent.
 * @param tauRef measured tau ref
 * @param wavelength measured wavelength
 * @param wavelengthRef measured wavelength ref
 * @param pressure measured pressure
 * @param pressureRef measured pressure ref
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun rayleighOpticalDepth(
    tauRef: Measured,
    wavelength: Measured,
    wavelengthRef: Measured,
    pressure: Measured,
    pressureRef: Measured,
): MeasuredResult =
    AstroObs.rayleighOpticalDepth(tauRef, wavelength, wavelengthRef, pressure, pressureRef)

/**
 * Rayleigh optical depth through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_rayleigh_optical_depth_propagate
 */
fun rayleighOpticalDepthPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.rayleighOpticalDepthPropagate(values, stdDevs, correlation)

/**
 * Ab magnitude with measured inputs, independent.
 * @param fluxDensity measured flux density
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun abMagnitude(fluxDensity: Measured): MeasuredResult =
    AstroObs.abMagnitude(fluxDensity)

/**
 * Ab magnitude through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ab_magnitude_propagate
 */
fun abMagnitudePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.abMagnitudePropagate(values, stdDevs, correlation)

/**
 * Flux density from ab with measured inputs, independent.
 * @param magnitude measured magnitude
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun fluxDensityFromAb(magnitude: Measured): MeasuredResult =
    AstroObs.fluxDensityFromAb(magnitude)

/**
 * Flux density from ab through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_density_from_ab_propagate
 */
fun fluxDensityFromAbPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.fluxDensityFromAbPropagate(values, stdDevs, correlation)

/**
 * St magnitude with measured inputs, independent.
 * @param fluxDensity measured flux density
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun stMagnitude(fluxDensity: Measured): MeasuredResult =
    AstroObs.stMagnitude(fluxDensity)

/**
 * St magnitude through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_st_magnitude_propagate
 */
fun stMagnitudePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.stMagnitudePropagate(values, stdDevs, correlation)

/**
 * Flux density from st with measured inputs, independent.
 * @param magnitude measured magnitude
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun fluxDensityFromSt(magnitude: Measured): MeasuredResult =
    AstroObs.fluxDensityFromSt(magnitude)

/**
 * Flux density from st through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_density_from_st_propagate
 */
fun fluxDensityFromStPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.fluxDensityFromStPropagate(values, stdDevs, correlation)

/**
 * Flux nu from lambda with measured inputs, independent.
 * @param fluxDensity measured flux density
 * @param wavelength measured wavelength
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun fluxNuFromLambda(fluxDensity: Measured, wavelength: Measured): MeasuredResult =
    AstroObs.fluxNuFromLambda(fluxDensity, wavelength)

/**
 * Flux nu from lambda through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_nu_from_lambda_propagate
 */
fun fluxNuFromLambdaPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.fluxNuFromLambdaPropagate(values, stdDevs, correlation)

/**
 * Flux lambda from nu with measured inputs, independent.
 * @param fluxDensity measured flux density
 * @param wavelength measured wavelength
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun fluxLambdaFromNu(fluxDensity: Measured, wavelength: Measured): MeasuredResult =
    AstroObs.fluxLambdaFromNu(fluxDensity, wavelength)

/**
 * Flux lambda from nu through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_lambda_from_nu_propagate
 */
fun fluxLambdaFromNuPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.fluxLambdaFromNuPropagate(values, stdDevs, correlation)

/**
 * Zenith distance with measured inputs, independent.
 * @param hourAngle measured hour angle
 * @param declination measured declination
 * @param latitude measured latitude
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun zenithDistance(
    hourAngle: Measured,
    declination: Measured,
    latitude: Measured,
): MeasuredResult =
    AstroObs.zenithDistance(hourAngle, declination, latitude)

/**
 * Zenith distance through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_zenith_distance_propagate
 */
fun zenithDistancePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.zenithDistancePropagate(values, stdDevs, correlation)

/**
 * Parallactic angle with measured inputs, independent.
 * @param hourAngle measured hour angle
 * @param declination measured declination
 * @param latitude measured latitude
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun parallacticAngle(
    hourAngle: Measured,
    declination: Measured,
    latitude: Measured,
): MeasuredResult =
    AstroObs.parallacticAngle(hourAngle, declination, latitude)

/**
 * Parallactic angle through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_parallactic_angle_propagate
 */
fun parallacticAnglePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.parallacticAnglePropagate(values, stdDevs, correlation)

/**
 * Hour angle at zenith distance with measured inputs, independent.
 * @param zenith measured zenith
 * @param declination measured declination
 * @param latitude measured latitude
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun hourAngleAtZenithDistance(
    zenith: Measured,
    declination: Measured,
    latitude: Measured,
): MeasuredResult =
    AstroObs.hourAngleAtZenithDistance(zenith, declination, latitude)

/**
 * Hour angle at zenith distance through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_hour_angle_at_zenith_distance_propagate
 */
fun hourAngleAtZenithDistancePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.hourAngleAtZenithDistancePropagate(values, stdDevs, correlation)

/**
 * Zenith distance rate with measured inputs, independent.
 * @param hourAngle measured hour angle
 * @param declination measured declination
 * @param latitude measured latitude
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun zenithDistanceRate(
    hourAngle: Measured,
    declination: Measured,
    latitude: Measured,
): MeasuredResult =
    AstroObs.zenithDistanceRate(hourAngle, declination, latitude)

/**
 * Zenith distance rate through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_zenith_distance_rate_propagate
 */
fun zenithDistanceRatePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.zenithDistanceRatePropagate(values, stdDevs, correlation)

/**
 * Parallactic angle rate with measured inputs, independent.
 * @param hourAngle measured hour angle
 * @param declination measured declination
 * @param latitude measured latitude
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun parallacticAngleRate(
    hourAngle: Measured,
    declination: Measured,
    latitude: Measured,
): MeasuredResult =
    AstroObs.parallacticAngleRate(hourAngle, declination, latitude)

/**
 * Parallactic angle rate through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_parallactic_angle_rate_propagate
 */
fun parallacticAngleRatePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.parallacticAngleRatePropagate(values, stdDevs, correlation)

/**
 * Magnitude from flux ratio with measured inputs, independent.
 * @param ratio measured ratio
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun magnitudeFromFluxRatio(ratio: Measured): MeasuredResult =
    AstroObs.magnitudeFromFluxRatio(ratio)

/**
 * Magnitude from flux ratio through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_from_flux_ratio_propagate
 */
fun magnitudeFromFluxRatioPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.magnitudeFromFluxRatioPropagate(values, stdDevs, correlation)

/**
 * Flux ratio from magnitude with measured inputs, independent.
 * @param magnitudeDifference measured magnitude difference
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun fluxRatioFromMagnitude(magnitudeDifference: Measured): MeasuredResult =
    AstroObs.fluxRatioFromMagnitude(magnitudeDifference)

/**
 * Flux ratio from magnitude through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_ratio_from_magnitude_propagate
 */
fun fluxRatioFromMagnitudePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.fluxRatioFromMagnitudePropagate(values, stdDevs, correlation)

/**
 * Magnitude sum with measured inputs, independent.
 * @param magnitude1 measured magnitude 1
 * @param magnitude2 measured magnitude 2
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun magnitudeSum(magnitude1: Measured, magnitude2: Measured): MeasuredResult =
    AstroObs.magnitudeSum(magnitude1, magnitude2)

/**
 * Magnitude sum through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_sum_propagate
 */
fun magnitudeSumPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.magnitudeSumPropagate(values, stdDevs, correlation)

/**
 * Distance modulus with measured inputs, independent.
 * @param distancePc measured distance pc
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun distanceModulus(distancePc: Measured): MeasuredResult =
    AstroObs.distanceModulus(distancePc)

/**
 * Distance modulus through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_distance_modulus_propagate
 */
fun distanceModulusPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.distanceModulusPropagate(values, stdDevs, correlation)

/**
 * Distance from modulus with measured inputs, independent.
 * @param modulus measured modulus
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun distanceFromModulus(modulus: Measured): MeasuredResult =
    AstroObs.distanceFromModulus(modulus)

/**
 * Distance from modulus through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_distance_from_modulus_propagate
 */
fun distanceFromModulusPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.distanceFromModulusPropagate(values, stdDevs, correlation)

/**
 * Absolute magnitude with measured inputs, independent.
 * @param magnitude measured magnitude
 * @param distancePc measured distance pc
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun absoluteMagnitude(magnitude: Measured, distancePc: Measured): MeasuredResult =
    AstroObs.absoluteMagnitude(magnitude, distancePc)

/**
 * Absolute magnitude through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_absolute_magnitude_propagate
 */
fun absoluteMagnitudePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.absoluteMagnitudePropagate(values, stdDevs, correlation)

/**
 * Magnitude per pixel with measured inputs, independent.
 * @param surfaceBrightness measured surface brightness
 * @param pixelArea measured pixel area
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun magnitudePerPixel(surfaceBrightness: Measured, pixelArea: Measured): MeasuredResult =
    AstroObs.magnitudePerPixel(surfaceBrightness, pixelArea)

/**
 * Magnitude per pixel through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_per_pixel_propagate
 */
fun magnitudePerPixelPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.magnitudePerPixelPropagate(values, stdDevs, correlation)

/**
 * Count rate with measured inputs, independent.
 * @param magnitude measured magnitude
 * @param zeroPoint measured zero point
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun countRate(magnitude: Measured, zeroPoint: Measured): MeasuredResult =
    AstroObs.countRate(magnitude, zeroPoint)

/**
 * Count rate through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_count_rate_propagate
 */
fun countRatePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.countRatePropagate(values, stdDevs, correlation)

/**
 * Surface brightness with measured inputs, independent.
 * @param magnitude measured magnitude
 * @param pixelArea measured pixel area
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun surfaceBrightness(magnitude: Measured, pixelArea: Measured): MeasuredResult =
    AstroObs.surfaceBrightness(magnitude, pixelArea)

/**
 * Surface brightness through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_surface_brightness_propagate
 */
fun surfaceBrightnessPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.surfaceBrightnessPropagate(values, stdDevs, correlation)

/**
 * Apparent magnitude with measured inputs, independent.
 * @param absolute measured absolute
 * @param distancePc measured distance pc
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun apparentMagnitude(absolute: Measured, distancePc: Measured): MeasuredResult =
    AstroObs.apparentMagnitude(absolute, distancePc)

/**
 * Apparent magnitude through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_apparent_magnitude_propagate
 */
fun apparentMagnitudePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.apparentMagnitudePropagate(values, stdDevs, correlation)

/**
 * Magnitude error from snr with measured inputs, independent.
 * @param snr measured snr
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun magnitudeErrorFromSnr(snr: Measured): MeasuredResult =
    AstroObs.magnitudeErrorFromSnr(snr)

/**
 * Magnitude error from snr through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_magnitude_error_from_snr_propagate
 */
fun magnitudeErrorFromSnrPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.magnitudeErrorFromSnrPropagate(values, stdDevs, correlation)

/**
 * Ozone column from dobson with measured inputs, independent.
 * @param dobson measured dobson
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun ozoneColumnFromDobson(dobson: Measured): MeasuredResult =
    AstroObs.ozoneColumnFromDobson(dobson)

/**
 * Ozone column from dobson through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_column_from_dobson_propagate
 */
fun ozoneColumnFromDobsonPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.ozoneColumnFromDobsonPropagate(values, stdDevs, correlation)

/**
 * Ozone optical depth with measured inputs, independent.
 * @param crossSection measured cross section
 * @param dobson measured dobson
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun ozoneOpticalDepth(crossSection: Measured, dobson: Measured): MeasuredResult =
    AstroObs.ozoneOpticalDepth(crossSection, dobson)

/**
 * Ozone optical depth through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_optical_depth_propagate
 */
fun ozoneOpticalDepthPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.ozoneOpticalDepthPropagate(values, stdDevs, correlation)

/**
 * Ozone extinction magnitude with measured inputs, independent.
 * @param opticalDepth measured optical depth
 * @param airmass measured airmass
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun ozoneExtinctionMagnitude(opticalDepth: Measured, airmass: Measured): MeasuredResult =
    AstroObs.ozoneExtinctionMagnitude(opticalDepth, airmass)

/**
 * Ozone extinction magnitude through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ozone_extinction_magnitude_propagate
 */
fun ozoneExtinctionMagnitudePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.ozoneExtinctionMagnitudePropagate(values, stdDevs, correlation)

/**
 * Plate scale with measured inputs, independent.
 * @param focalLength measured focal length
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun plateScale(focalLength: Measured): MeasuredResult =
    AstroObs.plateScale(focalLength)

/**
 * Plate scale through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_plate_scale_propagate
 */
fun plateScalePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.plateScalePropagate(values, stdDevs, correlation)

/**
 * Angular size with measured inputs, independent.
 * @param size measured size
 * @param focalLength measured focal length
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun angularSize(size: Measured, focalLength: Measured): MeasuredResult =
    AstroObs.angularSize(size, focalLength)

/**
 * Angular size through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_angular_size_propagate
 */
fun angularSizePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.angularSizePropagate(values, stdDevs, correlation)

/**
 * Size from angle with measured inputs, independent.
 * @param angle measured angle
 * @param focalLength measured focal length
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun sizeFromAngle(angle: Measured, focalLength: Measured): MeasuredResult =
    AstroObs.sizeFromAngle(angle, focalLength)

/**
 * Size from angle through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_size_from_angle_propagate
 */
fun sizeFromAnglePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.sizeFromAnglePropagate(values, stdDevs, correlation)

/**
 * Focal plane angle with measured inputs, independent.
 * @param offset measured offset
 * @param focalLength measured focal length
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun focalPlaneAngle(offset: Measured, focalLength: Measured): MeasuredResult =
    AstroObs.focalPlaneAngle(offset, focalLength)

/**
 * Focal plane angle through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_focal_plane_angle_propagate
 */
fun focalPlaneAnglePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.focalPlaneAnglePropagate(values, stdDevs, correlation)

/**
 * Focal plane offset with measured inputs, independent.
 * @param angle measured angle
 * @param focalLength measured focal length
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun focalPlaneOffset(angle: Measured, focalLength: Measured): MeasuredResult =
    AstroObs.focalPlaneOffset(angle, focalLength)

/**
 * Focal plane offset through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_focal_plane_offset_propagate
 */
fun focalPlaneOffsetPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.focalPlaneOffsetPropagate(values, stdDevs, correlation)

/**
 * Diffraction limit with measured inputs, independent.
 * @param wavelength measured wavelength
 * @param aperture measured aperture
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun diffractionLimit(wavelength: Measured, aperture: Measured): MeasuredResult =
    AstroObs.diffractionLimit(wavelength, aperture)

/**
 * Diffraction limit through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_diffraction_limit_propagate
 */
fun diffractionLimitPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.diffractionLimitPropagate(values, stdDevs, correlation)

/**
 * Refraction from apparent with measured inputs, independent.
 * @param apparentZenith measured apparent zenith
 * @param index measured index
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun refractionFromApparent(apparentZenith: Measured, index: Measured): MeasuredResult =
    AstroObs.refractionFromApparent(apparentZenith, index)

/**
 * Refraction from apparent through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_from_apparent_propagate
 */
fun refractionFromApparentPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.refractionFromApparentPropagate(values, stdDevs, correlation)

/**
 * Refraction from true with measured inputs, independent.
 * @param trueZenith measured true zenith
 * @param index measured index
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun refractionFromTrue(trueZenith: Measured, index: Measured): MeasuredResult =
    AstroObs.refractionFromTrue(trueZenith, index)

/**
 * Refraction from true through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_from_true_propagate
 */
fun refractionFromTruePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.refractionFromTruePropagate(values, stdDevs, correlation)

/**
 * Differential refraction with measured inputs, independent.
 * @param trueZenith measured true zenith
 * @param index1 measured index 1
 * @param index2 measured index 2
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun differentialRefraction(
    trueZenith: Measured,
    index1: Measured,
    index2: Measured,
): MeasuredResult =
    AstroObs.differentialRefraction(trueZenith, index1, index2)

/**
 * Differential refraction through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_differential_refraction_propagate
 */
fun differentialRefractionPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.differentialRefractionPropagate(values, stdDevs, correlation)

/**
 * Refraction tan series with measured inputs, independent.
 * @param apparentZenith measured apparent zenith
 * @param a measured a
 * @param b measured b
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun refractionTanSeries(apparentZenith: Measured, a: Measured, b: Measured): MeasuredResult =
    AstroObs.refractionTanSeries(apparentZenith, a, b)

/**
 * Refraction tan series through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_tan_series_propagate
 */
fun refractionTanSeriesPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.refractionTanSeriesPropagate(values, stdDevs, correlation)

/**
 * Refraction shell from apparent with measured inputs, independent.
 * @param apparentZenith measured apparent zenith
 * @param index measured index
 * @param radiusRatio measured radius ratio
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun refractionShellFromApparent(
    apparentZenith: Measured,
    index: Measured,
    radiusRatio: Measured,
): MeasuredResult =
    AstroObs.refractionShellFromApparent(apparentZenith, index, radiusRatio)

/**
 * Refraction shell from apparent through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_shell_from_apparent_propagate
 */
fun refractionShellFromApparentPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.refractionShellFromApparentPropagate(values, stdDevs, correlation)

/**
 * Refraction shell from true with measured inputs, independent.
 * @param trueZenith measured true zenith
 * @param index measured index
 * @param radiusRatio measured radius ratio
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun refractionShellFromTrue(
    trueZenith: Measured,
    index: Measured,
    radiusRatio: Measured,
): MeasuredResult =
    AstroObs.refractionShellFromTrue(trueZenith, index, radiusRatio)

/**
 * Refraction shell from true through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_refraction_shell_from_true_propagate
 */
fun refractionShellFromTruePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.refractionShellFromTruePropagate(values, stdDevs, correlation)

/**
 * Dawes limit with measured inputs, independent.
 * @param aperture measured aperture
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun dawesLimit(aperture: Measured): MeasuredResult =
    AstroObs.dawesLimit(aperture)

/**
 * Dawes limit through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dawes_limit_propagate
 */
fun dawesLimitPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.dawesLimitPropagate(values, stdDevs, correlation)

/**
 * Seeing fwhm fried with measured inputs, independent.
 * @param wavelength measured wavelength
 * @param r0 measured r0
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun seeingFwhmFried(wavelength: Measured, r0: Measured): MeasuredResult =
    AstroObs.seeingFwhmFried(wavelength, r0)

/**
 * Seeing fwhm fried through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_seeing_fwhm_fried_propagate
 */
fun seeingFwhmFriedPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.seeingFwhmFriedPropagate(values, stdDevs, correlation)

/**
 * Seeing fwhm power with measured inputs, independent.
 * @param fwhmRef measured fwhm ref
 * @param wavelength measured wavelength
 * @param referenceWavelength measured reference wavelength
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun seeingFwhmPower(
    fwhmRef: Measured,
    wavelength: Measured,
    referenceWavelength: Measured,
): MeasuredResult =
    AstroObs.seeingFwhmPower(fwhmRef, wavelength, referenceWavelength)

/**
 * Seeing fwhm power through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_seeing_fwhm_power_propagate
 */
fun seeingFwhmPowerPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.seeingFwhmPowerPropagate(values, stdDevs, correlation)

/**
 * Signal to noise with measured inputs, independent.
 * @param sourceRate measured source rate
 * @param skyRate measured sky rate
 * @param darkRate measured dark rate
 * @param readNoise measured read noise
 * @param pixels measured pixels
 * @param exposure measured exposure
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun signalToNoise(
    sourceRate: Measured,
    skyRate: Measured,
    darkRate: Measured,
    readNoise: Measured,
    pixels: Measured,
    exposure: Measured,
): MeasuredResult =
    AstroObs.signalToNoise(sourceRate, skyRate, darkRate, readNoise, pixels, exposure)

/**
 * Signal to noise through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_signal_to_noise_propagate
 */
fun signalToNoisePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.signalToNoisePropagate(values, stdDevs, correlation)

/**
 * Exposure time with measured inputs, independent.
 * @param snr measured snr
 * @param sourceRate measured source rate
 * @param skyRate measured sky rate
 * @param darkRate measured dark rate
 * @param readNoise measured read noise
 * @param pixels measured pixels
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun exposureTime(
    snr: Measured,
    sourceRate: Measured,
    skyRate: Measured,
    darkRate: Measured,
    readNoise: Measured,
    pixels: Measured,
): MeasuredResult =
    AstroObs.exposureTime(snr, sourceRate, skyRate, darkRate, readNoise, pixels)

/**
 * Exposure time through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_exposure_time_propagate
 */
fun exposureTimePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.exposureTimePropagate(values, stdDevs, correlation)

/**
 * Limiting source rate with measured inputs, independent.
 * @param snr measured snr
 * @param exposure measured exposure
 * @param skyRate measured sky rate
 * @param darkRate measured dark rate
 * @param readNoise measured read noise
 * @param pixels measured pixels
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun limitingSourceRate(
    snr: Measured,
    exposure: Measured,
    skyRate: Measured,
    darkRate: Measured,
    readNoise: Measured,
    pixels: Measured,
): MeasuredResult =
    AstroObs.limitingSourceRate(snr, exposure, skyRate, darkRate, readNoise, pixels)

/**
 * Limiting source rate through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_limiting_source_rate_propagate
 */
fun limitingSourceRatePropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.limitingSourceRatePropagate(values, stdDevs, correlation)

/**
 * Signal to noise ccd with measured inputs, independent.
 * @param sourceRate measured source rate
 * @param skyRate measured sky rate
 * @param darkRate measured dark rate
 * @param readNoise measured read noise
 * @param digitizationNoise measured digitization noise
 * @param pixels measured pixels
 * @param skyPixels measured sky pixels
 * @param exposure measured exposure
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun signalToNoiseCcd(
    sourceRate: Measured,
    skyRate: Measured,
    darkRate: Measured,
    readNoise: Measured,
    digitizationNoise: Measured,
    pixels: Measured,
    skyPixels: Measured,
    exposure: Measured,
): MeasuredResult =
    AstroObs.signalToNoiseCcd(sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure)

/**
 * Signal to noise ccd through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_signal_to_noise_ccd_propagate
 */
fun signalToNoiseCcdPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.signalToNoiseCcdPropagate(values, stdDevs, correlation)

/**
 * Exposure time ccd with measured inputs, independent.
 * @param snr measured snr
 * @param sourceRate measured source rate
 * @param skyRate measured sky rate
 * @param darkRate measured dark rate
 * @param readNoise measured read noise
 * @param digitizationNoise measured digitization noise
 * @param pixels measured pixels
 * @param skyPixels measured sky pixels
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun exposureTimeCcd(
    snr: Measured,
    sourceRate: Measured,
    skyRate: Measured,
    darkRate: Measured,
    readNoise: Measured,
    digitizationNoise: Measured,
    pixels: Measured,
    skyPixels: Measured,
): MeasuredResult =
    AstroObs.exposureTimeCcd(snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)

/**
 * Exposure time ccd through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_exposure_time_ccd_propagate
 */
fun exposureTimeCcdPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.exposureTimeCcdPropagate(values, stdDevs, correlation)

/**
 * Limiting source rate ccd with measured inputs, independent.
 * @param snr measured snr
 * @param exposure measured exposure
 * @param skyRate measured sky rate
 * @param darkRate measured dark rate
 * @param readNoise measured read noise
 * @param digitizationNoise measured digitization noise
 * @param pixels measured pixels
 * @param skyPixels measured sky pixels
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun limitingSourceRateCcd(
    snr: Measured,
    exposure: Measured,
    skyRate: Measured,
    darkRate: Measured,
    readNoise: Measured,
    digitizationNoise: Measured,
    pixels: Measured,
    skyPixels: Measured,
): MeasuredResult =
    AstroObs.limitingSourceRateCcd(snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)

/**
 * Limiting source rate ccd through the C propagation call.
 * @param values input values in the plain argument order
 * @param stdDevs input standard deviations in the same order
 * @param correlation row-major correlation matrix as rows, or null for independent inputs
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_limiting_source_rate_ccd_propagate
 */
fun limitingSourceRateCcdPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>? = null,
): MeasuredResult =
    AstroObs.limitingSourceRateCcdPropagate(values, stdDevs, correlation)

/**
 * The ab_magnitude function with the settings of the library.
 * @param settings the settings
 * @param fluxDensity input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_ab_magnitude_with
 */
fun abMagnitude(fluxDensity: Double, settings: Settings): Double =
    AstroObs.abMagnitude(fluxDensity, settings)

/**
 * The flux_density_from_ab function with the settings of the library.
 * @param settings the settings
 * @param magnitude input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_density_from_ab_with
 */
fun fluxDensityFromAb(magnitude: Double, settings: Settings): Double =
    AstroObs.fluxDensityFromAb(magnitude, settings)

/**
 * The st_magnitude function with the settings of the library.
 * @param settings the settings
 * @param fluxDensity input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_st_magnitude_with
 */
fun stMagnitude(fluxDensity: Double, settings: Settings): Double =
    AstroObs.stMagnitude(fluxDensity, settings)

/**
 * The flux_density_from_st function with the settings of the library.
 * @param settings the settings
 * @param magnitude input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_flux_density_from_st_with
 */
fun fluxDensityFromSt(magnitude: Double, settings: Settings): Double =
    AstroObs.fluxDensityFromSt(magnitude, settings)

/**
 * The air_refractivity function with the settings of the library.
 * @param settings the settings
 * @param vacuumWavelength input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_air_refractivity_with
 */
fun airRefractivity(vacuumWavelength: Double, settings: Settings): Double =
    AstroObs.airRefractivity(vacuumWavelength, settings)

/**
 * The air_wavelength_from_vacuum function with the settings of the library.
 * @param settings the settings
 * @param vacuumWavelength input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_air_wavelength_from_vacuum_with
 */
fun airWavelengthFromVacuum(vacuumWavelength: Double, settings: Settings): Double =
    AstroObs.airWavelengthFromVacuum(vacuumWavelength, settings)

/**
 * The vacuum_wavelength_from_air function with the settings of the library.
 * @param settings the settings
 * @param airWavelength input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_vacuum_wavelength_from_air_with
 */
fun vacuumWavelengthFromAir(airWavelength: Double, settings: Settings): Double =
    AstroObs.vacuumWavelengthFromAir(airWavelength, settings)

/**
 * The velocity_from_redshift function with the settings of the library.
 * @param settings the settings
 * @param redshift input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_velocity_from_redshift_with
 */
fun velocityFromRedshift(redshift: Double, settings: Settings): Double =
    AstroObs.velocityFromRedshift(redshift, settings)

/**
 * The redshift_from_velocity function with the settings of the library.
 * @param settings the settings
 * @param velocityKmS input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_redshift_from_velocity_with
 */
fun redshiftFromVelocity(velocityKmS: Double, settings: Settings): Double =
    AstroObs.redshiftFromVelocity(velocityKmS, settings)

/**
 * The velocity_from_wavelength function with the settings of the library.
 * @param settings the settings
 * @param wavelength input of the C function
 * @param restWavelength input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_velocity_from_wavelength_with
 */
fun velocityFromWavelength(
    wavelength: Double,
    restWavelength: Double,
    settings: Settings,
): Double =
    AstroObs.velocityFromWavelength(wavelength, restWavelength, settings)

/**
 * The dust_extinction_ratio function with the settings of the library.
 * @param settings the settings
 * @param wavelengthUm input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dust_extinction_ratio_with
 */
fun dustExtinctionRatio(wavelengthUm: Double, settings: Settings): Double =
    AstroObs.dustExtinctionRatio(wavelengthUm, settings)

/**
 * The dust_extinction_coefficient function with the settings of the library.
 * @param settings the settings
 * @param wavelengthUm input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dust_extinction_coefficient_with
 */
fun dustExtinctionCoefficient(wavelengthUm: Double, settings: Settings): Double =
    AstroObs.dustExtinctionCoefficient(wavelengthUm, settings)

/**
 * The dust_extinction_magnitude function with the settings of the library.
 * @param settings the settings
 * @param wavelengthUm input of the C function
 * @param colourExcess input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dust_extinction_magnitude_with
 */
fun dustExtinctionMagnitude(
    wavelengthUm: Double,
    colourExcess: Double,
    settings: Settings,
): Double =
    AstroObs.dustExtinctionMagnitude(wavelengthUm, colourExcess, settings)

/**
 * Dust extinction magnitude with the settings and a measured colour excess.
 * @param wavelengthUm wavelength, exact
 * @param colourExcess measured colour excess
 * @param settings the settings
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun dustExtinctionMagnitude(
    wavelengthUm: Double,
    colourExcess: Measured,
    settings: Settings,
): MeasuredResult =
    AstroObs.dustExtinctionMagnitude(wavelengthUm, colourExcess, settings)

/**
 * Dust extinction magnitude with the settings through the C propagation call.
 * @param wavelengthUm wavelength, exact
 * @param values colour excess value
 * @param stdDevs colour excess standard deviation
 * @param correlation correlation matrix as rows, or null
 * @param settings the settings
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dust_extinction_magnitude_with_propagate
 */
fun dustExtinctionMagnitudePropagate(
    wavelengthUm: Double,
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>,
    settings: Settings,
): MeasuredResult =
    AstroObs.dustExtinctionMagnitudePropagate(wavelengthUm, values, stdDevs, correlation, settings)

/**
 * Stellar colour excess with the settings and a measured nebular colour excess.
 * @param nebularColourExcess measured nebular colour excess
 * @param settings the settings
 * @return value, uncertainty, gradient and warnings
 * @throws AstroObsException when the C library rejects an input or has no result
 */
fun stellarColourExcess(nebularColourExcess: Measured, settings: Settings): MeasuredResult =
    AstroObs.stellarColourExcess(nebularColourExcess, settings)

/**
 * Stellar colour excess with the settings through the C propagation call.
 * @param values nebular colour excess value
 * @param stdDevs nebular colour excess standard deviation
 * @param correlation correlation matrix as rows, or null
 * @param settings the settings
 * @return value, uncertainty, gradient and warnings
 * or the output is unavailable
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_stellar_colour_excess_with_propagate
 */
fun stellarColourExcessPropagate(
    values: DoubleArray,
    stdDevs: DoubleArray,
    correlation: Array<DoubleArray>,
    settings: Settings,
): MeasuredResult =
    AstroObs.stellarColourExcessPropagate(values, stdDevs, correlation, settings)

/**
 * The stellar_colour_excess function with the settings of the library.
 * @param settings the settings
 * @param nebularColourExcess input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_stellar_colour_excess_with
 */
fun stellarColourExcess(nebularColourExcess: Double, settings: Settings): Double =
    AstroObs.stellarColourExcess(nebularColourExcess, settings)

/**
 * The rayleigh_optical_depth function with the settings of the library.
 * @param settings the settings
 * @param tauRef input of the C function
 * @param wavelength input of the C function
 * @param wavelengthRef input of the C function
 * @param pressure input of the C function
 * @param pressureRef input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_rayleigh_optical_depth_with
 */
fun rayleighOpticalDepth(
    tauRef: Double,
    wavelength: Double,
    wavelengthRef: Double,
    pressure: Double,
    pressureRef: Double,
    settings: Settings,
): Double =
    AstroObs.rayleighOpticalDepth(tauRef, wavelength, wavelengthRef, pressure, pressureRef, settings)

/**
 * The dawes_limit function with the settings of the library.
 * @param settings the settings
 * @param aperture input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_dawes_limit_with
 */
fun dawesLimit(aperture: Double, settings: Settings): Double =
    AstroObs.dawesLimit(aperture, settings)

/**
 * The seeing_fwhm_fried function with the settings of the library.
 * @param settings the settings
 * @param wavelength input of the C function
 * @param r0 input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_seeing_fwhm_fried_with
 */
fun seeingFwhmFried(wavelength: Double, r0: Double, settings: Settings): Double =
    AstroObs.seeingFwhmFried(wavelength, r0, settings)

/**
 * The seeing_fwhm_power function with the settings of the library.
 * @param settings the settings
 * @param fwhmRef input of the C function
 * @param wavelength input of the C function
 * @param referenceWavelength input of the C function
 * @return the result
 * @throws AstroObsException when the C library rejects an input or has no result
 *
 * C function: rm_astroobs_seeing_fwhm_power_with
 */
fun seeingFwhmPower(
    fwhmRef: Double,
    wavelength: Double,
    referenceWavelength: Double,
    settings: Settings,
): Double =
    AstroObs.seeingFwhmPower(fwhmRef, wavelength, referenceWavelength, settings)
