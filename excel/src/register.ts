import { load } from "../../wasm/js/astro-obs.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";
import * as functions_u from "./functions_u.ts";
declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};
export const registrations = {
  OZONE_COLUMN_FROM_DOBSON: functions.ozone_column_from_dobson,
  OZONE_OPTICAL_DEPTH: functions.ozone_optical_depth,
  OZONE_EXTINCTION_MAGNITUDE: functions.ozone_extinction_magnitude,
  OZONE_CROSS_SECTION_INTERPOLATED: functions.ozone_cross_section_interpolated,
  OZONE_OPTICAL_DEPTH_FROM_TABLE: functions.ozone_optical_depth_from_table,

  AIRMASS_PLANE_PARALLEL: functions.airmass_plane_parallel,
  AIRMASS_SPHERICAL: functions.airmass_spherical,
  AIRMASS_EXPONENTIAL: functions.airmass_exponential,
  OBSERVED_MAGNITUDE: functions.observed_magnitude,
  EXTRA_ATMOSPHERIC_MAGNITUDE: functions.extra_atmospheric_magnitude,
  TRANSMISSION: functions.transmission,
  EXTINCTION_FROM_OPTICAL_DEPTH: functions.extinction_from_optical_depth,
  OPTICAL_DEPTH_FROM_EXTINCTION: functions.optical_depth_from_extinction,
  OPTICAL_DEPTH_POWER_LAW: functions.optical_depth_power_law,
  ANGSTROM_EXPONENT: functions.angstrom_exponent,
  RAYLEIGH_OPTICAL_DEPTH: functions.rayleigh_optical_depth,
  AB_MAGNITUDE: functions.ab_magnitude,
  FLUX_DENSITY_FROM_AB: functions.flux_density_from_ab,
  ST_MAGNITUDE: functions.st_magnitude,
  FLUX_DENSITY_FROM_ST: functions.flux_density_from_st,
  FLUX_NU_FROM_LAMBDA: functions.flux_nu_from_lambda,
  FLUX_LAMBDA_FROM_NU: functions.flux_lambda_from_nu,
  ZENITH_DISTANCE: functions.zenith_distance,
  PARALLACTIC_ANGLE: functions.parallactic_angle,
  HOUR_ANGLE_AT_ZENITH_DISTANCE: functions.hour_angle_at_zenith_distance,
  ZENITH_DISTANCE_RATE: functions.zenith_distance_rate,
  PARALLACTIC_ANGLE_RATE: functions.parallactic_angle_rate,
  MAGNITUDE_FROM_FLUX_RATIO: functions.magnitude_from_flux_ratio,
  FLUX_RATIO_FROM_MAGNITUDE: functions.flux_ratio_from_magnitude,
  MAGNITUDE_SUM: functions.magnitude_sum,
  DISTANCE_MODULUS: functions.distance_modulus,
  DISTANCE_FROM_MODULUS: functions.distance_from_modulus,
  ABSOLUTE_MAGNITUDE: functions.absolute_magnitude,
  LANGLEY_FIT: functions.langley_fit,
  MAGNITUDE_PER_PIXEL: functions.magnitude_per_pixel,
  COUNT_RATE: functions.count_rate,
  MAGNITUDE_TOTAL: functions.magnitude_total,
  SURFACE_BRIGHTNESS: functions.surface_brightness,
  APPARENT_MAGNITUDE: functions.apparent_magnitude,
  MAGNITUDE_ERROR_FROM_SNR: functions.magnitude_error_from_snr,
  PLATE_SCALE: functions.plate_scale,
  ANGULAR_SIZE: functions.angular_size,
  SIZE_FROM_ANGLE: functions.size_from_angle,
  FOCAL_PLANE_ANGLE: functions.focal_plane_angle,
  FOCAL_PLANE_OFFSET: functions.focal_plane_offset,
  DIFFRACTION_LIMIT: functions.diffraction_limit,
  DAWES_LIMIT: functions.dawes_limit,
  SEEING_FWHM_FRIED: functions.seeing_fwhm_fried,
  SEEING_FWHM_POWER: functions.seeing_fwhm_power,
  REFRACTION_FROM_APPARENT: functions.refraction_from_apparent,
  REFRACTION_FROM_TRUE: functions.refraction_from_true,
  DIFFERENTIAL_REFRACTION: functions.differential_refraction,
  REFRACTION_TAN_SERIES: functions.refraction_tan_series,
  REFRACTION_SHELL_FROM_APPARENT: functions.refraction_shell_from_apparent,
  REFRACTION_SHELL_FROM_TRUE: functions.refraction_shell_from_true,
  SIGNAL_TO_NOISE: functions.signal_to_noise,
  EXPOSURE_TIME: functions.exposure_time,
  LIMITING_SOURCE_RATE: functions.limiting_source_rate,
  SIGNAL_TO_NOISE_CCD: functions.signal_to_noise_ccd,
  EXPOSURE_TIME_CCD: functions.exposure_time_ccd,
  LIMITING_SOURCE_RATE_CCD: functions.limiting_source_rate_ccd,
  AIRMASS_PLANE_PARALLEL_U: functions_u.airmass_plane_parallel_u,
  AIRMASS_SPHERICAL_U: functions_u.airmass_spherical_u,
  AIRMASS_EXPONENTIAL_U: functions_u.airmass_exponential_u,
  OBSERVED_MAGNITUDE_U: functions_u.observed_magnitude_u,
  REFRACTION_FROM_APPARENT_U: functions_u.refraction_from_apparent_u,
  REFRACTION_FROM_TRUE_U: functions_u.refraction_from_true_u,
  DIFFERENTIAL_REFRACTION_U: functions_u.differential_refraction_u,
  REFRACTION_TAN_SERIES_U: functions_u.refraction_tan_series_u,
  ZENITH_DISTANCE_U: functions_u.zenith_distance_u,
  PARALLACTIC_ANGLE_U: functions_u.parallactic_angle_u,
  HOUR_ANGLE_AT_ZENITH_DISTANCE_U: functions_u.hour_angle_at_zenith_distance_u,
  EXTRA_ATMOSPHERIC_MAGNITUDE_U: functions_u.extra_atmospheric_magnitude_u,
  TRANSMISSION_U: functions_u.transmission_u,
  EXTINCTION_FROM_OPTICAL_DEPTH_U: functions_u.extinction_from_optical_depth_u,
  OPTICAL_DEPTH_FROM_EXTINCTION_U: functions_u.optical_depth_from_extinction_u,
  MAGNITUDE_FROM_FLUX_RATIO_U: functions_u.magnitude_from_flux_ratio_u,
  FLUX_RATIO_FROM_MAGNITUDE_U: functions_u.flux_ratio_from_magnitude_u,
  MAGNITUDE_SUM_U: functions_u.magnitude_sum_u,
  DISTANCE_MODULUS_U: functions_u.distance_modulus_u,
  DISTANCE_FROM_MODULUS_U: functions_u.distance_from_modulus_u,
  ABSOLUTE_MAGNITUDE_U: functions_u.absolute_magnitude_u,
  MAGNITUDE_PER_PIXEL_U: functions_u.magnitude_per_pixel_u,
  COUNT_RATE_U: functions_u.count_rate_u,
  AB_MAGNITUDE_U: functions_u.ab_magnitude_u,
  FLUX_DENSITY_FROM_AB_U: functions_u.flux_density_from_ab_u,
};
Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("./ricemath_astro_obs_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`Cannot load AstroObs module: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  const codes = {
    "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
    "#N/A": CustomFunctions.ErrorCode.notAvailable,
    "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
  };
  setErrorFactory((code, message): Error => new CustomFunctions.Error(codes[code], message));
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
