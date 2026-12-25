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
 * Airmass by the Young and Irvine fit, for a true zenith distance.
 * @customfunction AIRMASS_YOUNG_IRVINE
 * @param zenith True zenith distance in radians, finite in [0, 80 degrees].
 * @returns Dimensionless airmass.
 */
export function airmass_young_irvine(zenith: number): number {
  return call(() => engine().f64.airmassYoungIrvine(zenith));
}

/**
 * Airmass by the Hardie formula, for an apparent zenith distance.
 * @customfunction AIRMASS_HARDIE
 * @param zenith Apparent zenith distance in radians, finite in [0, 85 degrees].
 * @returns Dimensionless airmass.
 */
export function airmass_hardie(zenith: number): number {
  return call(() => engine().f64.airmassHardie(zenith));
}

/**
 * Airmass by the Rozenberg formula, for an apparent zenith distance.
 * @customfunction AIRMASS_ROZENBERG
 * @param zenith Apparent zenith distance in radians, finite in [0, pi/2].
 * @returns Dimensionless airmass.
 */
export function airmass_rozenberg(zenith: number): number {
  return call(() => engine().f64.airmassRozenberg(zenith));
}

/**
 * Airmass by the Kasten and Young formula, for an apparent zenith distance.
 * @customfunction AIRMASS_KASTEN_YOUNG
 * @param zenith Apparent zenith distance in radians, finite in [0, pi/2].
 * @returns Dimensionless airmass.
 */
export function airmass_kasten_young(zenith: number): number {
  return call(() => engine().f64.airmassKastenYoung(zenith));
}

/**
 * Airmass by the Young formula, for a true zenith distance.
 * @customfunction AIRMASS_YOUNG
 * @param zenith True zenith distance in radians, finite in [0, pi/2].
 * @returns Dimensionless airmass.
 */
export function airmass_young(zenith: number): number {
  return call(() => engine().f64.airmassYoung(zenith));
}

/**
 * Airmass by the Pickering formula, for an apparent zenith distance.
 * @customfunction AIRMASS_PICKERING
 * @param zenith Apparent zenith distance in radians, finite in [0, pi/2].
 * @returns Dimensionless airmass.
 */
export function airmass_pickering(zenith: number): number {
  return call(() => engine().f64.airmassPickering(zenith));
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
/** Magnitude of a pixel from surface brightness.
 * @customfunction MAGNITUDE_PER_PIXEL
 * @param surface_brightness Brightness in mag per square arcsecond, finite.
 * @param pixel_area Area in square arcseconds, finite and above zero.
 * @returns Pixel magnitude in mag. */
export function magnitude_per_pixel(surface_brightness: number, pixel_area: number): number {
  return call(() => engine().f64.magnitudePerPixel(surface_brightness, pixel_area));
}
/** Count rate from an instrument zero point.
 * @customfunction COUNT_RATE
 * @param magnitude Magnitude in mag, finite.
 * @param zero_point Magnitude in mag giving one count per time unit, finite.
 * @returns Counts per time unit of the zero point. */
export function count_rate(magnitude: number, zero_point: number): number {
  return call(() => engine().f64.countRate(magnitude, zero_point));
}
/** Combined magnitude of a range of sources.
 * @customfunction MAGNITUDE_TOTAL
 * @param magnitudes Nonempty range of finite magnitudes in mag in one system, read row by row.
 * @returns Total magnitude in mag. */
export function magnitude_total(magnitudes: number[][]): number {
  return call(() => engine().f64.magnitudeTotal(magnitudes.flat()));
}
/** Surface brightness from pixel magnitude.
 * @customfunction SURFACE_BRIGHTNESS
 * @param magnitude Magnitude in mag, finite.
 * @param pixel_area Area in square arcseconds, finite and above zero.
 * @returns Brightness in mag per square arcsecond. */
export function surface_brightness(magnitude: number, pixel_area: number): number {
  return call(() => engine().f64.surfaceBrightness(magnitude, pixel_area));
}
/** Apparent magnitude without extinction.
 * @customfunction APPARENT_MAGNITUDE
 * @param absolute Magnitude in mag, finite.
 * @param distance_pc Distance in parsecs, finite and above zero.
 * @returns Apparent magnitude in mag. */
export function apparent_magnitude(absolute: number, distance_pc: number): number {
  return call(() => engine().f64.apparentMagnitude(absolute, distance_pc));
}
/** First-order magnitude error in the high-SNR approximation.
 * @customfunction MAGNITUDE_ERROR_FROM_SNR
 * @param snr Signal-to-noise ratio, dimensionless, finite and above zero.
 * @returns Magnitude error in mag. */
export function magnitude_error_from_snr(snr: number): number {
  return call(() => engine().f64.magnitudeErrorFromSnr(snr));
}
/** On-axis plate scale.
 * @customfunction PLATE_SCALE
 * @param focal_length Length in the common length unit, finite and above zero.
 * @returns Radians per common length unit. */
export function plate_scale(focal_length: number): number {
  return call(() => engine().f64.plateScale(focal_length));
}
/** Angular size of a centred focal-plane length.
 * @customfunction ANGULAR_SIZE
 * @param size Centred size in the common length unit, finite and at least zero.
 * @param focal_length Length in the common length unit, finite and above zero.
 * @returns Angular size in radians. */
export function angular_size(size: number, focal_length: number): number {
  return call(() => engine().f64.angularSize(size, focal_length));
}
/** Focal-plane size from angular size.
 * @customfunction SIZE_FROM_ANGLE
 * @param angle Angular size in radians, finite in [0, pi).
 * @param focal_length Length in the common length unit, finite and above zero.
 * @returns Size in the common length unit. */
export function size_from_angle(angle: number, focal_length: number): number {
  return call(() => engine().f64.sizeFromAngle(angle, focal_length));
}
/** Field angle of a focal-plane offset.
 * @customfunction FOCAL_PLANE_ANGLE
 * @param offset Offset in the common length unit, finite, either sign.
 * @param focal_length Length in the common length unit, finite and above zero.
 * @returns Field angle in radians. */
export function focal_plane_angle(offset: number, focal_length: number): number {
  return call(() => engine().f64.focalPlaneAngle(offset, focal_length));
}
/** Focal-plane offset from field angle.
 * @customfunction FOCAL_PLANE_OFFSET
 * @param angle Field angle in radians, finite with absolute value below pi/2.
 * @param focal_length Length in the common length unit, finite and above zero.
 * @returns Offset in the common length unit. */
export function focal_plane_offset(angle: number, focal_length: number): number {
  return call(() => engine().f64.focalPlaneOffset(angle, focal_length));
}
/** Angular radius of the first dark Airy ring.
 * @customfunction DIFFRACTION_LIMIT
 * @param wavelength Length in the common length unit, finite and above zero.
 * @param aperture Length in the common length unit, finite and above zero.
 * @returns Angular radius in radians. */
export function diffraction_limit(wavelength: number, aperture: number): number {
  return call(() => engine().f64.diffractionLimit(wavelength, aperture));
}
/** Dawes empirical double-star limit for an aperture diameter in millimetres.
 * @customfunction DAWES_LIMIT
 * @param aperture Aperture diameter in millimetres, finite and above zero.
 * @returns Angular separation in radians. */
export function dawes_limit(aperture: number): number {
  return call(() => engine().f64.dawesLimit(aperture));
}
/** Long-exposure seeing FWHM from the Fried parameter.
 * @customfunction SEEING_FWHM_FRIED
 * @param wavelength Wavelength in a common length unit, finite and above zero.
 * @param r0 Fried parameter in the same length unit, finite and above zero.
 * @returns FWHM in radians. */
export function seeing_fwhm_fried(wavelength: number, r0: number): number {
  return call(() => engine().f64.seeingFwhmFried(wavelength, r0));
}
/** Scale measured seeing with the wavelength power law.
 * @customfunction SEEING_FWHM_POWER
 * @param fwhm_ref Reference FWHM in radians, finite and above zero.
 * @param wavelength Target wavelength in a common length unit, finite and above zero.
 * @param reference_wavelength Reference wavelength in the same unit, finite and above zero.
 * @returns Scaled FWHM in radians. */
export function seeing_fwhm_power(
  fwhm_ref: number,
  wavelength: number,
  reference_wavelength: number,
): number {
  return call(() => engine().f64.seeingFwhmPower(fwhm_ref, wavelength, reference_wavelength));
}
/** Plane-parallel refraction from apparent zenith distance.
 * @customfunction REFRACTION_FROM_APPARENT
 * @param apparent_zenith Zenith distance in radians, finite in [0, pi/2].
 * @param index Refractive index, dimensionless, finite and at least 1.
 * @returns Refraction in radians; no ray gives an error. */
export function refraction_from_apparent(apparent_zenith: number, index: number): number {
  return call(() => engine().f64.refractionFromApparent(apparent_zenith, index));
}
/** Plane-parallel refraction from true zenith distance.
 * @customfunction REFRACTION_FROM_TRUE
 * @param true_zenith Zenith distance in radians, finite in [0, pi/2].
 * @param index Refractive index, dimensionless, finite and at least 1.
 * @returns Refraction in radians. */
export function refraction_from_true(true_zenith: number, index: number): number {
  return call(() => engine().f64.refractionFromTrue(true_zenith, index));
}
/** Differential refraction at two refractive indices.
 * @customfunction DIFFERENTIAL_REFRACTION
 * @param true_zenith Zenith distance in radians, finite in [0, pi/2].
 * @param index_1 Refractive index, dimensionless, finite and at least 1.
 * @param index_2 Refractive index, dimensionless, finite and at least 1.
 * @returns First apparent zenith minus second, in radians. */
export function differential_refraction(
  true_zenith: number,
  index_1: number,
  index_2: number,
): number {
  return call(() => engine().f64.differentialRefraction(true_zenith, index_1, index_2));
}
/** Two-term tangent refraction series with caller coefficients.
 * @customfunction REFRACTION_TAN_SERIES
 * @param apparent_zenith Zenith distance in radians, finite in [0, pi/2).
 * @param a First coefficient in radians, finite.
 * @param b Cubic coefficient in radians, finite.
 * @returns Refraction in radians. */
export function refraction_tan_series(apparent_zenith: number, a: number, b: number): number {
  return call(() => engine().f64.refractionTanSeries(apparent_zenith, a, b));
}
/** Homogeneous shell refraction from apparent zenith distance.
 * @customfunction REFRACTION_SHELL_FROM_APPARENT
 * @param apparent_zenith Zenith distance in radians, finite in [0, pi/2].
 * @param index Refractive index, dimensionless, finite and at least 1.
 * @param radius_ratio Planet radius / shell height, dimensionless, finite in (0, Number.MAX_VALUE/4].
 * @returns Refraction in radians; no ray gives an error. */
export function refraction_shell_from_apparent(
  apparent_zenith: number,
  index: number,
  radius_ratio: number,
): number {
  return call(() => engine().f64.refractionShellFromApparent(apparent_zenith, index, radius_ratio));
}
/** Homogeneous shell refraction from true zenith distance.
 * @customfunction REFRACTION_SHELL_FROM_TRUE
 * @param true_zenith Zenith distance in radians, finite in [0, pi/2].
 * @param index Refractive index, dimensionless, finite and at least 1.
 * @param radius_ratio Planet radius / shell height, dimensionless, finite in (0, Number.MAX_VALUE/4].
 * @returns Refraction in radians. */
export function refraction_shell_from_true(
  true_zenith: number,
  index: number,
  radius_ratio: number,
): number {
  return call(() => engine().f64.refractionShellFromTrue(true_zenith, index, radius_ratio));
}
/** Signal-to-noise ratio.
 * @customfunction SIGNAL_TO_NOISE
 * @param source_rate Whole-source electrons per time unit, finite and at least zero.
 * @param sky_rate Sky electrons per pixel per time unit, finite and at least zero.
 * @param dark_rate Dark electrons per pixel per time unit, finite and at least zero.
 * @param read_noise Read noise in electrons rms per pixel, finite and at least zero.
 * @param pixels Aperture pixel count, may be fractional, finite and above zero.
 * @param exposure Exposure in the rate time unit, finite and above zero.
 * @returns Dimensionless signal-to-noise ratio. */
export function signal_to_noise(
  source_rate: number,
  sky_rate: number,
  dark_rate: number,
  read_noise: number,
  pixels: number,
  exposure: number,
): number {
  return call(() =>
    engine().f64.signalToNoise(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure),
  );
}
/** Exposure for a requested signal-to-noise ratio.
 * @customfunction EXPOSURE_TIME
 * @param snr Signal-to-noise ratio, dimensionless, finite and above zero.
 * @param source_rate Whole-source electrons per time unit, finite and above zero.
 * @param sky_rate Sky electrons per pixel per time unit, finite and at least zero.
 * @param dark_rate Dark electrons per pixel per time unit, finite and at least zero.
 * @param read_noise Read noise in electrons rms per pixel, finite and at least zero.
 * @param pixels Aperture pixel count, may be fractional, finite and above zero.
 * @returns Exposure in the rate time unit. */
export function exposure_time(
  snr: number,
  source_rate: number,
  sky_rate: number,
  dark_rate: number,
  read_noise: number,
  pixels: number,
): number {
  return call(() =>
    engine().f64.exposureTime(snr, source_rate, sky_rate, dark_rate, read_noise, pixels),
  );
}
/** Faintest source rate for a requested signal-to-noise ratio.
 * @customfunction LIMITING_SOURCE_RATE
 * @param snr Signal-to-noise ratio, dimensionless, finite and above zero.
 * @param exposure Exposure in the rate time unit, finite and above zero.
 * @param sky_rate Sky electrons per pixel per time unit, finite and at least zero.
 * @param dark_rate Dark electrons per pixel per time unit, finite and at least zero.
 * @param read_noise Read noise in electrons rms per pixel, finite and at least zero.
 * @param pixels Aperture pixel count, may be fractional, finite and above zero.
 * @returns Whole-source electrons per time unit. */
export function limiting_source_rate(
  snr: number,
  exposure: number,
  sky_rate: number,
  dark_rate: number,
  read_noise: number,
  pixels: number,
): number {
  return call(() =>
    engine().f64.limitingSourceRate(snr, exposure, sky_rate, dark_rate, read_noise, pixels),
  );
}
/** Signal-to-noise ratio including digitization and sky-estimate noise.
 * @customfunction SIGNAL_TO_NOISE_CCD
 * @param source_rate Whole-source electrons per time unit, finite and at least zero.
 * @param sky_rate Sky electrons per pixel per time unit, finite and at least zero.
 * @param dark_rate Dark electrons per pixel per time unit, finite and at least zero.
 * @param read_noise Read noise in electrons rms per pixel, finite and at least zero.
 * @param digitization_noise Digitization noise in electrons rms per pixel, finite and at least zero.
 * @param pixels Aperture pixel count, may be fractional, finite and above zero.
 * @param sky_pixels Sky-estimate pixel count, finite and above zero.
 * @param exposure Exposure in the rate time unit, finite and above zero.
 * @returns Dimensionless signal-to-noise ratio. */
export function signal_to_noise_ccd(
  source_rate: number,
  sky_rate: number,
  dark_rate: number,
  read_noise: number,
  digitization_noise: number,
  pixels: number,
  sky_pixels: number,
  exposure: number,
): number {
  return call(() =>
    engine().f64.signalToNoiseCcd(
      source_rate,
      sky_rate,
      dark_rate,
      read_noise,
      digitization_noise,
      pixels,
      sky_pixels,
      exposure,
    ),
  );
}
/** Exposure for a requested signal-to-noise ratio including digitization and sky-estimate noise.
 * @customfunction EXPOSURE_TIME_CCD
 * @param snr Signal-to-noise ratio, dimensionless, finite and above zero.
 * @param source_rate Whole-source electrons per time unit, finite and above zero.
 * @param sky_rate Sky electrons per pixel per time unit, finite and at least zero.
 * @param dark_rate Dark electrons per pixel per time unit, finite and at least zero.
 * @param read_noise Read noise in electrons rms per pixel, finite and at least zero.
 * @param digitization_noise Digitization noise in electrons rms per pixel, finite and at least zero.
 * @param pixels Aperture pixel count, may be fractional, finite and above zero.
 * @param sky_pixels Sky-estimate pixel count, finite and above zero.
 * @returns Exposure in the rate time unit. */
export function exposure_time_ccd(
  snr: number,
  source_rate: number,
  sky_rate: number,
  dark_rate: number,
  read_noise: number,
  digitization_noise: number,
  pixels: number,
  sky_pixels: number,
): number {
  return call(() =>
    engine().f64.exposureTimeCcd(
      snr,
      source_rate,
      sky_rate,
      dark_rate,
      read_noise,
      digitization_noise,
      pixels,
      sky_pixels,
    ),
  );
}
/** Faintest source rate for a requested signal-to-noise ratio including digitization and sky-estimate noise.
 * @customfunction LIMITING_SOURCE_RATE_CCD
 * @param snr Signal-to-noise ratio, dimensionless, finite and above zero.
 * @param exposure Exposure in the rate time unit, finite and above zero.
 * @param sky_rate Sky electrons per pixel per time unit, finite and at least zero.
 * @param dark_rate Dark electrons per pixel per time unit, finite and at least zero.
 * @param read_noise Read noise in electrons rms per pixel, finite and at least zero.
 * @param digitization_noise Digitization noise in electrons rms per pixel, finite and at least zero.
 * @param pixels Aperture pixel count, may be fractional, finite and above zero.
 * @param sky_pixels Sky-estimate pixel count, finite and above zero.
 * @returns Whole-source electrons per time unit. */
export function limiting_source_rate_ccd(
  snr: number,
  exposure: number,
  sky_rate: number,
  dark_rate: number,
  read_noise: number,
  digitization_noise: number,
  pixels: number,
  sky_pixels: number,
): number {
  return call(() =>
    engine().f64.limitingSourceRateCcd(
      snr,
      exposure,
      sky_rate,
      dark_rate,
      read_noise,
      digitization_noise,
      pixels,
      sky_pixels,
    ),
  );
}

/** Ozone: Molecules per square centimetre.
 * @customfunction OZONE_COLUMN_FROM_DOBSON
 * @param dobson Ozone column in Dobson units, finite and nonnegative.
 * @returns Molecules per square centimetre.
 */
export function ozone_column_from_dobson(dobson: number): number {
  return call(() => engine().f64.ozoneColumnFromDobson(dobson));
}

/** Ozone: Dimensionless optical depth.
 * @customfunction OZONE_OPTICAL_DEPTH
 * @param cross_section Cross section in cm squared per molecule, finite and nonnegative.
 * @param dobson Ozone column in Dobson units, finite and nonnegative.
 * @returns Dimensionless optical depth.
 */
export function ozone_optical_depth(cross_section: number, dobson: number): number {
  return call(() => engine().f64.ozoneOpticalDepth(cross_section, dobson));
}

/** Ozone: Extinction in magnitudes.
 * @customfunction OZONE_EXTINCTION_MAGNITUDE
 * @param optical_depth Dimensionless optical depth, finite and nonnegative.
 * @param airmass Dimensionless airmass, finite and nonnegative.
 * @returns Extinction in magnitudes.
 */
export function ozone_extinction_magnitude(optical_depth: number, airmass: number): number {
  return call(() => engine().f64.ozoneExtinctionMagnitude(optical_depth, airmass));
}

/** Ozone: Cross section in cm squared per molecule.
 * @customfunction OZONE_CROSS_SECTION_INTERPOLATED
 * @param wavelengths Wavelength range, at least two finite positive values, strictly increasing row by row.
 * @param cross_sections Cross section range in cm squared per molecule, finite and nonnegative, same count as wavelengths.
 * @param wavelength Query wavelength in the table unit, finite and inside the table.
 * @returns Cross section in cm squared per molecule.
 */
export function ozone_cross_section_interpolated(
  wavelengths: number[][],
  cross_sections: number[][],
  wavelength: number,
): number {
  return call(() =>
    engine().f64.ozoneCrossSectionInterpolated(
      wavelengths.flat(),
      cross_sections.flat(),
      wavelength,
    ),
  );
}

/** Ozone: Dimensionless optical depth.
 * @customfunction OZONE_OPTICAL_DEPTH_FROM_TABLE
 * @param wavelengths Wavelength range, at least two finite positive values, strictly increasing row by row.
 * @param cross_sections Cross section range in cm squared per molecule, finite and nonnegative, same count as wavelengths.
 * @param wavelength Query wavelength in the table unit, finite and inside the table.
 * @param dobson Ozone column in Dobson units, finite and nonnegative.
 * @returns Dimensionless optical depth.
 */
export function ozone_optical_depth_from_table(
  wavelengths: number[][],
  cross_sections: number[][],
  wavelength: number,
  dobson: number,
): number {
  return call(() =>
    engine().f64.ozoneOpticalDepthFromTable(
      wavelengths.flat(),
      cross_sections.flat(),
      wavelength,
      dobson,
    ),
  );
}

/**
 * Extinction A(lambda)/A(V) of a dust curve.
 * @customfunction DUST_EXTINCTION_RATIO
 * @param curve Curve number: 0 CCM 1989, 1 CCM with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar (Gordon 2003).
 * @param wavelength_um Wavelength in micron, finite and above zero, inside the curve.
 * @param r_v Ratio R_V, finite and above zero.
 * @returns Dimensionless ratio.
 */
export function dust_extinction_ratio(curve: number, wavelength_um: number, r_v: number): number {
  return call(() => engine().f64.dustExtinctionRatio(curve, wavelength_um, r_v));
}

/**
 * Extinction k = R_V A(lambda)/A(V) for each unit of E(B-V).
 * @customfunction DUST_EXTINCTION_COEFFICIENT
 * @param curve Curve number as for DUST_EXTINCTION_RATIO.
 * @param wavelength_um Wavelength in micron, finite and above zero, inside the curve.
 * @param r_v Ratio R_V, finite and above zero.
 * @returns Dimensionless k.
 */
export function dust_extinction_coefficient(
  curve: number,
  wavelength_um: number,
  r_v: number,
): number {
  return call(() => engine().f64.dustExtinctionCoefficient(curve, wavelength_um, r_v));
}

/**
 * Extinction k E(B-V) at a wavelength.
 * @customfunction DUST_EXTINCTION_MAGNITUDE
 * @param curve Curve number as for DUST_EXTINCTION_RATIO.
 * @param wavelength_um Wavelength in micron, finite and above zero, inside the curve.
 * @param r_v Ratio R_V, finite and above zero.
 * @param colour_excess E(B-V) in mag, finite.
 * @returns Extinction in mag.
 */
export function dust_extinction_magnitude(
  curve: number,
  wavelength_um: number,
  r_v: number,
  colour_excess: number,
): number {
  return call(() => engine().f64.dustExtinctionMagnitude(curve, wavelength_um, r_v, colour_excess));
}

/**
 * Flux corrected for dust extinction.
 * @customfunction FLUX_CORRECTED_FOR_EXTINCTION
 * @param flux Observed flux, finite.
 * @param extinction_magnitude Extinction in mag, finite.
 * @returns Corrected flux in the unit of the flux.
 */
export function flux_corrected_for_extinction(flux: number, extinction_magnitude: number): number {
  return call(() => engine().f64.fluxCorrectedForExtinction(flux, extinction_magnitude));
}

/**
 * E(B-V) from an observed line ratio such as the Balmer decrement.
 * @customfunction COLOUR_EXCESS_FROM_LINE_RATIO
 * @param observed_ratio Observed ratio, finite and above zero.
 * @param intrinsic_ratio Intrinsic ratio, finite and above zero.
 * @param k_numerator k at the numerator line, finite.
 * @param k_denominator k at the denominator line, finite and not equal to k_numerator.
 * @returns E(B-V) in mag.
 */
export function colour_excess_from_line_ratio(
  observed_ratio: number,
  intrinsic_ratio: number,
  k_numerator: number,
  k_denominator: number,
): number {
  return call(() =>
    engine().f64.colourExcessFromLineRatio(
      observed_ratio,
      intrinsic_ratio,
      k_numerator,
      k_denominator,
    ),
  );
}

/**
 * Stellar E(B-V) from the nebular E(B-V).
 * @customfunction STELLAR_COLOUR_EXCESS
 * @param nebular_colour_excess Nebular E(B-V) in mag, finite.
 * @param stellar_to_nebular Factor, finite and above zero; Calzetti 2000 uses 0.44.
 * @returns Stellar E(B-V) in mag.
 */
export function stellar_colour_excess(
  nebular_colour_excess: number,
  stellar_to_nebular: number,
): number {
  return call(() => engine().f64.stellarColourExcess(nebular_colour_excess, stellar_to_nebular));
}

/**
 * Refractivity n - 1 of air.
 * @customfunction AIR_REFRACTIVITY
 * @param set Set number: 0 Ciddor 1996, 1 Peck and Reeder 1972, 2 Edlen 1953, 3 IUGG 1999.
 * @param vacuum_wavelength Vacuum wavelength in angstrom, finite and at least 2000.
 * @returns Dimensionless n - 1.
 */
export function air_refractivity(set: number, vacuum_wavelength: number): number {
  return call(() => engine().f64.airRefractivity(set, vacuum_wavelength));
}

/**
 * Air wavelength for a vacuum wavelength.
 * @customfunction AIR_WAVELENGTH_FROM_VACUUM
 * @param set Set number as for AIR_REFRACTIVITY.
 * @param vacuum_wavelength Vacuum wavelength in angstrom, finite and at least 2000.
 * @returns Air wavelength in angstrom.
 */
export function air_wavelength_from_vacuum(set: number, vacuum_wavelength: number): number {
  return call(() => engine().f64.airWavelengthFromVacuum(set, vacuum_wavelength));
}

/**
 * Vacuum wavelength for an air wavelength.
 * @customfunction VACUUM_WAVELENGTH_FROM_AIR
 * @param set Set number as for AIR_REFRACTIVITY.
 * @param air_wavelength Air wavelength in angstrom, finite and at least 2000.
 * @returns Vacuum wavelength in angstrom.
 */
export function vacuum_wavelength_from_air(set: number, air_wavelength: number): number {
  return call(() => engine().f64.vacuumWavelengthFromAir(set, air_wavelength));
}

/**
 * Velocity of a redshift in a Doppler convention.
 * @customfunction VELOCITY_FROM_REDSHIFT
 * @param convention Convention number: 0 radio, 1 optical, 2 relativistic.
 * @param redshift Redshift, finite and above -1.
 * @returns Velocity in km/s.
 */
export function velocity_from_redshift(convention: number, redshift: number): number {
  return call(() => engine().f64.velocityFromRedshift(convention, redshift));
}

/**
 * Redshift of a velocity in a Doppler convention.
 * @customfunction REDSHIFT_FROM_VELOCITY
 * @param convention Convention number as for VELOCITY_FROM_REDSHIFT.
 * @param velocity_km_s Velocity in km/s, finite and inside the limit of the convention.
 * @returns Dimensionless redshift.
 */
export function redshift_from_velocity(convention: number, velocity_km_s: number): number {
  return call(() => engine().f64.redshiftFromVelocity(convention, velocity_km_s));
}

/**
 * Velocity of a line from its wavelength and rest wavelength.
 * @customfunction VELOCITY_FROM_WAVELENGTH
 * @param convention Convention number as for VELOCITY_FROM_REDSHIFT.
 * @param wavelength Observed wavelength, finite and above zero.
 * @param rest_wavelength Rest wavelength in the same unit, finite and above zero.
 * @returns Velocity in km/s.
 */
export function velocity_from_wavelength(
  convention: number,
  wavelength: number,
  rest_wavelength: number,
): number {
  return call(() => engine().f64.velocityFromWavelength(convention, wavelength, rest_wavelength));
}

/**
 * Width of a line in km/s.
 * @customfunction LINE_WIDTH_KM_S
 * @param width Width, finite and at least zero.
 * @param wavelength Wavelength in the same unit, finite and above zero.
 * @returns Width in km/s.
 */
export function line_width_km_s(width: number, wavelength: number): number {
  return call(() => engine().f64.lineWidthKmS(width, wavelength));
}

/**
 * Intrinsic line width after the instrument width is removed in quadrature.
 * @customfunction LINE_WIDTH_INTRINSIC
 * @param observed_width Observed width, finite and above zero.
 * @param instrumental_width Instrumental width in the same unit, from zero to the observed width.
 * @returns Width in the unit of the inputs.
 */
export function line_width_intrinsic(observed_width: number, instrumental_width: number): number {
  return call(() => engine().f64.lineWidthIntrinsic(observed_width, instrumental_width));
}

/**
 * K correction of a power-law spectrum.
 * @customfunction K_CORRECTION_POWER_LAW
 * @param redshift Redshift, finite and above -1.
 * @param spectral_index Spectral index, finite.
 * @returns K correction in mag.
 */
export function k_correction_power_law(redshift: number, spectral_index: number): number {
  return call(() => engine().f64.kCorrectionPowerLaw(redshift, spectral_index));
}

/**
 * Log10 of nu L_nu from a flux density.
 * @customfunction LOG10_NU_L_NU
 * @param flux_density_jy Flux density in Jy, finite and above zero.
 * @param wavelength Wavelength in angstrom, finite and above zero.
 * @param luminosity_distance_pc Luminosity distance in pc, finite and above zero.
 * @returns Log10 of nu L_nu in erg/s.
 */
export function log10_nu_l_nu(
  flux_density_jy: number,
  wavelength: number,
  luminosity_distance_pc: number,
): number {
  return call(() => engine().f64.log10NuLNu(flux_density_jy, wavelength, luminosity_distance_pc));
}
