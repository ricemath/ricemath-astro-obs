// DO NOT EDIT: written by tools/gen_swift.py from the C headers.

import CRiceMathAstroObs

/// Call the C function `rm_astroobs_airmass_plane_parallel`. Result: dimensionless.
public func airmassPlaneParallel(zenith: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_plane_parallel(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_plane_parallel_f32`. Result: dimensionless.
public func airmassPlaneParallel(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_plane_parallel_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_spherical`. Result: dimensionless.
public func airmassSpherical(zenith: Double, radiusRatio: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_spherical(zenith, radiusRatio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_spherical_f32`. Result: dimensionless.
public func airmassSpherical(zenith: Float, radiusRatio: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_spherical_f32(zenith, radiusRatio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_exponential`. Result: dimensionless.
public func airmassExponential(zenith: Double, radiusRatio: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_exponential(zenith, radiusRatio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_exponential_f32`. Result: dimensionless.
public func airmassExponential(zenith: Float, radiusRatio: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_exponential_f32(zenith, radiusRatio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_young_irvine`. Result: dimensionless.
public func airmassYoungIrvine(zenith: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_young_irvine(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_young_irvine_f32`. Result: dimensionless.
public func airmassYoungIrvine(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_young_irvine_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_hardie`. Result: dimensionless.
public func airmassHardie(zenith: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_hardie(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_hardie_f32`. Result: dimensionless.
public func airmassHardie(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_hardie_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_rozenberg`. Result: dimensionless.
public func airmassRozenberg(zenith: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_rozenberg(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_rozenberg_f32`. Result: dimensionless.
public func airmassRozenberg(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_rozenberg_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_kasten_young`. Result: dimensionless.
public func airmassKastenYoung(zenith: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_kasten_young(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_kasten_young_f32`. Result: dimensionless.
public func airmassKastenYoung(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_kasten_young_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_young`. Result: dimensionless.
public func airmassYoung(zenith: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_young(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_young_f32`. Result: dimensionless.
public func airmassYoung(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_young_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_pickering`. Result: dimensionless.
public func airmassPickering(zenith: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_pickering(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_pickering_f32`. Result: dimensionless.
public func airmassPickering(zenith: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_pickering_f32(zenith, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_from_apparent`. Result: radians.
public func refractionFromApparent(apparentZenith: Double, index: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_from_apparent(apparentZenith, index, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_from_apparent_f32`. Result: radians.
public func refractionFromApparent(apparentZenith: Float, index: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_from_apparent_f32(apparentZenith, index, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_from_true`. Result: radians.
public func refractionFromTrue(trueZenith: Double, index: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_from_true(trueZenith, index, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_from_true_f32`. Result: radians.
public func refractionFromTrue(trueZenith: Float, index: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_from_true_f32(trueZenith, index, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_differential_refraction`. Result: radians.
public func differentialRefraction(trueZenith: Double, index1: Double, index2: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_differential_refraction(trueZenith, index1, index2, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_differential_refraction_f32`. Result: radians.
public func differentialRefraction(trueZenith: Float, index1: Float, index2: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_differential_refraction_f32(trueZenith, index1, index2, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_tan_series`. Result: radians.
public func refractionTanSeries(apparentZenith: Double, a: Double, b: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_tan_series(apparentZenith, a, b, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_tan_series_f32`. Result: radians.
public func refractionTanSeries(apparentZenith: Float, a: Float, b: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_tan_series_f32(apparentZenith, a, b, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_zenith_distance`. Result: radians.
public func zenithDistance(hourAngle: Double, declination: Double, latitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_zenith_distance(hourAngle, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_zenith_distance_f32`. Result: radians.
public func zenithDistance(hourAngle: Float, declination: Float, latitude: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_zenith_distance_f32(hourAngle, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_parallactic_angle`. Result: radians.
public func parallacticAngle(hourAngle: Double, declination: Double, latitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_parallactic_angle(hourAngle, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_parallactic_angle_f32`. Result: radians.
public func parallacticAngle(hourAngle: Float, declination: Float, latitude: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_parallactic_angle_f32(hourAngle, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_hour_angle_at_zenith_distance`. Result: radians.
public func hourAngleAtZenithDistance(zenith: Double, declination: Double, latitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_hour_angle_at_zenith_distance(zenith, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_hour_angle_at_zenith_distance_f32`. Result: radians.
public func hourAngleAtZenithDistance(zenith: Float, declination: Float, latitude: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_hour_angle_at_zenith_distance_f32(zenith, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_observed_magnitude`. Result: magnitudes.
public func observedMagnitude(magnitude: Double, coefficient: Double, airmass: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_observed_magnitude(magnitude, coefficient, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_observed_magnitude_f32`. Result: magnitudes.
public func observedMagnitude(magnitude: Float, coefficient: Float, airmass: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_observed_magnitude_f32(magnitude, coefficient, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_extra_atmospheric_magnitude`. Result: magnitudes.
public func extraAtmosphericMagnitude(magnitude: Double, coefficient: Double, airmass: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_extra_atmospheric_magnitude(magnitude, coefficient, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_extra_atmospheric_magnitude_f32`. Result: magnitudes.
public func extraAtmosphericMagnitude(magnitude: Float, coefficient: Float, airmass: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_extra_atmospheric_magnitude_f32(magnitude, coefficient, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_transmission`. Result: dimensionless.
public func transmission(opticalDepth: Double, airmass: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_transmission(opticalDepth, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_transmission_f32`. Result: dimensionless.
public func transmission(opticalDepth: Float, airmass: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_transmission_f32(opticalDepth, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_extinction_from_optical_depth`. Result: magnitudes per airmass.
public func extinctionFromOpticalDepth(opticalDepth: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_extinction_from_optical_depth(opticalDepth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_extinction_from_optical_depth_f32`. Result: magnitudes per airmass.
public func extinctionFromOpticalDepth(opticalDepth: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_extinction_from_optical_depth_f32(opticalDepth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_optical_depth_from_extinction`. Result: dimensionless.
public func opticalDepthFromExtinction(coefficient: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_optical_depth_from_extinction(coefficient, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_optical_depth_from_extinction_f32`. Result: dimensionless.
public func opticalDepthFromExtinction(coefficient: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_optical_depth_from_extinction_f32(coefficient, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_from_flux_ratio`. Result: magnitudes.
public func magnitudeFromFluxRatio(ratio: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_from_flux_ratio(ratio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_from_flux_ratio_f32`. Result: magnitudes.
public func magnitudeFromFluxRatio(ratio: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_from_flux_ratio_f32(ratio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_ratio_from_magnitude`. Result: dimensionless.
public func fluxRatioFromMagnitude(magnitudeDifference: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_ratio_from_magnitude(magnitudeDifference, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_ratio_from_magnitude_f32`. Result: dimensionless.
public func fluxRatioFromMagnitude(magnitudeDifference: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_ratio_from_magnitude_f32(magnitudeDifference, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_sum`. Result: magnitudes.
public func magnitudeSum(magnitude1: Double, magnitude2: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_sum(magnitude1, magnitude2, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_sum_f32`. Result: magnitudes.
public func magnitudeSum(magnitude1: Float, magnitude2: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_sum_f32(magnitude1, magnitude2, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_distance_modulus`. Result: magnitudes.
public func distanceModulus(distancePc: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_distance_modulus(distancePc, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_distance_modulus_f32`. Result: magnitudes.
public func distanceModulus(distancePc: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_distance_modulus_f32(distancePc, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_distance_from_modulus`. Result: parsecs.
public func distanceFromModulus(modulus: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_distance_from_modulus(modulus, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_distance_from_modulus_f32`. Result: parsecs.
public func distanceFromModulus(modulus: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_distance_from_modulus_f32(modulus, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_absolute_magnitude`. Result: magnitudes.
public func absoluteMagnitude(magnitude: Double, distancePc: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_absolute_magnitude(magnitude, distancePc, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_absolute_magnitude_f32`. Result: magnitudes.
public func absoluteMagnitude(magnitude: Float, distancePc: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_absolute_magnitude_f32(magnitude, distancePc, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_per_pixel`. Result: magnitudes (brightness and pixel area use the same solid-angle unit).
public func magnitudePerPixel(surfaceBrightness: Double, pixelArea: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_per_pixel(surfaceBrightness, pixelArea, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_per_pixel_f32`. Result: magnitudes (brightness and pixel area use the same solid-angle unit).
public func magnitudePerPixel(surfaceBrightness: Float, pixelArea: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_per_pixel_f32(surfaceBrightness, pixelArea, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_count_rate`. Result: counts per time unit of the zero point.
public func countRate(magnitude: Double, zeroPoint: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_count_rate(magnitude, zeroPoint, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_count_rate_f32`. Result: counts per time unit of the zero point.
public func countRate(magnitude: Float, zeroPoint: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_count_rate_f32(magnitude, zeroPoint, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ab_magnitude`. Result: magnitudes (flux density in Jy).
public func abMagnitude(fluxDensity: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ab_magnitude(fluxDensity, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ab_magnitude_f32`. Result: magnitudes (flux density in Jy).
public func abMagnitude(fluxDensity: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ab_magnitude_f32(fluxDensity, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_density_from_ab`. Result: Jy.
public func fluxDensityFromAb(magnitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_density_from_ab(magnitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_density_from_ab_f32`. Result: Jy.
public func fluxDensityFromAb(magnitude: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_density_from_ab_f32(magnitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_st_magnitude`. Result: magnitudes (flux density in erg s^-1 cm^-2 A^-1).
public func stMagnitude(fluxDensity: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_st_magnitude(fluxDensity, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_st_magnitude_f32`. Result: magnitudes (flux density in erg s^-1 cm^-2 A^-1).
public func stMagnitude(fluxDensity: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_st_magnitude_f32(fluxDensity, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_density_from_st`. Result: erg s^-1 cm^-2 A^-1.
public func fluxDensityFromSt(magnitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_density_from_st(magnitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_density_from_st_f32`. Result: erg s^-1 cm^-2 A^-1.
public func fluxDensityFromSt(magnitude: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_density_from_st_f32(magnitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_nu_from_lambda`. Result: Jy (input in erg s^-1 cm^-2 A^-1, wavelength in angstrom).
public func fluxNuFromLambda(fluxDensity: Double, wavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_nu_from_lambda(fluxDensity, wavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_nu_from_lambda_f32`. Result: Jy (input in erg s^-1 cm^-2 A^-1, wavelength in angstrom).
public func fluxNuFromLambda(fluxDensity: Float, wavelength: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_nu_from_lambda_f32(fluxDensity, wavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_lambda_from_nu`. Result: erg s^-1 cm^-2 A^-1 (input in Jy, wavelength in angstrom).
public func fluxLambdaFromNu(fluxDensity: Double, wavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_lambda_from_nu(fluxDensity, wavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_lambda_from_nu_f32`. Result: erg s^-1 cm^-2 A^-1 (input in Jy, wavelength in angstrom).
public func fluxLambdaFromNu(fluxDensity: Float, wavelength: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_lambda_from_nu_f32(fluxDensity, wavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_plate_scale`. Result: radians per length unit.
public func plateScale(focalLength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_plate_scale(focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_plate_scale_f32`. Result: radians per length unit.
public func plateScale(focalLength: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_plate_scale_f32(focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_angular_size`. Result: radians (size and focal length in the same unit).
public func angularSize(size: Double, focalLength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_angular_size(size, focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_angular_size_f32`. Result: radians (size and focal length in the same unit).
public func angularSize(size: Float, focalLength: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_angular_size_f32(size, focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_size_from_angle`. Result: the focal length unit (angle in radians).
public func sizeFromAngle(angle: Double, focalLength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_size_from_angle(angle, focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_size_from_angle_f32`. Result: the focal length unit (angle in radians).
public func sizeFromAngle(angle: Float, focalLength: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_size_from_angle_f32(angle, focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_focal_plane_angle`. Result: radians (offset and focal length in the same unit).
public func focalPlaneAngle(offset: Double, focalLength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_focal_plane_angle(offset, focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_focal_plane_angle_f32`. Result: radians (offset and focal length in the same unit).
public func focalPlaneAngle(offset: Float, focalLength: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_focal_plane_angle_f32(offset, focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_focal_plane_offset`. Result: the focal length unit (angle in radians).
public func focalPlaneOffset(angle: Double, focalLength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_focal_plane_offset(angle, focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_focal_plane_offset_f32`. Result: the focal length unit (angle in radians).
public func focalPlaneOffset(angle: Float, focalLength: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_focal_plane_offset_f32(angle, focalLength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_diffraction_limit`. Result: radians (wavelength and aperture in the same unit).
public func diffractionLimit(wavelength: Double, aperture: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_diffraction_limit(wavelength, aperture, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_diffraction_limit_f32`. Result: radians (wavelength and aperture in the same unit).
public func diffractionLimit(wavelength: Float, aperture: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_diffraction_limit_f32(wavelength, aperture, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_dawes_limit`. Result: radians (aperture in millimetres).
public func dawesLimit(aperture: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_dawes_limit(aperture, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_dawes_limit_f32`. Result: radians (aperture in millimetres).
public func dawesLimit(aperture: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_dawes_limit_f32(aperture, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_seeing_fwhm_fried`. Result: radians (wavelength and r0 in the same length unit).
public func seeingFwhmFried(wavelength: Double, r0: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_seeing_fwhm_fried(wavelength, r0, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_seeing_fwhm_fried_f32`. Result: radians (wavelength and r0 in the same length unit).
public func seeingFwhmFried(wavelength: Float, r0: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_seeing_fwhm_fried_f32(wavelength, r0, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_seeing_fwhm_power`. Result: radians (reference FWHM in radians; the two wavelengths in the same length unit).
public func seeingFwhmPower(fwhmRef: Double, wavelength: Double, referenceWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_seeing_fwhm_power(fwhmRef, wavelength, referenceWavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_seeing_fwhm_power_f32`. Result: radians (reference FWHM in radians; the two wavelengths in the same length unit).
public func seeingFwhmPower(fwhmRef: Float, wavelength: Float, referenceWavelength: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_seeing_fwhm_power_f32(fwhmRef, wavelength, referenceWavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_signal_to_noise`. Result: dimensionless (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel, exposure in that time unit).
public func signalToNoise(sourceRate: Double, skyRate: Double, darkRate: Double, readNoise: Double, pixels: Double, exposure: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_signal_to_noise(sourceRate, skyRate, darkRate, readNoise, pixels, exposure, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_signal_to_noise_f32`. Result: dimensionless (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel, exposure in that time unit).
public func signalToNoise(sourceRate: Float, skyRate: Float, darkRate: Float, readNoise: Float, pixels: Float, exposure: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_signal_to_noise_f32(sourceRate, skyRate, darkRate, readNoise, pixels, exposure, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_exposure_time`. Result: the rate time unit (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel).
public func exposureTime(snr: Double, sourceRate: Double, skyRate: Double, darkRate: Double, readNoise: Double, pixels: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_exposure_time(snr, sourceRate, skyRate, darkRate, readNoise, pixels, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_exposure_time_f32`. Result: the rate time unit (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel).
public func exposureTime(snr: Float, sourceRate: Float, skyRate: Float, darkRate: Float, readNoise: Float, pixels: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_exposure_time_f32(snr, sourceRate, skyRate, darkRate, readNoise, pixels, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_limiting_source_rate`. Result: electrons per exposure time unit (sky and dark rates per pixel, noise in electrons per pixel).
public func limitingSourceRate(snr: Double, exposure: Double, skyRate: Double, darkRate: Double, readNoise: Double, pixels: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_limiting_source_rate(snr, exposure, skyRate, darkRate, readNoise, pixels, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_limiting_source_rate_f32`. Result: electrons per exposure time unit (sky and dark rates per pixel, noise in electrons per pixel).
public func limitingSourceRate(snr: Float, exposure: Float, skyRate: Float, darkRate: Float, readNoise: Float, pixels: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_limiting_source_rate_f32(snr, exposure, skyRate, darkRate, readNoise, pixels, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_langley_fit`. Result: magnitudes per airmass and magnitudes.
public func langleyFit(airmass: [Double], magnitude: [Double]) throws -> LineFit {
    let safe_airmass = airmass.isEmpty ? [0.0] : airmass
    let safe_magnitude = magnitude.isEmpty ? [0.0] : magnitude
    var out = rm_astroobs_line_fit()
    var detail = rm_astroobs_error_detail()
    let code = safe_airmass.withUnsafeBufferPointer { p_airmass in
        safe_magnitude.withUnsafeBufferPointer { p_magnitude in
            rm_astroobs_langley_fit(p_airmass.baseAddress, airmass.count, p_magnitude.baseAddress, magnitude.count, &out, &detail)
        }
    }
    try check(code, detail)
    return LineFit(slope: out.slope, intercept: out.intercept)
}

/// Call the C function `rm_astroobs_langley_fit_f32`. Result: magnitudes per airmass and magnitudes.
public func langleyFit(airmass: [Float], magnitude: [Float]) throws -> LineFitF32 {
    let safe_airmass = airmass.isEmpty ? [0] : airmass
    let safe_magnitude = magnitude.isEmpty ? [0] : magnitude
    var out = rm_astroobs_line_fit_f32()
    var detail = rm_astroobs_error_detail()
    let code = safe_airmass.withUnsafeBufferPointer { p_airmass in
        safe_magnitude.withUnsafeBufferPointer { p_magnitude in
            rm_astroobs_langley_fit_f32(p_airmass.baseAddress, airmass.count, p_magnitude.baseAddress, magnitude.count, &out, &detail)
        }
    }
    try check(code, detail)
    return LineFitF32(slope: out.slope, intercept: out.intercept)
}

/// Call the C function `rm_astroobs_optical_depth_power_law`. Result: dimensionless.
public func opticalDepthPowerLaw(tauRef: Double, wavelength: Double, wavelengthRef: Double, exponent: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_optical_depth_power_law(tauRef, wavelength, wavelengthRef, exponent, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_optical_depth_power_law_f32`. Result: dimensionless.
public func opticalDepthPowerLaw(tauRef: Float, wavelength: Float, wavelengthRef: Float, exponent: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_optical_depth_power_law_f32(tauRef, wavelength, wavelengthRef, exponent, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_angstrom_exponent`. Result: dimensionless.
public func angstromExponent(tau1: Double, wavelength1: Double, tau2: Double, wavelength2: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_angstrom_exponent(tau1, wavelength1, tau2, wavelength2, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_angstrom_exponent_f32`. Result: dimensionless.
public func angstromExponent(tau1: Float, wavelength1: Float, tau2: Float, wavelength2: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_angstrom_exponent_f32(tau1, wavelength1, tau2, wavelength2, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_rayleigh_optical_depth`. Result: dimensionless.
public func rayleighOpticalDepth(tauRef: Double, wavelength: Double, wavelengthRef: Double, pressure: Double, pressureRef: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_rayleigh_optical_depth(tauRef, wavelength, wavelengthRef, pressure, pressureRef, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_rayleigh_optical_depth_f32`. Result: dimensionless.
public func rayleighOpticalDepth(tauRef: Float, wavelength: Float, wavelengthRef: Float, pressure: Float, pressureRef: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_rayleigh_optical_depth_f32(tauRef, wavelength, wavelengthRef, pressure, pressureRef, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_zenith_distance_rate`. Result: radians per radian of hour angle.
public func zenithDistanceRate(hourAngle: Double, declination: Double, latitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_zenith_distance_rate(hourAngle, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_zenith_distance_rate_f32`. Result: radians per radian of hour angle.
public func zenithDistanceRate(hourAngle: Float, declination: Float, latitude: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_zenith_distance_rate_f32(hourAngle, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_parallactic_angle_rate`. Result: radians per radian of hour angle.
public func parallacticAngleRate(hourAngle: Double, declination: Double, latitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_parallactic_angle_rate(hourAngle, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_parallactic_angle_rate_f32`. Result: radians per radian of hour angle.
public func parallacticAngleRate(hourAngle: Float, declination: Float, latitude: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_parallactic_angle_rate_f32(hourAngle, declination, latitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_surface_brightness`. Result: magnitudes.
public func surfaceBrightness(magnitude: Double, pixelArea: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_surface_brightness(magnitude, pixelArea, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_surface_brightness_f32`. Result: magnitudes.
public func surfaceBrightness(magnitude: Float, pixelArea: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_surface_brightness_f32(magnitude, pixelArea, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_apparent_magnitude`. Result: magnitudes.
public func apparentMagnitude(absolute: Double, distancePc: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_apparent_magnitude(absolute, distancePc, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_apparent_magnitude_f32`. Result: magnitudes.
public func apparentMagnitude(absolute: Float, distancePc: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_apparent_magnitude_f32(absolute, distancePc, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_error_from_snr`. Result: magnitudes.
public func magnitudeErrorFromSnr(snr: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_error_from_snr(snr, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_error_from_snr_f32`. Result: magnitudes.
public func magnitudeErrorFromSnr(snr: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_error_from_snr_f32(snr, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_shell_from_apparent`. Result: radians.
public func refractionShellFromApparent(apparentZenith: Double, index: Double, radiusRatio: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_shell_from_apparent(apparentZenith, index, radiusRatio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_shell_from_apparent_f32`. Result: radians.
public func refractionShellFromApparent(apparentZenith: Float, index: Float, radiusRatio: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_shell_from_apparent_f32(apparentZenith, index, radiusRatio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_shell_from_true`. Result: radians.
public func refractionShellFromTrue(trueZenith: Double, index: Double, radiusRatio: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_shell_from_true(trueZenith, index, radiusRatio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_refraction_shell_from_true_f32`. Result: radians.
public func refractionShellFromTrue(trueZenith: Float, index: Float, radiusRatio: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_shell_from_true_f32(trueZenith, index, radiusRatio, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_signal_to_noise_ccd`. Result: dimensionless.
public func signalToNoiseCcd(sourceRate: Double, skyRate: Double, darkRate: Double, readNoise: Double, digitizationNoise: Double, pixels: Double, skyPixels: Double, exposure: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_signal_to_noise_ccd(sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_signal_to_noise_ccd_f32`. Result: dimensionless.
public func signalToNoiseCcd(sourceRate: Float, skyRate: Float, darkRate: Float, readNoise: Float, digitizationNoise: Float, pixels: Float, skyPixels: Float, exposure: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_signal_to_noise_ccd_f32(sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_exposure_time_ccd`. Result: the rate time unit.
public func exposureTimeCcd(snr: Double, sourceRate: Double, skyRate: Double, darkRate: Double, readNoise: Double, digitizationNoise: Double, pixels: Double, skyPixels: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_exposure_time_ccd(snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_exposure_time_ccd_f32`. Result: the rate time unit.
public func exposureTimeCcd(snr: Float, sourceRate: Float, skyRate: Float, darkRate: Float, readNoise: Float, digitizationNoise: Float, pixels: Float, skyPixels: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_exposure_time_ccd_f32(snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_limiting_source_rate_ccd`. Result: electrons per time unit.
public func limitingSourceRateCcd(snr: Double, exposure: Double, skyRate: Double, darkRate: Double, readNoise: Double, digitizationNoise: Double, pixels: Double, skyPixels: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_limiting_source_rate_ccd(snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_limiting_source_rate_ccd_f32`. Result: electrons per time unit.
public func limitingSourceRateCcd(snr: Float, exposure: Float, skyRate: Float, darkRate: Float, readNoise: Float, digitizationNoise: Float, pixels: Float, skyPixels: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_limiting_source_rate_ccd_f32(snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_optical_depth_from_table`. Result: dimensionless (cross sections in cm^2 per molecule, ozone column in Dobson units).
public func ozoneOpticalDepthFromTable(wavelengths: [Double], crossSections: [Double], wavelength: Double, dobson: Double) throws -> Double {
    let safe_wavelengths = wavelengths.isEmpty ? [0.0] : wavelengths
    let safe_crossSections = crossSections.isEmpty ? [0.0] : crossSections
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = safe_wavelengths.withUnsafeBufferPointer { p_wavelengths in
        safe_crossSections.withUnsafeBufferPointer { p_crossSections in
            rm_astroobs_ozone_optical_depth_from_table(p_wavelengths.baseAddress, wavelengths.count, p_crossSections.baseAddress, crossSections.count, wavelength, dobson, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_optical_depth_from_table_f32`. Result: dimensionless (cross sections in cm^2 per molecule, ozone column in Dobson units).
public func ozoneOpticalDepthFromTable(wavelengths: [Float], crossSections: [Float], wavelength: Float, dobson: Float) throws -> Float {
    let safe_wavelengths = wavelengths.isEmpty ? [0] : wavelengths
    let safe_crossSections = crossSections.isEmpty ? [0] : crossSections
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = safe_wavelengths.withUnsafeBufferPointer { p_wavelengths in
        safe_crossSections.withUnsafeBufferPointer { p_crossSections in
            rm_astroobs_ozone_optical_depth_from_table_f32(p_wavelengths.baseAddress, wavelengths.count, p_crossSections.baseAddress, crossSections.count, wavelength, dobson, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_cross_section_interpolated`. Result: cm^2 per molecule (wavelengths in any one unit, the same as the query).
public func ozoneCrossSectionInterpolated(wavelengths: [Double], crossSections: [Double], wavelength: Double) throws -> Double {
    let safe_wavelengths = wavelengths.isEmpty ? [0.0] : wavelengths
    let safe_crossSections = crossSections.isEmpty ? [0.0] : crossSections
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = safe_wavelengths.withUnsafeBufferPointer { p_wavelengths in
        safe_crossSections.withUnsafeBufferPointer { p_crossSections in
            rm_astroobs_ozone_cross_section_interpolated(p_wavelengths.baseAddress, wavelengths.count, p_crossSections.baseAddress, crossSections.count, wavelength, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_cross_section_interpolated_f32`. Result: cm^2 per molecule (wavelengths in any one unit, the same as the query).
public func ozoneCrossSectionInterpolated(wavelengths: [Float], crossSections: [Float], wavelength: Float) throws -> Float {
    let safe_wavelengths = wavelengths.isEmpty ? [0] : wavelengths
    let safe_crossSections = crossSections.isEmpty ? [0] : crossSections
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = safe_wavelengths.withUnsafeBufferPointer { p_wavelengths in
        safe_crossSections.withUnsafeBufferPointer { p_crossSections in
            rm_astroobs_ozone_cross_section_interpolated_f32(p_wavelengths.baseAddress, wavelengths.count, p_crossSections.baseAddress, crossSections.count, wavelength, &out, &detail)
        }
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_column_from_dobson`. Result: molecules per cm^2 (column in Dobson units).
public func ozoneColumnFromDobson(dobson: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_column_from_dobson(dobson, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_column_from_dobson_f32`. Result: molecules per cm^2 (column in Dobson units).
public func ozoneColumnFromDobson(dobson: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_column_from_dobson_f32(dobson, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_optical_depth`. Result: dimensionless (cross section in cm^2 per molecule, column in Dobson units).
public func ozoneOpticalDepth(crossSection: Double, dobson: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_optical_depth(crossSection, dobson, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_optical_depth_f32`. Result: dimensionless (cross section in cm^2 per molecule, column in Dobson units).
public func ozoneOpticalDepth(crossSection: Float, dobson: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_optical_depth_f32(crossSection, dobson, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_extinction_magnitude`. Result: magnitudes.
public func ozoneExtinctionMagnitude(opticalDepth: Double, airmass: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_extinction_magnitude(opticalDepth, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_ozone_extinction_magnitude_f32`. Result: magnitudes.
public func ozoneExtinctionMagnitude(opticalDepth: Float, airmass: Float) throws -> Float {
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_extinction_magnitude_f32(opticalDepth, airmass, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_total`. Result: Combined magnitude in magnitudes.
public func magnitudeTotal(magnitudes: [Double]) throws -> Double {
    let safe_magnitudes = magnitudes.isEmpty ? [0.0] : magnitudes
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = safe_magnitudes.withUnsafeBufferPointer { p_magnitudes in
        rm_astroobs_magnitude_total(p_magnitudes.baseAddress, magnitudes.count, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_magnitude_total_f32`. Result: Combined magnitude in magnitudes.
public func magnitudeTotal(magnitudes: [Float]) throws -> Float {
    let safe_magnitudes = magnitudes.isEmpty ? [0] : magnitudes
    var out: Float = 0
    var detail = rm_astroobs_error_detail()
    let code = safe_magnitudes.withUnsafeBufferPointer { p_magnitudes in
        rm_astroobs_magnitude_total_f32(p_magnitudes.baseAddress, magnitudes.count, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_dust_extinction_ratio`. Result: dimensionless (wavelength in micrometre).
public func dustExtinctionRatio(curve: Int32, wavelengthUm: Double, rV: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_dust_extinction_ratio(curve, wavelengthUm, rV, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_dust_extinction_coefficient`. Result: dimensionless (wavelength in micrometre).
public func dustExtinctionCoefficient(curve: Int32, wavelengthUm: Double, rV: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_dust_extinction_coefficient(curve, wavelengthUm, rV, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_dust_extinction_magnitude`. Result: magnitudes (wavelength in micrometre).
public func dustExtinctionMagnitude(curve: Int32, wavelengthUm: Double, rV: Double, colourExcess: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_dust_extinction_magnitude(curve, wavelengthUm, rV, colourExcess, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_corrected_for_extinction`. Result: the unit of the flux.
public func fluxCorrectedForExtinction(flux: Double, extinctionMagnitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_corrected_for_extinction(flux, extinctionMagnitude, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_colour_excess_from_line_ratio`. Result: magnitudes.
public func colourExcessFromLineRatio(observedRatio: Double, intrinsicRatio: Double, kNumerator: Double, kDenominator: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_colour_excess_from_line_ratio(observedRatio, intrinsicRatio, kNumerator, kDenominator, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_stellar_colour_excess`. Result: magnitudes.
public func stellarColourExcess(nebularColourExcess: Double, stellarToNebular: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_stellar_colour_excess(nebularColourExcess, stellarToNebular, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_air_refractivity`. Result: dimensionless (vacuum wavelength in angstrom).
public func airRefractivity(`set`: Int32, vacuumWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_air_refractivity(`set`, vacuumWavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_air_wavelength_from_vacuum`. Result: angstrom.
public func airWavelengthFromVacuum(`set`: Int32, vacuumWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_air_wavelength_from_vacuum(`set`, vacuumWavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_vacuum_wavelength_from_air`. Result: angstrom.
public func vacuumWavelengthFromAir(`set`: Int32, airWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_vacuum_wavelength_from_air(`set`, airWavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_velocity_from_redshift`. Result: km/s.
public func velocityFromRedshift(convention: Int32, redshift: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_velocity_from_redshift(convention, redshift, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_redshift_from_velocity`. Result: dimensionless.
public func redshiftFromVelocity(convention: Int32, velocityKmS: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_redshift_from_velocity(convention, velocityKmS, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_velocity_from_wavelength`. Result: km/s (wavelengths in angstrom).
public func velocityFromWavelength(convention: Int32, wavelength: Double, restWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_velocity_from_wavelength(convention, wavelength, restWavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_line_width_km_s`. Result: km/s (width and wavelength in one unit).
public func lineWidthKmS(width: Double, wavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_line_width_km_s(width, wavelength, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_line_width_intrinsic`. Result: the unit of the widths.
public func lineWidthIntrinsic(observedWidth: Double, instrumentalWidth: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_line_width_intrinsic(observedWidth, instrumentalWidth, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_k_correction_power_law`. Result: magnitudes.
public func kCorrectionPowerLaw(redshift: Double, spectralIndex: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_k_correction_power_law(redshift, spectralIndex, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_log10_nu_l_nu`. Result: the log10 of nu L_nu in erg/s (flux density in Jy, wavelength in angstrom, distance in parsec).
public func log10NuLNu(fluxDensityJy: Double, wavelength: Double, luminosityDistancePc: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_log10_nu_l_nu(fluxDensityJy, wavelength, luminosityDistancePc, &out, &detail)
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_airmass_plane_parallel_u`.
public func airmassPlaneParallel(zenith: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_plane_parallel_u(zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_airmass_plane_parallel_f32_u`.
public func airmassPlaneParallel(zenith: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_plane_parallel_f32_u(zenith.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_airmass_spherical_u`.
public func airmassSpherical(zenith: Measured, radiusRatio: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_spherical_u(zenith.c, radiusRatio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_airmass_spherical_f32_u`.
public func airmassSpherical(zenith: MeasuredF32, radiusRatio: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_spherical_f32_u(zenith.c, radiusRatio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_airmass_exponential_u`.
public func airmassExponential(zenith: Measured, radiusRatio: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_exponential_u(zenith.c, radiusRatio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_airmass_exponential_f32_u`.
public func airmassExponential(zenith: MeasuredF32, radiusRatio: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_airmass_exponential_f32_u(zenith.c, radiusRatio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_observed_magnitude_u`.
public func observedMagnitude(magnitude: Measured, coefficient: Measured, airmass: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_observed_magnitude_u(magnitude.c, coefficient.c, airmass.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_observed_magnitude_f32_u`.
public func observedMagnitude(magnitude: MeasuredF32, coefficient: MeasuredF32, airmass: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_observed_magnitude_f32_u(magnitude.c, coefficient.c, airmass.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_extra_atmospheric_magnitude_u`.
public func extraAtmosphericMagnitude(magnitude: Measured, coefficient: Measured, airmass: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_extra_atmospheric_magnitude_u(magnitude.c, coefficient.c, airmass.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_extra_atmospheric_magnitude_f32_u`.
public func extraAtmosphericMagnitude(magnitude: MeasuredF32, coefficient: MeasuredF32, airmass: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_extra_atmospheric_magnitude_f32_u(magnitude.c, coefficient.c, airmass.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_transmission_u`.
public func transmission(opticalDepth: Measured, airmass: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_transmission_u(opticalDepth.c, airmass.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_transmission_f32_u`.
public func transmission(opticalDepth: MeasuredF32, airmass: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_transmission_f32_u(opticalDepth.c, airmass.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_extinction_from_optical_depth_u`.
public func extinctionFromOpticalDepth(opticalDepth: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_extinction_from_optical_depth_u(opticalDepth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_extinction_from_optical_depth_f32_u`.
public func extinctionFromOpticalDepth(opticalDepth: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_extinction_from_optical_depth_f32_u(opticalDepth.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_optical_depth_from_extinction_u`.
public func opticalDepthFromExtinction(coefficient: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_optical_depth_from_extinction_u(coefficient.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_optical_depth_from_extinction_f32_u`.
public func opticalDepthFromExtinction(coefficient: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_optical_depth_from_extinction_f32_u(coefficient.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_optical_depth_power_law_u`.
public func opticalDepthPowerLaw(tauRef: Measured, wavelength: Measured, wavelengthRef: Measured, exponent: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_optical_depth_power_law_u(tauRef.c, wavelength.c, wavelengthRef.c, exponent.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_optical_depth_power_law_f32_u`.
public func opticalDepthPowerLaw(tauRef: MeasuredF32, wavelength: MeasuredF32, wavelengthRef: MeasuredF32, exponent: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_optical_depth_power_law_f32_u(tauRef.c, wavelength.c, wavelengthRef.c, exponent.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_angstrom_exponent_u`.
public func angstromExponent(tau1: Measured, wavelength1: Measured, tau2: Measured, wavelength2: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_angstrom_exponent_u(tau1.c, wavelength1.c, tau2.c, wavelength2.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_angstrom_exponent_f32_u`.
public func angstromExponent(tau1: MeasuredF32, wavelength1: MeasuredF32, tau2: MeasuredF32, wavelength2: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_angstrom_exponent_f32_u(tau1.c, wavelength1.c, tau2.c, wavelength2.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_rayleigh_optical_depth_u`.
public func rayleighOpticalDepth(tauRef: Measured, wavelength: Measured, wavelengthRef: Measured, pressure: Measured, pressureRef: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_rayleigh_optical_depth_u(tauRef.c, wavelength.c, wavelengthRef.c, pressure.c, pressureRef.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_rayleigh_optical_depth_f32_u`.
public func rayleighOpticalDepth(tauRef: MeasuredF32, wavelength: MeasuredF32, wavelengthRef: MeasuredF32, pressure: MeasuredF32, pressureRef: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_rayleigh_optical_depth_f32_u(tauRef.c, wavelength.c, wavelengthRef.c, pressure.c, pressureRef.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_ab_magnitude_u`.
public func abMagnitude(fluxDensity: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ab_magnitude_u(fluxDensity.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_ab_magnitude_f32_u`.
public func abMagnitude(fluxDensity: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ab_magnitude_f32_u(fluxDensity.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_flux_density_from_ab_u`.
public func fluxDensityFromAb(magnitude: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_density_from_ab_u(magnitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_flux_density_from_ab_f32_u`.
public func fluxDensityFromAb(magnitude: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_density_from_ab_f32_u(magnitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_st_magnitude_u`.
public func stMagnitude(fluxDensity: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_st_magnitude_u(fluxDensity.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_st_magnitude_f32_u`.
public func stMagnitude(fluxDensity: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_st_magnitude_f32_u(fluxDensity.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_flux_density_from_st_u`.
public func fluxDensityFromSt(magnitude: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_density_from_st_u(magnitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_flux_density_from_st_f32_u`.
public func fluxDensityFromSt(magnitude: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_density_from_st_f32_u(magnitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_flux_nu_from_lambda_u`.
public func fluxNuFromLambda(fluxDensity: Measured, wavelength: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_nu_from_lambda_u(fluxDensity.c, wavelength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_flux_nu_from_lambda_f32_u`.
public func fluxNuFromLambda(fluxDensity: MeasuredF32, wavelength: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_nu_from_lambda_f32_u(fluxDensity.c, wavelength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_flux_lambda_from_nu_u`.
public func fluxLambdaFromNu(fluxDensity: Measured, wavelength: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_lambda_from_nu_u(fluxDensity.c, wavelength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_flux_lambda_from_nu_f32_u`.
public func fluxLambdaFromNu(fluxDensity: MeasuredF32, wavelength: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_lambda_from_nu_f32_u(fluxDensity.c, wavelength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_zenith_distance_u`.
public func zenithDistance(hourAngle: Measured, declination: Measured, latitude: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_zenith_distance_u(hourAngle.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_zenith_distance_f32_u`.
public func zenithDistance(hourAngle: MeasuredF32, declination: MeasuredF32, latitude: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_zenith_distance_f32_u(hourAngle.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_parallactic_angle_u`.
public func parallacticAngle(hourAngle: Measured, declination: Measured, latitude: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_parallactic_angle_u(hourAngle.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_parallactic_angle_f32_u`.
public func parallacticAngle(hourAngle: MeasuredF32, declination: MeasuredF32, latitude: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_parallactic_angle_f32_u(hourAngle.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_hour_angle_at_zenith_distance_u`.
public func hourAngleAtZenithDistance(zenith: Measured, declination: Measured, latitude: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_hour_angle_at_zenith_distance_u(zenith.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_hour_angle_at_zenith_distance_f32_u`.
public func hourAngleAtZenithDistance(zenith: MeasuredF32, declination: MeasuredF32, latitude: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_hour_angle_at_zenith_distance_f32_u(zenith.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_zenith_distance_rate_u`.
public func zenithDistanceRate(hourAngle: Measured, declination: Measured, latitude: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_zenith_distance_rate_u(hourAngle.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_zenith_distance_rate_f32_u`.
public func zenithDistanceRate(hourAngle: MeasuredF32, declination: MeasuredF32, latitude: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_zenith_distance_rate_f32_u(hourAngle.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_parallactic_angle_rate_u`.
public func parallacticAngleRate(hourAngle: Measured, declination: Measured, latitude: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_parallactic_angle_rate_u(hourAngle.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_parallactic_angle_rate_f32_u`.
public func parallacticAngleRate(hourAngle: MeasuredF32, declination: MeasuredF32, latitude: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_parallactic_angle_rate_f32_u(hourAngle.c, declination.c, latitude.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_magnitude_from_flux_ratio_u`.
public func magnitudeFromFluxRatio(ratio: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_from_flux_ratio_u(ratio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_magnitude_from_flux_ratio_f32_u`.
public func magnitudeFromFluxRatio(ratio: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_from_flux_ratio_f32_u(ratio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_flux_ratio_from_magnitude_u`.
public func fluxRatioFromMagnitude(magnitudeDifference: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_ratio_from_magnitude_u(magnitudeDifference.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_flux_ratio_from_magnitude_f32_u`.
public func fluxRatioFromMagnitude(magnitudeDifference: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_flux_ratio_from_magnitude_f32_u(magnitudeDifference.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_magnitude_sum_u`.
public func magnitudeSum(magnitude1: Measured, magnitude2: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_sum_u(magnitude1.c, magnitude2.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_magnitude_sum_f32_u`.
public func magnitudeSum(magnitude1: MeasuredF32, magnitude2: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_sum_f32_u(magnitude1.c, magnitude2.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_distance_modulus_u`.
public func distanceModulus(distancePc: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_distance_modulus_u(distancePc.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_distance_modulus_f32_u`.
public func distanceModulus(distancePc: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_distance_modulus_f32_u(distancePc.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_distance_from_modulus_u`.
public func distanceFromModulus(modulus: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_distance_from_modulus_u(modulus.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_distance_from_modulus_f32_u`.
public func distanceFromModulus(modulus: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_distance_from_modulus_f32_u(modulus.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_absolute_magnitude_u`.
public func absoluteMagnitude(magnitude: Measured, distancePc: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_absolute_magnitude_u(magnitude.c, distancePc.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_absolute_magnitude_f32_u`.
public func absoluteMagnitude(magnitude: MeasuredF32, distancePc: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_absolute_magnitude_f32_u(magnitude.c, distancePc.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_magnitude_per_pixel_u`.
public func magnitudePerPixel(surfaceBrightness: Measured, pixelArea: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_per_pixel_u(surfaceBrightness.c, pixelArea.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_magnitude_per_pixel_f32_u`.
public func magnitudePerPixel(surfaceBrightness: MeasuredF32, pixelArea: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_per_pixel_f32_u(surfaceBrightness.c, pixelArea.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_count_rate_u`.
public func countRate(magnitude: Measured, zeroPoint: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_count_rate_u(magnitude.c, zeroPoint.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_count_rate_f32_u`.
public func countRate(magnitude: MeasuredF32, zeroPoint: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_count_rate_f32_u(magnitude.c, zeroPoint.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_surface_brightness_u`.
public func surfaceBrightness(magnitude: Measured, pixelArea: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_surface_brightness_u(magnitude.c, pixelArea.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_surface_brightness_f32_u`.
public func surfaceBrightness(magnitude: MeasuredF32, pixelArea: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_surface_brightness_f32_u(magnitude.c, pixelArea.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_apparent_magnitude_u`.
public func apparentMagnitude(absolute: Measured, distancePc: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_apparent_magnitude_u(absolute.c, distancePc.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_apparent_magnitude_f32_u`.
public func apparentMagnitude(absolute: MeasuredF32, distancePc: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_apparent_magnitude_f32_u(absolute.c, distancePc.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_magnitude_error_from_snr_u`.
public func magnitudeErrorFromSnr(snr: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_error_from_snr_u(snr.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_magnitude_error_from_snr_f32_u`.
public func magnitudeErrorFromSnr(snr: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_magnitude_error_from_snr_f32_u(snr.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_ozone_column_from_dobson_u`.
public func ozoneColumnFromDobson(dobson: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_column_from_dobson_u(dobson.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_ozone_column_from_dobson_f32_u`.
public func ozoneColumnFromDobson(dobson: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_column_from_dobson_f32_u(dobson.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_ozone_optical_depth_u`.
public func ozoneOpticalDepth(crossSection: Measured, dobson: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_optical_depth_u(crossSection.c, dobson.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_ozone_optical_depth_f32_u`.
public func ozoneOpticalDepth(crossSection: MeasuredF32, dobson: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_optical_depth_f32_u(crossSection.c, dobson.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_ozone_extinction_magnitude_u`.
public func ozoneExtinctionMagnitude(opticalDepth: Measured, airmass: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_extinction_magnitude_u(opticalDepth.c, airmass.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_ozone_extinction_magnitude_f32_u`.
public func ozoneExtinctionMagnitude(opticalDepth: MeasuredF32, airmass: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_ozone_extinction_magnitude_f32_u(opticalDepth.c, airmass.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_plate_scale_u`.
public func plateScale(focalLength: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_plate_scale_u(focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_plate_scale_f32_u`.
public func plateScale(focalLength: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_plate_scale_f32_u(focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_angular_size_u`.
public func angularSize(size: Measured, focalLength: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_angular_size_u(size.c, focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_angular_size_f32_u`.
public func angularSize(size: MeasuredF32, focalLength: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_angular_size_f32_u(size.c, focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_size_from_angle_u`.
public func sizeFromAngle(angle: Measured, focalLength: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_size_from_angle_u(angle.c, focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_size_from_angle_f32_u`.
public func sizeFromAngle(angle: MeasuredF32, focalLength: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_size_from_angle_f32_u(angle.c, focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_focal_plane_angle_u`.
public func focalPlaneAngle(offset: Measured, focalLength: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_focal_plane_angle_u(offset.c, focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_focal_plane_angle_f32_u`.
public func focalPlaneAngle(offset: MeasuredF32, focalLength: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_focal_plane_angle_f32_u(offset.c, focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_focal_plane_offset_u`.
public func focalPlaneOffset(angle: Measured, focalLength: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_focal_plane_offset_u(angle.c, focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_focal_plane_offset_f32_u`.
public func focalPlaneOffset(angle: MeasuredF32, focalLength: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_focal_plane_offset_f32_u(angle.c, focalLength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_diffraction_limit_u`.
public func diffractionLimit(wavelength: Measured, aperture: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_diffraction_limit_u(wavelength.c, aperture.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_diffraction_limit_f32_u`.
public func diffractionLimit(wavelength: MeasuredF32, aperture: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_diffraction_limit_f32_u(wavelength.c, aperture.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_refraction_from_apparent_u`.
public func refractionFromApparent(apparentZenith: Measured, index: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_from_apparent_u(apparentZenith.c, index.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_refraction_from_apparent_f32_u`.
public func refractionFromApparent(apparentZenith: MeasuredF32, index: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_from_apparent_f32_u(apparentZenith.c, index.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_refraction_from_true_u`.
public func refractionFromTrue(trueZenith: Measured, index: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_from_true_u(trueZenith.c, index.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_refraction_from_true_f32_u`.
public func refractionFromTrue(trueZenith: MeasuredF32, index: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_from_true_f32_u(trueZenith.c, index.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_differential_refraction_u`.
public func differentialRefraction(trueZenith: Measured, index1: Measured, index2: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_differential_refraction_u(trueZenith.c, index1.c, index2.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_differential_refraction_f32_u`.
public func differentialRefraction(trueZenith: MeasuredF32, index1: MeasuredF32, index2: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_differential_refraction_f32_u(trueZenith.c, index1.c, index2.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_refraction_tan_series_u`.
public func refractionTanSeries(apparentZenith: Measured, a: Measured, b: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_tan_series_u(apparentZenith.c, a.c, b.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_refraction_tan_series_f32_u`.
public func refractionTanSeries(apparentZenith: MeasuredF32, a: MeasuredF32, b: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_tan_series_f32_u(apparentZenith.c, a.c, b.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_refraction_shell_from_apparent_u`.
public func refractionShellFromApparent(apparentZenith: Measured, index: Measured, radiusRatio: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_shell_from_apparent_u(apparentZenith.c, index.c, radiusRatio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_refraction_shell_from_apparent_f32_u`.
public func refractionShellFromApparent(apparentZenith: MeasuredF32, index: MeasuredF32, radiusRatio: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_shell_from_apparent_f32_u(apparentZenith.c, index.c, radiusRatio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_refraction_shell_from_true_u`.
public func refractionShellFromTrue(trueZenith: Measured, index: Measured, radiusRatio: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_shell_from_true_u(trueZenith.c, index.c, radiusRatio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_refraction_shell_from_true_f32_u`.
public func refractionShellFromTrue(trueZenith: MeasuredF32, index: MeasuredF32, radiusRatio: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_refraction_shell_from_true_f32_u(trueZenith.c, index.c, radiusRatio.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_dawes_limit_u`.
public func dawesLimit(aperture: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_dawes_limit_u(aperture.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_dawes_limit_f32_u`.
public func dawesLimit(aperture: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_dawes_limit_f32_u(aperture.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_seeing_fwhm_fried_u`.
public func seeingFwhmFried(wavelength: Measured, r0: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_seeing_fwhm_fried_u(wavelength.c, r0.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_seeing_fwhm_fried_f32_u`.
public func seeingFwhmFried(wavelength: MeasuredF32, r0: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_seeing_fwhm_fried_f32_u(wavelength.c, r0.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_seeing_fwhm_power_u`.
public func seeingFwhmPower(fwhmRef: Measured, wavelength: Measured, referenceWavelength: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_seeing_fwhm_power_u(fwhmRef.c, wavelength.c, referenceWavelength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_seeing_fwhm_power_f32_u`.
public func seeingFwhmPower(fwhmRef: MeasuredF32, wavelength: MeasuredF32, referenceWavelength: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_seeing_fwhm_power_f32_u(fwhmRef.c, wavelength.c, referenceWavelength.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_signal_to_noise_u`.
public func signalToNoise(sourceRate: Measured, skyRate: Measured, darkRate: Measured, readNoise: Measured, pixels: Measured, exposure: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_signal_to_noise_u(sourceRate.c, skyRate.c, darkRate.c, readNoise.c, pixels.c, exposure.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_signal_to_noise_f32_u`.
public func signalToNoise(sourceRate: MeasuredF32, skyRate: MeasuredF32, darkRate: MeasuredF32, readNoise: MeasuredF32, pixels: MeasuredF32, exposure: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_signal_to_noise_f32_u(sourceRate.c, skyRate.c, darkRate.c, readNoise.c, pixels.c, exposure.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_exposure_time_u`.
public func exposureTime(snr: Measured, sourceRate: Measured, skyRate: Measured, darkRate: Measured, readNoise: Measured, pixels: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_exposure_time_u(snr.c, sourceRate.c, skyRate.c, darkRate.c, readNoise.c, pixels.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_exposure_time_f32_u`.
public func exposureTime(snr: MeasuredF32, sourceRate: MeasuredF32, skyRate: MeasuredF32, darkRate: MeasuredF32, readNoise: MeasuredF32, pixels: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_exposure_time_f32_u(snr.c, sourceRate.c, skyRate.c, darkRate.c, readNoise.c, pixels.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_limiting_source_rate_u`.
public func limitingSourceRate(snr: Measured, exposure: Measured, skyRate: Measured, darkRate: Measured, readNoise: Measured, pixels: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_limiting_source_rate_u(snr.c, exposure.c, skyRate.c, darkRate.c, readNoise.c, pixels.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_limiting_source_rate_f32_u`.
public func limitingSourceRate(snr: MeasuredF32, exposure: MeasuredF32, skyRate: MeasuredF32, darkRate: MeasuredF32, readNoise: MeasuredF32, pixels: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_limiting_source_rate_f32_u(snr.c, exposure.c, skyRate.c, darkRate.c, readNoise.c, pixels.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_signal_to_noise_ccd_u`.
public func signalToNoiseCcd(sourceRate: Measured, skyRate: Measured, darkRate: Measured, readNoise: Measured, digitizationNoise: Measured, pixels: Measured, skyPixels: Measured, exposure: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_signal_to_noise_ccd_u(sourceRate.c, skyRate.c, darkRate.c, readNoise.c, digitizationNoise.c, pixels.c, skyPixels.c, exposure.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_signal_to_noise_ccd_f32_u`.
public func signalToNoiseCcd(sourceRate: MeasuredF32, skyRate: MeasuredF32, darkRate: MeasuredF32, readNoise: MeasuredF32, digitizationNoise: MeasuredF32, pixels: MeasuredF32, skyPixels: MeasuredF32, exposure: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_signal_to_noise_ccd_f32_u(sourceRate.c, skyRate.c, darkRate.c, readNoise.c, digitizationNoise.c, pixels.c, skyPixels.c, exposure.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_exposure_time_ccd_u`.
public func exposureTimeCcd(snr: Measured, sourceRate: Measured, skyRate: Measured, darkRate: Measured, readNoise: Measured, digitizationNoise: Measured, pixels: Measured, skyPixels: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_exposure_time_ccd_u(snr.c, sourceRate.c, skyRate.c, darkRate.c, readNoise.c, digitizationNoise.c, pixels.c, skyPixels.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_exposure_time_ccd_f32_u`.
public func exposureTimeCcd(snr: MeasuredF32, sourceRate: MeasuredF32, skyRate: MeasuredF32, darkRate: MeasuredF32, readNoise: MeasuredF32, digitizationNoise: MeasuredF32, pixels: MeasuredF32, skyPixels: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_exposure_time_ccd_f32_u(snr.c, sourceRate.c, skyRate.c, darkRate.c, readNoise.c, digitizationNoise.c, pixels.c, skyPixels.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_limiting_source_rate_ccd_u`.
public func limitingSourceRateCcd(snr: Measured, exposure: Measured, skyRate: Measured, darkRate: Measured, readNoise: Measured, digitizationNoise: Measured, pixels: Measured, skyPixels: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_limiting_source_rate_ccd_u(snr.c, exposure.c, skyRate.c, darkRate.c, readNoise.c, digitizationNoise.c, pixels.c, skyPixels.c, &out, &detail)
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_limiting_source_rate_ccd_f32_u`.
public func limitingSourceRateCcd(snr: MeasuredF32, exposure: MeasuredF32, skyRate: MeasuredF32, darkRate: MeasuredF32, readNoise: MeasuredF32, digitizationNoise: MeasuredF32, pixels: MeasuredF32, skyPixels: MeasuredF32) throws -> MeasuredResultF32 {
    var out = rm_measured_out_f32()
    var detail = rm_astroobs_error_detail()
    let code = rm_astroobs_limiting_source_rate_ccd_f32_u(snr.c, exposure.c, skyRate.c, darkRate.c, readNoise.c, digitizationNoise.c, pixels.c, skyPixels.c, &out, &detail)
    try check(code, detail)
    return MeasuredResultF32(out)
}

/// Call the C function `rm_astroobs_dust_extinction_magnitude_with_u`.
public func dustExtinctionMagnitude(settings: Settings, wavelengthUm: Double, colourExcess: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_dust_extinction_magnitude_with_u(sp, wavelengthUm, colourExcess.c, &out, &detail)
    }
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_stellar_colour_excess_with_u`.
public func stellarColourExcess(settings: Settings, nebularColourExcess: Measured) throws -> MeasuredResult {
    var out = rm_measured_out()
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_stellar_colour_excess_with_u(sp, nebularColourExcess.c, &out, &detail)
    }
    try check(code, detail)
    return MeasuredResult(out)
}

/// Call the C function `rm_astroobs_ab_magnitude_with`. Result: magnitudes (flux density in erg/s/cm^2/Hz).
public func abMagnitude(settings: Settings, fluxDensity: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_ab_magnitude_with(sp, fluxDensity, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_density_from_ab_with`. Result: erg/s/cm^2/Hz.
public func fluxDensityFromAb(settings: Settings, magnitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_flux_density_from_ab_with(sp, magnitude, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_st_magnitude_with`. Result: magnitudes (flux density in erg/s/cm^2/A).
public func stMagnitude(settings: Settings, fluxDensity: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_st_magnitude_with(sp, fluxDensity, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_flux_density_from_st_with`. Result: erg/s/cm^2/A.
public func fluxDensityFromSt(settings: Settings, magnitude: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_flux_density_from_st_with(sp, magnitude, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_air_refractivity_with`. Result: dimensionless (vacuum wavelength in angstrom).
public func airRefractivity(settings: Settings, vacuumWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_air_refractivity_with(sp, vacuumWavelength, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_air_wavelength_from_vacuum_with`. Result: angstrom.
public func airWavelengthFromVacuum(settings: Settings, vacuumWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_air_wavelength_from_vacuum_with(sp, vacuumWavelength, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_vacuum_wavelength_from_air_with`. Result: angstrom.
public func vacuumWavelengthFromAir(settings: Settings, airWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_vacuum_wavelength_from_air_with(sp, airWavelength, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_velocity_from_redshift_with`. Result: km/s.
public func velocityFromRedshift(settings: Settings, redshift: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_velocity_from_redshift_with(sp, redshift, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_redshift_from_velocity_with`. Result: dimensionless (velocity in km/s).
public func redshiftFromVelocity(settings: Settings, velocityKmS: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_redshift_from_velocity_with(sp, velocityKmS, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_velocity_from_wavelength_with`. Result: km/s (wavelengths in one unit).
public func velocityFromWavelength(settings: Settings, wavelength: Double, restWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_velocity_from_wavelength_with(sp, wavelength, restWavelength, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_dust_extinction_ratio_with`. Result: dimensionless (wavelength in micrometre).
public func dustExtinctionRatio(settings: Settings, wavelengthUm: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_dust_extinction_ratio_with(sp, wavelengthUm, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_dust_extinction_coefficient_with`. Result: dimensionless (wavelength in micrometre).
public func dustExtinctionCoefficient(settings: Settings, wavelengthUm: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_dust_extinction_coefficient_with(sp, wavelengthUm, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_dust_extinction_magnitude_with`. Result: magnitudes (wavelength in micrometre).
public func dustExtinctionMagnitude(settings: Settings, wavelengthUm: Double, colourExcess: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_dust_extinction_magnitude_with(sp, wavelengthUm, colourExcess, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_stellar_colour_excess_with`. Result: magnitudes.
public func stellarColourExcess(settings: Settings, nebularColourExcess: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_stellar_colour_excess_with(sp, nebularColourExcess, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_rayleigh_optical_depth_with`. Result: dimensionless.
public func rayleighOpticalDepth(settings: Settings, tauRef: Double, wavelength: Double, wavelengthRef: Double, pressure: Double, pressureRef: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_rayleigh_optical_depth_with(sp, tauRef, wavelength, wavelengthRef, pressure, pressureRef, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_dawes_limit_with`. Result: arcsecond (aperture in millimetre).
public func dawesLimit(settings: Settings, aperture: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_dawes_limit_with(sp, aperture, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_seeing_fwhm_fried_with`. Result: the unit of the FWHM (Fried form).
public func seeingFwhmFried(settings: Settings, wavelength: Double, r0: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_seeing_fwhm_fried_with(sp, wavelength, r0, &out, &detail)
    }
    try check(code, detail)
    return out
}

/// Call the C function `rm_astroobs_seeing_fwhm_power_with`. Result: the unit of the reference FWHM (power form).
public func seeingFwhmPower(settings: Settings, fwhmRef: Double, wavelength: Double, referenceWavelength: Double) throws -> Double {
    var out = 0.0
    var detail = rm_astroobs_error_detail()
    let code = settings.withPointer { sp in
        rm_astroobs_seeing_fwhm_power_with(sp, fwhmRef, wavelength, referenceWavelength, &out, &detail)
    }
    try check(code, detail)
    return out
}
