// The settings argument of the functions that have a settings form in the C library.

namespace RiceMath.AstroObs;

public static partial class AstroObsLib
{
    private delegate int WithSettings(out double result, ref ErrorDetail detail);

    private static double Run(WithSettings call)
    {
        var detail = default(ErrorDetail);
        Check(call(out double result, ref detail), in detail);
        return result;
    }

    /// <summary>AbMagnitude with the numbers of the given settings.</summary>
    public static double AbMagnitude(double fluxDensity, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_ab_magnitude_with(settings.Block, fluxDensity, out r, ref d));

    /// <summary>FluxDensityFromAb with the numbers of the given settings.</summary>
    public static double FluxDensityFromAb(double magnitude, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_flux_density_from_ab_with(settings.Block, magnitude, out r, ref d));

    /// <summary>StMagnitude with the numbers of the given settings.</summary>
    public static double StMagnitude(double fluxDensity, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_st_magnitude_with(settings.Block, fluxDensity, out r, ref d));

    /// <summary>FluxDensityFromSt with the numbers of the given settings.</summary>
    public static double FluxDensityFromSt(double magnitude, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_flux_density_from_st_with(settings.Block, magnitude, out r, ref d));

    /// <summary>AirRefractivity with the numbers of the given settings.</summary>
    public static double AirRefractivity(double vacuumWavelength, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_air_refractivity_with(settings.Block, vacuumWavelength, out r, ref d));

    /// <summary>AirWavelengthFromVacuum with the numbers of the given settings.</summary>
    public static double AirWavelengthFromVacuum(double vacuumWavelength, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_air_wavelength_from_vacuum_with(settings.Block, vacuumWavelength, out r, ref d));

    /// <summary>VacuumWavelengthFromAir with the numbers of the given settings.</summary>
    public static double VacuumWavelengthFromAir(double airWavelength, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_vacuum_wavelength_from_air_with(settings.Block, airWavelength, out r, ref d));

    /// <summary>VelocityFromRedshift with the numbers of the given settings.</summary>
    public static double VelocityFromRedshift(double redshift, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_velocity_from_redshift_with(settings.Block, redshift, out r, ref d));

    /// <summary>RedshiftFromVelocity with the numbers of the given settings.</summary>
    public static double RedshiftFromVelocity(double velocityKmS, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_redshift_from_velocity_with(settings.Block, velocityKmS, out r, ref d));

    /// <summary>VelocityFromWavelength with the numbers of the given settings.</summary>
    public static double VelocityFromWavelength(double wavelength, double restWavelength, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_velocity_from_wavelength_with(settings.Block, wavelength, restWavelength, out r, ref d));

    /// <summary>DustExtinctionRatio with the numbers of the given settings.</summary>
    public static double DustExtinctionRatio(double wavelengthUm, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_dust_extinction_ratio_with(settings.Block, wavelengthUm, out r, ref d));

    /// <summary>DustExtinctionCoefficient with the numbers of the given settings.</summary>
    public static double DustExtinctionCoefficient(double wavelengthUm, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_dust_extinction_coefficient_with(settings.Block, wavelengthUm, out r, ref d));

    /// <summary>DustExtinctionMagnitude with the numbers of the given settings.</summary>
    public static double DustExtinctionMagnitude(double wavelengthUm, double colourExcess, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_dust_extinction_magnitude_with(settings.Block, wavelengthUm, colourExcess, out r, ref d));

    /// <summary>StellarColourExcess with the numbers of the given settings.</summary>
    public static double StellarColourExcess(double nebularColourExcess, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_stellar_colour_excess_with(settings.Block, nebularColourExcess, out r, ref d));

    /// <summary>RayleighOpticalDepth with the numbers of the given settings.</summary>
    public static double RayleighOpticalDepth(double tauRef, double wavelength, double wavelengthRef, double pressure, double pressureRef, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_rayleigh_optical_depth_with(settings.Block, tauRef, wavelength, wavelengthRef, pressure, pressureRef, out r, ref d));

    /// <summary>DawesLimit with the numbers of the given settings.</summary>
    public static double DawesLimit(double aperture, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_dawes_limit_with(settings.Block, aperture, out r, ref d));

    /// <summary>SeeingFwhmFried with the numbers of the given settings.</summary>
    public static double SeeingFwhmFried(double wavelength, double r0, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_seeing_fwhm_fried_with(settings.Block, wavelength, r0, out r, ref d));

    /// <summary>SeeingFwhmPower with the numbers of the given settings.</summary>
    public static double SeeingFwhmPower(double fwhmRef, double wavelength, double referenceWavelength, Settings settings) =>
        Run((out double r, ref ErrorDetail d) => Native.rm_astroobs_seeing_fwhm_power_with(settings.Block, fwhmRef, wavelength, referenceWavelength, out r, ref d));
}
