package Math::RiceMath::AstroObs;
use strict;
use warnings;
use Exporter 'import';
use Symbol qw(qualify_to_ref);
use Math::RiceMath::AstroObs::FFI;
our $VERSION = '0.1.0';
our @EXPORT_OK;
my @functions = (
    [qw(airmass_plane_parallel rm_astroobs_airmass_plane_parallel zenith)],
    [qw(airmass_spherical rm_astroobs_airmass_spherical zenith radius_ratio)],
    [qw(airmass_exponential rm_astroobs_airmass_exponential zenith radius_ratio)],
    [qw(observed_magnitude rm_astroobs_observed_magnitude magnitude coefficient airmass)],
    [   qw(extra_atmospheric_magnitude rm_astroobs_extra_atmospheric_magnitude magnitude coefficient airmass)
    ],
    [qw(transmission rm_astroobs_transmission optical_depth airmass)],
    [qw(extinction_from_optical_depth rm_astroobs_extinction_from_optical_depth optical_depth)],
    [qw(optical_depth_from_extinction rm_astroobs_optical_depth_from_extinction coefficient)],
    [qw(langley_fit rm_astroobs_langley_fit airmass magnitude)],
    [   qw(optical_depth_power_law rm_astroobs_optical_depth_power_law tau_ref wavelength wavelength_ref exponent)
    ],
    [qw(angstrom_exponent rm_astroobs_angstrom_exponent tau_1 wavelength_1 tau_2 wavelength_2)],
    [   qw(rayleigh_optical_depth rm_astroobs_rayleigh_optical_depth tau_ref wavelength wavelength_ref pressure pressure_ref)
    ],
    [qw(ab_magnitude rm_astroobs_ab_magnitude flux_density)],
    [qw(flux_density_from_ab rm_astroobs_flux_density_from_ab magnitude)],
    [qw(st_magnitude rm_astroobs_st_magnitude flux_density)],
    [qw(flux_density_from_st rm_astroobs_flux_density_from_st magnitude)],
    [qw(flux_nu_from_lambda rm_astroobs_flux_nu_from_lambda flux_density wavelength)],
    [qw(flux_lambda_from_nu rm_astroobs_flux_lambda_from_nu flux_density wavelength)],
    [qw(zenith_distance rm_astroobs_zenith_distance hour_angle declination latitude)],
    [qw(parallactic_angle rm_astroobs_parallactic_angle hour_angle declination latitude)],
    [   qw(hour_angle_at_zenith_distance rm_astroobs_hour_angle_at_zenith_distance zenith declination latitude)
    ],
    [qw(zenith_distance_rate rm_astroobs_zenith_distance_rate hour_angle declination latitude)],
    [qw(parallactic_angle_rate rm_astroobs_parallactic_angle_rate hour_angle declination latitude)],
);

for my $row (@functions) {
    my ( $name, $cname, @arguments ) = @{$row};
    for my $suffix ( q{}, '_f32' ) {
        my $bound;
        my $public = $name . $suffix;
        push @EXPORT_OK, $public;
        *{ qualify_to_ref( $public, __PACKAGE__ ) } = sub {
            $bound ||= Math::RiceMath::AstroObs::FFI::bind_function(
                $cname . $suffix,
                scalar @arguments,
                $suffix ne q{},
                $name eq 'langley_fit'
            );
            return $bound->(@_);
        };
    }
}
1;
__END__
=head1 NAME

Math::RiceMath::AstroObs - observational astronomy formulas over the ricemath C library

=head1 SYNOPSIS

    use Math::RiceMath::AstroObs qw(airmass_spherical);
    my $airmass = airmass_spherical(1.0, 758);

=head1 DESCRIPTION

Functions are optional exports. Angles are radians. Each C<_f32> twin rounds
inputs and results to single precision. Other functions use double precision.
Set RICEMATH_ASTRO_OBS_LIB to a shared library path; otherwise the repository
release library is used. See the repository C API documentation for input domains.

=head1 FUNCTIONS

=head2 airmass_plane_parallel, airmass_plane_parallel_f32

    airmass_plane_parallel($zenith)

=head2 airmass_spherical, airmass_spherical_f32

    airmass_spherical($zenith, $radius_ratio)

=head2 airmass_exponential, airmass_exponential_f32

    airmass_exponential($zenith, $radius_ratio)

=head2 observed_magnitude, observed_magnitude_f32

    observed_magnitude($magnitude, $coefficient, $airmass)

=head2 extra_atmospheric_magnitude, extra_atmospheric_magnitude_f32

    extra_atmospheric_magnitude($magnitude, $coefficient, $airmass)

=head2 transmission, transmission_f32

    transmission($optical_depth, $airmass)

=head2 extinction_from_optical_depth, extinction_from_optical_depth_f32

    extinction_from_optical_depth($optical_depth)

=head2 optical_depth_from_extinction, optical_depth_from_extinction_f32

    optical_depth_from_extinction($coefficient)

=head2 langley_fit, langley_fit_f32

    langley_fit($airmass, $magnitude)

=head2 optical_depth_power_law, optical_depth_power_law_f32

    optical_depth_power_law($tau_ref, $wavelength, $wavelength_ref, $exponent)

=head2 angstrom_exponent, angstrom_exponent_f32

    angstrom_exponent($tau_1, $wavelength_1, $tau_2, $wavelength_2)

=head2 rayleigh_optical_depth, rayleigh_optical_depth_f32

    rayleigh_optical_depth($tau_ref, $wavelength, $wavelength_ref, $pressure, $pressure_ref)

=head2 ab_magnitude, ab_magnitude_f32

    ab_magnitude($flux_density)

=head2 flux_density_from_ab, flux_density_from_ab_f32

    flux_density_from_ab($magnitude)

=head2 st_magnitude, st_magnitude_f32

    st_magnitude($flux_density)

=head2 flux_density_from_st, flux_density_from_st_f32

    flux_density_from_st($magnitude)

=head2 flux_nu_from_lambda, flux_nu_from_lambda_f32

    flux_nu_from_lambda($flux_density, $wavelength)

=head2 flux_lambda_from_nu, flux_lambda_from_nu_f32

    flux_lambda_from_nu($flux_density, $wavelength)

=head2 zenith_distance, zenith_distance_f32

    zenith_distance($hour_angle, $declination, $latitude)

=head2 parallactic_angle, parallactic_angle_f32

    parallactic_angle($hour_angle, $declination, $latitude)

=head2 hour_angle_at_zenith_distance, hour_angle_at_zenith_distance_f32

    hour_angle_at_zenith_distance($zenith, $declination, $latitude)

=head2 zenith_distance_rate, zenith_distance_rate_f32

    zenith_distance_rate($hour_angle, $declination, $latitude)

=head2 parallactic_angle_rate, parallactic_angle_rate_f32

    parallactic_angle_rate($hour_angle, $declination, $latitude)

Scalar functions return a number. C<langley_fit> takes two array references
and returns a hash reference with C<slope> and C<intercept>.
Flux densities use Jy for AB and erg s^-1 cm^-2 A^-1 for ST. Wavelengths in
flux conversions use angstroms; extinction wavelength and pressure ratios use
consistent caller units. Rates are radians per radian of westward hour angle.

=head1 ERRORS

A nonzero C status throws a L<Math::RiceMath::AstroObs::Error> subclass with
status, kind, kind_name, field, reason, position and optional numeric details.
Missing libraries throw Math::RiceMath::AstroObs::Error::LibraryNotFound.
Wrong argument counts or non-array Langley inputs throw usage messages.

=head1 LICENSE

MIT OR Apache-2.0

=cut
