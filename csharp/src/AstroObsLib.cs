// Typed methods over the C library, written from capi/include/ricemath_astroobs.h.

namespace RiceMath.AstroObs;

/// <summary>Observing calculations: airmass, refraction, brightness, camera exposure and geometry.</summary>
public static partial class AstroObsLib
{
    /// <summary>Result: dimensionless.</summary>
    public static double AirmassPlaneParallel(double zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_plane_parallel(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AirmassPlaneParallel(float zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_plane_parallel_f32(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double AirmassSpherical(double zenith, double radiusRatio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_spherical(zenith, radiusRatio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AirmassSpherical(float zenith, float radiusRatio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_spherical_f32(zenith, radiusRatio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double AirmassExponential(double zenith, double radiusRatio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_exponential(zenith, radiusRatio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AirmassExponential(float zenith, float radiusRatio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_exponential_f32(zenith, radiusRatio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double AirmassYoungIrvine(double zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_young_irvine(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AirmassYoungIrvine(float zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_young_irvine_f32(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double AirmassHardie(double zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_hardie(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AirmassHardie(float zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_hardie_f32(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double AirmassRozenberg(double zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_rozenberg(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AirmassRozenberg(float zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_rozenberg_f32(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double AirmassKastenYoung(double zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_kasten_young(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AirmassKastenYoung(float zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_kasten_young_f32(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double AirmassYoung(double zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_young(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AirmassYoung(float zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_young_f32(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double AirmassPickering(double zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_pickering(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AirmassPickering(float zenith)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_airmass_pickering_f32(zenith, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians.</summary>
    public static double RefractionFromApparent(double apparentZenith, double index)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_from_apparent(apparentZenith, index, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float RefractionFromApparent(float apparentZenith, float index)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_from_apparent_f32(apparentZenith, index, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians.</summary>
    public static double RefractionFromTrue(double trueZenith, double index)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_from_true(trueZenith, index, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float RefractionFromTrue(float trueZenith, float index)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_from_true_f32(trueZenith, index, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians.</summary>
    public static double DifferentialRefraction(double trueZenith, double index1, double index2)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_differential_refraction(trueZenith, index1, index2, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float DifferentialRefraction(float trueZenith, float index1, float index2)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_differential_refraction_f32(trueZenith, index1, index2, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians.</summary>
    public static double RefractionTanSeries(double apparentZenith, double a, double b)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_tan_series(apparentZenith, a, b, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float RefractionTanSeries(float apparentZenith, float a, float b)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_tan_series_f32(apparentZenith, a, b, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians.</summary>
    public static double ZenithDistance(double hourAngle, double declination, double latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_zenith_distance(hourAngle, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ZenithDistance(float hourAngle, float declination, float latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_zenith_distance_f32(hourAngle, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians.</summary>
    public static double ParallacticAngle(double hourAngle, double declination, double latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_parallactic_angle(hourAngle, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ParallacticAngle(float hourAngle, float declination, float latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_parallactic_angle_f32(hourAngle, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians.</summary>
    public static double HourAngleAtZenithDistance(double zenith, double declination, double latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_hour_angle_at_zenith_distance(zenith, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float HourAngleAtZenithDistance(float zenith, float declination, float latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_hour_angle_at_zenith_distance_f32(zenith, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double ObservedMagnitude(double magnitude, double coefficient, double airmass)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_observed_magnitude(magnitude, coefficient, airmass, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ObservedMagnitude(float magnitude, float coefficient, float airmass)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_observed_magnitude_f32(magnitude, coefficient, airmass, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double ExtraAtmosphericMagnitude(double magnitude, double coefficient, double airmass)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_extra_atmospheric_magnitude(magnitude, coefficient, airmass, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ExtraAtmosphericMagnitude(float magnitude, float coefficient, float airmass)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_extra_atmospheric_magnitude_f32(magnitude, coefficient, airmass, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double Transmission(double opticalDepth, double airmass)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_transmission(opticalDepth, airmass, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float Transmission(float opticalDepth, float airmass)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_transmission_f32(opticalDepth, airmass, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes per airmass.</summary>
    public static double ExtinctionFromOpticalDepth(double opticalDepth)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_extinction_from_optical_depth(opticalDepth, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ExtinctionFromOpticalDepth(float opticalDepth)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_extinction_from_optical_depth_f32(opticalDepth, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double OpticalDepthFromExtinction(double coefficient)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_optical_depth_from_extinction(coefficient, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float OpticalDepthFromExtinction(float coefficient)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_optical_depth_from_extinction_f32(coefficient, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double MagnitudeFromFluxRatio(double ratio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_from_flux_ratio(ratio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float MagnitudeFromFluxRatio(float ratio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_from_flux_ratio_f32(ratio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double FluxRatioFromMagnitude(double magnitudeDifference)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_ratio_from_magnitude(magnitudeDifference, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float FluxRatioFromMagnitude(float magnitudeDifference)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_ratio_from_magnitude_f32(magnitudeDifference, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double MagnitudeSum(double magnitude1, double magnitude2)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_sum(magnitude1, magnitude2, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float MagnitudeSum(float magnitude1, float magnitude2)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_sum_f32(magnitude1, magnitude2, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double DistanceModulus(double distancePc)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_distance_modulus(distancePc, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float DistanceModulus(float distancePc)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_distance_modulus_f32(distancePc, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: parsecs.</summary>
    public static double DistanceFromModulus(double modulus)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_distance_from_modulus(modulus, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float DistanceFromModulus(float modulus)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_distance_from_modulus_f32(modulus, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double AbsoluteMagnitude(double magnitude, double distancePc)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_absolute_magnitude(magnitude, distancePc, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AbsoluteMagnitude(float magnitude, float distancePc)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_absolute_magnitude_f32(magnitude, distancePc, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes (brightness and pixel area use the same solid-angle unit).</summary>
    public static double MagnitudePerPixel(double surfaceBrightness, double pixelArea)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_per_pixel(surfaceBrightness, pixelArea, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float MagnitudePerPixel(float surfaceBrightness, float pixelArea)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_per_pixel_f32(surfaceBrightness, pixelArea, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: counts per time unit of the zero point.</summary>
    public static double CountRate(double magnitude, double zeroPoint)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_count_rate(magnitude, zeroPoint, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float CountRate(float magnitude, float zeroPoint)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_count_rate_f32(magnitude, zeroPoint, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes (flux density in Jy).</summary>
    public static double AbMagnitude(double fluxDensity)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ab_magnitude(fluxDensity, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AbMagnitude(float fluxDensity)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ab_magnitude_f32(fluxDensity, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: Jy.</summary>
    public static double FluxDensityFromAb(double magnitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_density_from_ab(magnitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float FluxDensityFromAb(float magnitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_density_from_ab_f32(magnitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes (flux density in erg s^-1 cm^-2 A^-1).</summary>
    public static double StMagnitude(double fluxDensity)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_st_magnitude(fluxDensity, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float StMagnitude(float fluxDensity)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_st_magnitude_f32(fluxDensity, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: erg s^-1 cm^-2 A^-1.</summary>
    public static double FluxDensityFromSt(double magnitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_density_from_st(magnitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float FluxDensityFromSt(float magnitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_density_from_st_f32(magnitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: Jy (input in erg s^-1 cm^-2 A^-1, wavelength in angstrom).</summary>
    public static double FluxNuFromLambda(double fluxDensity, double wavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_nu_from_lambda(fluxDensity, wavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float FluxNuFromLambda(float fluxDensity, float wavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_nu_from_lambda_f32(fluxDensity, wavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: erg s^-1 cm^-2 A^-1 (input in Jy, wavelength in angstrom).</summary>
    public static double FluxLambdaFromNu(double fluxDensity, double wavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_lambda_from_nu(fluxDensity, wavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float FluxLambdaFromNu(float fluxDensity, float wavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_lambda_from_nu_f32(fluxDensity, wavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians per length unit.</summary>
    public static double PlateScale(double focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_plate_scale(focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float PlateScale(float focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_plate_scale_f32(focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians (size and focal length in the same unit).</summary>
    public static double AngularSize(double size, double focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_angular_size(size, focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AngularSize(float size, float focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_angular_size_f32(size, focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: the focal length unit (angle in radians).</summary>
    public static double SizeFromAngle(double angle, double focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_size_from_angle(angle, focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float SizeFromAngle(float angle, float focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_size_from_angle_f32(angle, focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians (offset and focal length in the same unit).</summary>
    public static double FocalPlaneAngle(double offset, double focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_focal_plane_angle(offset, focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float FocalPlaneAngle(float offset, float focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_focal_plane_angle_f32(offset, focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: the focal length unit (angle in radians).</summary>
    public static double FocalPlaneOffset(double angle, double focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_focal_plane_offset(angle, focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float FocalPlaneOffset(float angle, float focalLength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_focal_plane_offset_f32(angle, focalLength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians (wavelength and aperture in the same unit).</summary>
    public static double DiffractionLimit(double wavelength, double aperture)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_diffraction_limit(wavelength, aperture, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float DiffractionLimit(float wavelength, float aperture)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_diffraction_limit_f32(wavelength, aperture, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians (aperture in millimetres).</summary>
    public static double DawesLimit(double aperture)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_dawes_limit(aperture, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float DawesLimit(float aperture)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_dawes_limit_f32(aperture, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians (wavelength and r0 in the same length unit).</summary>
    public static double SeeingFwhmFried(double wavelength, double r0)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_seeing_fwhm_fried(wavelength, r0, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float SeeingFwhmFried(float wavelength, float r0)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_seeing_fwhm_fried_f32(wavelength, r0, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians (reference FWHM in radians; the two wavelengths in the same length unit).</summary>
    public static double SeeingFwhmPower(double fwhmRef, double wavelength, double referenceWavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_seeing_fwhm_power(fwhmRef, wavelength, referenceWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float SeeingFwhmPower(float fwhmRef, float wavelength, float referenceWavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_seeing_fwhm_power_f32(fwhmRef, wavelength, referenceWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel, exposure in that time unit).</summary>
    public static double SignalToNoise(double sourceRate, double skyRate, double darkRate, double readNoise, double pixels, double exposure)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_signal_to_noise(sourceRate, skyRate, darkRate, readNoise, pixels, exposure, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float SignalToNoise(float sourceRate, float skyRate, float darkRate, float readNoise, float pixels, float exposure)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_signal_to_noise_f32(sourceRate, skyRate, darkRate, readNoise, pixels, exposure, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: the rate time unit (source rate in electrons per time unit, sky and dark rates per pixel, read noise in electrons rms per pixel).</summary>
    public static double ExposureTime(double snr, double sourceRate, double skyRate, double darkRate, double readNoise, double pixels)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_exposure_time(snr, sourceRate, skyRate, darkRate, readNoise, pixels, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ExposureTime(float snr, float sourceRate, float skyRate, float darkRate, float readNoise, float pixels)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_exposure_time_f32(snr, sourceRate, skyRate, darkRate, readNoise, pixels, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: electrons per exposure time unit (sky and dark rates per pixel, noise in electrons per pixel).</summary>
    public static double LimitingSourceRate(double snr, double exposure, double skyRate, double darkRate, double readNoise, double pixels)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_limiting_source_rate(snr, exposure, skyRate, darkRate, readNoise, pixels, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float LimitingSourceRate(float snr, float exposure, float skyRate, float darkRate, float readNoise, float pixels)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_limiting_source_rate_f32(snr, exposure, skyRate, darkRate, readNoise, pixels, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes per airmass and magnitudes.</summary>
    public static LineFit LangleyFit(ReadOnlySpan<double> airmass, ReadOnlySpan<double> magnitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_langley_fit(in Native.First(airmass), (nuint)airmass.Length, in Native.First(magnitude), (nuint)magnitude.Length, out var result, ref detail);
        Check(code, in detail);
        return new LineFit(result.Slope, result.Intercept);
    }

    public static LineFitF32 LangleyFit(ReadOnlySpan<float> airmass, ReadOnlySpan<float> magnitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_langley_fit_f32(in Native.First(airmass), (nuint)airmass.Length, in Native.First(magnitude), (nuint)magnitude.Length, out var result, ref detail);
        Check(code, in detail);
        return new LineFitF32(result.Slope, result.Intercept);
    }

    /// <summary>Result: dimensionless.</summary>
    public static double OpticalDepthPowerLaw(double tauRef, double wavelength, double wavelengthRef, double exponent)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_optical_depth_power_law(tauRef, wavelength, wavelengthRef, exponent, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float OpticalDepthPowerLaw(float tauRef, float wavelength, float wavelengthRef, float exponent)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_optical_depth_power_law_f32(tauRef, wavelength, wavelengthRef, exponent, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double AngstromExponent(double tau1, double wavelength1, double tau2, double wavelength2)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_angstrom_exponent(tau1, wavelength1, tau2, wavelength2, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float AngstromExponent(float tau1, float wavelength1, float tau2, float wavelength2)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_angstrom_exponent_f32(tau1, wavelength1, tau2, wavelength2, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double RayleighOpticalDepth(double tauRef, double wavelength, double wavelengthRef, double pressure, double pressureRef)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_rayleigh_optical_depth(tauRef, wavelength, wavelengthRef, pressure, pressureRef, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float RayleighOpticalDepth(float tauRef, float wavelength, float wavelengthRef, float pressure, float pressureRef)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_rayleigh_optical_depth_f32(tauRef, wavelength, wavelengthRef, pressure, pressureRef, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians per radian of hour angle.</summary>
    public static double ZenithDistanceRate(double hourAngle, double declination, double latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_zenith_distance_rate(hourAngle, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ZenithDistanceRate(float hourAngle, float declination, float latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_zenith_distance_rate_f32(hourAngle, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians per radian of hour angle.</summary>
    public static double ParallacticAngleRate(double hourAngle, double declination, double latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_parallactic_angle_rate(hourAngle, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ParallacticAngleRate(float hourAngle, float declination, float latitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_parallactic_angle_rate_f32(hourAngle, declination, latitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double SurfaceBrightness(double magnitude, double pixelArea)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_surface_brightness(magnitude, pixelArea, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float SurfaceBrightness(float magnitude, float pixelArea)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_surface_brightness_f32(magnitude, pixelArea, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double ApparentMagnitude(double absolute, double distancePc)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_apparent_magnitude(absolute, distancePc, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ApparentMagnitude(float absolute, float distancePc)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_apparent_magnitude_f32(absolute, distancePc, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double MagnitudeErrorFromSnr(double snr)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_error_from_snr(snr, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float MagnitudeErrorFromSnr(float snr)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_error_from_snr_f32(snr, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians.</summary>
    public static double RefractionShellFromApparent(double apparentZenith, double index, double radiusRatio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_shell_from_apparent(apparentZenith, index, radiusRatio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float RefractionShellFromApparent(float apparentZenith, float index, float radiusRatio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_shell_from_apparent_f32(apparentZenith, index, radiusRatio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: radians.</summary>
    public static double RefractionShellFromTrue(double trueZenith, double index, double radiusRatio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_shell_from_true(trueZenith, index, radiusRatio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float RefractionShellFromTrue(float trueZenith, float index, float radiusRatio)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_refraction_shell_from_true_f32(trueZenith, index, radiusRatio, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless.</summary>
    public static double SignalToNoiseCcd(double sourceRate, double skyRate, double darkRate, double readNoise, double digitizationNoise, double pixels, double skyPixels, double exposure)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_signal_to_noise_ccd(sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float SignalToNoiseCcd(float sourceRate, float skyRate, float darkRate, float readNoise, float digitizationNoise, float pixels, float skyPixels, float exposure)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_signal_to_noise_ccd_f32(sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: the rate time unit.</summary>
    public static double ExposureTimeCcd(double snr, double sourceRate, double skyRate, double darkRate, double readNoise, double digitizationNoise, double pixels, double skyPixels)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_exposure_time_ccd(snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float ExposureTimeCcd(float snr, float sourceRate, float skyRate, float darkRate, float readNoise, float digitizationNoise, float pixels, float skyPixels)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_exposure_time_ccd_f32(snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: electrons per time unit.</summary>
    public static double LimitingSourceRateCcd(double snr, double exposure, double skyRate, double darkRate, double readNoise, double digitizationNoise, double pixels, double skyPixels)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_limiting_source_rate_ccd(snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float LimitingSourceRateCcd(float snr, float exposure, float skyRate, float darkRate, float readNoise, float digitizationNoise, float pixels, float skyPixels)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_limiting_source_rate_ccd_f32(snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless (cross sections in cm^2 per molecule, ozone column in Dobson units).</summary>
    public static double OzoneOpticalDepthFromTable(ReadOnlySpan<double> wavelengths, ReadOnlySpan<double> crossSections, double wavelength, double dobson)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_optical_depth_from_table(in Native.First(wavelengths), (nuint)wavelengths.Length, in Native.First(crossSections), (nuint)crossSections.Length, wavelength, dobson, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float OzoneOpticalDepthFromTable(ReadOnlySpan<float> wavelengths, ReadOnlySpan<float> crossSections, float wavelength, float dobson)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_optical_depth_from_table_f32(in Native.First(wavelengths), (nuint)wavelengths.Length, in Native.First(crossSections), (nuint)crossSections.Length, wavelength, dobson, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: cm^2 per molecule (wavelengths in any one unit, the same as the query).</summary>
    public static double OzoneCrossSectionInterpolated(ReadOnlySpan<double> wavelengths, ReadOnlySpan<double> crossSections, double wavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_cross_section_interpolated(in Native.First(wavelengths), (nuint)wavelengths.Length, in Native.First(crossSections), (nuint)crossSections.Length, wavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float OzoneCrossSectionInterpolated(ReadOnlySpan<float> wavelengths, ReadOnlySpan<float> crossSections, float wavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_cross_section_interpolated_f32(in Native.First(wavelengths), (nuint)wavelengths.Length, in Native.First(crossSections), (nuint)crossSections.Length, wavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: molecules per cm^2 (column in Dobson units).</summary>
    public static double OzoneColumnFromDobson(double dobson)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_column_from_dobson(dobson, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float OzoneColumnFromDobson(float dobson)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_column_from_dobson_f32(dobson, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: dimensionless (cross section in cm^2 per molecule, column in Dobson units).</summary>
    public static double OzoneOpticalDepth(double crossSection, double dobson)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_optical_depth(crossSection, dobson, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float OzoneOpticalDepth(float crossSection, float dobson)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_optical_depth_f32(crossSection, dobson, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: magnitudes.</summary>
    public static double OzoneExtinctionMagnitude(double opticalDepth, double airmass)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_extinction_magnitude(opticalDepth, airmass, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float OzoneExtinctionMagnitude(float opticalDepth, float airmass)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ozone_extinction_magnitude_f32(opticalDepth, airmass, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Result: Combined magnitude in magnitudes.</summary>
    public static double MagnitudeTotal(ReadOnlySpan<double> magnitudes)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_total(in Native.First(magnitudes), (nuint)magnitudes.Length, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    public static float MagnitudeTotal(ReadOnlySpan<float> magnitudes)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_magnitude_total_f32(in Native.First(magnitudes), (nuint)magnitudes.Length, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double DustExtinctionRatio(int curve, double wavelengthUm, double rV)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_dust_extinction_ratio(curve, wavelengthUm, rV, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double DustExtinctionCoefficient(int curve, double wavelengthUm, double rV)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_dust_extinction_coefficient(curve, wavelengthUm, rV, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double DustExtinctionMagnitude(int curve, double wavelengthUm, double rV, double colourExcess)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_dust_extinction_magnitude(curve, wavelengthUm, rV, colourExcess, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double FluxCorrectedForExtinction(double flux, double extinctionMagnitude)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_corrected_for_extinction(flux, extinctionMagnitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double ColourExcessFromLineRatio(double observedRatio, double intrinsicRatio, double kNumerator, double kDenominator)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_colour_excess_from_line_ratio(observedRatio, intrinsicRatio, kNumerator, kDenominator, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double StellarColourExcess(double nebularColourExcess, double stellarToNebular)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_stellar_colour_excess(nebularColourExcess, stellarToNebular, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double AirRefractivity(int set, double vacuumWavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_air_refractivity(set, vacuumWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double AirWavelengthFromVacuum(int set, double vacuumWavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_air_wavelength_from_vacuum(set, vacuumWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double VacuumWavelengthFromAir(int set, double airWavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_vacuum_wavelength_from_air(set, airWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double VelocityFromRedshift(int convention, double redshift)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_velocity_from_redshift(convention, redshift, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double RedshiftFromVelocity(int convention, double velocityKmS)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_redshift_from_velocity(convention, velocityKmS, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double VelocityFromWavelength(int convention, double wavelength, double restWavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_velocity_from_wavelength(convention, wavelength, restWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double LineWidthKmS(double width, double wavelength)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_line_width_km_s(width, wavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double LineWidthIntrinsic(double observedWidth, double instrumentalWidth)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_line_width_intrinsic(observedWidth, instrumentalWidth, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double KCorrectionPowerLaw(double redshift, double spectralIndex)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_k_correction_power_law(redshift, spectralIndex, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>Dust and spectrum conventions. Selector values and units: see the C header comment and the user page.</summary>
    public static double Log10NuLNu(double fluxDensityJy, double wavelength, double luminosityDistancePc)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_log10_nu_l_nu(fluxDensityJy, wavelength, luminosityDistancePc, out var result, ref detail);
        Check(code, in detail);
        return result;
    }
}
