// The settings argument of the functions that have a settings form in the C library.

namespace RiceMath.AstroObs;

public static partial class AstroObsLib
{
    /// <summary>The function AbMagnitude with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="fluxDensity">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double AbMagnitude(double fluxDensity, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_ab_magnitude_with(settings.Block, fluxDensity, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function FluxDensityFromAb with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="magnitude">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double FluxDensityFromAb(double magnitude, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_density_from_ab_with(settings.Block, magnitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function StMagnitude with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="fluxDensity">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double StMagnitude(double fluxDensity, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_st_magnitude_with(settings.Block, fluxDensity, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function FluxDensityFromSt with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="magnitude">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double FluxDensityFromSt(double magnitude, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_flux_density_from_st_with(settings.Block, magnitude, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function AirRefractivity with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="vacuumWavelength">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double AirRefractivity(double vacuumWavelength, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_air_refractivity_with(settings.Block, vacuumWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function AirWavelengthFromVacuum with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="vacuumWavelength">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double AirWavelengthFromVacuum(double vacuumWavelength, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_air_wavelength_from_vacuum_with(settings.Block, vacuumWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function VacuumWavelengthFromAir with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="airWavelength">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double VacuumWavelengthFromAir(double airWavelength, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_vacuum_wavelength_from_air_with(settings.Block, airWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function VelocityFromRedshift with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="redshift">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double VelocityFromRedshift(double redshift, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_velocity_from_redshift_with(settings.Block, redshift, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function RedshiftFromVelocity with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="velocityKmS">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double RedshiftFromVelocity(double velocityKmS, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_redshift_from_velocity_with(settings.Block, velocityKmS, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function VelocityFromWavelength with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="wavelength">An input of the function.</param>
    /// <param name="restWavelength">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double VelocityFromWavelength(double wavelength, double restWavelength, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_velocity_from_wavelength_with(settings.Block, wavelength, restWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function DustExtinctionRatio with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="wavelengthUm">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double DustExtinctionRatio(double wavelengthUm, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_dust_extinction_ratio_with(settings.Block, wavelengthUm, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function DustExtinctionCoefficient with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="wavelengthUm">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double DustExtinctionCoefficient(double wavelengthUm, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_dust_extinction_coefficient_with(settings.Block, wavelengthUm, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function DustExtinctionMagnitude with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="wavelengthUm">An input of the function.</param>
    /// <param name="colourExcess">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double DustExtinctionMagnitude(double wavelengthUm, double colourExcess, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_dust_extinction_magnitude_with(settings.Block, wavelengthUm, colourExcess, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function StellarColourExcess with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="nebularColourExcess">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double StellarColourExcess(double nebularColourExcess, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_stellar_colour_excess_with(settings.Block, nebularColourExcess, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function RayleighOpticalDepth with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="tauRef">An input of the function.</param>
    /// <param name="wavelength">An input of the function.</param>
    /// <param name="wavelengthRef">An input of the function.</param>
    /// <param name="pressure">An input of the function.</param>
    /// <param name="pressureRef">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double RayleighOpticalDepth(double tauRef, double wavelength, double wavelengthRef, double pressure, double pressureRef, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_rayleigh_optical_depth_with(settings.Block, tauRef, wavelength, wavelengthRef, pressure, pressureRef, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function DawesLimit with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="aperture">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double DawesLimit(double aperture, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_dawes_limit_with(settings.Block, aperture, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function SeeingFwhmFried with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="wavelength">An input of the function.</param>
    /// <param name="r0">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double SeeingFwhmFried(double wavelength, double r0, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_seeing_fwhm_fried_with(settings.Block, wavelength, r0, out var result, ref detail);
        Check(code, in detail);
        return result;
    }

    /// <summary>The function SeeingFwhmPower with the numbers of the given settings; the selector comes from the settings.</summary>
    /// <param name="settings">The settings.</param>
    /// <param name="fwhmRef">An input of the function.</param>
    /// <param name="wavelength">An input of the function.</param>
    /// <param name="referenceWavelength">An input of the function.</param>
    /// <returns>The result.</returns>
    public static double SeeingFwhmPower(double fwhmRef, double wavelength, double referenceWavelength, Settings settings)
    {
        var detail = default(ErrorDetail);
        int code = Native.rm_astroobs_seeing_fwhm_power_with(settings.Block, fwhmRef, wavelength, referenceWavelength, out var result, ref detail);
        Check(code, in detail);
        return result;
    }
}
