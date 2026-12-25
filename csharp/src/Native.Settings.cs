// Settings calls of the C library (rm_astroobs_settings_*); the text is parsed in C only.

using System.Runtime.InteropServices;

namespace RiceMath.AstroObs;

internal static partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_size", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial nuint rm_astroobs_settings_size();

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_default", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_default(Span<byte> settings, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_get", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_get(ReadOnlySpan<byte> settings, string key, out double value, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_set", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_set(Span<byte> settings, string key, double value, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_set_named", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_set_named(Span<byte> settings, string key, string name, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_get_named", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_get_named(ReadOnlySpan<byte> settings, string key, Span<byte> buffer, nuint capacity, out nuint length, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_apply_yaml", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_apply_yaml(Span<byte> settings, string text, out nuint count, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_apply_env_text", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_apply_env_text(Span<byte> settings, string text, out nuint count, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_apply_env_var", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_apply_env_var(Span<byte> settings, string name, string value, out int applied, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_write_yaml", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_write_yaml(ReadOnlySpan<byte> settings, Span<byte> buffer, nuint capacity, out nuint length, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_fingerprint", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_fingerprint(ReadOnlySpan<byte> settings, out ulong value, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_settings_validate", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_settings_validate(ReadOnlySpan<byte> settings, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_ab_magnitude_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_ab_magnitude_with(ReadOnlySpan<byte> settings, double fluxDensity, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_density_from_ab_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_flux_density_from_ab_with(ReadOnlySpan<byte> settings, double magnitude, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_st_magnitude_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_st_magnitude_with(ReadOnlySpan<byte> settings, double fluxDensity, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_flux_density_from_st_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_flux_density_from_st_with(ReadOnlySpan<byte> settings, double magnitude, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_air_refractivity_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_air_refractivity_with(ReadOnlySpan<byte> settings, double vacuumWavelength, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_air_wavelength_from_vacuum_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_air_wavelength_from_vacuum_with(ReadOnlySpan<byte> settings, double vacuumWavelength, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_vacuum_wavelength_from_air_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_vacuum_wavelength_from_air_with(ReadOnlySpan<byte> settings, double airWavelength, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_velocity_from_redshift_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_velocity_from_redshift_with(ReadOnlySpan<byte> settings, double redshift, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_redshift_from_velocity_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_redshift_from_velocity_with(ReadOnlySpan<byte> settings, double velocityKmS, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_velocity_from_wavelength_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_velocity_from_wavelength_with(ReadOnlySpan<byte> settings, double wavelength, double restWavelength, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_dust_extinction_ratio_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_dust_extinction_ratio_with(ReadOnlySpan<byte> settings, double wavelengthUm, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_dust_extinction_coefficient_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_dust_extinction_coefficient_with(ReadOnlySpan<byte> settings, double wavelengthUm, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_dust_extinction_magnitude_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_dust_extinction_magnitude_with(ReadOnlySpan<byte> settings, double wavelengthUm, double colourExcess, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_stellar_colour_excess_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_stellar_colour_excess_with(ReadOnlySpan<byte> settings, double nebularColourExcess, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_rayleigh_optical_depth_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_rayleigh_optical_depth_with(ReadOnlySpan<byte> settings, double tauRef, double wavelength, double wavelengthRef, double pressure, double pressureRef, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_dawes_limit_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_dawes_limit_with(ReadOnlySpan<byte> settings, double aperture, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_seeing_fwhm_fried_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_seeing_fwhm_fried_with(ReadOnlySpan<byte> settings, double wavelength, double r0, out double result, ref ErrorDetail detail);

    [LibraryImport(Library, EntryPoint = "rm_astroobs_seeing_fwhm_power_with", StringMarshalling = StringMarshalling.Utf8)]
    internal static partial int rm_astroobs_seeing_fwhm_power_with(ReadOnlySpan<byte> settings, double fwhmRef, double wavelength, double referenceWavelength, out double result, ref ErrorDetail detail);
}
