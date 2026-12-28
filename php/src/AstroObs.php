<?php
// DO NOT EDIT: made by python3 -I tools/gen_php.py from capi/include.
declare(strict_types=1);

namespace RiceMath\AstroObs;

/** Static methods, one for each function of the C library. */
final class AstroObs
{
    /** Result: dimensionless. */
    public static function airmassPlaneParallel(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_plane_parallel', 'double zenith, double * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Call rm_astroobs_airmass_plane_parallel_f32. */
    public static function airmassPlaneParallelF32(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_plane_parallel_f32', 'float zenith, float * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Result: dimensionless. */
    public static function airmassSpherical(float $zenith, float $radiusRatio): float
    {
        return Native::call('rm_astroobs_airmass_spherical', 'double zenith, double radius_ratio, double * out, rm_astroobs_error_detail * detail', [$zenith, $radiusRatio]);
    }

    /** Call rm_astroobs_airmass_spherical_f32. */
    public static function airmassSphericalF32(float $zenith, float $radiusRatio): float
    {
        return Native::call('rm_astroobs_airmass_spherical_f32', 'float zenith, float radius_ratio, float * out, rm_astroobs_error_detail * detail', [$zenith, $radiusRatio]);
    }

    /** Result: dimensionless. */
    public static function airmassExponential(float $zenith, float $radiusRatio): float
    {
        return Native::call('rm_astroobs_airmass_exponential', 'double zenith, double radius_ratio, double * out, rm_astroobs_error_detail * detail', [$zenith, $radiusRatio]);
    }

    /** Call rm_astroobs_airmass_exponential_f32. */
    public static function airmassExponentialF32(float $zenith, float $radiusRatio): float
    {
        return Native::call('rm_astroobs_airmass_exponential_f32', 'float zenith, float radius_ratio, float * out, rm_astroobs_error_detail * detail', [$zenith, $radiusRatio]);
    }

    /** Result: dimensionless. */
    public static function airmassYoungIrvine(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_young_irvine', 'double zenith, double * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Call rm_astroobs_airmass_young_irvine_f32. */
    public static function airmassYoungIrvineF32(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_young_irvine_f32', 'float zenith, float * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Result: dimensionless. */
    public static function airmassHardie(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_hardie', 'double zenith, double * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Call rm_astroobs_airmass_hardie_f32. */
    public static function airmassHardieF32(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_hardie_f32', 'float zenith, float * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Result: dimensionless. */
    public static function airmassRozenberg(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_rozenberg', 'double zenith, double * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Call rm_astroobs_airmass_rozenberg_f32. */
    public static function airmassRozenbergF32(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_rozenberg_f32', 'float zenith, float * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Result: dimensionless. */
    public static function airmassKastenYoung(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_kasten_young', 'double zenith, double * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Call rm_astroobs_airmass_kasten_young_f32. */
    public static function airmassKastenYoungF32(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_kasten_young_f32', 'float zenith, float * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Result: dimensionless. */
    public static function airmassYoung(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_young', 'double zenith, double * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Call rm_astroobs_airmass_young_f32. */
    public static function airmassYoungF32(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_young_f32', 'float zenith, float * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Result: dimensionless. */
    public static function airmassPickering(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_pickering', 'double zenith, double * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Call rm_astroobs_airmass_pickering_f32. */
    public static function airmassPickeringF32(float $zenith): float
    {
        return Native::call('rm_astroobs_airmass_pickering_f32', 'float zenith, float * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Result: radians. */
    public static function refractionFromApparent(float $apparentZenith, float $index): float
    {
        return Native::call('rm_astroobs_refraction_from_apparent', 'double apparent_zenith, double index, double * out, rm_astroobs_error_detail * detail', [$apparentZenith, $index]);
    }

    /** Call rm_astroobs_refraction_from_apparent_f32. */
    public static function refractionFromApparentF32(float $apparentZenith, float $index): float
    {
        return Native::call('rm_astroobs_refraction_from_apparent_f32', 'float apparent_zenith, float index, float * out, rm_astroobs_error_detail * detail', [$apparentZenith, $index]);
    }

    /** Result: radians. */
    public static function refractionFromTrue(float $trueZenith, float $index): float
    {
        return Native::call('rm_astroobs_refraction_from_true', 'double true_zenith, double index, double * out, rm_astroobs_error_detail * detail', [$trueZenith, $index]);
    }

    /** Call rm_astroobs_refraction_from_true_f32. */
    public static function refractionFromTrueF32(float $trueZenith, float $index): float
    {
        return Native::call('rm_astroobs_refraction_from_true_f32', 'float true_zenith, float index, float * out, rm_astroobs_error_detail * detail', [$trueZenith, $index]);
    }

    /** Result: radians. */
    public static function differentialRefraction(float $trueZenith, float $index1, float $index2): float
    {
        return Native::call('rm_astroobs_differential_refraction', 'double true_zenith, double index_1, double index_2, double * out, rm_astroobs_error_detail * detail', [$trueZenith, $index1, $index2]);
    }

    /** Call rm_astroobs_differential_refraction_f32. */
    public static function differentialRefractionF32(float $trueZenith, float $index1, float $index2): float
    {
        return Native::call('rm_astroobs_differential_refraction_f32', 'float true_zenith, float index_1, float index_2, float * out, rm_astroobs_error_detail * detail', [$trueZenith, $index1, $index2]);
    }

    /** Result: radians. */
    public static function refractionTanSeries(float $apparentZenith, float $a, float $b): float
    {
        return Native::call('rm_astroobs_refraction_tan_series', 'double apparent_zenith, double a, double b, double * out, rm_astroobs_error_detail * detail', [$apparentZenith, $a, $b]);
    }

    /** Call rm_astroobs_refraction_tan_series_f32. */
    public static function refractionTanSeriesF32(float $apparentZenith, float $a, float $b): float
    {
        return Native::call('rm_astroobs_refraction_tan_series_f32', 'float apparent_zenith, float a, float b, float * out, rm_astroobs_error_detail * detail', [$apparentZenith, $a, $b]);
    }

    /** Result: radians. */
    public static function zenithDistance(float $hourAngle, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_zenith_distance', 'double hour_angle, double declination, double latitude, double * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_zenith_distance_f32. */
    public static function zenithDistanceF32(float $hourAngle, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_zenith_distance_f32', 'float hour_angle, float declination, float latitude, float * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Result: radians. */
    public static function parallacticAngle(float $hourAngle, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_parallactic_angle', 'double hour_angle, double declination, double latitude, double * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_parallactic_angle_f32. */
    public static function parallacticAngleF32(float $hourAngle, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_parallactic_angle_f32', 'float hour_angle, float declination, float latitude, float * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Result: radians. */
    public static function hourAngleAtZenithDistance(float $zenith, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_hour_angle_at_zenith_distance', 'double zenith, double declination, double latitude, double * out, rm_astroobs_error_detail * detail', [$zenith, $declination, $latitude]);
    }

    /** Call rm_astroobs_hour_angle_at_zenith_distance_f32. */
    public static function hourAngleAtZenithDistanceF32(float $zenith, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_hour_angle_at_zenith_distance_f32', 'float zenith, float declination, float latitude, float * out, rm_astroobs_error_detail * detail', [$zenith, $declination, $latitude]);
    }

    /** Result: magnitudes. */
    public static function observedMagnitude(float $magnitude, float $coefficient, float $airmass): float
    {
        return Native::call('rm_astroobs_observed_magnitude', 'double magnitude, double coefficient, double airmass, double * out, rm_astroobs_error_detail * detail', [$magnitude, $coefficient, $airmass]);
    }

    /** Call rm_astroobs_observed_magnitude_f32. */
    public static function observedMagnitudeF32(float $magnitude, float $coefficient, float $airmass): float
    {
        return Native::call('rm_astroobs_observed_magnitude_f32', 'float magnitude, float coefficient, float airmass, float * out, rm_astroobs_error_detail * detail', [$magnitude, $coefficient, $airmass]);
    }

    /** Result: magnitudes. */
    public static function extraAtmosphericMagnitude(float $magnitude, float $coefficient, float $airmass): float
    {
        return Native::call('rm_astroobs_extra_atmospheric_magnitude', 'double magnitude, double coefficient, double airmass, double * out, rm_astroobs_error_detail * detail', [$magnitude, $coefficient, $airmass]);
    }

    /** Call rm_astroobs_extra_atmospheric_magnitude_f32. */
    public static function extraAtmosphericMagnitudeF32(float $magnitude, float $coefficient, float $airmass): float
    {
        return Native::call('rm_astroobs_extra_atmospheric_magnitude_f32', 'float magnitude, float coefficient, float airmass, float * out, rm_astroobs_error_detail * detail', [$magnitude, $coefficient, $airmass]);
    }

    /** Result: dimensionless. */
    public static function transmission(float $opticalDepth, float $airmass): float
    {
        return Native::call('rm_astroobs_transmission', 'double optical_depth, double airmass, double * out, rm_astroobs_error_detail * detail', [$opticalDepth, $airmass]);
    }

    /** Call rm_astroobs_transmission_f32. */
    public static function transmissionF32(float $opticalDepth, float $airmass): float
    {
        return Native::call('rm_astroobs_transmission_f32', 'float optical_depth, float airmass, float * out, rm_astroobs_error_detail * detail', [$opticalDepth, $airmass]);
    }

    /** Result: magnitudes per airmass. */
    public static function extinctionFromOpticalDepth(float $opticalDepth): float
    {
        return Native::call('rm_astroobs_extinction_from_optical_depth', 'double optical_depth, double * out, rm_astroobs_error_detail * detail', [$opticalDepth]);
    }

    /** Call rm_astroobs_extinction_from_optical_depth_f32. */
    public static function extinctionFromOpticalDepthF32(float $opticalDepth): float
    {
        return Native::call('rm_astroobs_extinction_from_optical_depth_f32', 'float optical_depth, float * out, rm_astroobs_error_detail * detail', [$opticalDepth]);
    }

    /** Result: dimensionless. */
    public static function opticalDepthFromExtinction(float $coefficient): float
    {
        return Native::call('rm_astroobs_optical_depth_from_extinction', 'double coefficient, double * out, rm_astroobs_error_detail * detail', [$coefficient]);
    }

    /** Call rm_astroobs_optical_depth_from_extinction_f32. */
    public static function opticalDepthFromExtinctionF32(float $coefficient): float
    {
        return Native::call('rm_astroobs_optical_depth_from_extinction_f32', 'float coefficient, float * out, rm_astroobs_error_detail * detail', [$coefficient]);
    }

    /** Result: magnitudes. */
    public static function magnitudeFromFluxRatio(float $ratio): float
    {
        return Native::call('rm_astroobs_magnitude_from_flux_ratio', 'double ratio, double * out, rm_astroobs_error_detail * detail', [$ratio]);
    }

    /** Call rm_astroobs_magnitude_from_flux_ratio_f32. */
    public static function magnitudeFromFluxRatioF32(float $ratio): float
    {
        return Native::call('rm_astroobs_magnitude_from_flux_ratio_f32', 'float ratio, float * out, rm_astroobs_error_detail * detail', [$ratio]);
    }

    /** Result: dimensionless. */
    public static function fluxRatioFromMagnitude(float $magnitudeDifference): float
    {
        return Native::call('rm_astroobs_flux_ratio_from_magnitude', 'double magnitude_difference, double * out, rm_astroobs_error_detail * detail', [$magnitudeDifference]);
    }

    /** Call rm_astroobs_flux_ratio_from_magnitude_f32. */
    public static function fluxRatioFromMagnitudeF32(float $magnitudeDifference): float
    {
        return Native::call('rm_astroobs_flux_ratio_from_magnitude_f32', 'float magnitude_difference, float * out, rm_astroobs_error_detail * detail', [$magnitudeDifference]);
    }

    /** Result: magnitudes. */
    public static function magnitudeSum(float $magnitude1, float $magnitude2): float
    {
        return Native::call('rm_astroobs_magnitude_sum', 'double magnitude_1, double magnitude_2, double * out, rm_astroobs_error_detail * detail', [$magnitude1, $magnitude2]);
    }

    /** Call rm_astroobs_magnitude_sum_f32. */
    public static function magnitudeSumF32(float $magnitude1, float $magnitude2): float
    {
        return Native::call('rm_astroobs_magnitude_sum_f32', 'float magnitude_1, float magnitude_2, float * out, rm_astroobs_error_detail * detail', [$magnitude1, $magnitude2]);
    }

    /** Result: magnitudes. */
    public static function distanceModulus(float $distancePc): float
    {
        return Native::call('rm_astroobs_distance_modulus', 'double distance_pc, double * out, rm_astroobs_error_detail * detail', [$distancePc]);
    }

    /** Call rm_astroobs_distance_modulus_f32. */
    public static function distanceModulusF32(float $distancePc): float
    {
        return Native::call('rm_astroobs_distance_modulus_f32', 'float distance_pc, float * out, rm_astroobs_error_detail * detail', [$distancePc]);
    }

    /** Result: parsecs. */
    public static function distanceFromModulus(float $modulus): float
    {
        return Native::call('rm_astroobs_distance_from_modulus', 'double modulus, double * out, rm_astroobs_error_detail * detail', [$modulus]);
    }

    /** Call rm_astroobs_distance_from_modulus_f32. */
    public static function distanceFromModulusF32(float $modulus): float
    {
        return Native::call('rm_astroobs_distance_from_modulus_f32', 'float modulus, float * out, rm_astroobs_error_detail * detail', [$modulus]);
    }

    /** Result: magnitudes. */
    public static function absoluteMagnitude(float $magnitude, float $distancePc): float
    {
        return Native::call('rm_astroobs_absolute_magnitude', 'double magnitude, double distance_pc, double * out, rm_astroobs_error_detail * detail', [$magnitude, $distancePc]);
    }

    /** Call rm_astroobs_absolute_magnitude_f32. */
    public static function absoluteMagnitudeF32(float $magnitude, float $distancePc): float
    {
        return Native::call('rm_astroobs_absolute_magnitude_f32', 'float magnitude, float distance_pc, float * out, rm_astroobs_error_detail * detail', [$magnitude, $distancePc]);
    }

    /** Result: magnitudes (brightness and pixel area use the same solid-angle unit). */
    public static function magnitudePerPixel(float $surfaceBrightness, float $pixelArea): float
    {
        return Native::call('rm_astroobs_magnitude_per_pixel', 'double surface_brightness, double pixel_area, double * out, rm_astroobs_error_detail * detail', [$surfaceBrightness, $pixelArea]);
    }

    /** Call rm_astroobs_magnitude_per_pixel_f32. */
    public static function magnitudePerPixelF32(float $surfaceBrightness, float $pixelArea): float
    {
        return Native::call('rm_astroobs_magnitude_per_pixel_f32', 'float surface_brightness, float pixel_area, float * out, rm_astroobs_error_detail * detail', [$surfaceBrightness, $pixelArea]);
    }

    /** Result: counts per time unit of the zero point. */
    public static function countRate(float $magnitude, float $zeroPoint): float
    {
        return Native::call('rm_astroobs_count_rate', 'double magnitude, double zero_point, double * out, rm_astroobs_error_detail * detail', [$magnitude, $zeroPoint]);
    }

    /** Call rm_astroobs_count_rate_f32. */
    public static function countRateF32(float $magnitude, float $zeroPoint): float
    {
        return Native::call('rm_astroobs_count_rate_f32', 'float magnitude, float zero_point, float * out, rm_astroobs_error_detail * detail', [$magnitude, $zeroPoint]);
    }

    /** Result: magnitudes (flux density in Jy). */
    public static function abMagnitude(float $fluxDensity): float
    {
        return Native::call('rm_astroobs_ab_magnitude', 'double flux_density, double * out, rm_astroobs_error_detail * detail', [$fluxDensity]);
    }

    /** Call rm_astroobs_ab_magnitude_f32. */
    public static function abMagnitudeF32(float $fluxDensity): float
    {
        return Native::call('rm_astroobs_ab_magnitude_f32', 'float flux_density, float * out, rm_astroobs_error_detail * detail', [$fluxDensity]);
    }

    /** Result: Jy. */
    public static function fluxDensityFromAb(float $magnitude): float
    {
        return Native::call('rm_astroobs_flux_density_from_ab', 'double magnitude, double * out, rm_astroobs_error_detail * detail', [$magnitude]);
    }

    /** Call rm_astroobs_flux_density_from_ab_f32. */
    public static function fluxDensityFromAbF32(float $magnitude): float
    {
        return Native::call('rm_astroobs_flux_density_from_ab_f32', 'float magnitude, float * out, rm_astroobs_error_detail * detail', [$magnitude]);
    }

    /** Result: magnitudes (flux density in erg s^-1 cm^-2 A^-1). */
    public static function stMagnitude(float $fluxDensity): float
    {
        return Native::call('rm_astroobs_st_magnitude', 'double flux_density, double * out, rm_astroobs_error_detail * detail', [$fluxDensity]);
    }

    /** Call rm_astroobs_st_magnitude_f32. */
    public static function stMagnitudeF32(float $fluxDensity): float
    {
        return Native::call('rm_astroobs_st_magnitude_f32', 'float flux_density, float * out, rm_astroobs_error_detail * detail', [$fluxDensity]);
    }

    /** Result: erg s^-1 cm^-2 A^-1. */
    public static function fluxDensityFromSt(float $magnitude): float
    {
        return Native::call('rm_astroobs_flux_density_from_st', 'double magnitude, double * out, rm_astroobs_error_detail * detail', [$magnitude]);
    }

    /** Call rm_astroobs_flux_density_from_st_f32. */
    public static function fluxDensityFromStF32(float $magnitude): float
    {
        return Native::call('rm_astroobs_flux_density_from_st_f32', 'float magnitude, float * out, rm_astroobs_error_detail * detail', [$magnitude]);
    }

    /** Result: Jy (input in erg s^-1 cm^-2 A^-1, wavelength in angstrom). */
    public static function fluxNuFromLambda(float $fluxDensity, float $wavelength): float
    {
        return Native::call('rm_astroobs_flux_nu_from_lambda', 'double flux_density, double wavelength, double * out, rm_astroobs_error_detail * detail', [$fluxDensity, $wavelength]);
    }

    /** Call rm_astroobs_flux_nu_from_lambda_f32. */
    public static function fluxNuFromLambdaF32(float $fluxDensity, float $wavelength): float
    {
        return Native::call('rm_astroobs_flux_nu_from_lambda_f32', 'float flux_density, float wavelength, float * out, rm_astroobs_error_detail * detail', [$fluxDensity, $wavelength]);
    }

    /** Result: erg s^-1 cm^-2 A^-1 (input in Jy, wavelength in angstrom). */
    public static function fluxLambdaFromNu(float $fluxDensity, float $wavelength): float
    {
        return Native::call('rm_astroobs_flux_lambda_from_nu', 'double flux_density, double wavelength, double * out, rm_astroobs_error_detail * detail', [$fluxDensity, $wavelength]);
    }

    /** Call rm_astroobs_flux_lambda_from_nu_f32. */
    public static function fluxLambdaFromNuF32(float $fluxDensity, float $wavelength): float
    {
        return Native::call('rm_astroobs_flux_lambda_from_nu_f32', 'float flux_density, float wavelength, float * out, rm_astroobs_error_detail * detail', [$fluxDensity, $wavelength]);
    }

    /** Result: radians per length unit. */
    public static function plateScale(float $focalLength): float
    {
        return Native::call('rm_astroobs_plate_scale', 'double focal_length, double * out, rm_astroobs_error_detail * detail', [$focalLength]);
    }

    /** Call rm_astroobs_plate_scale_f32. */
    public static function plateScaleF32(float $focalLength): float
    {
        return Native::call('rm_astroobs_plate_scale_f32', 'float focal_length, float * out, rm_astroobs_error_detail * detail', [$focalLength]);
    }

    /** Result: radians (size and focal length in the same unit). */
    public static function angularSize(float $size, float $focalLength): float
    {
        return Native::call('rm_astroobs_angular_size', 'double size, double focal_length, double * out, rm_astroobs_error_detail * detail', [$size, $focalLength]);
    }

    /** Call rm_astroobs_angular_size_f32. */
    public static function angularSizeF32(float $size, float $focalLength): float
    {
        return Native::call('rm_astroobs_angular_size_f32', 'float size, float focal_length, float * out, rm_astroobs_error_detail * detail', [$size, $focalLength]);
    }

    /** Result: the focal length unit (angle in radians). */
    public static function sizeFromAngle(float $angle, float $focalLength): float
    {
        return Native::call('rm_astroobs_size_from_angle', 'double angle, double focal_length, double * out, rm_astroobs_error_detail * detail', [$angle, $focalLength]);
    }

    /** Call rm_astroobs_size_from_angle_f32. */
    public static function sizeFromAngleF32(float $angle, float $focalLength): float
    {
        return Native::call('rm_astroobs_size_from_angle_f32', 'float angle, float focal_length, float * out, rm_astroobs_error_detail * detail', [$angle, $focalLength]);
    }

    /** Result: radians (offset and focal length in the same unit). */
    public static function focalPlaneAngle(float $offset, float $focalLength): float
    {
        return Native::call('rm_astroobs_focal_plane_angle', 'double offset, double focal_length, double * out, rm_astroobs_error_detail * detail', [$offset, $focalLength]);
    }

    /** Call rm_astroobs_focal_plane_angle_f32. */
    public static function focalPlaneAngleF32(float $offset, float $focalLength): float
    {
        return Native::call('rm_astroobs_focal_plane_angle_f32', 'float offset, float focal_length, float * out, rm_astroobs_error_detail * detail', [$offset, $focalLength]);
    }

    /** Result: the focal length unit (angle in radians). */
    public static function focalPlaneOffset(float $angle, float $focalLength): float
    {
        return Native::call('rm_astroobs_focal_plane_offset', 'double angle, double focal_length, double * out, rm_astroobs_error_detail * detail', [$angle, $focalLength]);
    }

    /** Call rm_astroobs_focal_plane_offset_f32. */
    public static function focalPlaneOffsetF32(float $angle, float $focalLength): float
    {
        return Native::call('rm_astroobs_focal_plane_offset_f32', 'float angle, float focal_length, float * out, rm_astroobs_error_detail * detail', [$angle, $focalLength]);
    }

    /** Result: radians (wavelength and aperture in the same unit). */
    public static function diffractionLimit(float $wavelength, float $aperture): float
    {
        return Native::call('rm_astroobs_diffraction_limit', 'double wavelength, double aperture, double * out, rm_astroobs_error_detail * detail', [$wavelength, $aperture]);
    }

    /** Call rm_astroobs_diffraction_limit_f32. */
    public static function diffractionLimitF32(float $wavelength, float $aperture): float
    {
        return Native::call('rm_astroobs_diffraction_limit_f32', 'float wavelength, float aperture, float * out, rm_astroobs_error_detail * detail', [$wavelength, $aperture]);
    }

    /** Result: radians (aperture in millimetres). */
    public static function dawesLimit(float $aperture): float
    {
        return Native::call('rm_astroobs_dawes_limit', 'double aperture, double * out, rm_astroobs_error_detail * detail', [$aperture]);
    }

    /** Call rm_astroobs_dawes_limit_f32. */
    public static function dawesLimitF32(float $aperture): float
    {
        return Native::call('rm_astroobs_dawes_limit_f32', 'float aperture, float * out, rm_astroobs_error_detail * detail', [$aperture]);
    }

    /** Result: radians (wavelength and r0 in the same length unit). */
    public static function seeingFwhmFried(float $wavelength, float $r0): float
    {
        return Native::call('rm_astroobs_seeing_fwhm_fried', 'double wavelength, double r0, double * out, rm_astroobs_error_detail * detail', [$wavelength, $r0]);
    }

    /** Call rm_astroobs_seeing_fwhm_fried_f32. */
    public static function seeingFwhmFriedF32(float $wavelength, float $r0): float
    {
        return Native::call('rm_astroobs_seeing_fwhm_fried_f32', 'float wavelength, float r0, float * out, rm_astroobs_error_detail * detail', [$wavelength, $r0]);
    }

    /** Result: radians (reference FWHM in radians; the two wavelengths in the same length unit). */
    public static function seeingFwhmPower(float $fwhmRef, float $wavelength, float $referenceWavelength): float
    {
        return Native::call('rm_astroobs_seeing_fwhm_power', 'double fwhm_ref, double wavelength, double reference_wavelength, double * out, rm_astroobs_error_detail * detail', [$fwhmRef, $wavelength, $referenceWavelength]);
    }

    /** Call rm_astroobs_seeing_fwhm_power_f32. */
    public static function seeingFwhmPowerF32(float $fwhmRef, float $wavelength, float $referenceWavelength): float
    {
        return Native::call('rm_astroobs_seeing_fwhm_power_f32', 'float fwhm_ref, float wavelength, float reference_wavelength, float * out, rm_astroobs_error_detail * detail', [$fwhmRef, $wavelength, $referenceWavelength]);
    }

    /** Result: dimensionless (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel, exposure in that time unit). */
    public static function signalToNoise(float $sourceRate, float $skyRate, float $darkRate, float $readNoise, float $pixels, float $exposure): float
    {
        return Native::call('rm_astroobs_signal_to_noise', 'double source_rate, double sky_rate, double dark_rate, double read_noise, double pixels, double exposure, double * out, rm_astroobs_error_detail * detail', [$sourceRate, $skyRate, $darkRate, $readNoise, $pixels, $exposure]);
    }

    /** Call rm_astroobs_signal_to_noise_f32. */
    public static function signalToNoiseF32(float $sourceRate, float $skyRate, float $darkRate, float $readNoise, float $pixels, float $exposure): float
    {
        return Native::call('rm_astroobs_signal_to_noise_f32', 'float source_rate, float sky_rate, float dark_rate, float read_noise, float pixels, float exposure, float * out, rm_astroobs_error_detail * detail', [$sourceRate, $skyRate, $darkRate, $readNoise, $pixels, $exposure]);
    }

    /** Result: the rate time unit (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel). */
    public static function exposureTime(float $snr, float $sourceRate, float $skyRate, float $darkRate, float $readNoise, float $pixels): float
    {
        return Native::call('rm_astroobs_exposure_time', 'double snr, double source_rate, double sky_rate, double dark_rate, double read_noise, double pixels, double * out, rm_astroobs_error_detail * detail', [$snr, $sourceRate, $skyRate, $darkRate, $readNoise, $pixels]);
    }

    /** Call rm_astroobs_exposure_time_f32. */
    public static function exposureTimeF32(float $snr, float $sourceRate, float $skyRate, float $darkRate, float $readNoise, float $pixels): float
    {
        return Native::call('rm_astroobs_exposure_time_f32', 'float snr, float source_rate, float sky_rate, float dark_rate, float read_noise, float pixels, float * out, rm_astroobs_error_detail * detail', [$snr, $sourceRate, $skyRate, $darkRate, $readNoise, $pixels]);
    }

    /** Result: electrons per exposure time unit (sky and dark rates per pixel, noise in electrons per pixel). */
    public static function limitingSourceRate(float $snr, float $exposure, float $skyRate, float $darkRate, float $readNoise, float $pixels): float
    {
        return Native::call('rm_astroobs_limiting_source_rate', 'double snr, double exposure, double sky_rate, double dark_rate, double read_noise, double pixels, double * out, rm_astroobs_error_detail * detail', [$snr, $exposure, $skyRate, $darkRate, $readNoise, $pixels]);
    }

    /** Call rm_astroobs_limiting_source_rate_f32. */
    public static function limitingSourceRateF32(float $snr, float $exposure, float $skyRate, float $darkRate, float $readNoise, float $pixels): float
    {
        return Native::call('rm_astroobs_limiting_source_rate_f32', 'float snr, float exposure, float sky_rate, float dark_rate, float read_noise, float pixels, float * out, rm_astroobs_error_detail * detail', [$snr, $exposure, $skyRate, $darkRate, $readNoise, $pixels]);
    }

    /** Result: magnitudes per airmass and magnitudes. */
    public static function langleyFit(array $airmass, array $magnitude): LineFit
    {
        return Native::call('rm_astroobs_langley_fit', 'const double * airmass, size_t airmass_len, const double * magnitude, size_t magnitude_len, rm_astroobs_line_fit * out, rm_astroobs_error_detail * detail', [$airmass, $magnitude]);
    }

    /** Call rm_astroobs_langley_fit_f32. */
    public static function langleyFitF32(array $airmass, array $magnitude): LineFit
    {
        return Native::call('rm_astroobs_langley_fit_f32', 'const float * airmass, size_t airmass_len, const float * magnitude, size_t magnitude_len, rm_astroobs_line_fit_f32 * out, rm_astroobs_error_detail * detail', [$airmass, $magnitude]);
    }

    /** Result: dimensionless. */
    public static function opticalDepthPowerLaw(float $tauRef, float $wavelength, float $wavelengthRef, float $exponent): float
    {
        return Native::call('rm_astroobs_optical_depth_power_law', 'double tau_ref, double wavelength, double wavelength_ref, double exponent, double * out, rm_astroobs_error_detail * detail', [$tauRef, $wavelength, $wavelengthRef, $exponent]);
    }

    /** Call rm_astroobs_optical_depth_power_law_f32. */
    public static function opticalDepthPowerLawF32(float $tauRef, float $wavelength, float $wavelengthRef, float $exponent): float
    {
        return Native::call('rm_astroobs_optical_depth_power_law_f32', 'float tau_ref, float wavelength, float wavelength_ref, float exponent, float * out, rm_astroobs_error_detail * detail', [$tauRef, $wavelength, $wavelengthRef, $exponent]);
    }

    /** Result: dimensionless. */
    public static function angstromExponent(float $tau1, float $wavelength1, float $tau2, float $wavelength2): float
    {
        return Native::call('rm_astroobs_angstrom_exponent', 'double tau_1, double wavelength_1, double tau_2, double wavelength_2, double * out, rm_astroobs_error_detail * detail', [$tau1, $wavelength1, $tau2, $wavelength2]);
    }

    /** Call rm_astroobs_angstrom_exponent_f32. */
    public static function angstromExponentF32(float $tau1, float $wavelength1, float $tau2, float $wavelength2): float
    {
        return Native::call('rm_astroobs_angstrom_exponent_f32', 'float tau_1, float wavelength_1, float tau_2, float wavelength_2, float * out, rm_astroobs_error_detail * detail', [$tau1, $wavelength1, $tau2, $wavelength2]);
    }

    /** Result: dimensionless. */
    public static function rayleighOpticalDepth(float $tauRef, float $wavelength, float $wavelengthRef, float $pressure, float $pressureRef): float
    {
        return Native::call('rm_astroobs_rayleigh_optical_depth', 'double tau_ref, double wavelength, double wavelength_ref, double pressure, double pressure_ref, double * out, rm_astroobs_error_detail * detail', [$tauRef, $wavelength, $wavelengthRef, $pressure, $pressureRef]);
    }

    /** Call rm_astroobs_rayleigh_optical_depth_f32. */
    public static function rayleighOpticalDepthF32(float $tauRef, float $wavelength, float $wavelengthRef, float $pressure, float $pressureRef): float
    {
        return Native::call('rm_astroobs_rayleigh_optical_depth_f32', 'float tau_ref, float wavelength, float wavelength_ref, float pressure, float pressure_ref, float * out, rm_astroobs_error_detail * detail', [$tauRef, $wavelength, $wavelengthRef, $pressure, $pressureRef]);
    }

    /** Result: radians per radian of hour angle. */
    public static function zenithDistanceRate(float $hourAngle, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_zenith_distance_rate', 'double hour_angle, double declination, double latitude, double * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_zenith_distance_rate_f32. */
    public static function zenithDistanceRateF32(float $hourAngle, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_zenith_distance_rate_f32', 'float hour_angle, float declination, float latitude, float * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Result: radians per radian of hour angle. */
    public static function parallacticAngleRate(float $hourAngle, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_parallactic_angle_rate', 'double hour_angle, double declination, double latitude, double * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_parallactic_angle_rate_f32. */
    public static function parallacticAngleRateF32(float $hourAngle, float $declination, float $latitude): float
    {
        return Native::call('rm_astroobs_parallactic_angle_rate_f32', 'float hour_angle, float declination, float latitude, float * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Result: magnitudes. */
    public static function surfaceBrightness(float $magnitude, float $pixelArea): float
    {
        return Native::call('rm_astroobs_surface_brightness', 'double magnitude, double pixel_area, double * out, rm_astroobs_error_detail * detail', [$magnitude, $pixelArea]);
    }

    /** Call rm_astroobs_surface_brightness_f32. */
    public static function surfaceBrightnessF32(float $magnitude, float $pixelArea): float
    {
        return Native::call('rm_astroobs_surface_brightness_f32', 'float magnitude, float pixel_area, float * out, rm_astroobs_error_detail * detail', [$magnitude, $pixelArea]);
    }

    /** Result: magnitudes. */
    public static function apparentMagnitude(float $absolute, float $distancePc): float
    {
        return Native::call('rm_astroobs_apparent_magnitude', 'double absolute, double distance_pc, double * out, rm_astroobs_error_detail * detail', [$absolute, $distancePc]);
    }

    /** Call rm_astroobs_apparent_magnitude_f32. */
    public static function apparentMagnitudeF32(float $absolute, float $distancePc): float
    {
        return Native::call('rm_astroobs_apparent_magnitude_f32', 'float absolute, float distance_pc, float * out, rm_astroobs_error_detail * detail', [$absolute, $distancePc]);
    }

    /** Result: magnitudes. */
    public static function magnitudeErrorFromSnr(float $snr): float
    {
        return Native::call('rm_astroobs_magnitude_error_from_snr', 'double snr, double * out, rm_astroobs_error_detail * detail', [$snr]);
    }

    /** Call rm_astroobs_magnitude_error_from_snr_f32. */
    public static function magnitudeErrorFromSnrF32(float $snr): float
    {
        return Native::call('rm_astroobs_magnitude_error_from_snr_f32', 'float snr, float * out, rm_astroobs_error_detail * detail', [$snr]);
    }

    /** Result: radians. */
    public static function refractionShellFromApparent(float $apparentZenith, float $index, float $radiusRatio): float
    {
        return Native::call('rm_astroobs_refraction_shell_from_apparent', 'double apparent_zenith, double index, double radius_ratio, double * out, rm_astroobs_error_detail * detail', [$apparentZenith, $index, $radiusRatio]);
    }

    /** Call rm_astroobs_refraction_shell_from_apparent_f32. */
    public static function refractionShellFromApparentF32(float $apparentZenith, float $index, float $radiusRatio): float
    {
        return Native::call('rm_astroobs_refraction_shell_from_apparent_f32', 'float apparent_zenith, float index, float radius_ratio, float * out, rm_astroobs_error_detail * detail', [$apparentZenith, $index, $radiusRatio]);
    }

    /** Result: radians. */
    public static function refractionShellFromTrue(float $trueZenith, float $index, float $radiusRatio): float
    {
        return Native::call('rm_astroobs_refraction_shell_from_true', 'double true_zenith, double index, double radius_ratio, double * out, rm_astroobs_error_detail * detail', [$trueZenith, $index, $radiusRatio]);
    }

    /** Call rm_astroobs_refraction_shell_from_true_f32. */
    public static function refractionShellFromTrueF32(float $trueZenith, float $index, float $radiusRatio): float
    {
        return Native::call('rm_astroobs_refraction_shell_from_true_f32', 'float true_zenith, float index, float radius_ratio, float * out, rm_astroobs_error_detail * detail', [$trueZenith, $index, $radiusRatio]);
    }

    /** Result: dimensionless. */
    public static function signalToNoiseCcd(float $sourceRate, float $skyRate, float $darkRate, float $readNoise, float $digitizationNoise, float $pixels, float $skyPixels, float $exposure): float
    {
        return Native::call('rm_astroobs_signal_to_noise_ccd', 'double source_rate, double sky_rate, double dark_rate, double read_noise, double digitization_noise, double pixels, double sky_pixels, double exposure, double * out, rm_astroobs_error_detail * detail', [$sourceRate, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels, $exposure]);
    }

    /** Call rm_astroobs_signal_to_noise_ccd_f32. */
    public static function signalToNoiseCcdF32(float $sourceRate, float $skyRate, float $darkRate, float $readNoise, float $digitizationNoise, float $pixels, float $skyPixels, float $exposure): float
    {
        return Native::call('rm_astroobs_signal_to_noise_ccd_f32', 'float source_rate, float sky_rate, float dark_rate, float read_noise, float digitization_noise, float pixels, float sky_pixels, float exposure, float * out, rm_astroobs_error_detail * detail', [$sourceRate, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels, $exposure]);
    }

    /** Result: the rate time unit. */
    public static function exposureTimeCcd(float $snr, float $sourceRate, float $skyRate, float $darkRate, float $readNoise, float $digitizationNoise, float $pixels, float $skyPixels): float
    {
        return Native::call('rm_astroobs_exposure_time_ccd', 'double snr, double source_rate, double sky_rate, double dark_rate, double read_noise, double digitization_noise, double pixels, double sky_pixels, double * out, rm_astroobs_error_detail * detail', [$snr, $sourceRate, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels]);
    }

    /** Call rm_astroobs_exposure_time_ccd_f32. */
    public static function exposureTimeCcdF32(float $snr, float $sourceRate, float $skyRate, float $darkRate, float $readNoise, float $digitizationNoise, float $pixels, float $skyPixels): float
    {
        return Native::call('rm_astroobs_exposure_time_ccd_f32', 'float snr, float source_rate, float sky_rate, float dark_rate, float read_noise, float digitization_noise, float pixels, float sky_pixels, float * out, rm_astroobs_error_detail * detail', [$snr, $sourceRate, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels]);
    }

    /** Result: electrons per time unit. */
    public static function limitingSourceRateCcd(float $snr, float $exposure, float $skyRate, float $darkRate, float $readNoise, float $digitizationNoise, float $pixels, float $skyPixels): float
    {
        return Native::call('rm_astroobs_limiting_source_rate_ccd', 'double snr, double exposure, double sky_rate, double dark_rate, double read_noise, double digitization_noise, double pixels, double sky_pixels, double * out, rm_astroobs_error_detail * detail', [$snr, $exposure, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels]);
    }

    /** Call rm_astroobs_limiting_source_rate_ccd_f32. */
    public static function limitingSourceRateCcdF32(float $snr, float $exposure, float $skyRate, float $darkRate, float $readNoise, float $digitizationNoise, float $pixels, float $skyPixels): float
    {
        return Native::call('rm_astroobs_limiting_source_rate_ccd_f32', 'float snr, float exposure, float sky_rate, float dark_rate, float read_noise, float digitization_noise, float pixels, float sky_pixels, float * out, rm_astroobs_error_detail * detail', [$snr, $exposure, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels]);
    }

    /** Result: dimensionless (cross sections in cm^2 per molecule, ozone column in Dobson units). */
    public static function ozoneOpticalDepthFromTable(array $wavelengths, array $crossSections, float $wavelength, float $dobson): float
    {
        return Native::call('rm_astroobs_ozone_optical_depth_from_table', 'const double * wavelengths, size_t wavelengths_len, const double * cross_sections, size_t cross_sections_len, double wavelength, double dobson, double * out, rm_astroobs_error_detail * detail', [$wavelengths, $crossSections, $wavelength, $dobson]);
    }

    /** Call rm_astroobs_ozone_optical_depth_from_table_f32. */
    public static function ozoneOpticalDepthFromTableF32(array $wavelengths, array $crossSections, float $wavelength, float $dobson): float
    {
        return Native::call('rm_astroobs_ozone_optical_depth_from_table_f32', 'const float * wavelengths, size_t wavelengths_len, const float * cross_sections, size_t cross_sections_len, float wavelength, float dobson, float * out, rm_astroobs_error_detail * detail', [$wavelengths, $crossSections, $wavelength, $dobson]);
    }

    /** Result: cm^2 per molecule (wavelengths in any one unit, the same as the query). */
    public static function ozoneCrossSectionInterpolated(array $wavelengths, array $crossSections, float $wavelength): float
    {
        return Native::call('rm_astroobs_ozone_cross_section_interpolated', 'const double * wavelengths, size_t wavelengths_len, const double * cross_sections, size_t cross_sections_len, double wavelength, double * out, rm_astroobs_error_detail * detail', [$wavelengths, $crossSections, $wavelength]);
    }

    /** Call rm_astroobs_ozone_cross_section_interpolated_f32. */
    public static function ozoneCrossSectionInterpolatedF32(array $wavelengths, array $crossSections, float $wavelength): float
    {
        return Native::call('rm_astroobs_ozone_cross_section_interpolated_f32', 'const float * wavelengths, size_t wavelengths_len, const float * cross_sections, size_t cross_sections_len, float wavelength, float * out, rm_astroobs_error_detail * detail', [$wavelengths, $crossSections, $wavelength]);
    }

    /** Result: molecules per cm^2 (column in Dobson units). */
    public static function ozoneColumnFromDobson(float $dobson): float
    {
        return Native::call('rm_astroobs_ozone_column_from_dobson', 'double dobson, double * out, rm_astroobs_error_detail * detail', [$dobson]);
    }

    /** Call rm_astroobs_ozone_column_from_dobson_f32. */
    public static function ozoneColumnFromDobsonF32(float $dobson): float
    {
        return Native::call('rm_astroobs_ozone_column_from_dobson_f32', 'float dobson, float * out, rm_astroobs_error_detail * detail', [$dobson]);
    }

    /** Result: dimensionless (cross section in cm^2 per molecule, column in Dobson units). */
    public static function ozoneOpticalDepth(float $crossSection, float $dobson): float
    {
        return Native::call('rm_astroobs_ozone_optical_depth', 'double cross_section, double dobson, double * out, rm_astroobs_error_detail * detail', [$crossSection, $dobson]);
    }

    /** Call rm_astroobs_ozone_optical_depth_f32. */
    public static function ozoneOpticalDepthF32(float $crossSection, float $dobson): float
    {
        return Native::call('rm_astroobs_ozone_optical_depth_f32', 'float cross_section, float dobson, float * out, rm_astroobs_error_detail * detail', [$crossSection, $dobson]);
    }

    /** Result: magnitudes. */
    public static function ozoneExtinctionMagnitude(float $opticalDepth, float $airmass): float
    {
        return Native::call('rm_astroobs_ozone_extinction_magnitude', 'double optical_depth, double airmass, double * out, rm_astroobs_error_detail * detail', [$opticalDepth, $airmass]);
    }

    /** Call rm_astroobs_ozone_extinction_magnitude_f32. */
    public static function ozoneExtinctionMagnitudeF32(float $opticalDepth, float $airmass): float
    {
        return Native::call('rm_astroobs_ozone_extinction_magnitude_f32', 'float optical_depth, float airmass, float * out, rm_astroobs_error_detail * detail', [$opticalDepth, $airmass]);
    }

    /** Result: Combined magnitude in magnitudes. */
    public static function magnitudeTotal(array $magnitudes): float
    {
        return Native::call('rm_astroobs_magnitude_total', 'const double * magnitudes, size_t magnitudes_len, double * out, rm_astroobs_error_detail * detail', [$magnitudes]);
    }

    /** Call rm_astroobs_magnitude_total_f32. */
    public static function magnitudeTotalF32(array $magnitudes): float
    {
        return Native::call('rm_astroobs_magnitude_total_f32', 'const float * magnitudes, size_t magnitudes_len, float * out, rm_astroobs_error_detail * detail', [$magnitudes]);
    }

    /** Result: dimensionless (wavelength in micrometre). */
    public static function dustExtinctionRatio(int $curve, float $wavelengthUm, float $rV): float
    {
        return Native::call('rm_astroobs_dust_extinction_ratio', 'int32_t curve, double wavelength_um, double r_v, double * out, rm_astroobs_error_detail * detail', [$curve, $wavelengthUm, $rV]);
    }

    /** Result: dimensionless (wavelength in micrometre). */
    public static function dustExtinctionCoefficient(int $curve, float $wavelengthUm, float $rV): float
    {
        return Native::call('rm_astroobs_dust_extinction_coefficient', 'int32_t curve, double wavelength_um, double r_v, double * out, rm_astroobs_error_detail * detail', [$curve, $wavelengthUm, $rV]);
    }

    /** Result: magnitudes (wavelength in micrometre). */
    public static function dustExtinctionMagnitude(int $curve, float $wavelengthUm, float $rV, float $colourExcess): float
    {
        return Native::call('rm_astroobs_dust_extinction_magnitude', 'int32_t curve, double wavelength_um, double r_v, double colour_excess, double * out, rm_astroobs_error_detail * detail', [$curve, $wavelengthUm, $rV, $colourExcess]);
    }

    /** Result: the unit of the flux. */
    public static function fluxCorrectedForExtinction(float $flux, float $extinctionMagnitude): float
    {
        return Native::call('rm_astroobs_flux_corrected_for_extinction', 'double flux, double extinction_magnitude, double * out, rm_astroobs_error_detail * detail', [$flux, $extinctionMagnitude]);
    }

    /** Result: magnitudes. */
    public static function colourExcessFromLineRatio(float $observedRatio, float $intrinsicRatio, float $kNumerator, float $kDenominator): float
    {
        return Native::call('rm_astroobs_colour_excess_from_line_ratio', 'double observed_ratio, double intrinsic_ratio, double k_numerator, double k_denominator, double * out, rm_astroobs_error_detail * detail', [$observedRatio, $intrinsicRatio, $kNumerator, $kDenominator]);
    }

    /** Result: magnitudes. */
    public static function stellarColourExcess(float $nebularColourExcess, float $stellarToNebular): float
    {
        return Native::call('rm_astroobs_stellar_colour_excess', 'double nebular_colour_excess, double stellar_to_nebular, double * out, rm_astroobs_error_detail * detail', [$nebularColourExcess, $stellarToNebular]);
    }

    /** Result: dimensionless (vacuum wavelength in angstrom). */
    public static function airRefractivity(int $set, float $vacuumWavelength): float
    {
        return Native::call('rm_astroobs_air_refractivity', 'int32_t set, double vacuum_wavelength, double * out, rm_astroobs_error_detail * detail', [$set, $vacuumWavelength]);
    }

    /** Result: angstrom. */
    public static function airWavelengthFromVacuum(int $set, float $vacuumWavelength): float
    {
        return Native::call('rm_astroobs_air_wavelength_from_vacuum', 'int32_t set, double vacuum_wavelength, double * out, rm_astroobs_error_detail * detail', [$set, $vacuumWavelength]);
    }

    /** Result: angstrom. */
    public static function vacuumWavelengthFromAir(int $set, float $airWavelength): float
    {
        return Native::call('rm_astroobs_vacuum_wavelength_from_air', 'int32_t set, double air_wavelength, double * out, rm_astroobs_error_detail * detail', [$set, $airWavelength]);
    }

    /** Result: km/s. */
    public static function velocityFromRedshift(int $convention, float $redshift): float
    {
        return Native::call('rm_astroobs_velocity_from_redshift', 'int32_t convention, double redshift, double * out, rm_astroobs_error_detail * detail', [$convention, $redshift]);
    }

    /** Result: dimensionless. */
    public static function redshiftFromVelocity(int $convention, float $velocityKmS): float
    {
        return Native::call('rm_astroobs_redshift_from_velocity', 'int32_t convention, double velocity_km_s, double * out, rm_astroobs_error_detail * detail', [$convention, $velocityKmS]);
    }

    /** Result: km/s (wavelengths in angstrom). */
    public static function velocityFromWavelength(int $convention, float $wavelength, float $restWavelength): float
    {
        return Native::call('rm_astroobs_velocity_from_wavelength', 'int32_t convention, double wavelength, double rest_wavelength, double * out, rm_astroobs_error_detail * detail', [$convention, $wavelength, $restWavelength]);
    }

    /** Result: km/s (width and wavelength in one unit). */
    public static function lineWidthKmS(float $width, float $wavelength): float
    {
        return Native::call('rm_astroobs_line_width_km_s', 'double width, double wavelength, double * out, rm_astroobs_error_detail * detail', [$width, $wavelength]);
    }

    /** Result: the unit of the widths. */
    public static function lineWidthIntrinsic(float $observedWidth, float $instrumentalWidth): float
    {
        return Native::call('rm_astroobs_line_width_intrinsic', 'double observed_width, double instrumental_width, double * out, rm_astroobs_error_detail * detail', [$observedWidth, $instrumentalWidth]);
    }

    /** Result: magnitudes. */
    public static function kCorrectionPowerLaw(float $redshift, float $spectralIndex): float
    {
        return Native::call('rm_astroobs_k_correction_power_law', 'double redshift, double spectral_index, double * out, rm_astroobs_error_detail * detail', [$redshift, $spectralIndex]);
    }

    /** Result: the log10 of nu L_nu in erg/s (flux density in Jy, wavelength in angstrom, distance in parsec). */
    public static function log10NuLNu(float $fluxDensityJy, float $wavelength, float $luminosityDistancePc): float
    {
        return Native::call('rm_astroobs_log10_nu_l_nu', 'double flux_density_jy, double wavelength, double luminosity_distance_pc, double * out, rm_astroobs_error_detail * detail', [$fluxDensityJy, $wavelength, $luminosityDistancePc]);
    }

    /** Call rm_astroobs_error_kind. */
    public static function errorKind(int $code): int
    {
        return Native::call('rm_astroobs_error_kind', 'int32_t code', [$code]);
    }

    /** Call rm_astroobs_error_kind_name. */
    public static function errorKindName(int $code): string
    {
        return Native::call('rm_astroobs_error_kind_name', 'int32_t code', [$code]);
    }

    /** Call rm_astroobs_version. */
    public static function version(): string
    {
        return Native::call('rm_astroobs_version', '', []);
    }

    /** Generated by python3 -I tools/gen_capi.py. Do not edit by hand. */
    public static function settingsSize(): int
    {
        return Native::call('rm_astroobs_settings_size', '', []);
    }

    /** Call rm_astroobs_settings_align. */
    public static function settingsAlign(): int
    {
        return Native::call('rm_astroobs_settings_align', '', []);
    }

    /** Call rm_astroobs_settings_key_count. */
    public static function settingsKeyCount(): int
    {
        return Native::call('rm_astroobs_settings_key_count', '', []);
    }

    /** Call rm_astroobs_settings_default. */
    public static function settingsDefault(Settings $settings): void
    {
        Native::call('rm_astroobs_settings_default', 'uint8_t * settings, rm_astroobs_error_detail * detail', [$settings]);
    }

    /** Call rm_astroobs_settings_get. */
    public static function settingsGet(Settings $settings, string $key): float
    {
        return Native::call('rm_astroobs_settings_get', 'const uint8_t * settings, const char * key, double * out, rm_astroobs_error_detail * detail', [$settings, $key]);
    }

    /** Call rm_astroobs_settings_set. */
    public static function settingsSet(Settings $settings, string $key, float $value): void
    {
        Native::call('rm_astroobs_settings_set', 'uint8_t * settings, const char * key, double value, rm_astroobs_error_detail * detail', [$settings, $key, $value]);
    }

    /** Call rm_astroobs_settings_set_named. */
    public static function settingsSetNamed(Settings $settings, string $key, string $name): void
    {
        Native::call('rm_astroobs_settings_set_named', 'uint8_t * settings, const char * key, const char * name, rm_astroobs_error_detail * detail', [$settings, $key, $name]);
    }

    /** Call rm_astroobs_settings_get_named. */
    public static function settingsGetNamed(Settings $settings, string $key): string
    {
        return Native::call('rm_astroobs_settings_get_named', 'const uint8_t * settings, const char * key, char * buffer, size_t capacity, size_t * out_len, rm_astroobs_error_detail * detail', [$settings, $key]);
    }

    /** Applies `.yml` config text (section `astroobs`). */
    public static function settingsApplyYaml(Settings $settings, string $text): int
    {
        return Native::call('rm_astroobs_settings_apply_yaml', 'uint8_t * settings, const char * text, size_t * out_count, rm_astroobs_error_detail * detail', [$settings, $text]);
    }

    /** Applies `.env` config text (`RICEMATH_ASTROOBS_*` lines). */
    public static function settingsApplyEnvText(Settings $settings, string $text): int
    {
        return Native::call('rm_astroobs_settings_apply_env_text', 'uint8_t * settings, const char * text, size_t * out_count, rm_astroobs_error_detail * detail', [$settings, $text]);
    }

    /** Call rm_astroobs_settings_apply_env_var. */
    public static function settingsApplyEnvVar(Settings $settings, string $name, string $value): int
    {
        return Native::call('rm_astroobs_settings_apply_env_var', 'uint8_t * settings, const char * name, const char * value, int32_t * out_applied, rm_astroobs_error_detail * detail', [$settings, $name, $value]);
    }

    /** Call rm_astroobs_settings_write_yaml. */
    public static function settingsWriteYaml(Settings $settings): string
    {
        return Native::call('rm_astroobs_settings_write_yaml', 'const uint8_t * settings, char * buffer, size_t capacity, size_t * out_len, rm_astroobs_error_detail * detail', [$settings]);
    }

    /** Call rm_astroobs_settings_fingerprint. */
    public static function settingsFingerprint(Settings $settings): int
    {
        return Native::call('rm_astroobs_settings_fingerprint', 'const uint8_t * settings, uint64_t * out, rm_astroobs_error_detail * detail', [$settings]);
    }

    /** Call rm_astroobs_settings_validate. */
    public static function settingsValidate(Settings $settings): void
    {
        Native::call('rm_astroobs_settings_validate', 'const uint8_t * settings, rm_astroobs_error_detail * detail', [$settings]);
    }

    /** Call rm_astroobs_settings_info. */
    public static function settingsInfo(float $index): KeyInfo
    {
        return Native::call('rm_astroobs_settings_info', 'size_t index, rm_astroobs_key_info * out, rm_astroobs_error_detail * detail', [$index]);
    }

    /** Result: magnitudes (flux density in erg/s/cm^2/Hz). */
    public static function abMagnitudeWith(Settings $settings, float $fluxDensity): float
    {
        return Native::call('rm_astroobs_ab_magnitude_with', 'const uint8_t * settings, double flux_density, double * out, rm_astroobs_error_detail * detail', [$settings, $fluxDensity]);
    }

    /** Result: erg/s/cm^2/Hz. */
    public static function fluxDensityFromAbWith(Settings $settings, float $magnitude): float
    {
        return Native::call('rm_astroobs_flux_density_from_ab_with', 'const uint8_t * settings, double magnitude, double * out, rm_astroobs_error_detail * detail', [$settings, $magnitude]);
    }

    /** Result: magnitudes (flux density in erg/s/cm^2/A). */
    public static function stMagnitudeWith(Settings $settings, float $fluxDensity): float
    {
        return Native::call('rm_astroobs_st_magnitude_with', 'const uint8_t * settings, double flux_density, double * out, rm_astroobs_error_detail * detail', [$settings, $fluxDensity]);
    }

    /** Result: erg/s/cm^2/A. */
    public static function fluxDensityFromStWith(Settings $settings, float $magnitude): float
    {
        return Native::call('rm_astroobs_flux_density_from_st_with', 'const uint8_t * settings, double magnitude, double * out, rm_astroobs_error_detail * detail', [$settings, $magnitude]);
    }

    /** Result: dimensionless (vacuum wavelength in angstrom). */
    public static function airRefractivityWith(Settings $settings, float $vacuumWavelength): float
    {
        return Native::call('rm_astroobs_air_refractivity_with', 'const uint8_t * settings, double vacuum_wavelength, double * out, rm_astroobs_error_detail * detail', [$settings, $vacuumWavelength]);
    }

    /** Result: angstrom. */
    public static function airWavelengthFromVacuumWith(Settings $settings, float $vacuumWavelength): float
    {
        return Native::call('rm_astroobs_air_wavelength_from_vacuum_with', 'const uint8_t * settings, double vacuum_wavelength, double * out, rm_astroobs_error_detail * detail', [$settings, $vacuumWavelength]);
    }

    /** Result: angstrom. */
    public static function vacuumWavelengthFromAirWith(Settings $settings, float $airWavelength): float
    {
        return Native::call('rm_astroobs_vacuum_wavelength_from_air_with', 'const uint8_t * settings, double air_wavelength, double * out, rm_astroobs_error_detail * detail', [$settings, $airWavelength]);
    }

    /** Result: km/s. */
    public static function velocityFromRedshiftWith(Settings $settings, float $redshift): float
    {
        return Native::call('rm_astroobs_velocity_from_redshift_with', 'const uint8_t * settings, double redshift, double * out, rm_astroobs_error_detail * detail', [$settings, $redshift]);
    }

    /** Result: dimensionless (velocity in km/s). */
    public static function redshiftFromVelocityWith(Settings $settings, float $velocityKmS): float
    {
        return Native::call('rm_astroobs_redshift_from_velocity_with', 'const uint8_t * settings, double velocity_km_s, double * out, rm_astroobs_error_detail * detail', [$settings, $velocityKmS]);
    }

    /** Result: km/s (wavelengths in one unit). */
    public static function velocityFromWavelengthWith(Settings $settings, float $wavelength, float $restWavelength): float
    {
        return Native::call('rm_astroobs_velocity_from_wavelength_with', 'const uint8_t * settings, double wavelength, double rest_wavelength, double * out, rm_astroobs_error_detail * detail', [$settings, $wavelength, $restWavelength]);
    }

    /** Result: dimensionless (wavelength in micrometre). */
    public static function dustExtinctionRatioWith(Settings $settings, float $wavelengthUm): float
    {
        return Native::call('rm_astroobs_dust_extinction_ratio_with', 'const uint8_t * settings, double wavelength_um, double * out, rm_astroobs_error_detail * detail', [$settings, $wavelengthUm]);
    }

    /** Result: dimensionless (wavelength in micrometre). */
    public static function dustExtinctionCoefficientWith(Settings $settings, float $wavelengthUm): float
    {
        return Native::call('rm_astroobs_dust_extinction_coefficient_with', 'const uint8_t * settings, double wavelength_um, double * out, rm_astroobs_error_detail * detail', [$settings, $wavelengthUm]);
    }

    /** Result: magnitudes (wavelength in micrometre). */
    public static function dustExtinctionMagnitudeWith(Settings $settings, float $wavelengthUm, float $colourExcess): float
    {
        return Native::call('rm_astroobs_dust_extinction_magnitude_with', 'const uint8_t * settings, double wavelength_um, double colour_excess, double * out, rm_astroobs_error_detail * detail', [$settings, $wavelengthUm, $colourExcess]);
    }

    /** Result: magnitudes. */
    public static function stellarColourExcessWith(Settings $settings, float $nebularColourExcess): float
    {
        return Native::call('rm_astroobs_stellar_colour_excess_with', 'const uint8_t * settings, double nebular_colour_excess, double * out, rm_astroobs_error_detail * detail', [$settings, $nebularColourExcess]);
    }

    /** Result: dimensionless. */
    public static function rayleighOpticalDepthWith(Settings $settings, float $tauRef, float $wavelength, float $wavelengthRef, float $pressure, float $pressureRef): float
    {
        return Native::call('rm_astroobs_rayleigh_optical_depth_with', 'const uint8_t * settings, double tau_ref, double wavelength, double wavelength_ref, double pressure, double pressure_ref, double * out, rm_astroobs_error_detail * detail', [$settings, $tauRef, $wavelength, $wavelengthRef, $pressure, $pressureRef]);
    }

    /** Result: arcsecond (aperture in millimetre). */
    public static function dawesLimitWith(Settings $settings, float $aperture): float
    {
        return Native::call('rm_astroobs_dawes_limit_with', 'const uint8_t * settings, double aperture, double * out, rm_astroobs_error_detail * detail', [$settings, $aperture]);
    }

    /** Result: the unit of the FWHM (Fried form). */
    public static function seeingFwhmFriedWith(Settings $settings, float $wavelength, float $r0): float
    {
        return Native::call('rm_astroobs_seeing_fwhm_fried_with', 'const uint8_t * settings, double wavelength, double r0, double * out, rm_astroobs_error_detail * detail', [$settings, $wavelength, $r0]);
    }

    /** Result: the unit of the reference FWHM (power form). */
    public static function seeingFwhmPowerWith(Settings $settings, float $fwhmRef, float $wavelength, float $referenceWavelength): float
    {
        return Native::call('rm_astroobs_seeing_fwhm_power_with', 'const uint8_t * settings, double fwhm_ref, double wavelength, double reference_wavelength, double * out, rm_astroobs_error_detail * detail', [$settings, $fwhmRef, $wavelength, $referenceWavelength]);
    }

    /** Static text of the kind of a note: "no report", "near_limit", "unavailable" or "unknown". */
    public static function noteText(int $note): string
    {
        return Native::call('rm_astro_obs_note_text', 'int32_t note', [$note]);
    }

    /** Call rm_astroobs_airmass_plane_parallel_u. */
    public static function airmassPlaneParallelU(Measured $zenith): MeasuredResult
    {
        return Native::call('rm_astroobs_airmass_plane_parallel_u', 'rm_measured zenith, rm_measured_out * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Call rm_astroobs_airmass_plane_parallel_f32_u. */
    public static function airmassPlaneParallelF32U(Measured $zenith): MeasuredResult
    {
        return Native::call('rm_astroobs_airmass_plane_parallel_f32_u', 'rm_measured_f32 zenith, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$zenith]);
    }

    /** Call rm_astroobs_airmass_spherical_u. */
    public static function airmassSphericalU(Measured $zenith, Measured $radiusRatio): MeasuredResult
    {
        return Native::call('rm_astroobs_airmass_spherical_u', 'rm_measured zenith, rm_measured radius_ratio, rm_measured_out * out, rm_astroobs_error_detail * detail', [$zenith, $radiusRatio]);
    }

    /** Call rm_astroobs_airmass_spherical_f32_u. */
    public static function airmassSphericalF32U(Measured $zenith, Measured $radiusRatio): MeasuredResult
    {
        return Native::call('rm_astroobs_airmass_spherical_f32_u', 'rm_measured_f32 zenith, rm_measured_f32 radius_ratio, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$zenith, $radiusRatio]);
    }

    /** Call rm_astroobs_airmass_exponential_u. */
    public static function airmassExponentialU(Measured $zenith, Measured $radiusRatio): MeasuredResult
    {
        return Native::call('rm_astroobs_airmass_exponential_u', 'rm_measured zenith, rm_measured radius_ratio, rm_measured_out * out, rm_astroobs_error_detail * detail', [$zenith, $radiusRatio]);
    }

    /** Call rm_astroobs_airmass_exponential_f32_u. */
    public static function airmassExponentialF32U(Measured $zenith, Measured $radiusRatio): MeasuredResult
    {
        return Native::call('rm_astroobs_airmass_exponential_f32_u', 'rm_measured_f32 zenith, rm_measured_f32 radius_ratio, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$zenith, $radiusRatio]);
    }

    /** Call rm_astroobs_observed_magnitude_u. */
    public static function observedMagnitudeU(Measured $magnitude, Measured $coefficient, Measured $airmass): MeasuredResult
    {
        return Native::call('rm_astroobs_observed_magnitude_u', 'rm_measured magnitude, rm_measured coefficient, rm_measured airmass, rm_measured_out * out, rm_astroobs_error_detail * detail', [$magnitude, $coefficient, $airmass]);
    }

    /** Call rm_astroobs_observed_magnitude_f32_u. */
    public static function observedMagnitudeF32U(Measured $magnitude, Measured $coefficient, Measured $airmass): MeasuredResult
    {
        return Native::call('rm_astroobs_observed_magnitude_f32_u', 'rm_measured_f32 magnitude, rm_measured_f32 coefficient, rm_measured_f32 airmass, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$magnitude, $coefficient, $airmass]);
    }

    /** Call rm_astroobs_extra_atmospheric_magnitude_u. */
    public static function extraAtmosphericMagnitudeU(Measured $magnitude, Measured $coefficient, Measured $airmass): MeasuredResult
    {
        return Native::call('rm_astroobs_extra_atmospheric_magnitude_u', 'rm_measured magnitude, rm_measured coefficient, rm_measured airmass, rm_measured_out * out, rm_astroobs_error_detail * detail', [$magnitude, $coefficient, $airmass]);
    }

    /** Call rm_astroobs_extra_atmospheric_magnitude_f32_u. */
    public static function extraAtmosphericMagnitudeF32U(Measured $magnitude, Measured $coefficient, Measured $airmass): MeasuredResult
    {
        return Native::call('rm_astroobs_extra_atmospheric_magnitude_f32_u', 'rm_measured_f32 magnitude, rm_measured_f32 coefficient, rm_measured_f32 airmass, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$magnitude, $coefficient, $airmass]);
    }

    /** Call rm_astroobs_transmission_u. */
    public static function transmissionU(Measured $opticalDepth, Measured $airmass): MeasuredResult
    {
        return Native::call('rm_astroobs_transmission_u', 'rm_measured optical_depth, rm_measured airmass, rm_measured_out * out, rm_astroobs_error_detail * detail', [$opticalDepth, $airmass]);
    }

    /** Call rm_astroobs_transmission_f32_u. */
    public static function transmissionF32U(Measured $opticalDepth, Measured $airmass): MeasuredResult
    {
        return Native::call('rm_astroobs_transmission_f32_u', 'rm_measured_f32 optical_depth, rm_measured_f32 airmass, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$opticalDepth, $airmass]);
    }

    /** Call rm_astroobs_extinction_from_optical_depth_u. */
    public static function extinctionFromOpticalDepthU(Measured $opticalDepth): MeasuredResult
    {
        return Native::call('rm_astroobs_extinction_from_optical_depth_u', 'rm_measured optical_depth, rm_measured_out * out, rm_astroobs_error_detail * detail', [$opticalDepth]);
    }

    /** Call rm_astroobs_extinction_from_optical_depth_f32_u. */
    public static function extinctionFromOpticalDepthF32U(Measured $opticalDepth): MeasuredResult
    {
        return Native::call('rm_astroobs_extinction_from_optical_depth_f32_u', 'rm_measured_f32 optical_depth, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$opticalDepth]);
    }

    /** Call rm_astroobs_optical_depth_from_extinction_u. */
    public static function opticalDepthFromExtinctionU(Measured $coefficient): MeasuredResult
    {
        return Native::call('rm_astroobs_optical_depth_from_extinction_u', 'rm_measured coefficient, rm_measured_out * out, rm_astroobs_error_detail * detail', [$coefficient]);
    }

    /** Call rm_astroobs_optical_depth_from_extinction_f32_u. */
    public static function opticalDepthFromExtinctionF32U(Measured $coefficient): MeasuredResult
    {
        return Native::call('rm_astroobs_optical_depth_from_extinction_f32_u', 'rm_measured_f32 coefficient, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$coefficient]);
    }

    /** Call rm_astroobs_optical_depth_power_law_u. */
    public static function opticalDepthPowerLawU(Measured $tauRef, Measured $wavelength, Measured $wavelengthRef, Measured $exponent): MeasuredResult
    {
        return Native::call('rm_astroobs_optical_depth_power_law_u', 'rm_measured tau_ref, rm_measured wavelength, rm_measured wavelength_ref, rm_measured exponent, rm_measured_out * out, rm_astroobs_error_detail * detail', [$tauRef, $wavelength, $wavelengthRef, $exponent]);
    }

    /** Call rm_astroobs_optical_depth_power_law_f32_u. */
    public static function opticalDepthPowerLawF32U(Measured $tauRef, Measured $wavelength, Measured $wavelengthRef, Measured $exponent): MeasuredResult
    {
        return Native::call('rm_astroobs_optical_depth_power_law_f32_u', 'rm_measured_f32 tau_ref, rm_measured_f32 wavelength, rm_measured_f32 wavelength_ref, rm_measured_f32 exponent, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$tauRef, $wavelength, $wavelengthRef, $exponent]);
    }

    /** Call rm_astroobs_angstrom_exponent_u. */
    public static function angstromExponentU(Measured $tau1, Measured $wavelength1, Measured $tau2, Measured $wavelength2): MeasuredResult
    {
        return Native::call('rm_astroobs_angstrom_exponent_u', 'rm_measured tau_1, rm_measured wavelength_1, rm_measured tau_2, rm_measured wavelength_2, rm_measured_out * out, rm_astroobs_error_detail * detail', [$tau1, $wavelength1, $tau2, $wavelength2]);
    }

    /** Call rm_astroobs_angstrom_exponent_f32_u. */
    public static function angstromExponentF32U(Measured $tau1, Measured $wavelength1, Measured $tau2, Measured $wavelength2): MeasuredResult
    {
        return Native::call('rm_astroobs_angstrom_exponent_f32_u', 'rm_measured_f32 tau_1, rm_measured_f32 wavelength_1, rm_measured_f32 tau_2, rm_measured_f32 wavelength_2, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$tau1, $wavelength1, $tau2, $wavelength2]);
    }

    /** Call rm_astroobs_rayleigh_optical_depth_u. */
    public static function rayleighOpticalDepthU(Measured $tauRef, Measured $wavelength, Measured $wavelengthRef, Measured $pressure, Measured $pressureRef): MeasuredResult
    {
        return Native::call('rm_astroobs_rayleigh_optical_depth_u', 'rm_measured tau_ref, rm_measured wavelength, rm_measured wavelength_ref, rm_measured pressure, rm_measured pressure_ref, rm_measured_out * out, rm_astroobs_error_detail * detail', [$tauRef, $wavelength, $wavelengthRef, $pressure, $pressureRef]);
    }

    /** Call rm_astroobs_rayleigh_optical_depth_f32_u. */
    public static function rayleighOpticalDepthF32U(Measured $tauRef, Measured $wavelength, Measured $wavelengthRef, Measured $pressure, Measured $pressureRef): MeasuredResult
    {
        return Native::call('rm_astroobs_rayleigh_optical_depth_f32_u', 'rm_measured_f32 tau_ref, rm_measured_f32 wavelength, rm_measured_f32 wavelength_ref, rm_measured_f32 pressure, rm_measured_f32 pressure_ref, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$tauRef, $wavelength, $wavelengthRef, $pressure, $pressureRef]);
    }

    /** Call rm_astroobs_ab_magnitude_u. */
    public static function abMagnitudeU(Measured $fluxDensity): MeasuredResult
    {
        return Native::call('rm_astroobs_ab_magnitude_u', 'rm_measured flux_density, rm_measured_out * out, rm_astroobs_error_detail * detail', [$fluxDensity]);
    }

    /** Call rm_astroobs_ab_magnitude_f32_u. */
    public static function abMagnitudeF32U(Measured $fluxDensity): MeasuredResult
    {
        return Native::call('rm_astroobs_ab_magnitude_f32_u', 'rm_measured_f32 flux_density, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$fluxDensity]);
    }

    /** Call rm_astroobs_flux_density_from_ab_u. */
    public static function fluxDensityFromAbU(Measured $magnitude): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_density_from_ab_u', 'rm_measured magnitude, rm_measured_out * out, rm_astroobs_error_detail * detail', [$magnitude]);
    }

    /** Call rm_astroobs_flux_density_from_ab_f32_u. */
    public static function fluxDensityFromAbF32U(Measured $magnitude): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_density_from_ab_f32_u', 'rm_measured_f32 magnitude, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$magnitude]);
    }

    /** Call rm_astroobs_st_magnitude_u. */
    public static function stMagnitudeU(Measured $fluxDensity): MeasuredResult
    {
        return Native::call('rm_astroobs_st_magnitude_u', 'rm_measured flux_density, rm_measured_out * out, rm_astroobs_error_detail * detail', [$fluxDensity]);
    }

    /** Call rm_astroobs_st_magnitude_f32_u. */
    public static function stMagnitudeF32U(Measured $fluxDensity): MeasuredResult
    {
        return Native::call('rm_astroobs_st_magnitude_f32_u', 'rm_measured_f32 flux_density, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$fluxDensity]);
    }

    /** Call rm_astroobs_flux_density_from_st_u. */
    public static function fluxDensityFromStU(Measured $magnitude): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_density_from_st_u', 'rm_measured magnitude, rm_measured_out * out, rm_astroobs_error_detail * detail', [$magnitude]);
    }

    /** Call rm_astroobs_flux_density_from_st_f32_u. */
    public static function fluxDensityFromStF32U(Measured $magnitude): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_density_from_st_f32_u', 'rm_measured_f32 magnitude, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$magnitude]);
    }

    /** Call rm_astroobs_flux_nu_from_lambda_u. */
    public static function fluxNuFromLambdaU(Measured $fluxDensity, Measured $wavelength): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_nu_from_lambda_u', 'rm_measured flux_density, rm_measured wavelength, rm_measured_out * out, rm_astroobs_error_detail * detail', [$fluxDensity, $wavelength]);
    }

    /** Call rm_astroobs_flux_nu_from_lambda_f32_u. */
    public static function fluxNuFromLambdaF32U(Measured $fluxDensity, Measured $wavelength): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_nu_from_lambda_f32_u', 'rm_measured_f32 flux_density, rm_measured_f32 wavelength, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$fluxDensity, $wavelength]);
    }

    /** Call rm_astroobs_flux_lambda_from_nu_u. */
    public static function fluxLambdaFromNuU(Measured $fluxDensity, Measured $wavelength): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_lambda_from_nu_u', 'rm_measured flux_density, rm_measured wavelength, rm_measured_out * out, rm_astroobs_error_detail * detail', [$fluxDensity, $wavelength]);
    }

    /** Call rm_astroobs_flux_lambda_from_nu_f32_u. */
    public static function fluxLambdaFromNuF32U(Measured $fluxDensity, Measured $wavelength): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_lambda_from_nu_f32_u', 'rm_measured_f32 flux_density, rm_measured_f32 wavelength, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$fluxDensity, $wavelength]);
    }

    /** Call rm_astroobs_zenith_distance_u. */
    public static function zenithDistanceU(Measured $hourAngle, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_zenith_distance_u', 'rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_measured_out * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_zenith_distance_f32_u. */
    public static function zenithDistanceF32U(Measured $hourAngle, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_zenith_distance_f32_u', 'rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_parallactic_angle_u. */
    public static function parallacticAngleU(Measured $hourAngle, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_parallactic_angle_u', 'rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_measured_out * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_parallactic_angle_f32_u. */
    public static function parallacticAngleF32U(Measured $hourAngle, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_parallactic_angle_f32_u', 'rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_hour_angle_at_zenith_distance_u. */
    public static function hourAngleAtZenithDistanceU(Measured $zenith, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_hour_angle_at_zenith_distance_u', 'rm_measured zenith, rm_measured declination, rm_measured latitude, rm_measured_out * out, rm_astroobs_error_detail * detail', [$zenith, $declination, $latitude]);
    }

    /** Call rm_astroobs_hour_angle_at_zenith_distance_f32_u. */
    public static function hourAngleAtZenithDistanceF32U(Measured $zenith, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_hour_angle_at_zenith_distance_f32_u', 'rm_measured_f32 zenith, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$zenith, $declination, $latitude]);
    }

    /** Call rm_astroobs_zenith_distance_rate_u. */
    public static function zenithDistanceRateU(Measured $hourAngle, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_zenith_distance_rate_u', 'rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_measured_out * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_zenith_distance_rate_f32_u. */
    public static function zenithDistanceRateF32U(Measured $hourAngle, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_zenith_distance_rate_f32_u', 'rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_parallactic_angle_rate_u. */
    public static function parallacticAngleRateU(Measured $hourAngle, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_parallactic_angle_rate_u', 'rm_measured hour_angle, rm_measured declination, rm_measured latitude, rm_measured_out * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_parallactic_angle_rate_f32_u. */
    public static function parallacticAngleRateF32U(Measured $hourAngle, Measured $declination, Measured $latitude): MeasuredResult
    {
        return Native::call('rm_astroobs_parallactic_angle_rate_f32_u', 'rm_measured_f32 hour_angle, rm_measured_f32 declination, rm_measured_f32 latitude, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$hourAngle, $declination, $latitude]);
    }

    /** Call rm_astroobs_magnitude_from_flux_ratio_u. */
    public static function magnitudeFromFluxRatioU(Measured $ratio): MeasuredResult
    {
        return Native::call('rm_astroobs_magnitude_from_flux_ratio_u', 'rm_measured ratio, rm_measured_out * out, rm_astroobs_error_detail * detail', [$ratio]);
    }

    /** Call rm_astroobs_magnitude_from_flux_ratio_f32_u. */
    public static function magnitudeFromFluxRatioF32U(Measured $ratio): MeasuredResult
    {
        return Native::call('rm_astroobs_magnitude_from_flux_ratio_f32_u', 'rm_measured_f32 ratio, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$ratio]);
    }

    /** Call rm_astroobs_flux_ratio_from_magnitude_u. */
    public static function fluxRatioFromMagnitudeU(Measured $magnitudeDifference): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_ratio_from_magnitude_u', 'rm_measured magnitude_difference, rm_measured_out * out, rm_astroobs_error_detail * detail', [$magnitudeDifference]);
    }

    /** Call rm_astroobs_flux_ratio_from_magnitude_f32_u. */
    public static function fluxRatioFromMagnitudeF32U(Measured $magnitudeDifference): MeasuredResult
    {
        return Native::call('rm_astroobs_flux_ratio_from_magnitude_f32_u', 'rm_measured_f32 magnitude_difference, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$magnitudeDifference]);
    }

    /** Call rm_astroobs_magnitude_sum_u. */
    public static function magnitudeSumU(Measured $magnitude1, Measured $magnitude2): MeasuredResult
    {
        return Native::call('rm_astroobs_magnitude_sum_u', 'rm_measured magnitude_1, rm_measured magnitude_2, rm_measured_out * out, rm_astroobs_error_detail * detail', [$magnitude1, $magnitude2]);
    }

    /** Call rm_astroobs_magnitude_sum_f32_u. */
    public static function magnitudeSumF32U(Measured $magnitude1, Measured $magnitude2): MeasuredResult
    {
        return Native::call('rm_astroobs_magnitude_sum_f32_u', 'rm_measured_f32 magnitude_1, rm_measured_f32 magnitude_2, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$magnitude1, $magnitude2]);
    }

    /** Call rm_astroobs_distance_modulus_u. */
    public static function distanceModulusU(Measured $distancePc): MeasuredResult
    {
        return Native::call('rm_astroobs_distance_modulus_u', 'rm_measured distance_pc, rm_measured_out * out, rm_astroobs_error_detail * detail', [$distancePc]);
    }

    /** Call rm_astroobs_distance_modulus_f32_u. */
    public static function distanceModulusF32U(Measured $distancePc): MeasuredResult
    {
        return Native::call('rm_astroobs_distance_modulus_f32_u', 'rm_measured_f32 distance_pc, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$distancePc]);
    }

    /** Call rm_astroobs_distance_from_modulus_u. */
    public static function distanceFromModulusU(Measured $modulus): MeasuredResult
    {
        return Native::call('rm_astroobs_distance_from_modulus_u', 'rm_measured modulus, rm_measured_out * out, rm_astroobs_error_detail * detail', [$modulus]);
    }

    /** Call rm_astroobs_distance_from_modulus_f32_u. */
    public static function distanceFromModulusF32U(Measured $modulus): MeasuredResult
    {
        return Native::call('rm_astroobs_distance_from_modulus_f32_u', 'rm_measured_f32 modulus, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$modulus]);
    }

    /** Call rm_astroobs_absolute_magnitude_u. */
    public static function absoluteMagnitudeU(Measured $magnitude, Measured $distancePc): MeasuredResult
    {
        return Native::call('rm_astroobs_absolute_magnitude_u', 'rm_measured magnitude, rm_measured distance_pc, rm_measured_out * out, rm_astroobs_error_detail * detail', [$magnitude, $distancePc]);
    }

    /** Call rm_astroobs_absolute_magnitude_f32_u. */
    public static function absoluteMagnitudeF32U(Measured $magnitude, Measured $distancePc): MeasuredResult
    {
        return Native::call('rm_astroobs_absolute_magnitude_f32_u', 'rm_measured_f32 magnitude, rm_measured_f32 distance_pc, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$magnitude, $distancePc]);
    }

    /** Call rm_astroobs_magnitude_per_pixel_u. */
    public static function magnitudePerPixelU(Measured $surfaceBrightness, Measured $pixelArea): MeasuredResult
    {
        return Native::call('rm_astroobs_magnitude_per_pixel_u', 'rm_measured surface_brightness, rm_measured pixel_area, rm_measured_out * out, rm_astroobs_error_detail * detail', [$surfaceBrightness, $pixelArea]);
    }

    /** Call rm_astroobs_magnitude_per_pixel_f32_u. */
    public static function magnitudePerPixelF32U(Measured $surfaceBrightness, Measured $pixelArea): MeasuredResult
    {
        return Native::call('rm_astroobs_magnitude_per_pixel_f32_u', 'rm_measured_f32 surface_brightness, rm_measured_f32 pixel_area, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$surfaceBrightness, $pixelArea]);
    }

    /** Call rm_astroobs_count_rate_u. */
    public static function countRateU(Measured $magnitude, Measured $zeroPoint): MeasuredResult
    {
        return Native::call('rm_astroobs_count_rate_u', 'rm_measured magnitude, rm_measured zero_point, rm_measured_out * out, rm_astroobs_error_detail * detail', [$magnitude, $zeroPoint]);
    }

    /** Call rm_astroobs_count_rate_f32_u. */
    public static function countRateF32U(Measured $magnitude, Measured $zeroPoint): MeasuredResult
    {
        return Native::call('rm_astroobs_count_rate_f32_u', 'rm_measured_f32 magnitude, rm_measured_f32 zero_point, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$magnitude, $zeroPoint]);
    }

    /** Call rm_astroobs_surface_brightness_u. */
    public static function surfaceBrightnessU(Measured $magnitude, Measured $pixelArea): MeasuredResult
    {
        return Native::call('rm_astroobs_surface_brightness_u', 'rm_measured magnitude, rm_measured pixel_area, rm_measured_out * out, rm_astroobs_error_detail * detail', [$magnitude, $pixelArea]);
    }

    /** Call rm_astroobs_surface_brightness_f32_u. */
    public static function surfaceBrightnessF32U(Measured $magnitude, Measured $pixelArea): MeasuredResult
    {
        return Native::call('rm_astroobs_surface_brightness_f32_u', 'rm_measured_f32 magnitude, rm_measured_f32 pixel_area, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$magnitude, $pixelArea]);
    }

    /** Call rm_astroobs_apparent_magnitude_u. */
    public static function apparentMagnitudeU(Measured $absolute, Measured $distancePc): MeasuredResult
    {
        return Native::call('rm_astroobs_apparent_magnitude_u', 'rm_measured absolute, rm_measured distance_pc, rm_measured_out * out, rm_astroobs_error_detail * detail', [$absolute, $distancePc]);
    }

    /** Call rm_astroobs_apparent_magnitude_f32_u. */
    public static function apparentMagnitudeF32U(Measured $absolute, Measured $distancePc): MeasuredResult
    {
        return Native::call('rm_astroobs_apparent_magnitude_f32_u', 'rm_measured_f32 absolute, rm_measured_f32 distance_pc, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$absolute, $distancePc]);
    }

    /** Call rm_astroobs_magnitude_error_from_snr_u. */
    public static function magnitudeErrorFromSnrU(Measured $snr): MeasuredResult
    {
        return Native::call('rm_astroobs_magnitude_error_from_snr_u', 'rm_measured snr, rm_measured_out * out, rm_astroobs_error_detail * detail', [$snr]);
    }

    /** Call rm_astroobs_magnitude_error_from_snr_f32_u. */
    public static function magnitudeErrorFromSnrF32U(Measured $snr): MeasuredResult
    {
        return Native::call('rm_astroobs_magnitude_error_from_snr_f32_u', 'rm_measured_f32 snr, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$snr]);
    }

    /** Call rm_astroobs_ozone_column_from_dobson_u. */
    public static function ozoneColumnFromDobsonU(Measured $dobson): MeasuredResult
    {
        return Native::call('rm_astroobs_ozone_column_from_dobson_u', 'rm_measured dobson, rm_measured_out * out, rm_astroobs_error_detail * detail', [$dobson]);
    }

    /** Call rm_astroobs_ozone_column_from_dobson_f32_u. */
    public static function ozoneColumnFromDobsonF32U(Measured $dobson): MeasuredResult
    {
        return Native::call('rm_astroobs_ozone_column_from_dobson_f32_u', 'rm_measured_f32 dobson, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$dobson]);
    }

    /** Call rm_astroobs_ozone_optical_depth_u. */
    public static function ozoneOpticalDepthU(Measured $crossSection, Measured $dobson): MeasuredResult
    {
        return Native::call('rm_astroobs_ozone_optical_depth_u', 'rm_measured cross_section, rm_measured dobson, rm_measured_out * out, rm_astroobs_error_detail * detail', [$crossSection, $dobson]);
    }

    /** Call rm_astroobs_ozone_optical_depth_f32_u. */
    public static function ozoneOpticalDepthF32U(Measured $crossSection, Measured $dobson): MeasuredResult
    {
        return Native::call('rm_astroobs_ozone_optical_depth_f32_u', 'rm_measured_f32 cross_section, rm_measured_f32 dobson, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$crossSection, $dobson]);
    }

    /** Call rm_astroobs_ozone_extinction_magnitude_u. */
    public static function ozoneExtinctionMagnitudeU(Measured $opticalDepth, Measured $airmass): MeasuredResult
    {
        return Native::call('rm_astroobs_ozone_extinction_magnitude_u', 'rm_measured optical_depth, rm_measured airmass, rm_measured_out * out, rm_astroobs_error_detail * detail', [$opticalDepth, $airmass]);
    }

    /** Call rm_astroobs_ozone_extinction_magnitude_f32_u. */
    public static function ozoneExtinctionMagnitudeF32U(Measured $opticalDepth, Measured $airmass): MeasuredResult
    {
        return Native::call('rm_astroobs_ozone_extinction_magnitude_f32_u', 'rm_measured_f32 optical_depth, rm_measured_f32 airmass, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$opticalDepth, $airmass]);
    }

    /** Call rm_astroobs_plate_scale_u. */
    public static function plateScaleU(Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_plate_scale_u', 'rm_measured focal_length, rm_measured_out * out, rm_astroobs_error_detail * detail', [$focalLength]);
    }

    /** Call rm_astroobs_plate_scale_f32_u. */
    public static function plateScaleF32U(Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_plate_scale_f32_u', 'rm_measured_f32 focal_length, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$focalLength]);
    }

    /** Call rm_astroobs_angular_size_u. */
    public static function angularSizeU(Measured $size, Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_angular_size_u', 'rm_measured size, rm_measured focal_length, rm_measured_out * out, rm_astroobs_error_detail * detail', [$size, $focalLength]);
    }

    /** Call rm_astroobs_angular_size_f32_u. */
    public static function angularSizeF32U(Measured $size, Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_angular_size_f32_u', 'rm_measured_f32 size, rm_measured_f32 focal_length, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$size, $focalLength]);
    }

    /** Call rm_astroobs_size_from_angle_u. */
    public static function sizeFromAngleU(Measured $angle, Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_size_from_angle_u', 'rm_measured angle, rm_measured focal_length, rm_measured_out * out, rm_astroobs_error_detail * detail', [$angle, $focalLength]);
    }

    /** Call rm_astroobs_size_from_angle_f32_u. */
    public static function sizeFromAngleF32U(Measured $angle, Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_size_from_angle_f32_u', 'rm_measured_f32 angle, rm_measured_f32 focal_length, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$angle, $focalLength]);
    }

    /** Call rm_astroobs_focal_plane_angle_u. */
    public static function focalPlaneAngleU(Measured $offset, Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_focal_plane_angle_u', 'rm_measured offset, rm_measured focal_length, rm_measured_out * out, rm_astroobs_error_detail * detail', [$offset, $focalLength]);
    }

    /** Call rm_astroobs_focal_plane_angle_f32_u. */
    public static function focalPlaneAngleF32U(Measured $offset, Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_focal_plane_angle_f32_u', 'rm_measured_f32 offset, rm_measured_f32 focal_length, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$offset, $focalLength]);
    }

    /** Call rm_astroobs_focal_plane_offset_u. */
    public static function focalPlaneOffsetU(Measured $angle, Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_focal_plane_offset_u', 'rm_measured angle, rm_measured focal_length, rm_measured_out * out, rm_astroobs_error_detail * detail', [$angle, $focalLength]);
    }

    /** Call rm_astroobs_focal_plane_offset_f32_u. */
    public static function focalPlaneOffsetF32U(Measured $angle, Measured $focalLength): MeasuredResult
    {
        return Native::call('rm_astroobs_focal_plane_offset_f32_u', 'rm_measured_f32 angle, rm_measured_f32 focal_length, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$angle, $focalLength]);
    }

    /** Call rm_astroobs_diffraction_limit_u. */
    public static function diffractionLimitU(Measured $wavelength, Measured $aperture): MeasuredResult
    {
        return Native::call('rm_astroobs_diffraction_limit_u', 'rm_measured wavelength, rm_measured aperture, rm_measured_out * out, rm_astroobs_error_detail * detail', [$wavelength, $aperture]);
    }

    /** Call rm_astroobs_diffraction_limit_f32_u. */
    public static function diffractionLimitF32U(Measured $wavelength, Measured $aperture): MeasuredResult
    {
        return Native::call('rm_astroobs_diffraction_limit_f32_u', 'rm_measured_f32 wavelength, rm_measured_f32 aperture, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$wavelength, $aperture]);
    }

    /** Call rm_astroobs_refraction_from_apparent_u. */
    public static function refractionFromApparentU(Measured $apparentZenith, Measured $index): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_from_apparent_u', 'rm_measured apparent_zenith, rm_measured index, rm_measured_out * out, rm_astroobs_error_detail * detail', [$apparentZenith, $index]);
    }

    /** Call rm_astroobs_refraction_from_apparent_f32_u. */
    public static function refractionFromApparentF32U(Measured $apparentZenith, Measured $index): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_from_apparent_f32_u', 'rm_measured_f32 apparent_zenith, rm_measured_f32 index, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$apparentZenith, $index]);
    }

    /** Call rm_astroobs_refraction_from_true_u. */
    public static function refractionFromTrueU(Measured $trueZenith, Measured $index): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_from_true_u', 'rm_measured true_zenith, rm_measured index, rm_measured_out * out, rm_astroobs_error_detail * detail', [$trueZenith, $index]);
    }

    /** Call rm_astroobs_refraction_from_true_f32_u. */
    public static function refractionFromTrueF32U(Measured $trueZenith, Measured $index): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_from_true_f32_u', 'rm_measured_f32 true_zenith, rm_measured_f32 index, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$trueZenith, $index]);
    }

    /** Call rm_astroobs_differential_refraction_u. */
    public static function differentialRefractionU(Measured $trueZenith, Measured $index1, Measured $index2): MeasuredResult
    {
        return Native::call('rm_astroobs_differential_refraction_u', 'rm_measured true_zenith, rm_measured index_1, rm_measured index_2, rm_measured_out * out, rm_astroobs_error_detail * detail', [$trueZenith, $index1, $index2]);
    }

    /** Call rm_astroobs_differential_refraction_f32_u. */
    public static function differentialRefractionF32U(Measured $trueZenith, Measured $index1, Measured $index2): MeasuredResult
    {
        return Native::call('rm_astroobs_differential_refraction_f32_u', 'rm_measured_f32 true_zenith, rm_measured_f32 index_1, rm_measured_f32 index_2, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$trueZenith, $index1, $index2]);
    }

    /** Call rm_astroobs_refraction_tan_series_u. */
    public static function refractionTanSeriesU(Measured $apparentZenith, Measured $a, Measured $b): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_tan_series_u', 'rm_measured apparent_zenith, rm_measured a, rm_measured b, rm_measured_out * out, rm_astroobs_error_detail * detail', [$apparentZenith, $a, $b]);
    }

    /** Call rm_astroobs_refraction_tan_series_f32_u. */
    public static function refractionTanSeriesF32U(Measured $apparentZenith, Measured $a, Measured $b): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_tan_series_f32_u', 'rm_measured_f32 apparent_zenith, rm_measured_f32 a, rm_measured_f32 b, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$apparentZenith, $a, $b]);
    }

    /** Call rm_astroobs_refraction_shell_from_apparent_u. */
    public static function refractionShellFromApparentU(Measured $apparentZenith, Measured $index, Measured $radiusRatio): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_shell_from_apparent_u', 'rm_measured apparent_zenith, rm_measured index, rm_measured radius_ratio, rm_measured_out * out, rm_astroobs_error_detail * detail', [$apparentZenith, $index, $radiusRatio]);
    }

    /** Call rm_astroobs_refraction_shell_from_apparent_f32_u. */
    public static function refractionShellFromApparentF32U(Measured $apparentZenith, Measured $index, Measured $radiusRatio): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_shell_from_apparent_f32_u', 'rm_measured_f32 apparent_zenith, rm_measured_f32 index, rm_measured_f32 radius_ratio, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$apparentZenith, $index, $radiusRatio]);
    }

    /** Call rm_astroobs_refraction_shell_from_true_u. */
    public static function refractionShellFromTrueU(Measured $trueZenith, Measured $index, Measured $radiusRatio): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_shell_from_true_u', 'rm_measured true_zenith, rm_measured index, rm_measured radius_ratio, rm_measured_out * out, rm_astroobs_error_detail * detail', [$trueZenith, $index, $radiusRatio]);
    }

    /** Call rm_astroobs_refraction_shell_from_true_f32_u. */
    public static function refractionShellFromTrueF32U(Measured $trueZenith, Measured $index, Measured $radiusRatio): MeasuredResult
    {
        return Native::call('rm_astroobs_refraction_shell_from_true_f32_u', 'rm_measured_f32 true_zenith, rm_measured_f32 index, rm_measured_f32 radius_ratio, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$trueZenith, $index, $radiusRatio]);
    }

    /** Call rm_astroobs_dawes_limit_u. */
    public static function dawesLimitU(Measured $aperture): MeasuredResult
    {
        return Native::call('rm_astroobs_dawes_limit_u', 'rm_measured aperture, rm_measured_out * out, rm_astroobs_error_detail * detail', [$aperture]);
    }

    /** Call rm_astroobs_dawes_limit_f32_u. */
    public static function dawesLimitF32U(Measured $aperture): MeasuredResult
    {
        return Native::call('rm_astroobs_dawes_limit_f32_u', 'rm_measured_f32 aperture, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$aperture]);
    }

    /** Call rm_astroobs_seeing_fwhm_fried_u. */
    public static function seeingFwhmFriedU(Measured $wavelength, Measured $r0): MeasuredResult
    {
        return Native::call('rm_astroobs_seeing_fwhm_fried_u', 'rm_measured wavelength, rm_measured r0, rm_measured_out * out, rm_astroobs_error_detail * detail', [$wavelength, $r0]);
    }

    /** Call rm_astroobs_seeing_fwhm_fried_f32_u. */
    public static function seeingFwhmFriedF32U(Measured $wavelength, Measured $r0): MeasuredResult
    {
        return Native::call('rm_astroobs_seeing_fwhm_fried_f32_u', 'rm_measured_f32 wavelength, rm_measured_f32 r0, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$wavelength, $r0]);
    }

    /** Call rm_astroobs_seeing_fwhm_power_u. */
    public static function seeingFwhmPowerU(Measured $fwhmRef, Measured $wavelength, Measured $referenceWavelength): MeasuredResult
    {
        return Native::call('rm_astroobs_seeing_fwhm_power_u', 'rm_measured fwhm_ref, rm_measured wavelength, rm_measured reference_wavelength, rm_measured_out * out, rm_astroobs_error_detail * detail', [$fwhmRef, $wavelength, $referenceWavelength]);
    }

    /** Call rm_astroobs_seeing_fwhm_power_f32_u. */
    public static function seeingFwhmPowerF32U(Measured $fwhmRef, Measured $wavelength, Measured $referenceWavelength): MeasuredResult
    {
        return Native::call('rm_astroobs_seeing_fwhm_power_f32_u', 'rm_measured_f32 fwhm_ref, rm_measured_f32 wavelength, rm_measured_f32 reference_wavelength, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$fwhmRef, $wavelength, $referenceWavelength]);
    }

    /** Call rm_astroobs_signal_to_noise_u. */
    public static function signalToNoiseU(Measured $sourceRate, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $pixels, Measured $exposure): MeasuredResult
    {
        return Native::call('rm_astroobs_signal_to_noise_u', 'rm_measured source_rate, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured pixels, rm_measured exposure, rm_measured_out * out, rm_astroobs_error_detail * detail', [$sourceRate, $skyRate, $darkRate, $readNoise, $pixels, $exposure]);
    }

    /** Call rm_astroobs_signal_to_noise_f32_u. */
    public static function signalToNoiseF32U(Measured $sourceRate, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $pixels, Measured $exposure): MeasuredResult
    {
        return Native::call('rm_astroobs_signal_to_noise_f32_u', 'rm_measured_f32 source_rate, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 pixels, rm_measured_f32 exposure, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$sourceRate, $skyRate, $darkRate, $readNoise, $pixels, $exposure]);
    }

    /** Call rm_astroobs_exposure_time_u. */
    public static function exposureTimeU(Measured $snr, Measured $sourceRate, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $pixels): MeasuredResult
    {
        return Native::call('rm_astroobs_exposure_time_u', 'rm_measured snr, rm_measured source_rate, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured pixels, rm_measured_out * out, rm_astroobs_error_detail * detail', [$snr, $sourceRate, $skyRate, $darkRate, $readNoise, $pixels]);
    }

    /** Call rm_astroobs_exposure_time_f32_u. */
    public static function exposureTimeF32U(Measured $snr, Measured $sourceRate, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $pixels): MeasuredResult
    {
        return Native::call('rm_astroobs_exposure_time_f32_u', 'rm_measured_f32 snr, rm_measured_f32 source_rate, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 pixels, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$snr, $sourceRate, $skyRate, $darkRate, $readNoise, $pixels]);
    }

    /** Call rm_astroobs_limiting_source_rate_u. */
    public static function limitingSourceRateU(Measured $snr, Measured $exposure, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $pixels): MeasuredResult
    {
        return Native::call('rm_astroobs_limiting_source_rate_u', 'rm_measured snr, rm_measured exposure, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured pixels, rm_measured_out * out, rm_astroobs_error_detail * detail', [$snr, $exposure, $skyRate, $darkRate, $readNoise, $pixels]);
    }

    /** Call rm_astroobs_limiting_source_rate_f32_u. */
    public static function limitingSourceRateF32U(Measured $snr, Measured $exposure, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $pixels): MeasuredResult
    {
        return Native::call('rm_astroobs_limiting_source_rate_f32_u', 'rm_measured_f32 snr, rm_measured_f32 exposure, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 pixels, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$snr, $exposure, $skyRate, $darkRate, $readNoise, $pixels]);
    }

    /** Call rm_astroobs_signal_to_noise_ccd_u. */
    public static function signalToNoiseCcdU(Measured $sourceRate, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $digitizationNoise, Measured $pixels, Measured $skyPixels, Measured $exposure): MeasuredResult
    {
        return Native::call('rm_astroobs_signal_to_noise_ccd_u', 'rm_measured source_rate, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured digitization_noise, rm_measured pixels, rm_measured sky_pixels, rm_measured exposure, rm_measured_out * out, rm_astroobs_error_detail * detail', [$sourceRate, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels, $exposure]);
    }

    /** Call rm_astroobs_signal_to_noise_ccd_f32_u. */
    public static function signalToNoiseCcdF32U(Measured $sourceRate, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $digitizationNoise, Measured $pixels, Measured $skyPixels, Measured $exposure): MeasuredResult
    {
        return Native::call('rm_astroobs_signal_to_noise_ccd_f32_u', 'rm_measured_f32 source_rate, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 digitization_noise, rm_measured_f32 pixels, rm_measured_f32 sky_pixels, rm_measured_f32 exposure, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$sourceRate, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels, $exposure]);
    }

    /** Call rm_astroobs_exposure_time_ccd_u. */
    public static function exposureTimeCcdU(Measured $snr, Measured $sourceRate, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $digitizationNoise, Measured $pixels, Measured $skyPixels): MeasuredResult
    {
        return Native::call('rm_astroobs_exposure_time_ccd_u', 'rm_measured snr, rm_measured source_rate, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured digitization_noise, rm_measured pixels, rm_measured sky_pixels, rm_measured_out * out, rm_astroobs_error_detail * detail', [$snr, $sourceRate, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels]);
    }

    /** Call rm_astroobs_exposure_time_ccd_f32_u. */
    public static function exposureTimeCcdF32U(Measured $snr, Measured $sourceRate, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $digitizationNoise, Measured $pixels, Measured $skyPixels): MeasuredResult
    {
        return Native::call('rm_astroobs_exposure_time_ccd_f32_u', 'rm_measured_f32 snr, rm_measured_f32 source_rate, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 digitization_noise, rm_measured_f32 pixels, rm_measured_f32 sky_pixels, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$snr, $sourceRate, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels]);
    }

    /** Call rm_astroobs_limiting_source_rate_ccd_u. */
    public static function limitingSourceRateCcdU(Measured $snr, Measured $exposure, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $digitizationNoise, Measured $pixels, Measured $skyPixels): MeasuredResult
    {
        return Native::call('rm_astroobs_limiting_source_rate_ccd_u', 'rm_measured snr, rm_measured exposure, rm_measured sky_rate, rm_measured dark_rate, rm_measured read_noise, rm_measured digitization_noise, rm_measured pixels, rm_measured sky_pixels, rm_measured_out * out, rm_astroobs_error_detail * detail', [$snr, $exposure, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels]);
    }

    /** Call rm_astroobs_limiting_source_rate_ccd_f32_u. */
    public static function limitingSourceRateCcdF32U(Measured $snr, Measured $exposure, Measured $skyRate, Measured $darkRate, Measured $readNoise, Measured $digitizationNoise, Measured $pixels, Measured $skyPixels): MeasuredResult
    {
        return Native::call('rm_astroobs_limiting_source_rate_ccd_f32_u', 'rm_measured_f32 snr, rm_measured_f32 exposure, rm_measured_f32 sky_rate, rm_measured_f32 dark_rate, rm_measured_f32 read_noise, rm_measured_f32 digitization_noise, rm_measured_f32 pixels, rm_measured_f32 sky_pixels, rm_measured_out_f32 * out, rm_astroobs_error_detail * detail', [$snr, $exposure, $skyRate, $darkRate, $readNoise, $digitizationNoise, $pixels, $skyPixels]);
    }

    /** Call rm_astroobs_airmass_plane_parallel_propagate. */
    public static function airmassPlaneParallelPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_airmass_plane_parallel_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_airmass_spherical_propagate. */
    public static function airmassSphericalPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_airmass_spherical_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_airmass_exponential_propagate. */
    public static function airmassExponentialPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_airmass_exponential_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_observed_magnitude_propagate. */
    public static function observedMagnitudePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_observed_magnitude_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_extra_atmospheric_magnitude_propagate. */
    public static function extraAtmosphericMagnitudePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_extra_atmospheric_magnitude_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_transmission_propagate. */
    public static function transmissionPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_transmission_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_extinction_from_optical_depth_propagate. */
    public static function extinctionFromOpticalDepthPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_extinction_from_optical_depth_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_optical_depth_from_extinction_propagate. */
    public static function opticalDepthFromExtinctionPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_optical_depth_from_extinction_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_optical_depth_power_law_propagate. */
    public static function opticalDepthPowerLawPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_optical_depth_power_law_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_angstrom_exponent_propagate. */
    public static function angstromExponentPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_angstrom_exponent_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_rayleigh_optical_depth_propagate. */
    public static function rayleighOpticalDepthPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_rayleigh_optical_depth_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_ab_magnitude_propagate. */
    public static function abMagnitudePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_ab_magnitude_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_flux_density_from_ab_propagate. */
    public static function fluxDensityFromAbPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_flux_density_from_ab_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_st_magnitude_propagate. */
    public static function stMagnitudePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_st_magnitude_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_flux_density_from_st_propagate. */
    public static function fluxDensityFromStPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_flux_density_from_st_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_flux_nu_from_lambda_propagate. */
    public static function fluxNuFromLambdaPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_flux_nu_from_lambda_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_flux_lambda_from_nu_propagate. */
    public static function fluxLambdaFromNuPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_flux_lambda_from_nu_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_zenith_distance_propagate. */
    public static function zenithDistancePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_zenith_distance_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_parallactic_angle_propagate. */
    public static function parallacticAnglePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_parallactic_angle_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_hour_angle_at_zenith_distance_propagate. */
    public static function hourAngleAtZenithDistancePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_hour_angle_at_zenith_distance_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_zenith_distance_rate_propagate. */
    public static function zenithDistanceRatePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_zenith_distance_rate_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_parallactic_angle_rate_propagate. */
    public static function parallacticAngleRatePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_parallactic_angle_rate_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_magnitude_from_flux_ratio_propagate. */
    public static function magnitudeFromFluxRatioPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_magnitude_from_flux_ratio_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_flux_ratio_from_magnitude_propagate. */
    public static function fluxRatioFromMagnitudePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_flux_ratio_from_magnitude_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_magnitude_sum_propagate. */
    public static function magnitudeSumPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_magnitude_sum_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_distance_modulus_propagate. */
    public static function distanceModulusPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_distance_modulus_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_distance_from_modulus_propagate. */
    public static function distanceFromModulusPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_distance_from_modulus_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_absolute_magnitude_propagate. */
    public static function absoluteMagnitudePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_absolute_magnitude_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_magnitude_per_pixel_propagate. */
    public static function magnitudePerPixelPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_magnitude_per_pixel_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_count_rate_propagate. */
    public static function countRatePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_count_rate_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_surface_brightness_propagate. */
    public static function surfaceBrightnessPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_surface_brightness_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_apparent_magnitude_propagate. */
    public static function apparentMagnitudePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_apparent_magnitude_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_magnitude_error_from_snr_propagate. */
    public static function magnitudeErrorFromSnrPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_magnitude_error_from_snr_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_ozone_column_from_dobson_propagate. */
    public static function ozoneColumnFromDobsonPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_ozone_column_from_dobson_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_ozone_optical_depth_propagate. */
    public static function ozoneOpticalDepthPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_ozone_optical_depth_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_ozone_extinction_magnitude_propagate. */
    public static function ozoneExtinctionMagnitudePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_ozone_extinction_magnitude_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_plate_scale_propagate. */
    public static function plateScalePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_plate_scale_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_angular_size_propagate. */
    public static function angularSizePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_angular_size_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_size_from_angle_propagate. */
    public static function sizeFromAnglePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_size_from_angle_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_focal_plane_angle_propagate. */
    public static function focalPlaneAnglePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_focal_plane_angle_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_focal_plane_offset_propagate. */
    public static function focalPlaneOffsetPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_focal_plane_offset_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_diffraction_limit_propagate. */
    public static function diffractionLimitPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_diffraction_limit_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_refraction_from_apparent_propagate. */
    public static function refractionFromApparentPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_refraction_from_apparent_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_refraction_from_true_propagate. */
    public static function refractionFromTruePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_refraction_from_true_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_differential_refraction_propagate. */
    public static function differentialRefractionPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_differential_refraction_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_refraction_tan_series_propagate. */
    public static function refractionTanSeriesPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_refraction_tan_series_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_refraction_shell_from_apparent_propagate. */
    public static function refractionShellFromApparentPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_refraction_shell_from_apparent_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_refraction_shell_from_true_propagate. */
    public static function refractionShellFromTruePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_refraction_shell_from_true_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_dawes_limit_propagate. */
    public static function dawesLimitPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_dawes_limit_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_seeing_fwhm_fried_propagate. */
    public static function seeingFwhmFriedPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_seeing_fwhm_fried_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_seeing_fwhm_power_propagate. */
    public static function seeingFwhmPowerPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_seeing_fwhm_power_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_signal_to_noise_propagate. */
    public static function signalToNoisePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_signal_to_noise_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_exposure_time_propagate. */
    public static function exposureTimePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_exposure_time_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_limiting_source_rate_propagate. */
    public static function limitingSourceRatePropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_limiting_source_rate_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_signal_to_noise_ccd_propagate. */
    public static function signalToNoiseCcdPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_signal_to_noise_ccd_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_exposure_time_ccd_propagate. */
    public static function exposureTimeCcdPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_exposure_time_ccd_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_limiting_source_rate_ccd_propagate. */
    public static function limitingSourceRateCcdPropagate(array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_limiting_source_rate_ccd_propagate', 'const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_dust_extinction_magnitude_with_u. */
    public static function dustExtinctionMagnitudeWithU(Settings $settings, float $wavelengthUm, Measured $colourExcess): MeasuredResult
    {
        return Native::call('rm_astroobs_dust_extinction_magnitude_with_u', 'const uint8_t * settings, double wavelength_um, rm_measured colour_excess, rm_measured_out * out, rm_astroobs_error_detail * detail', [$settings, $wavelengthUm, $colourExcess]);
    }

    /** Call rm_astroobs_stellar_colour_excess_with_u. */
    public static function stellarColourExcessWithU(Settings $settings, Measured $nebularColourExcess): MeasuredResult
    {
        return Native::call('rm_astroobs_stellar_colour_excess_with_u', 'const uint8_t * settings, rm_measured nebular_colour_excess, rm_measured_out * out, rm_astroobs_error_detail * detail', [$settings, $nebularColourExcess]);
    }

    /** Call rm_astroobs_dust_extinction_magnitude_with_propagate. */
    public static function dustExtinctionMagnitudeWithPropagate(Settings $settings, float $wavelengthUm, array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_dust_extinction_magnitude_with_propagate', 'const uint8_t * settings, double wavelength_um, const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$settings, $wavelengthUm, $value, $stdDev, $corr]);
    }

    /** Call rm_astroobs_stellar_colour_excess_with_propagate. */
    public static function stellarColourExcessWithPropagate(Settings $settings, array $value, array $stdDev, ?array $corr): PropagateResult
    {
        return Native::call('rm_astroobs_stellar_colour_excess_with_propagate', 'const uint8_t * settings, const double * value, const double * std_dev, const double * corr, double * out_value, double * out_std_dev, int32_t * out_note, double * out_grad, rm_astroobs_error_detail * detail', [$settings, $value, $stdDev, $corr]);
    }
}
