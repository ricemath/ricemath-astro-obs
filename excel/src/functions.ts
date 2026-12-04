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
