package Math::RiceMath::AstroObs;
use strict;
use warnings;
use Exporter 'import';
use Symbol         qw(qualify_to_ref);
use File::Basename qw(dirname);
use File::Spec     ();
use Math::RiceMath::AstroObs::FFI;
our $VERSION = 'v0.1.1';
our @EXPORT_OK;
my $repository_root = dirname( File::Spec->rel2abs(__FILE__) );
$repository_root = dirname($repository_root) for 1 .. 4;

# Discovery does not load native code. Keep it usable on a bare CPAN tester.
sub library_names {
    my ($platform) = @_;
    return qw(ricemath_astro_obs_capi.dll libricemath_astro_obs_capi.dll)
        if $platform eq 'MSWin32';
    return 'libricemath_astro_obs_capi.dylib' if $platform eq 'darwin';
    return 'libricemath_astro_obs_capi.so';
}

sub _first_library {
    my (@paths) = @_;
    for my $path (@paths) {
        return $path if defined $path && !ref $path && -f $path;
    }
    return;
}

sub _optional_alien {
    my @paths;
    my $loaded = eval { require Alien::RiceMath; @paths = Alien::RiceMath->dynamic_libs; 1 };
    return $loaded ? _first_library(@paths) : undef;
}

sub _optional_checklib {
    my @paths;
    my $loaded = eval {
        require FFI::CheckLib;
        @paths = FFI::CheckLib::find_lib( lib => 'ricemath_astro_obs_capi' );
        1;
    };
    return $loaded ? _first_library(@paths) : undef;
}

sub library_path {
    my @names    = library_names($^O);
    my $override = $ENV{RICEMATH_ASTRO_OBS_LIB};
    if ( defined $override && length $override ) {
        return $override if -f $override;
        _library_missing( $override, @names );
    }
    my $alien = _optional_alien();
    return $alien if defined $alien;
    for my $include (@INC) {
        next if ref $include;
        my $path = _first_library(
            map {
                File::Spec->catfile( $include, 'auto', 'share', 'dist',
                    'Math-RiceMath-AstroObs', $_ )
            } @names
        );
        return $path if defined $path;
    }
    my $checked = _optional_checklib();
    return $checked if defined $checked;
    my @variables   = $^O eq 'MSWin32' ? ('PATH') : qw(LD_LIBRARY_PATH DYLD_LIBRARY_PATH);
    my $separator   = $^O eq 'MSWin32' ? ';'      : ':';
    my @directories = map { split /\Q$separator\E/xms, $ENV{$_} // q{} } @variables;
    push @directories, qw(/usr/local/lib /usr/lib /opt/homebrew/lib);
    push @directories, File::Spec->catdir( $repository_root, 'target', 'release' );

    for my $directory (@directories) {
        next if !length $directory;
        my $path = _first_library( map { File::Spec->catfile( $directory, $_ ) } @names );
        return $path if defined $path;
    }
    _library_missing( undef, @names );
    return;
}

sub _library_missing {
    my ( $override, @names ) = @_;
    Math::RiceMath::AstroObs::Error::LibraryNotFound->throw(
              message => 'Library not found: RICEMATH_ASTRO_OBS_LIB='
            . ( defined $override ? $override : '(unset)' )
            . '; expected '
            . join( ' or ', @names )
            . '; install a prebuilt C archive from '
            . 'https://github.com/ricemath/ricemath-astro-obs/releases' );
    return;
}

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
    [qw(magnitude_from_flux_ratio rm_astroobs_magnitude_from_flux_ratio ratio)],
    [qw(flux_ratio_from_magnitude rm_astroobs_flux_ratio_from_magnitude magnitude_difference)],
    [qw(magnitude_sum rm_astroobs_magnitude_sum magnitude_1 magnitude_2)],
    [qw(distance_modulus rm_astroobs_distance_modulus distance_pc)],
    [qw(distance_from_modulus rm_astroobs_distance_from_modulus modulus)],
    [qw(absolute_magnitude rm_astroobs_absolute_magnitude magnitude distance_pc)],
    [qw(magnitude_per_pixel rm_astroobs_magnitude_per_pixel surface_brightness pixel_area)],
    [qw(count_rate rm_astroobs_count_rate magnitude zero_point)],
    [qw(magnitude_total rm_astroobs_magnitude_total magnitudes)],
    [qw(surface_brightness rm_astroobs_surface_brightness magnitude pixel_area)],
    [qw(apparent_magnitude rm_astroobs_apparent_magnitude absolute distance_pc)],
    [qw(magnitude_error_from_snr rm_astroobs_magnitude_error_from_snr snr)],
    [qw(plate_scale rm_astroobs_plate_scale focal_length)],
    [qw(angular_size rm_astroobs_angular_size size focal_length)],
    [qw(size_from_angle rm_astroobs_size_from_angle angle focal_length)],
    [qw(focal_plane_angle rm_astroobs_focal_plane_angle offset focal_length)],
    [qw(focal_plane_offset rm_astroobs_focal_plane_offset angle focal_length)],
    [qw(diffraction_limit rm_astroobs_diffraction_limit wavelength aperture)],
    [qw(refraction_from_apparent rm_astroobs_refraction_from_apparent apparent_zenith index)],
    [qw(refraction_from_true rm_astroobs_refraction_from_true true_zenith index)],
    [qw(differential_refraction rm_astroobs_differential_refraction true_zenith index_1 index_2)],
    [qw(refraction_tan_series rm_astroobs_refraction_tan_series apparent_zenith a b)],
    [   qw(refraction_shell_from_apparent rm_astroobs_refraction_shell_from_apparent apparent_zenith index radius_ratio)
    ],
    [   qw(refraction_shell_from_true rm_astroobs_refraction_shell_from_true true_zenith index radius_ratio)
    ],
    [   qw(signal_to_noise rm_astroobs_signal_to_noise source_rate sky_rate dark_rate read_noise pixels exposure)
    ],
    [   qw(exposure_time rm_astroobs_exposure_time snr source_rate sky_rate dark_rate read_noise pixels)
    ],
    [   qw(limiting_source_rate rm_astroobs_limiting_source_rate snr exposure sky_rate dark_rate read_noise pixels)
    ],
    [   qw(signal_to_noise_ccd rm_astroobs_signal_to_noise_ccd source_rate sky_rate dark_rate read_noise digitization_noise pixels sky_pixels exposure)
    ],
    [   qw(exposure_time_ccd rm_astroobs_exposure_time_ccd snr source_rate sky_rate dark_rate read_noise digitization_noise pixels sky_pixels)
    ],
    [   qw(limiting_source_rate_ccd rm_astroobs_limiting_source_rate_ccd snr exposure sky_rate dark_rate read_noise digitization_noise pixels sky_pixels)
    ],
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
                $name eq 'langley_fit',
                $name eq 'magnitude_total'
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

Functions are optional exports; angles are radians. C<_f32> twins use single
precision; others use double precision. RICEMATH_ASTRO_OBS_LIB selects the shared
library. A missing explicit path throws C<LibraryNotFound>.
Otherwise discovery checks optional C<Alien::RiceMath>, installed share directories,
optional C<FFI::CheckLib>, library search paths, standard library directories,
and the repository release directory, in that order.
Linux uses C<.so>, macOS uses C<.dylib>, and Windows uses C<.dll>.
The optional discovery modules are not required dependencies.
Prebuilt C archives: L<https://github.com/ricemath/ricemath-astro-obs/releases>.
See the C API input domains.

=head1 FUNCTIONS

Scalar functions return a number. C<langley_fit> takes two array references
and returns a hash reference with C<slope> and C<intercept>.
C<magnitude_total> takes one nonempty array reference of finite magnitudes
and returns their combined magnitude. Inputs are rounded to the chosen precision.
Plate scale is radians per length unit; geometry lengths use consistent units.
Diffraction wavelength and aperture use the same unit. SNR rates are electrons
per time unit, sky and dark rates per pixel, noise is rms electrons per pixel,
and sky_pixels is the number of pixels in the sky estimate.
Flux densities use Jy for AB and erg s^-1 cm^-2 A^-1 for ST. Wavelengths in
flux conversions use angstroms; extinction wavelength and pressure ratios use
consistent caller units. Rates are radians per radian of westward hour angle.

=over 4

=item airmass_plane_parallel(zenith), airmass_plane_parallel_f32

=item airmass_spherical(zenith, radius_ratio), airmass_spherical_f32

=item airmass_exponential(zenith, radius_ratio), airmass_exponential_f32

=item observed_magnitude(magnitude, coefficient, airmass), observed_magnitude_f32

=item extra_atmospheric_magnitude(magnitude, coefficient, airmass), extra_atmospheric_magnitude_f32

=item transmission(optical_depth, airmass), transmission_f32

=item extinction_from_optical_depth(optical_depth), extinction_from_optical_depth_f32

=item optical_depth_from_extinction(coefficient), optical_depth_from_extinction_f32

=item langley_fit(airmass, magnitude), langley_fit_f32

=item optical_depth_power_law(tau_ref, wavelength, wavelength_ref, exponent), optical_depth_power_law_f32

=item angstrom_exponent(tau_1, wavelength_1, tau_2, wavelength_2), angstrom_exponent_f32

=item rayleigh_optical_depth(tau_ref, wavelength, wavelength_ref, pressure, pressure_ref), rayleigh_optical_depth_f32

=item ab_magnitude(flux_density), ab_magnitude_f32

=item flux_density_from_ab(magnitude), flux_density_from_ab_f32

=item st_magnitude(flux_density), st_magnitude_f32

=item flux_density_from_st(magnitude), flux_density_from_st_f32

=item flux_nu_from_lambda(flux_density, wavelength), flux_nu_from_lambda_f32

=item flux_lambda_from_nu(flux_density, wavelength), flux_lambda_from_nu_f32

=item zenith_distance(hour_angle, declination, latitude), zenith_distance_f32

=item parallactic_angle(hour_angle, declination, latitude), parallactic_angle_f32

=item hour_angle_at_zenith_distance(zenith, declination, latitude), hour_angle_at_zenith_distance_f32

=item zenith_distance_rate(hour_angle, declination, latitude), zenith_distance_rate_f32

=item parallactic_angle_rate(hour_angle, declination, latitude), parallactic_angle_rate_f32

=item magnitude_from_flux_ratio(ratio), magnitude_from_flux_ratio_f32

=item flux_ratio_from_magnitude(magnitude_difference), flux_ratio_from_magnitude_f32

=item magnitude_sum(magnitude_1, magnitude_2), magnitude_sum_f32

=item distance_modulus(distance_pc), distance_modulus_f32

=item distance_from_modulus(modulus), distance_from_modulus_f32

=item absolute_magnitude(magnitude, distance_pc), absolute_magnitude_f32

=item magnitude_per_pixel(surface_brightness, pixel_area), magnitude_per_pixel_f32

=item count_rate(magnitude, zero_point), count_rate_f32

=item magnitude_total(magnitudes), magnitude_total_f32

=item surface_brightness(magnitude, pixel_area), surface_brightness_f32

=item apparent_magnitude(absolute, distance_pc), apparent_magnitude_f32

=item magnitude_error_from_snr(snr), magnitude_error_from_snr_f32

=item plate_scale(focal_length), plate_scale_f32

=item angular_size(size, focal_length), angular_size_f32

=item size_from_angle(angle, focal_length), size_from_angle_f32

=item focal_plane_angle(offset, focal_length), focal_plane_angle_f32

=item focal_plane_offset(angle, focal_length), focal_plane_offset_f32

=item diffraction_limit(wavelength, aperture), diffraction_limit_f32

=item refraction_from_apparent(apparent_zenith, index), refraction_from_apparent_f32

=item refraction_from_true(true_zenith, index), refraction_from_true_f32

=item differential_refraction(true_zenith, index_1, index_2), differential_refraction_f32

=item refraction_tan_series(apparent_zenith, a, b), refraction_tan_series_f32

=item refraction_shell_from_apparent(apparent_zenith, index, radius_ratio), refraction_shell_from_apparent_f32

=item refraction_shell_from_true(true_zenith, index, radius_ratio), refraction_shell_from_true_f32

=item signal_to_noise(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure), signal_to_noise_f32

=item exposure_time(snr, source_rate, sky_rate, dark_rate, read_noise, pixels), exposure_time_f32

=item limiting_source_rate(snr, exposure, sky_rate, dark_rate, read_noise, pixels), limiting_source_rate_f32

=item signal_to_noise_ccd(source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure), signal_to_noise_ccd_f32

=item exposure_time_ccd(snr, source_rate, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels), exposure_time_ccd_f32

=item limiting_source_rate_ccd(snr, exposure, sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels), limiting_source_rate_ccd_f32

=back

=head1 ERRORS

A nonzero C status throws a L<Math::RiceMath::AstroObs::Error> subclass with
status, kind, kind_name, field, reason, position and optional numeric details.
Missing libraries throw Math::RiceMath::AstroObs::Error::LibraryNotFound.
Wrong argument counts or non-array inputs to array functions throw usage messages.

=head1 LICENSE

MIT OR Apache-2.0

=cut
