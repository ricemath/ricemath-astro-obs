import { call, engine } from "./engine.ts";

/**
 * Airmass of a plane-parallel atmosphere.
 * @customfunction AIRMASS_PLANE_PARALLEL
 * @param zenith Zenith distance in radians, finite in [0, pi/2).
 * @returns Dimensionless airmass.
 */
export function airmass_plane_parallel(zenith: number): number {
  return call(() => engine().f64.airmassPlaneParallel(zenith));
}

/**
 * Airmass of a homogeneous spherical atmosphere.
 * @customfunction AIRMASS_SPHERICAL
 * @param zenith Zenith distance in radians, finite in [0, pi/2].
 * @param radius_ratio Planet radius / atmosphere height, dimensionless, finite in (0, Number.MAX_VALUE/4].
 * @returns Dimensionless airmass.
 */
export function airmass_spherical(zenith: number, radius_ratio: number): number {
  return call(() => engine().f64.airmassSpherical(zenith, radius_ratio));
}

/**
 * Airmass of an exponential spherical atmosphere.
 * @customfunction AIRMASS_EXPONENTIAL
 * @param zenith Zenith distance in radians, finite in [0, pi/2].
 * @param radius_ratio Planet radius / scale height, dimensionless, finite in (0, Number.MAX_VALUE/4].
 * @returns Dimensionless airmass.
 */
export function airmass_exponential(zenith: number, radius_ratio: number): number {
  return call(() => engine().f64.airmassExponential(zenith, radius_ratio));
}

/**
 * Observed magnitude after atmospheric extinction.
 * @customfunction OBSERVED_MAGNITUDE
 * @param magnitude Extra-atmospheric magnitude in mag, finite.
 * @param coefficient Extinction in mag per unit airmass, finite, either sign.
 * @param airmass Dimensionless airmass, finite and at least zero.
 * @returns Observed magnitude in mag.
 */
export function observed_magnitude(
  magnitude: number,
  coefficient: number,
  airmass: number,
): number {
  return call(() => engine().f64.observedMagnitude(magnitude, coefficient, airmass));
}

/** Remove atmospheric extinction.
 * @customfunction EXTRA_ATMOSPHERIC_MAGNITUDE
 * @param magnitude Observed magnitude in mag, finite.
 * @param coefficient Extinction in mag per unit airmass, finite, either sign.
 * @param airmass Dimensionless airmass, finite and at least zero.
 * @returns Extra-atmospheric magnitude in mag.
 */
export function extra_atmospheric_magnitude(
  magnitude: number,
  coefficient: number,
  airmass: number,
): number {
  return call(() => engine().f64.extraAtmosphericMagnitude(magnitude, coefficient, airmass));
}
/** Fraction of flux transmitted through the atmosphere.
 * @customfunction TRANSMISSION
 * @param optical_depth Dimensionless optical depth, finite and at least zero.
 * @param airmass Dimensionless airmass, finite and at least zero.
 * @returns Dimensionless transmission.
 */
export function transmission(optical_depth: number, airmass: number): number {
  return call(() => engine().f64.transmission(optical_depth, airmass));
}
/** Convert optical depth to an extinction coefficient.
 * @customfunction EXTINCTION_FROM_OPTICAL_DEPTH
 * @param optical_depth Dimensionless optical depth, finite, either sign.
 * @returns Extinction in mag per unit airmass.
 */
export function extinction_from_optical_depth(optical_depth: number): number {
  return call(() => engine().f64.extinctionFromOpticalDepth(optical_depth));
}
/** Convert an extinction coefficient to optical depth.
 * @customfunction OPTICAL_DEPTH_FROM_EXTINCTION
 * @param coefficient Extinction in mag per unit airmass, finite, either sign.
 * @returns Dimensionless optical depth.
 */
export function optical_depth_from_extinction(coefficient: number): number {
  return call(() => engine().f64.opticalDepthFromExtinction(coefficient));
}
/** Scale optical depth by a wavelength power law.
 * @customfunction OPTICAL_DEPTH_POWER_LAW
 * @param tau_ref Dimensionless reference optical depth, finite and at least zero.
 * @param wavelength Target wavelength in a common wavelength unit, finite and above zero.
 * @param wavelength_ref Reference wavelength in a common wavelength unit, finite and above zero.
 * @param exponent Dimensionless exponent, finite, either sign.
 * @returns Dimensionless optical depth.
 */
export function optical_depth_power_law(
  tau_ref: number,
  wavelength: number,
  wavelength_ref: number,
  exponent: number,
): number {
  return call(() =>
    engine().f64.opticalDepthPowerLaw(tau_ref, wavelength, wavelength_ref, exponent),
  );
}
/** Find the power-law exponent from two optical depths.
 * @customfunction ANGSTROM_EXPONENT
 * @param tau_1 Dimensionless first optical depth, finite and above zero.
 * @param wavelength_1 First wavelength in a common wavelength unit, finite and above zero.
 * @param tau_2 Dimensionless second optical depth, finite and above zero.
 * @param wavelength_2 Second wavelength in a common wavelength unit, finite and above zero.
 * @returns Dimensionless exponent; equal wavelengths have no value.
 */
export function angstrom_exponent(
  tau_1: number,
  wavelength_1: number,
  tau_2: number,
  wavelength_2: number,
): number {
  return call(() => engine().f64.angstromExponent(tau_1, wavelength_1, tau_2, wavelength_2));
}
/** Scale Rayleigh optical depth by wavelength and pressure.
 * @customfunction RAYLEIGH_OPTICAL_DEPTH
 * @param tau_ref Dimensionless reference optical depth, finite and at least zero.
 * @param wavelength Target wavelength in a common wavelength unit, finite and above zero.
 * @param wavelength_ref Reference wavelength in a common wavelength unit, finite and above zero.
 * @param pressure Pressure in the reference pressure unit, finite and at least zero.
 * @param pressure_ref Reference pressure in the same unit, finite and above zero.
 * @returns Dimensionless optical depth.
 */
export function rayleigh_optical_depth(
  tau_ref: number,
  wavelength: number,
  wavelength_ref: number,
  pressure: number,
  pressure_ref: number,
): number {
  return call(() =>
    engine().f64.rayleighOpticalDepth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref),
  );
}
/** AB magnitude from flux density.
 * @customfunction AB_MAGNITUDE
 * @param flux_density Flux density in Jy, finite and above zero.
 * @returns AB magnitude in mag.
 */
export function ab_magnitude(flux_density: number): number {
  return call(() => engine().f64.abMagnitude(flux_density));
}
/** Flux density from AB magnitude.
 * @customfunction FLUX_DENSITY_FROM_AB
 * @param magnitude AB magnitude in mag, finite.
 * @returns Flux density in Jy.
 */
export function flux_density_from_ab(magnitude: number): number {
  return call(() => engine().f64.fluxDensityFromAb(magnitude));
}
/** ST magnitude from flux density.
 * @customfunction ST_MAGNITUDE
 * @param flux_density Flux density in erg s^-1 cm^-2 A^-1, finite and above zero.
 * @returns ST magnitude in mag.
 */
export function st_magnitude(flux_density: number): number {
  return call(() => engine().f64.stMagnitude(flux_density));
}
/** Flux density from ST magnitude.
 * @customfunction FLUX_DENSITY_FROM_ST
 * @param magnitude ST magnitude in mag, finite.
 * @returns Flux density in erg s^-1 cm^-2 A^-1.
 */
export function flux_density_from_st(magnitude: number): number {
  return call(() => engine().f64.fluxDensityFromSt(magnitude));
}
/** Convert wavelength flux density to frequency flux density.
 * @customfunction FLUX_NU_FROM_LAMBDA
 * @param flux_density Flux density in erg s^-1 cm^-2 A^-1, finite, either sign.
 * @param wavelength Wavelength in angstrom, finite and above zero.
 * @returns Flux density in Jy.
 */
export function flux_nu_from_lambda(flux_density: number, wavelength: number): number {
  return call(() => engine().f64.fluxNuFromLambda(flux_density, wavelength));
}
/** Convert frequency flux density to wavelength flux density.
 * @customfunction FLUX_LAMBDA_FROM_NU
 * @param flux_density Flux density in Jy, finite, either sign.
 * @param wavelength Wavelength in angstrom, finite and above zero.
 * @returns Flux density in erg s^-1 cm^-2 A^-1.
 */
export function flux_lambda_from_nu(flux_density: number, wavelength: number): number {
  return call(() => engine().f64.fluxLambdaFromNu(flux_density, wavelength));
}
/** Zenith distance of an object.
 * @customfunction ZENITH_DISTANCE
 * @param hour_angle Westward hour angle in radians, finite.
 * @param declination Northward declination in radians, finite in [-pi/2, pi/2].
 * @param latitude Northward latitude in radians, finite in [-pi/2, pi/2].
 * @returns Zenith distance in radians.
 */
export function zenith_distance(hour_angle: number, declination: number, latitude: number): number {
  return call(() => engine().f64.zenithDistance(hour_angle, declination, latitude));
}
/** Parallactic angle of an object.
 * @customfunction PARALLACTIC_ANGLE
 * @param hour_angle Westward hour angle in radians, finite.
 * @param declination Northward declination in radians, finite in [-pi/2, pi/2].
 * @param latitude Northward latitude in radians, finite in [-pi/2, pi/2].
 * @returns Parallactic angle in radians, in (-pi, pi].
 */
export function parallactic_angle(
  hour_angle: number,
  declination: number,
  latitude: number,
): number {
  return call(() => engine().f64.parallacticAngle(hour_angle, declination, latitude));
}
/** Hour angle at a specified zenith distance.
 * @customfunction HOUR_ANGLE_AT_ZENITH_DISTANCE
 * @param zenith Zenith distance in radians, finite in [0, pi].
 * @param declination Northward declination in radians, finite in [-pi/2, pi/2].
 * @param latitude Northward latitude in radians, finite in [-pi/2, pi/2].
 * @returns Westward hour angle in radians, in [0, pi].
 */
export function hour_angle_at_zenith_distance(
  zenith: number,
  declination: number,
  latitude: number,
): number {
  return call(() => engine().f64.hourAngleAtZenithDistance(zenith, declination, latitude));
}
/** Zenith distance derivative with respect to westward hour angle.
 * @customfunction ZENITH_DISTANCE_RATE
 * @param hour_angle Westward hour angle in radians, finite.
 * @param declination Northward declination in radians, finite in [-pi/2, pi/2].
 * @param latitude Northward latitude in radians, finite in [-pi/2, pi/2].
 * @returns Rate in radians per radian of westward hour angle.
 */
export function zenith_distance_rate(
  hour_angle: number,
  declination: number,
  latitude: number,
): number {
  return call(() => engine().f64.zenithDistanceRate(hour_angle, declination, latitude));
}
/** Parallactic angle derivative with respect to westward hour angle.
 * @customfunction PARALLACTIC_ANGLE_RATE
 * @param hour_angle Westward hour angle in radians, finite.
 * @param declination Northward declination in radians, finite in [-pi/2, pi/2].
 * @param latitude Northward latitude in radians, finite in [-pi/2, pi/2].
 * @returns Rate in radians per radian of westward hour angle.
 */
export function parallactic_angle_rate(
  hour_angle: number,
  declination: number,
  latitude: number,
): number {
  return call(() => engine().f64.parallacticAngleRate(hour_angle, declination, latitude));
}
/** Magnitude difference from a flux ratio.
 * @customfunction MAGNITUDE_FROM_FLUX_RATIO
 * @param ratio Dimensionless flux ratio F1/F2, finite and above zero.
 * @returns Magnitude difference m1-m2 in mag.
 */
export function magnitude_from_flux_ratio(ratio: number): number {
  return call(() => engine().f64.magnitudeFromFluxRatio(ratio));
}
/** Flux ratio from a magnitude difference.
 * @customfunction FLUX_RATIO_FROM_MAGNITUDE
 * @param magnitude_difference Magnitude difference m1-m2 in mag, finite.
 * @returns Dimensionless flux ratio F1/F2.
 */
export function flux_ratio_from_magnitude(magnitude_difference: number): number {
  return call(() => engine().f64.fluxRatioFromMagnitude(magnitude_difference));
}
/** Combined magnitude of two sources.
 * @customfunction MAGNITUDE_SUM
 * @param magnitude_1 First magnitude in the same system, in mag, finite.
 * @param magnitude_2 Second magnitude in the same system, in mag, finite.
 * @returns Combined magnitude in mag.
 */
export function magnitude_sum(magnitude_1: number, magnitude_2: number): number {
  return call(() => engine().f64.magnitudeSum(magnitude_1, magnitude_2));
}
/** Distance modulus from distance.
 * @customfunction DISTANCE_MODULUS
 * @param distance_pc Distance in parsecs, finite and above zero.
 * @returns Distance modulus in mag.
 */
export function distance_modulus(distance_pc: number): number {
  return call(() => engine().f64.distanceModulus(distance_pc));
}
/** Distance from distance modulus.
 * @customfunction DISTANCE_FROM_MODULUS
 * @param modulus Distance modulus in mag, finite.
 * @returns Distance in parsecs.
 */
export function distance_from_modulus(modulus: number): number {
  return call(() => engine().f64.distanceFromModulus(modulus));
}
/** Absolute magnitude from apparent magnitude and distance.
 * @customfunction ABSOLUTE_MAGNITUDE
 * @param magnitude Apparent magnitude in mag, finite.
 * @param distance_pc Distance in parsecs, finite and above zero.
 * @returns Absolute magnitude in mag.
 */
export function absolute_magnitude(magnitude: number, distance_pc: number): number {
  return call(() => engine().f64.absoluteMagnitude(magnitude, distance_pc));
}
/** Fit magnitudes against airmass with a least-squares line.
 * @customfunction LANGLEY_FIT
 * @param airmass Dimensionless range, row by row, at least two finite values, either sign.
 * @param magnitude Range in mag, row by row, finite values, same count as airmass.
 * @returns One row: slope (mag per unit airmass), intercept (mag); constant airmass has no value.
 */
export function langley_fit(airmass: number[][], magnitude: number[][]): number[][] {
  return call(() => {
    const { slope, intercept } = engine().f64.langleyFit(airmass.flat(), magnitude.flat());
    return [[slope, intercept]];
  });
}
