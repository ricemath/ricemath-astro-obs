package Math::RiceMath::AstroObs;
use strict;
use warnings;
use Exporter 'import';
use Symbol         qw(qualify_to_ref);
use File::Basename qw(dirname);
use File::Spec     ();
use Math::RiceMath::AstroObs::FFI;
our $VERSION = 'v0.1.2';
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

sub library_path {
    my @names    = library_names($^O);
    my $override = $ENV{RICEMATH_ASTRO_OBS_LIB};
    if ( defined $override && length $override ) {
        return $override if -f $override;
        _library_missing( $override, @names );
    }
    my $alien = eval { require Alien::RiceMath; _first_library( Alien::RiceMath->dynamic_libs ) };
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
    my $checked = eval {
        require FFI::CheckLib;
        _first_library( FFI::CheckLib::find_lib( lib => 'ricemath_astro_obs_capi' ) );
    };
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
    [qw(dawes_limit rm_astroobs_dawes_limit aperture)],
    [qw(seeing_fwhm_fried rm_astroobs_seeing_fwhm_fried wavelength r0)],
    [qw(seeing_fwhm_power rm_astroobs_seeing_fwhm_power fwhm_ref wavelength reference_wavelength)],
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
    [qw(ozone_column_from_dobson rm_astroobs_ozone_column_from_dobson dobson)],
    [qw(ozone_optical_depth rm_astroobs_ozone_optical_depth cross_section dobson)],
    [qw(ozone_extinction_magnitude rm_astroobs_ozone_extinction_magnitude optical_depth airmass)],
    [   qw(ozone_cross_section_interpolated rm_astroobs_ozone_cross_section_interpolated wavelengths cross_sections wavelength)
    ],
    [   qw(ozone_optical_depth_from_table rm_astroobs_ozone_optical_depth_from_table wavelengths cross_sections wavelength dobson)
    ],
);

my %TWO_TABLE = map { $_ => 1 } qw(ozone_cross_section_interpolated ozone_optical_depth_from_table);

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
                {   single  => $suffix ne q{},
                    fit     => $name eq 'langley_fit',
                    array   => $name eq 'magnitude_total',
                    leading => ( $TWO_TABLE{$name} ? 2 : 0 ),
                    public  => $public,
                    names   => \@arguments,
                }
            );
            return $bound->(@_);
        };
    }
}

# Dust and spectrum functions: double only, no _f32 twin. The first argument of some is a whole number.
my @double_only = (
    [qw(dust_extinction_ratio rm_astroobs_dust_extinction_ratio 1 curve wavelength_um r_v)],
    [qw(dust_extinction_coefficient rm_astroobs_dust_extinction_coefficient 1 curve wavelength_um r_v)],
    [   qw(dust_extinction_magnitude rm_astroobs_dust_extinction_magnitude 1 curve wavelength_um r_v colour_excess)
    ],
    [qw(flux_corrected_for_extinction rm_astroobs_flux_corrected_for_extinction 0 flux extinction_magnitude)],
    [   qw(colour_excess_from_line_ratio rm_astroobs_colour_excess_from_line_ratio 0 observed_ratio intrinsic_ratio k_numerator k_denominator)
    ],
    [qw(stellar_colour_excess rm_astroobs_stellar_colour_excess 0 nebular_colour_excess stellar_to_nebular)],
    [qw(air_refractivity rm_astroobs_air_refractivity 1 air_set vacuum_wavelength)],
    [qw(air_wavelength_from_vacuum rm_astroobs_air_wavelength_from_vacuum 1 air_set vacuum_wavelength)],
    [qw(vacuum_wavelength_from_air rm_astroobs_vacuum_wavelength_from_air 1 air_set air_wavelength)],
    [qw(velocity_from_redshift rm_astroobs_velocity_from_redshift 1 convention redshift)],
    [qw(redshift_from_velocity rm_astroobs_redshift_from_velocity 1 convention velocity_km_s)],
    [qw(velocity_from_wavelength rm_astroobs_velocity_from_wavelength 1 convention wavelength rest_wavelength)],
    [qw(line_width_km_s rm_astroobs_line_width_km_s 0 width wavelength)],
    [qw(line_width_intrinsic rm_astroobs_line_width_intrinsic 0 observed_width instrumental_width)],
    [qw(k_correction_power_law rm_astroobs_k_correction_power_law 0 redshift spectral_index)],
    [qw(log10_nu_l_nu rm_astroobs_log10_nu_l_nu 0 flux_density_jy wavelength luminosity_distance_pc)],
);

for my $row (@double_only) {
    my ( $name, $cname, $ints, @arguments ) = @{$row};
    my $bound;
    push @EXPORT_OK, $name;
    *{ qualify_to_ref( $name, __PACKAGE__ ) } = sub {
        $bound ||= Math::RiceMath::AstroObs::FFI::bind_function(
            $cname,
            scalar @arguments,
            {   single => 0,
                ints   => $ints,
                public => $name,
                names  => \@arguments,
            }
        );
        return $bound->(@_);
    };
}
1;
__END__

=encoding utf-8

=head1 NAME

Math::RiceMath::AstroObs - observational astronomy formulas (airmass, extinction, magnitudes, signal to noise, refraction) from the verified ricemath Rust core

=head1 VERSION

This document describes version v0.1.2 of Math::RiceMath::AstroObs.

=head1 SYNOPSIS

    use strict;
    use warnings;
    use Math::RiceMath::AstroObs qw(airmass_spherical airmass_plane_parallel langley_fit);

    printf "airmass_spherical: %.8f\n", airmass_spherical( 1.2, 758 );
    printf "airmass_plane_parallel: %.8g\n", airmass_plane_parallel(1.0);
    my @airmass   = ( 1, 2, 3 );
    my @magnitude = ( 10.15, 10.3, 10.45 );
    my $fit       = langley_fit( \@airmass, \@magnitude );
    printf "slope %.8g intercept %.8g\n", $fit->{slope}, $fit->{intercept};

This program prints:

    airmass_spherical: 2.74777955
    airmass_plane_parallel: 1.8508157
    slope 0.15 intercept 10

=head1 DESCRIPTION

Math::RiceMath::AstroObs calculates quantities of observational astronomy.
It has airmass models, atmospheric extinction, magnitude systems and flux
conversions, hour angle and zenith geometry, magnitude arithmetic, focal plane
geometry, atmospheric refraction, and signal to noise for an exposure.
Angles are radians.

The module does no maths of its own. It calls the verified Rust core through
the C<ricemath-astro-obs-capi> C shared library. It uses L<FFI::Platypus> for
the calls. Prebuilt binaries are at
L<https://github.com/ricemath/ricemath-astro-obs/releases>. You can also set
C<RICEMATH_ASTRO_OBS_LIB> to the path of the library file.

An explicit path must exist. A missing explicit path throws C<LibraryNotFound>.
With no explicit path, discovery checks these places in order: optional
C<Alien::RiceMath>, share directories under C<@INC>, optional
C<FFI::CheckLib>, library search paths, standard library directories, and the
repository release directory. Linux uses C<.so>, macOS uses C<.dylib>, and
Windows uses C<.dll>. The discovery modules are not required dependencies.
Loading is lazy: the C<use> line does not load the native library. The first
call to a function loads it.

=head1 INSTALLATION

Install the native C library first. Download a prebuilt
C<ricemath-astro-obs-capi> archive from
L<https://github.com/ricemath/ricemath-astro-obs/releases>. Set
C<RICEMATH_ASTRO_OBS_LIB> to the absolute path of its library file. You can
also install the library in a system library directory.

Then install the module:

    cpanm Math::RiceMath::AstroObs

The module needs Perl 5.20 or newer and L<FFI::Platypus> 2.00 or newer.
C<cpanm> installs FFI::Platypus as a dependency. To install from a checkout,
run C<perl Makefile.PL>, C<make>, C<make test> and C<make install> in the
C<perl/> folder. These steps do not build the C library.

=head1 EXPORTS

The module exports nothing by default. Each function is in C<@EXPORT_OK>.
Import the names that you need:

    use Math::RiceMath::AstroObs qw(airmass_spherical langley_fit);

Each function also has a single-precision twin with the suffix C<_f32>.

=head1 FUNCTIONS

A plain name computes in double precision. A name that ends in C<_f32> rounds
each input to a C float and computes in single precision. Scalar functions
return a Perl number. C<langley_fit> takes two array references and returns a
hash reference with C<slope> and C<intercept>. C<magnitude_total> takes one
array reference that is not empty. Each function throws an error object when a
call fails (see L</ERRORS>).

=over 4

=item C<airmass_plane_parallel>, C<airmass_plane_parallel_f32>

See L</airmass_plane_parallel> and L</airmass_plane_parallel_f32>.

=item C<airmass_spherical>, C<airmass_spherical_f32>

See L</airmass_spherical> and L</airmass_spherical_f32>.

=item C<airmass_exponential>, C<airmass_exponential_f32>

See L</airmass_exponential> and L</airmass_exponential_f32>.

=item C<observed_magnitude>, C<observed_magnitude_f32>

See L</observed_magnitude> and L</observed_magnitude_f32>.

=item C<extra_atmospheric_magnitude>, C<extra_atmospheric_magnitude_f32>

See L</extra_atmospheric_magnitude> and L</extra_atmospheric_magnitude_f32>.

=item C<transmission>, C<transmission_f32>

See L</transmission> and L</transmission_f32>.

=item C<extinction_from_optical_depth>, C<extinction_from_optical_depth_f32>

See L</extinction_from_optical_depth> and L</extinction_from_optical_depth_f32>.

=item C<optical_depth_from_extinction>, C<optical_depth_from_extinction_f32>

See L</optical_depth_from_extinction> and L</optical_depth_from_extinction_f32>.

=item C<langley_fit>, C<langley_fit_f32>

See L</langley_fit> and L</langley_fit_f32>.

=item C<optical_depth_power_law>, C<optical_depth_power_law_f32>

See L</optical_depth_power_law> and L</optical_depth_power_law_f32>.

=item C<angstrom_exponent>, C<angstrom_exponent_f32>

See L</angstrom_exponent> and L</angstrom_exponent_f32>.

=item C<rayleigh_optical_depth>, C<rayleigh_optical_depth_f32>

See L</rayleigh_optical_depth> and L</rayleigh_optical_depth_f32>.

=item C<ab_magnitude>, C<ab_magnitude_f32>

See L</ab_magnitude> and L</ab_magnitude_f32>.

=item C<flux_density_from_ab>, C<flux_density_from_ab_f32>

See L</flux_density_from_ab> and L</flux_density_from_ab_f32>.

=item C<st_magnitude>, C<st_magnitude_f32>

See L</st_magnitude> and L</st_magnitude_f32>.

=item C<flux_density_from_st>, C<flux_density_from_st_f32>

See L</flux_density_from_st> and L</flux_density_from_st_f32>.

=item C<flux_nu_from_lambda>, C<flux_nu_from_lambda_f32>

See L</flux_nu_from_lambda> and L</flux_nu_from_lambda_f32>.

=item C<flux_lambda_from_nu>, C<flux_lambda_from_nu_f32>

See L</flux_lambda_from_nu> and L</flux_lambda_from_nu_f32>.

=item C<zenith_distance>, C<zenith_distance_f32>

See L</zenith_distance> and L</zenith_distance_f32>.

=item C<parallactic_angle>, C<parallactic_angle_f32>

See L</parallactic_angle> and L</parallactic_angle_f32>.

=item C<hour_angle_at_zenith_distance>, C<hour_angle_at_zenith_distance_f32>

See L</hour_angle_at_zenith_distance> and L</hour_angle_at_zenith_distance_f32>.

=item C<zenith_distance_rate>, C<zenith_distance_rate_f32>

See L</zenith_distance_rate> and L</zenith_distance_rate_f32>.

=item C<parallactic_angle_rate>, C<parallactic_angle_rate_f32>

See L</parallactic_angle_rate> and L</parallactic_angle_rate_f32>.

=item C<magnitude_from_flux_ratio>, C<magnitude_from_flux_ratio_f32>

See L</magnitude_from_flux_ratio> and L</magnitude_from_flux_ratio_f32>.

=item C<flux_ratio_from_magnitude>, C<flux_ratio_from_magnitude_f32>

See L</flux_ratio_from_magnitude> and L</flux_ratio_from_magnitude_f32>.

=item C<magnitude_sum>, C<magnitude_sum_f32>

See L</magnitude_sum> and L</magnitude_sum_f32>.

=item C<distance_modulus>, C<distance_modulus_f32>

See L</distance_modulus> and L</distance_modulus_f32>.

=item C<distance_from_modulus>, C<distance_from_modulus_f32>

See L</distance_from_modulus> and L</distance_from_modulus_f32>.

=item C<absolute_magnitude>, C<absolute_magnitude_f32>

See L</absolute_magnitude> and L</absolute_magnitude_f32>.

=item C<magnitude_per_pixel>, C<magnitude_per_pixel_f32>

See L</magnitude_per_pixel> and L</magnitude_per_pixel_f32>.

=item C<count_rate>, C<count_rate_f32>

See L</count_rate> and L</count_rate_f32>.

=item C<magnitude_total>, C<magnitude_total_f32>

See L</magnitude_total> and L</magnitude_total_f32>.

=item C<surface_brightness>, C<surface_brightness_f32>

See L</surface_brightness> and L</surface_brightness_f32>.

=item C<apparent_magnitude>, C<apparent_magnitude_f32>

See L</apparent_magnitude> and L</apparent_magnitude_f32>.

=item C<magnitude_error_from_snr>, C<magnitude_error_from_snr_f32>

See L</magnitude_error_from_snr> and L</magnitude_error_from_snr_f32>.

=item C<plate_scale>, C<plate_scale_f32>

See L</plate_scale> and L</plate_scale_f32>.

=item C<angular_size>, C<angular_size_f32>

See L</angular_size> and L</angular_size_f32>.

=item C<size_from_angle>, C<size_from_angle_f32>

See L</size_from_angle> and L</size_from_angle_f32>.

=item C<focal_plane_angle>, C<focal_plane_angle_f32>

See L</focal_plane_angle> and L</focal_plane_angle_f32>.

=item C<focal_plane_offset>, C<focal_plane_offset_f32>

See L</focal_plane_offset> and L</focal_plane_offset_f32>.

=item C<diffraction_limit>, C<diffraction_limit_f32>

See L</diffraction_limit> and L</diffraction_limit_f32>.

=item C<dawes_limit>, C<dawes_limit_f32>

See L</dawes_limit> and L</dawes_limit_f32>.

=item C<seeing_fwhm_fried>, C<seeing_fwhm_fried_f32>

See L</seeing_fwhm_fried> and L</seeing_fwhm_fried_f32>.

=item C<seeing_fwhm_power>, C<seeing_fwhm_power_f32>

See L</seeing_fwhm_power> and L</seeing_fwhm_power_f32>.

=item C<refraction_from_apparent>, C<refraction_from_apparent_f32>

See L</refraction_from_apparent> and L</refraction_from_apparent_f32>.

=item C<refraction_from_true>, C<refraction_from_true_f32>

See L</refraction_from_true> and L</refraction_from_true_f32>.

=item C<differential_refraction>, C<differential_refraction_f32>

See L</differential_refraction> and L</differential_refraction_f32>.

=item C<refraction_tan_series>, C<refraction_tan_series_f32>

See L</refraction_tan_series> and L</refraction_tan_series_f32>.

=item C<refraction_shell_from_apparent>, C<refraction_shell_from_apparent_f32>

See L</refraction_shell_from_apparent> and L</refraction_shell_from_apparent_f32>.

=item C<refraction_shell_from_true>, C<refraction_shell_from_true_f32>

See L</refraction_shell_from_true> and L</refraction_shell_from_true_f32>.

=item C<signal_to_noise>, C<signal_to_noise_f32>

See L</signal_to_noise> and L</signal_to_noise_f32>.

=item C<exposure_time>, C<exposure_time_f32>

See L</exposure_time> and L</exposure_time_f32>.

=item C<limiting_source_rate>, C<limiting_source_rate_f32>

See L</limiting_source_rate> and L</limiting_source_rate_f32>.

=item C<signal_to_noise_ccd>, C<signal_to_noise_ccd_f32>

See L</signal_to_noise_ccd> and L</signal_to_noise_ccd_f32>.

=item C<exposure_time_ccd>, C<exposure_time_ccd_f32>

See L</exposure_time_ccd> and L</exposure_time_ccd_f32>.

=item C<limiting_source_rate_ccd>, C<limiting_source_rate_ccd_f32>

See L</limiting_source_rate_ccd> and L</limiting_source_rate_ccd_f32>.

=item C<ozone_column_from_dobson>, C<ozone_column_from_dobson_f32>

See L</ozone_column_from_dobson> and L</ozone_column_from_dobson_f32>.

=item C<ozone_optical_depth>, C<ozone_optical_depth_f32>

See L</ozone_optical_depth> and L</ozone_optical_depth_f32>.

=item C<ozone_extinction_magnitude>, C<ozone_extinction_magnitude_f32>

See L</ozone_extinction_magnitude> and L</ozone_extinction_magnitude_f32>.

=item C<ozone_cross_section_interpolated>, C<ozone_cross_section_interpolated_f32>

See L</ozone_cross_section_interpolated> and L</ozone_cross_section_interpolated_f32>.

=item C<ozone_optical_depth_from_table>, C<ozone_optical_depth_from_table_f32>

See L</ozone_optical_depth_from_table> and L</ozone_optical_depth_from_table_f32>.

=item C<dust_extinction_ratio> (double only)

See L</dust_extinction_ratio>.

=item C<dust_extinction_coefficient> (double only)

See L</dust_extinction_coefficient>.

=item C<dust_extinction_magnitude> (double only)

See L</dust_extinction_magnitude>.

=item C<flux_corrected_for_extinction> (double only)

See L</flux_corrected_for_extinction>.

=item C<colour_excess_from_line_ratio> (double only)

See L</colour_excess_from_line_ratio>.

=item C<stellar_colour_excess> (double only)

See L</stellar_colour_excess>.

=item C<air_refractivity> (double only)

See L</air_refractivity>.

=item C<air_wavelength_from_vacuum> (double only)

See L</air_wavelength_from_vacuum>.

=item C<vacuum_wavelength_from_air> (double only)

See L</vacuum_wavelength_from_air>.

=item C<velocity_from_redshift> (double only)

See L</velocity_from_redshift>.

=item C<redshift_from_velocity> (double only)

See L</redshift_from_velocity>.

=item C<velocity_from_wavelength> (double only)

See L</velocity_from_wavelength>.

=item C<line_width_km_s> (double only)

See L</line_width_km_s>.

=item C<line_width_intrinsic> (double only)

See L</line_width_intrinsic>.

=item C<k_correction_power_law> (double only)

See L</k_correction_power_law>.

=item C<log10_nu_l_nu> (double only)

See L</log10_nu_l_nu>.

=back

=head2 airmass_plane_parallel

B<In plain words:> Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

B<Call:> C<my $result = airmass_plane_parallel( $zenith );>

Single precision: C<airmass_plane_parallel_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<zenith>. Type: Number. Unit: radians. Angle from straight overhead, in radians. Limits: At least 0 and less than pi/2 (about 1.5708).

B<Result:> Type: Perl number. The airmass. It has no unit. It is 1 straight overhead.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<zenith> is not a finite number, is below 0, or is pi/2 or more. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is too large for the number type. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(airmass_plane_parallel);
    printf "%.8g\n", airmass_plane_parallel( 1.0 );

Output:

    1.8508157

B<Method:> It returns 1 divided by the cosine of the zenith angle.

=head2 airmass_plane_parallel_f32

Single-precision twin of L</airmass_plane_parallel>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<airmass_plane_parallel>.

=head2 airmass_spherical

B<In plain words:> Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

B<Call:> C<my $result = airmass_spherical( $zenith, $radius_ratio );>

Single precision: C<airmass_spherical_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<zenith>. Type: Number. Unit: radians. Angle from straight overhead, in radians. Limits: From 0 to pi/2, including pi/2.

Input C<radius_ratio>. Type: Number. Unit: none. Planet radius divided by the height of the air shell. It has no unit. Use one length unit for both lengths. Limits: It must be above 0 and at most the largest number of the type divided by 4.

B<Result:> Type: Perl number. The airmass. It has no unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<zenith> or C<radius_ratio> is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(airmass_spherical);
    printf "%.8g\n", airmass_spherical( 1.2, 758 );

Output:

    2.7477795

B<Method:> It finds the length of a straight line through a round shell of air and divides it by the shell height.

=head2 airmass_spherical_f32

Single-precision twin of L</airmass_spherical>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<airmass_spherical>.

=head2 airmass_exponential

B<In plain words:> Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

B<Call:> C<my $result = airmass_exponential( $zenith, $radius_ratio );>

Single precision: C<airmass_exponential_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<zenith>. Type: Number. Unit: radians. Angle from straight overhead, in radians. Limits: From 0 to pi/2, including pi/2.

Input C<radius_ratio>. Type: Number. Unit: none. Planet radius divided by the scale height (the height over which the air density falls by a factor of e). It has no unit. Limits: It must be above 0 and at most the largest number of the type divided by 4.

B<Result:> Type: Perl number. The airmass. It has no unit. It is exactly 1 straight overhead.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<zenith> or C<radius_ratio> is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(airmass_exponential);
    printf "%.8g\n", airmass_exponential( 1.2, 800 );

Output:

    2.7375044

B<Method:> It adds up the air density along the ray with a numerical integral.

=head2 airmass_exponential_f32

Single-precision twin of L</airmass_exponential>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<airmass_exponential>.

=head2 observed_magnitude

B<In plain words:> Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

B<Call:> C<my $result = observed_magnitude( $magnitude, $coefficient, $airmass );>

Single precision: C<observed_magnitude_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitude>. Type: Number. Unit: mag. Brightness above the air, in magnitudes. Limits: Any finite number.

Input C<coefficient>. Type: Number. Unit: mag. Extinction in magnitudes for each unit of airmass. Limits: Any finite number.

Input C<airmass>. Type: Number. Unit: none. The airmass, no unit. Limits: Finite and at least 0.

B<Result:> Type: Perl number. The magnitude seen from the ground, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite, or C<airmass> is below 0. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(observed_magnitude);
    printf "%.8g\n", observed_magnitude( 12, 0.2, 1.5 );

Output:

    12.3

B<Method:> It adds the coefficient times the airmass to the magnitude.

=head2 observed_magnitude_f32

Single-precision twin of L</observed_magnitude>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<observed_magnitude>.

=head2 extra_atmospheric_magnitude

B<In plain words:> Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

B<Call:> C<my $result = extra_atmospheric_magnitude( $magnitude, $coefficient, $airmass );>

Single precision: C<extra_atmospheric_magnitude_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitude>. Type: Number. Unit: mag. Measured brightness, in magnitudes. Limits: Any finite number.

Input C<coefficient>. Type: Number. Unit: mag. Extinction in magnitudes for each unit of airmass. Limits: Any finite number.

Input C<airmass>. Type: Number. Unit: none. The airmass, no unit. Limits: Finite and at least 0.

B<Result:> Type: Perl number. The magnitude above the air, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite, or C<airmass> is below 0. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(extra_atmospheric_magnitude);
    printf "%.8g\n", extra_atmospheric_magnitude( 12.3, 0.2, 1.5 );

Output:

    12

B<Method:> It subtracts the coefficient times the airmass from the magnitude.

=head2 extra_atmospheric_magnitude_f32

Single-precision twin of L</extra_atmospheric_magnitude>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<extra_atmospheric_magnitude>.

=head2 transmission

B<In plain words:> Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

B<Call:> C<my $result = transmission( $optical_depth, $airmass );>

Single precision: C<transmission_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<optical_depth>. Type: Number. Unit: none. How opaque the air is. No unit. Limits: Finite and at least 0.

Input C<airmass>. Type: Number. Unit: none. The airmass, no unit. Limits: Finite and at least 0.

B<Result:> Type: Perl number. A number from 0 to 1. It has no unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<optical_depth> or C<airmass> is not finite or is below 0. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(transmission);
    printf "%.8g\n", transmission( 0.2, 1.5 );

Output:

    0.74081822

B<Method:> It returns e raised to minus the optical depth times the airmass.

=head2 transmission_f32

Single-precision twin of L</transmission>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<transmission>.

=head2 extinction_from_optical_depth

B<In plain words:> Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

B<Call:> C<my $result = extinction_from_optical_depth( $optical_depth );>

Single precision: C<extinction_from_optical_depth_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<optical_depth>. Type: Number. Unit: none. How opaque the air is. No unit. Limits: Any finite number, also below 0.

B<Result:> Type: Perl number. The extinction coefficient, in magnitudes for each unit of airmass.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<optical_depth> is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(extinction_from_optical_depth);
    printf "%.8g\n", extinction_from_optical_depth( 0.2 );

Output:

    0.21714724

B<Method:> It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

=head2 extinction_from_optical_depth_f32

Single-precision twin of L</extinction_from_optical_depth>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<extinction_from_optical_depth>.

=head2 optical_depth_from_extinction

B<In plain words:> Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of C<extinction_from_optical_depth>.

B<Call:> C<my $result = optical_depth_from_extinction( $coefficient );>

Single precision: C<optical_depth_from_extinction_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<coefficient>. Type: Number. Unit: mag. Extinction in magnitudes for each unit of airmass. Limits: Any finite number.

B<Result:> Type: Perl number. The optical depth. It has no unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<coefficient> is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(optical_depth_from_extinction);
    printf "%.8g\n", optical_depth_from_extinction( 0.2 );

Output:

    0.18420681

B<Method:> It multiplies the coefficient by 0.4 times the natural logarithm of 10.

=head2 optical_depth_from_extinction_f32

Single-precision twin of L</optical_depth_from_extinction>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<optical_depth_from_extinction>.

=head2 langley_fit

B<In plain words:> Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

B<Call:> C<my $result = langley_fit( \@airmass, \@magnitude );>

Single precision: C<langley_fit_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<airmass>. Type: Array reference. Unit: none. A list of airmass values. No unit. Limits: Finite. At least 2 values. They must not all be equal.

Input C<magnitude>. Type: Array reference. Unit: mag. A list of measured magnitudes, one for each airmass value. Limits: Finite. It must have the same length as C<airmass>.

B<Result:> A hash reference with two fields. C<slope> is the extinction, in magnitudes for each unit of airmass. C<intercept> is the magnitude above the air, in magnitudes. Both are Perl numbers.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: all airmass values are equal or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(langley_fit);
    my @airmass = (1, 2, 3);
    my @magnitude = (10.15, 10.3, 10.45);
    my $fit = langley_fit( \@airmass, \@magnitude );
    printf "slope %.8g intercept %.8g\n", $fit->{slope}, $fit->{intercept};

Output:

    slope 0.15 intercept 10

B<Method:> It fits a straight line to the points with least squares.

=head2 langley_fit_f32

Single-precision twin of L</langley_fit>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<langley_fit>.

=head2 optical_depth_power_law

B<In plain words:> Tells you how opaque the air is at one colour, when you know it at another colour. The opacity of dust and haze changes with the colour as a power law.

B<Call:> C<my $result = optical_depth_power_law( $tau_ref, $wavelength, $wavelength_ref, $exponent );>

Single precision: C<optical_depth_power_law_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<tau_ref>. Type: Number. Unit: none. optical depth at the reference wavelength Limits: Finite and at least 0.

Input C<wavelength>. Type: Number. Unit: same unit as C<wavelength_ref>. wavelength to find the depth at Limits: Finite and above 0.

Input C<wavelength_ref>. Type: Number. Unit: same unit as C<wavelength>. reference wavelength Limits: Finite and above 0.

Input C<exponent>. Type: Number. Unit: none. the Angstrom exponent Limits: Finite. It can be negative.

B<Result:> Type: Perl number. The optical depth at C<wavelength>. It has no unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<tau_ref> is not finite or is below 0, a wavelength is not finite or not above 0, or C<exponent> is not finite. The inputs are checked in this order. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(optical_depth_power_law);
    printf "%.8g\n", optical_depth_power_law( 0.25, 0.7, 0.55, 1.3 );

Output:

    0.18271914

B<Method:> It returns C<tau_ref> times the exponential of minus C<exponent> times the natural logarithm of C<wavelength> divided by C<wavelength_ref>.

=head2 optical_depth_power_law_f32

Single-precision twin of L</optical_depth_power_law>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<optical_depth_power_law>.

=head2 angstrom_exponent

B<In plain words:> Tells you how fast the opacity of the air changes with colour, from two measurements at two colours. It is the reverse of C<optical_depth_power_law>.

B<Call:> C<my $result = angstrom_exponent( $tau_1, $wavelength_1, $tau_2, $wavelength_2 );>

Single precision: C<angstrom_exponent_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<tau_1>. Type: Number. Unit: none. optical depth at C<wavelength_1> Limits: Finite and above 0.

Input C<wavelength_1>. Type: Number. Unit: same unit as C<wavelength_2>. first wavelength Limits: Finite and above 0.

Input C<tau_2>. Type: Number. Unit: none. optical depth at C<wavelength_2> Limits: Finite and above 0.

Input C<wavelength_2>. Type: Number. Unit: same unit as C<wavelength_1>. second wavelength Limits: Finite and above 0.

B<Result:> Type: Perl number. The Angstrom exponent. It has no unit. It can be negative.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: a depth or a wavelength is not finite or not above 0. The inputs are checked in argument order. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the two wavelengths are equal, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(angstrom_exponent);
    printf "%.8g\n", angstrom_exponent( 0.3, 0.4, 0.2, 0.8 );

Output:

    0.5849625

B<Method:> It returns the natural logarithm of C<tau_1> divided by C<tau_2>, divided by the natural logarithm of C<wavelength_2> divided by C<wavelength_1>.

=head2 angstrom_exponent_f32

Single-precision twin of L</angstrom_exponent>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<angstrom_exponent>.

=head2 rayleigh_optical_depth

B<In plain words:> Tells you how opaque the air is because of the scatter of light by air molecules (Rayleigh scattering). Blue light scatters more than red light.

B<Call:> C<my $result = rayleigh_optical_depth( $tau_ref, $wavelength, $wavelength_ref, $pressure, $pressure_ref );>

Single precision: C<rayleigh_optical_depth_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<tau_ref>. Type: Number. Unit: none. optical depth at the reference wavelength and pressure Limits: Finite and at least 0.

Input C<wavelength>. Type: Number. Unit: same unit as C<wavelength_ref>. wavelength to find the depth at Limits: Finite and above 0.

Input C<wavelength_ref>. Type: Number. Unit: same unit as C<wavelength>. reference wavelength Limits: Finite and above 0.

Input C<pressure>. Type: Number. Unit: same unit as C<pressure_ref>. air pressure at the site Limits: Finite and at least 0. Zero gives depth 0.

Input C<pressure_ref>. Type: Number. Unit: same unit as C<pressure>. reference air pressure Limits: Finite and above 0.

B<Result:> Type: Perl number. The optical depth at C<wavelength> and C<pressure>. It has no unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is outside its limits. The inputs are checked in argument order. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(rayleigh_optical_depth);
    printf "%.8g\n", rayleigh_optical_depth( 0.1, 0.4, 0.55, 900, 1013 );

Output:

    0.31757321

B<Method:> It returns C<tau_ref> times the pressure ratio times the fourth power of C<wavelength_ref> divided by C<wavelength>.

=head2 rayleigh_optical_depth_f32

Single-precision twin of L</rayleigh_optical_depth>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<rayleigh_optical_depth>.

=head2 ab_magnitude

B<In plain words:> Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

B<Call:> C<my $result = ab_magnitude( $flux_density );>

Single precision: C<ab_magnitude_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<flux_density>. Type: Number. Unit: Jy. Flux density per unit of frequency, in jansky. Limits: Finite and above 0.

B<Result:> Type: Perl number. The AB magnitude, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<flux_density> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(ab_magnitude);
    printf "%.8g\n", ab_magnitude( 3631 );

Output:

    -6.5622282e-05

B<Method:> It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

=head2 ab_magnitude_f32

Single-precision twin of L</ab_magnitude>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<ab_magnitude>.

=head2 flux_density_from_ab

B<In plain words:> Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of C<ab_magnitude>.

B<Call:> C<my $result = flux_density_from_ab( $magnitude );>

Single precision: C<flux_density_from_ab_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitude>. Type: Number. Unit: see meaning. AB magnitude. Limits: Any finite number.

B<Result:> Type: Perl number. The flux density per unit of frequency, in jansky.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<magnitude> is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(flux_density_from_ab);
    printf "%.8g\n", flux_density_from_ab( 10.0 );

Output:

    0.36307805

B<Method:> It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

=head2 flux_density_from_ab_f32

Single-precision twin of L</flux_density_from_ab>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<flux_density_from_ab>.

=head2 st_magnitude

B<In plain words:> Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

B<Call:> C<my $result = st_magnitude( $flux_density );>

Single precision: C<st_magnitude_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<flux_density>. Type: Number. Unit: erg s^-1 cm^-2 Å^-1. Flux density per unit of wavelength, in erg per second per square centimetre per angstrom. Limits: Finite and above 0.

B<Result:> Type: Perl number. The ST magnitude, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<flux_density> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(st_magnitude);
    printf "%.8g\n", st_magnitude( 3.63e-09 );

Output:

    0.00023343741

B<Method:> It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

=head2 st_magnitude_f32

Single-precision twin of L</st_magnitude>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<st_magnitude>.

=head2 flux_density_from_st

B<In plain words:> Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of C<st_magnitude>.

B<Call:> C<my $result = flux_density_from_st( $magnitude );>

Single precision: C<flux_density_from_st_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitude>. Type: Number. Unit: see meaning. ST magnitude. Limits: Any finite number.

B<Result:> Type: Perl number. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<magnitude> is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(flux_density_from_st);
    printf "%.8g\n", flux_density_from_st( 10.0 );

Output:

    3.6307805e-13

B<Method:> It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

=head2 flux_density_from_st_f32

Single-precision twin of L</flux_density_from_st>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<flux_density_from_st>.

=head2 flux_nu_from_lambda

B<In plain words:> Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

B<Call:> C<my $result = flux_nu_from_lambda( $flux_density, $wavelength );>

Single precision: C<flux_nu_from_lambda_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<flux_density>. Type: Number. Unit: erg s^-1 cm^-2 Å^-1. The flux density, per unit of wavelength, in erg per second per square centimetre per angstrom. Limits: Any finite number, also below 0.

Input C<wavelength>. Type: Number. Unit: Å. The wavelength, in angstrom. Limits: Finite and above 0.

B<Result:> Type: Perl number. The flux density per unit of frequency, in jansky.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<flux_density> is not finite, or C<wavelength> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(flux_nu_from_lambda);
    printf "%.8g\n", flux_nu_from_lambda( 3.63e-09, 5500 );

Output:

    3662.7839

B<Method:> It multiplies by the wavelength squared and a fixed unit factor.

=head2 flux_nu_from_lambda_f32

Single-precision twin of L</flux_nu_from_lambda>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<flux_nu_from_lambda>.

=head2 flux_lambda_from_nu

B<In plain words:> Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of C<flux_nu_from_lambda>.

B<Call:> C<my $result = flux_lambda_from_nu( $flux_density, $wavelength );>

Single precision: C<flux_lambda_from_nu_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<flux_density>. Type: Number. Unit: Jy. The flux density, per unit of frequency, in jansky. Limits: Any finite number, also below 0.

Input C<wavelength>. Type: Number. Unit: Å. The wavelength, in angstrom. Limits: Finite and above 0.

B<Result:> Type: Perl number. The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<flux_density> is not finite, or C<wavelength> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(flux_lambda_from_nu);
    printf "%.8g\n", flux_lambda_from_nu( 3631, 5500 );

Output:

    3.5985005e-09

B<Method:> It divides by the wavelength squared and a fixed unit factor.

=head2 flux_lambda_from_nu_f32

Single-precision twin of L</flux_lambda_from_nu>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<flux_lambda_from_nu>.

=head2 zenith_distance

B<In plain words:> Tells you how far an object is from straight overhead. Use it before you find the airmass.

B<Call:> C<my $result = zenith_distance( $hour_angle, $declination, $latitude );>

Single precision: C<zenith_distance_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<hour_angle>. Type: Number. Unit: radians. How far the object is west of the north-south line in the sky, in radians. Limits: Finite. West is positive.

Input C<declination>. Type: Number. Unit: radians. The angle of the object north of the sky equator, in radians. Limits: From minus pi/2 to pi/2.

Input C<latitude>. Type: Number. Unit: radians. The angle of the observer north of the Earth equator, in radians. Limits: From minus pi/2 to pi/2.

B<Result:> Type: Perl number. The zenith distance, in radians, from 0 to pi.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(zenith_distance);
    printf "%.8g\n", zenith_distance( 0.5, 0.2, 0.6 );

Output:

    0.60581285

B<Method:> It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

=head2 zenith_distance_f32

Single-precision twin of L</zenith_distance>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<zenith_distance>.

=head2 parallactic_angle

B<In plain words:> Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

B<Call:> C<my $result = parallactic_angle( $hour_angle, $declination, $latitude );>

Single precision: C<parallactic_angle_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<hour_angle>. Type: Number. Unit: radians. How far the object is west of the north-south line in the sky, in radians. Limits: Finite. West is positive.

Input C<declination>. Type: Number. Unit: radians. The angle of the object north of the sky equator, in radians. Limits: From minus pi/2 to pi/2.

Input C<latitude>. Type: Number. Unit: radians. The angle of the observer north of the Earth equator, in radians. Limits: From minus pi/2 to pi/2.

B<Result:> Type: Perl number. The parallactic angle, in radians, from minus pi to pi.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the object is at the zenith, where the angle has no value, or when the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(parallactic_angle);
    printf "%.8g\n", parallactic_angle( 0.5, 0.2, 0.6 );

Output:

    0.76825578

B<Method:> It takes the arctangent of two parts of the direction of the zenith.

=head2 parallactic_angle_f32

Single-precision twin of L</parallactic_angle>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<parallactic_angle>.

=head2 hour_angle_at_zenith_distance

B<In plain words:> Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

B<Call:> C<my $result = hour_angle_at_zenith_distance( $zenith, $declination, $latitude );>

Single precision: C<hour_angle_at_zenith_distance_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<zenith>. Type: Number. Unit: radians. Wanted zenith distance, in radians. Limits: From 0 to pi.

Input C<declination>. Type: Number. Unit: radians. The angle of the object north of the sky equator, in radians. Limits: From minus pi/2 to pi/2.

Input C<latitude>. Type: Number. Unit: radians. The angle of the observer north of the Earth equator, in radians. Limits: From minus pi/2 to pi/2.

B<Result:> Type: Perl number. The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the object never reaches that zenith distance at this latitude. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(hour_angle_at_zenith_distance);
    printf "%.8g\n", hour_angle_at_zenith_distance( 1.0, 0.2, 0.6 );

Output:

    1.0130459

B<Method:> It solves the spherical law of cosines for the hour angle.

=head2 hour_angle_at_zenith_distance_f32

Single-precision twin of L</hour_angle_at_zenith_distance>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<hour_angle_at_zenith_distance>.

=head2 zenith_distance_rate

B<In plain words:> Tells you how fast the zenith distance of an object changes as the Earth turns. Use it to know how fast an object rises or sets.

B<Call:> C<my $result = zenith_distance_rate( $hour_angle, $declination, $latitude );>

Single precision: C<zenith_distance_rate_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<hour_angle>. Type: Number. Unit: radians. how far the object is west of the north-south line Limits: Finite. West is positive.

Input C<declination>. Type: Number. Unit: radians. angle of the object north of the sky equator Limits: From minus pi/2 to pi/2.

Input C<latitude>. Type: Number. Unit: radians. angle of the observer north of the Earth equator Limits: From minus pi/2 to pi/2.

B<Result:> Type: Perl number. The rate of the zenith distance, in radians for each radian of hour angle. Multiply it by the hour angle rate to get radians for each unit of time.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the object is at the zenith, so the rate is not defined, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(zenith_distance_rate);
    printf "%.8g\n", zenith_distance_rate( 0.5, 0.2, 0.6 );

Output:

    0.68103061

B<Method:> It differentiates the spherical law of cosines for the zenith distance with respect to the hour angle.

=head2 zenith_distance_rate_f32

Single-precision twin of L</zenith_distance_rate>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<zenith_distance_rate>.

=head2 parallactic_angle_rate

B<In plain words:> Tells you how fast the parallactic angle of an object changes as the Earth turns. Use it to know how fast a picture turns on an alt-az mount.

B<Call:> C<my $result = parallactic_angle_rate( $hour_angle, $declination, $latitude );>

Single precision: C<parallactic_angle_rate_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<hour_angle>. Type: Number. Unit: radians. how far the object is west of the north-south line Limits: Finite. West is positive.

Input C<declination>. Type: Number. Unit: radians. angle of the object north of the sky equator Limits: From minus pi/2 to pi/2.

Input C<latitude>. Type: Number. Unit: radians. angle of the observer north of the Earth equator Limits: From minus pi/2 to pi/2.

B<Result:> Type: Perl number. The rate of the parallactic angle, in radians for each radian of hour angle. Multiply it by the hour angle rate to get radians for each unit of time.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: both parts of the angle are zero, so the direction has no angle, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(parallactic_angle_rate);
    printf "%.8g\n", parallactic_angle_rate( 0.5, 0.2, 0.6 );

Output:

    0.81877634

B<Method:> It differentiates the C<atan2> form of the parallactic angle with respect to the hour angle.

=head2 parallactic_angle_rate_f32

Single-precision twin of L</parallactic_angle_rate>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<parallactic_angle_rate>.

=head2 magnitude_from_flux_ratio

B<In plain words:> Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

B<Call:> C<my $result = magnitude_from_flux_ratio( $ratio );>

Single precision: C<magnitude_from_flux_ratio_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<ratio>. Type: Number. Unit: none. Flux of the first source divided by flux of the second. No unit. Limits: Finite and above 0.

B<Result:> Type: Perl number. The magnitude of the first source minus the magnitude of the second, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<ratio> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(magnitude_from_flux_ratio);
    printf "%.8g\n", magnitude_from_flux_ratio( 2 );

Output:

    -0.75257499

B<Method:> It returns minus 2.5 times the base-10 logarithm of the ratio.

=head2 magnitude_from_flux_ratio_f32

Single-precision twin of L</magnitude_from_flux_ratio>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<magnitude_from_flux_ratio>.

=head2 flux_ratio_from_magnitude

B<In plain words:> Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

B<Call:> C<my $result = flux_ratio_from_magnitude( $magnitude_difference );>

Single precision: C<flux_ratio_from_magnitude_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitude_difference>. Type: Number. Unit: mag. Magnitude of the first source minus magnitude of the second, in magnitudes. Limits: Any finite number.

B<Result:> Type: Perl number. The flux of the first source divided by the flux of the second. No unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<magnitude_difference> is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(flux_ratio_from_magnitude);
    printf "%.8g\n", flux_ratio_from_magnitude( 1.5 );

Output:

    0.25118864

B<Method:> It raises 10 to the power of minus 0.4 times the difference.

=head2 flux_ratio_from_magnitude_f32

Single-precision twin of L</flux_ratio_from_magnitude>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<flux_ratio_from_magnitude>.

=head2 magnitude_sum

B<In plain words:> Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

B<Call:> C<my $result = magnitude_sum( $magnitude_1, $magnitude_2 );>

Single precision: C<magnitude_sum_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitude_1>. Type: Number. Unit: mag. The magnitude 1, in magnitudes. Limits: Finite.

Input C<magnitude_2>. Type: Number. Unit: mag. The magnitude 2, in magnitudes, in the same system. Limits: Finite.

B<Result:> Type: Perl number. The magnitude of both sources together, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(magnitude_sum);
    printf "%.8g\n", magnitude_sum( 10, 10.5 );

Output:

    9.4688935

B<Method:> It adds the two fluxes and changes the sum back into a magnitude.

=head2 magnitude_sum_f32

Single-precision twin of L</magnitude_sum>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<magnitude_sum>.

=head2 distance_modulus

B<In plain words:> Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

B<Call:> C<my $result = distance_modulus( $distance_pc );>

Single precision: C<distance_modulus_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<distance_pc>. Type: Number. Unit: parsec. Distance in parsec (1 parsec is about 3.26 light years). Limits: Finite and above 0.

B<Result:> Type: Perl number. The distance modulus, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<distance_pc> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(distance_modulus);
    printf "%.8g\n", distance_modulus( 100 );

Output:

    5

B<Method:> It returns 5 times the base-10 logarithm of the distance, minus 5.

=head2 distance_modulus_f32

Single-precision twin of L</distance_modulus>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<distance_modulus>.

=head2 distance_from_modulus

B<In plain words:> Tells you how far away a star is, when you know its distance modulus. It is the reverse of C<distance_modulus>.

B<Call:> C<my $result = distance_from_modulus( $modulus );>

Single precision: C<distance_from_modulus_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<modulus>. Type: Number. Unit: mag. Apparent magnitude minus absolute magnitude, in magnitudes. Limits: Finite.

B<Result:> Type: Perl number. The distance, in parsec.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<modulus> is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(distance_from_modulus);
    printf "%.8g\n", distance_from_modulus( 5 );

Output:

    100

B<Method:> It returns 10 raised to the power of (modulus plus 5) divided by 5.

=head2 distance_from_modulus_f32

Single-precision twin of L</distance_from_modulus>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<distance_from_modulus>.

=head2 absolute_magnitude

B<In plain words:> Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

B<Call:> C<my $result = absolute_magnitude( $magnitude, $distance_pc );>

Single precision: C<absolute_magnitude_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitude>. Type: Number. Unit: mag. Apparent magnitude, in magnitudes. Limits: Finite.

Input C<distance_pc>. Type: Number. Unit: parsec. Distance in parsec. Limits: Finite and above 0.

B<Result:> Type: Perl number. The absolute magnitude, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<magnitude> is not finite, or C<distance_pc> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(absolute_magnitude);
    printf "%.8g\n", absolute_magnitude( 12, 100 );

Output:

    7

B<Method:> It subtracts the distance modulus from the apparent magnitude.

=head2 absolute_magnitude_f32

Single-precision twin of L</absolute_magnitude>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<absolute_magnitude>.

=head2 magnitude_per_pixel

B<In plain words:> Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

B<Call:> C<my $result = magnitude_per_pixel( $surface_brightness, $pixel_area );>

Single precision: C<magnitude_per_pixel_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<surface_brightness>. Type: Number. Unit: mag. Magnitudes for each square arcsecond. Limits: Finite.

Input C<pixel_area>. Type: Number. Unit: arcsec². Area of one pixel, in square arcseconds. Limits: Finite and above 0.

B<Result:> Type: Perl number. The magnitude of one pixel, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<surface_brightness> is not finite, or C<pixel_area> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(magnitude_per_pixel);
    printf "%.8g\n", magnitude_per_pixel( 21.5, 0.25 );

Output:

    23.00515

B<Method:> It adds 2.5 times the base-10 logarithm of the pixel area.

=head2 magnitude_per_pixel_f32

Single-precision twin of L</magnitude_per_pixel>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<magnitude_per_pixel>.

=head2 count_rate

B<In plain words:> Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

B<Call:> C<my $result = count_rate( $magnitude, $zero_point );>

Single precision: C<count_rate_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitude>. Type: Number. Unit: mag. The magnitude, of the source, in magnitudes. Limits: Finite.

Input C<zero_point>. Type: Number. Unit: see meaning. The magnitude that gives 1 count in one time unit. Limits: Finite.

B<Result:> Type: Perl number. The count rate, in counts for each time unit of the zero point.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is too large or not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(count_rate);
    printf "%.8g\n", count_rate( 15, 25 );

Output:

    10000

B<Method:> It raises 10 to the power of 0.4 times (zero point minus magnitude).

=head2 count_rate_f32

Single-precision twin of L</count_rate>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<count_rate>.

=head2 magnitude_total

B<In plain words:> Tells you how bright a group of stars looks when you see them as one point. Use it for stars that are too close to see apart.

B<Call:> C<my $result = magnitude_total( \@magnitudes );>

Single precision: C<magnitude_total_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitudes>. Type: Array reference. Unit: mag. array reference of magnitudes, all in the same system Limits: Not empty. Every value is finite.

B<Result:> Type: Perl number. The total magnitude, in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: the array is empty or has a value that is not finite. C<field> is C<magnitudes>. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(magnitude_total);
    my @magnitudes = (12, 12.5, 13);
    printf "%.8g\n", magnitude_total( \@magnitudes );

Output:

    11.23176

B<Method:> It adds the relative fluxes of all sources and converts the sum back to a magnitude.

=head2 magnitude_total_f32

Single-precision twin of L</magnitude_total>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<magnitude_total>.

=head2 surface_brightness

B<In plain words:> Tells you how bright a patch of sky looks for each unit of area, from the magnitude of one pixel and the area of the pixel. It is the reverse of C<magnitude_per_pixel>.

B<Call:> C<my $result = surface_brightness( $magnitude, $pixel_area );>

Single precision: C<surface_brightness_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<magnitude>. Type: Number. Unit: mag. magnitude of the pixel Limits: Finite.

Input C<pixel_area>. Type: Number. Unit: arcsec² usually. area of one pixel Limits: Finite and above 0.

B<Result:> Type: Perl number. The surface brightness, in magnitudes for each unit of area of C<pixel_area>.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<magnitude> is not finite, or C<pixel_area> is not finite or not above 0. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result overflows. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(surface_brightness);
    printf "%.8g\n", surface_brightness( 18, 0.25 );

Output:

    16.49485

B<Method:> It adds 2.5 times the base 10 logarithm of C<pixel_area> to the magnitude.

=head2 surface_brightness_f32

Single-precision twin of L</surface_brightness>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<surface_brightness>.

=head2 apparent_magnitude

B<In plain words:> Tells you how bright a star looks from a given distance, when you know how bright it is at 10 parsec. It is the reverse of C<absolute_magnitude>.

B<Call:> C<my $result = apparent_magnitude( $absolute, $distance_pc );>

Single precision: C<apparent_magnitude_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<absolute>. Type: Number. Unit: mag. absolute magnitude Limits: Finite.

Input C<distance_pc>. Type: Number. Unit: parsec. distance Limits: Finite and above 0.

B<Result:> Type: Perl number. The apparent magnitude, in magnitudes. It has no loss of light in the air in it.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<absolute> is not finite, or C<distance_pc> is not finite or not above 0. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result overflows. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(apparent_magnitude);
    printf "%.8g\n", apparent_magnitude( 4.8, 100 );

Output:

    9.8

B<Method:> It adds the distance modulus (5 times the base 10 logarithm of the distance, minus 5) to the absolute magnitude.

=head2 apparent_magnitude_f32

Single-precision twin of L</apparent_magnitude>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<apparent_magnitude>.

=head2 magnitude_error_from_snr

B<In plain words:> Tells you the error of a magnitude, from the signal-to-noise ratio of the measurement. Use it when the signal is strong.

B<Call:> C<my $result = magnitude_error_from_snr( $snr );>

Single precision: C<magnitude_error_from_snr_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<snr>. Type: Number. Unit: none. signal-to-noise ratio Limits: Finite and above 0.

B<Result:> Type: Perl number. The error of the magnitude, in magnitudes. It is a first-order value for a high ratio.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<snr> is not finite or not above 0. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result overflows. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(magnitude_error_from_snr);
    printf "%.8g\n", magnitude_error_from_snr( 50 );

Output:

    0.021714724

B<Method:> It returns 2.5 times the base 10 logarithm of e, divided by C<snr>.

=head2 magnitude_error_from_snr_f32

Single-precision twin of L</magnitude_error_from_snr>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<magnitude_error_from_snr>.

=head2 plate_scale

B<In plain words:> Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

B<Call:> C<my $result = plate_scale( $focal_length );>

Single precision: C<plate_scale_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<focal_length>. Type: Number. Unit: same unit as stated. Length of the telescope focus. The result uses the same unit. Limits: Finite and above 0.

B<Result:> Type: Perl number. Radians for each unit of length.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<focal_length> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(plate_scale);
    printf "%.8g\n", plate_scale( 2000 );

Output:

    0.0005

B<Method:> It returns 1 divided by the focal length.

=head2 plate_scale_f32

Single-precision twin of L</plate_scale>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<plate_scale>.

=head2 angular_size

B<In plain words:> Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

B<Call:> C<my $result = angular_size( $size, $focal_length );>

Single precision: C<angular_size_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<size>. Type: Number. Unit: see meaning. Length of the pixel or sensor, centred on the axis. Limits: Finite and at least 0.

Input C<focal_length>. Type: Number. Unit: same unit as stated. The focal length, in the same unit as C<size>. Limits: Finite and above 0.

B<Result:> Type: Perl number. The angle, in radians.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<size> is not finite or is below 0, or C<focal_length> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(angular_size);
    printf "%.8g\n", angular_size( 0.009, 2000 );

Output:

    4.5e-06

B<Method:> It returns 2 times the arctangent of the size divided by twice the focal length.

=head2 angular_size_f32

Single-precision twin of L</angular_size>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<angular_size>.

=head2 size_from_angle

B<In plain words:> Tells you how long a patch of sky is on the sensor, when you know the angle.

B<Call:> C<my $result = size_from_angle( $angle, $focal_length );>

Single precision: C<size_from_angle_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<angle>. Type: Number. Unit: radians. The angle, in radians. Limits: At least 0 and less than pi.

Input C<focal_length>. Type: Number. Unit: see meaning. The result uses its unit. Limits: above 0.

B<Result:> Type: Perl number. The length on the sensor, in the unit of C<focal_length>.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<angle> is not finite or is outside 0 to pi, or C<focal_length> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(size_from_angle);
    printf "%.8g\n", size_from_angle( 0.0002, 2000 );

Output:

    0.4

B<Method:> It returns 2 times the focal length times the tangent of half the angle.

=head2 size_from_angle_f32

Single-precision twin of L</size_from_angle>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<size_from_angle>.

=head2 focal_plane_angle

B<In plain words:> Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

B<Call:> C<my $result = focal_plane_angle( $offset, $focal_length );>

Single precision: C<focal_plane_angle_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<offset>. Type: Number. Unit: see meaning. Signed distance from the centre of the sensor. Limits: Any finite number.

Input C<focal_length>. Type: Number. Unit: same unit as stated. The focal length, in the same unit. Limits: Finite and above 0.

B<Result:> Type: Perl number. The angle from the axis, in radians.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<offset> is not finite, or C<focal_length> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(focal_plane_angle);
    printf "%.8g\n", focal_plane_angle( 0.01, 2000 );

Output:

    5e-06

B<Method:> It returns the arctangent of the offset divided by the focal length.

=head2 focal_plane_angle_f32

Single-precision twin of L</focal_plane_angle>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<focal_plane_angle>.

=head2 focal_plane_offset

B<In plain words:> Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

B<Call:> C<my $result = focal_plane_offset( $angle, $focal_length );>

Single precision: C<focal_plane_offset_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<angle>. Type: Number. Unit: radians. The angle, in radians, between minus pi/2 and pi/2, not including the ends. Limits: none

Input C<focal_length>. Type: Number. Unit: see meaning. The result uses its unit. Limits: above 0.

B<Result:> Type: Perl number. The signed distance from the centre, in the unit of C<focal_length>.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<angle> is not finite or is outside the range, or C<focal_length> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(focal_plane_offset);
    printf "%.8g\n", focal_plane_offset( 5e-06, 2000 );

Output:

    0.01

B<Method:> It returns the focal length times the tangent of the angle.

=head2 focal_plane_offset_f32

Single-precision twin of L</focal_plane_offset>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<focal_plane_offset>.

=head2 diffraction_limit

B<In plain words:> Tells you the smallest detail that a telescope can show, set by the wave nature of light.

B<Call:> C<my $result = diffraction_limit( $wavelength, $aperture );>

Single precision: C<diffraction_limit_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<wavelength>. Type: Number. Unit: see meaning. The wavelength, of the light. Limits: Finite and above 0.

Input C<aperture>. Type: Number. Unit: same unit as stated. Diameter of the telescope opening, in the same unit as the wavelength. Limits: Finite and above 0.

B<Result:> Type: Perl number. The radius of the first dark ring of the blur of a point, in radians.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<wavelength> or C<aperture> is not finite or is 0 or below. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(diffraction_limit);
    printf "%.8g\n", diffraction_limit( 5.5e-07, 0.2 );

Output:

    3.3540922e-06

B<Method:> It returns 1.22 times the wavelength divided by the aperture.

=head2 diffraction_limit_f32

Single-precision twin of L</diffraction_limit>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<diffraction_limit>.

=head2 refraction_from_apparent

B<In plain words:> Tells you how much the air lifts a star, when you know where you see it.

B<Call:> C<my $result = refraction_from_apparent( $apparent_zenith, $index );>

Single precision: C<refraction_from_apparent_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<apparent_zenith>. Type: Number. Unit: radians. Seen zenith distance, in radians. Limits: From 0 to pi/2.

Input C<index>. Type: Number. Unit: none. Refractive index of the air at the ground. No unit. Limits: At least 1 (air is about 1.0003).

B<Result:> Type: Perl number. The size of the bend, in radians.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<apparent_zenith> is outside 0 to pi/2, or C<index> is below 1 or not finite. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(refraction_from_apparent);
    printf "%.8g\n", refraction_from_apparent( 0.8, 1.0003 );

Output:

    0.00030894071

B<Method:> It follows a ray through a flat layer of air with Snell's law.

=head2 refraction_from_apparent_f32

Single-precision twin of L</refraction_from_apparent>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<refraction_from_apparent>.

=head2 refraction_from_true

B<In plain words:> Tells you how much the air lifts a star, when you know where the star truly is.

B<Call:> C<my $result = refraction_from_true( $true_zenith, $index );>

Single precision: C<refraction_from_true_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<true_zenith>. Type: Number. Unit: radians. True zenith distance, in radians. Limits: From 0 to pi/2.

Input C<index>. Type: Number. Unit: see meaning. Refractive index of the air at the ground. Limits: At least 1.

B<Result:> Type: Perl number. The size of the bend, in radians.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<true_zenith> is outside 0 to pi/2, or C<index> is below 1 or not finite. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(refraction_from_true);
    printf "%.8g\n", refraction_from_true( 0.8, 1.0003 );

Output:

    0.00030874986

B<Method:> It follows a ray through a flat layer of air with Snell's law.

=head2 refraction_from_true_f32

Single-precision twin of L</refraction_from_true>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<refraction_from_true>.

=head2 differential_refraction

B<In plain words:> Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

B<Call:> C<my $result = differential_refraction( $true_zenith, $index_1, $index_2 );>

Single precision: C<differential_refraction_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<true_zenith>. Type: Number. Unit: radians. The true zenith, in radians. Limits: From 0 to pi/2.

Input C<index_1>. Type: Number. Unit: see meaning. Refractive index for the first colour. Limits: At least 1.

Input C<index_2>. Type: Number. Unit: see meaning. Refractive index for the second colour. Limits: At least 1.

B<Result:> Type: Perl number. The difference between the two bends, in radians. It changes sign when you swap the colours.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<true_zenith> is outside its range, or an index is below 1 or not finite. To correct it: Give the input that C<field> names a value inside its limits.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(differential_refraction);
    printf "%.8g\n", differential_refraction( 0.8, 1.00029, 1.00031 );

Output:

    2.0573882e-05

B<Method:> It subtracts the two refraction values.

=head2 differential_refraction_f32

Single-precision twin of L</differential_refraction>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<differential_refraction>.

=head2 refraction_tan_series

B<In plain words:> Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

B<Call:> C<my $result = refraction_tan_series( $apparent_zenith, $a, $b );>

Single precision: C<refraction_tan_series_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<apparent_zenith>. Type: Number. Unit: radians. The apparent zenith, in radians. Limits: At least 0 and less than pi/2.

Input C<a>. Type: Number. Unit: radians. First coefficient, in radians. Limits: Finite.

Input C<b>. Type: Number. Unit: radians. Second coefficient, in radians. Limits: Finite.

B<Result:> Type: Perl number. The size of the bend, in radians.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<apparent_zenith> is outside its range, or C<a> or C<b> is not finite. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(refraction_tan_series);
    printf "%.8g\n", refraction_tan_series( 0.8, 0.00029, -3e-07 );

Output:

    0.00029826771

B<Method:> It returns a times the tangent of the zenith angle plus b times its cube.

=head2 refraction_tan_series_f32

Single-precision twin of L</refraction_tan_series>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<refraction_tan_series>.

=head2 refraction_shell_from_apparent

B<In plain words:> Tells you how much the air bends the light of an object, when the air is a round shell of equal density around the planet. You give the zenith distance that you see.

B<Call:> C<my $result = refraction_shell_from_apparent( $apparent_zenith, $index, $radius_ratio );>

Single precision: C<refraction_shell_from_apparent_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<apparent_zenith>. Type: Number. Unit: radians. seen zenith distance Limits: From 0 to pi/2.

Input C<index>. Type: Number. Unit: none. refractive index of the air at the ground Limits: At least 1 (air is about 1.0003).

Input C<radius_ratio>. Type: Number. Unit: none. planet radius divided by the height of the air shell Limits: Above 0 and at most the largest number of the type divided by 4.

B<Result:> Type: Perl number. The refraction, in radians.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is outside its limits. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: no ray reaches the observer for these inputs, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(refraction_shell_from_apparent);
    printf "%.8g\n", refraction_shell_from_apparent( 0.8, 1.0003, 800 );

Output:

    0.00030814744

B<Method:> It follows a ray through a shell of equal density with Snell's law at the top of the shell.

=head2 refraction_shell_from_apparent_f32

Single-precision twin of L</refraction_shell_from_apparent>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<refraction_shell_from_apparent>.

=head2 refraction_shell_from_true

B<In plain words:> Tells you how much the air bends the light of an object, when the air is a round shell of equal density around the planet. You give the true zenith distance.

B<Call:> C<my $result = refraction_shell_from_true( $true_zenith, $index, $radius_ratio );>

Single precision: C<refraction_shell_from_true_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<true_zenith>. Type: Number. Unit: radians. true zenith distance Limits: From 0 to pi/2.

Input C<index>. Type: Number. Unit: none. refractive index of the air at the ground Limits: At least 1 (air is about 1.0003).

Input C<radius_ratio>. Type: Number. Unit: none. planet radius divided by the height of the air shell Limits: Above 0 and at most the largest number of the type divided by 4.

B<Result:> Type: Perl number. The refraction, in radians.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is outside its limits. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(refraction_shell_from_true);
    printf "%.8g\n", refraction_shell_from_true( 0.8, 1.0003, 800 );

Output:

    0.00030795807

B<Method:> It solves C<refraction_shell_from_apparent> for the seen angle with up to 200 bisection steps.

=head2 refraction_shell_from_true_f32

Single-precision twin of L</refraction_shell_from_true>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<refraction_shell_from_true>.

=head2 signal_to_noise

B<In plain words:> Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

B<Call:> C<my $result = signal_to_noise( $source_rate, $sky_rate, $dark_rate, $read_noise, $pixels, $exposure );>

Single precision: C<signal_to_noise_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<source_rate>. Type: Number. Unit: electrons. Electrons for each time unit from the whole source. Limits: Finite and at least 0.

Input C<sky_rate>. Type: Number. Unit: electrons. Electrons for each pixel for each time unit from the sky. Limits: Finite and at least 0.

Input C<dark_rate>. Type: Number. Unit: electrons. Electrons for each pixel for each time unit from the camera heat. Limits: Finite and at least 0.

Input C<read_noise>. Type: Number. Unit: electrons. Electrons (rms) for each pixel from the camera read-out. Limits: Finite and at least 0.

Input C<pixels>. Type: Number. Unit: see meaning. Number of pixels in the aperture. A part of a pixel is allowed. Limits: Finite and above 0.

Input C<exposure>. Type: Number. Unit: see meaning. Time, in the time unit of the rates. Limits: Finite and above 0.

B<Result:> Type: Perl number. The signal-to-noise ratio. It has no unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: all noise and the source are 0, or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(signal_to_noise);
    printf "%.8g\n", signal_to_noise( 100, 5, 0.1, 3, 9, 60 );

Output:

    63.833399

B<Method:> It divides the source count by the square root of the total variance of the counts.

=head2 signal_to_noise_f32

Single-precision twin of L</signal_to_noise>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<signal_to_noise>.

=head2 exposure_time

B<In plain words:> Tells you how long to expose to reach the signal-to-noise ratio that you want.

B<Call:> C<my $result = exposure_time( $snr, $source_rate, $sky_rate, $dark_rate, $read_noise, $pixels );>

Single precision: C<exposure_time_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<snr>. Type: Number. Unit: see meaning. Wanted ratio. Limits: Finite and above 0.

Input C<source_rate>. Type: Number. Unit: electrons. Electrons for each time unit. Limits: Finite and above 0.

Input C<sky_rate>. Type: Number. Unit: electrons. Electrons for each pixel for each time unit from the sky. Limits: Finite and at least 0.

Input C<dark_rate>. Type: Number. Unit: electrons. Electrons for each pixel for each time unit from the camera heat. Limits: Finite and at least 0.

Input C<read_noise>. Type: Number. Unit: electrons. Electrons (rms) for each pixel from the camera read-out. Limits: Finite and at least 0.

Input C<pixels>. Type: Number. Unit: see meaning. Number of pixels in the aperture. A part of a pixel is allowed. Limits: Finite and above 0.

B<Result:> Type: Perl number. The exposure time, in the time unit of the rates.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(exposure_time);
    printf "%.8g\n", exposure_time( 20, 100, 5, 0.1, 3, 9 );

Output:

    6.3465163

B<Method:> It solves the signal-to-noise equation, which is a quadratic, for the time.

=head2 exposure_time_f32

Single-precision twin of L</exposure_time>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<exposure_time>.

=head2 limiting_source_rate

B<In plain words:> Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

B<Call:> C<my $result = limiting_source_rate( $snr, $exposure, $sky_rate, $dark_rate, $read_noise, $pixels );>

Single precision: C<limiting_source_rate_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<snr>. Type: Number. Unit: see meaning. Wanted ratio. Limits: Finite and above 0.

Input C<exposure>. Type: Number. Unit: see meaning. Time, in the time unit of the rates. Limits: Finite and above 0.

Input C<sky_rate>. Type: Number. Unit: electrons. Electrons for each pixel for each time unit from the sky. Limits: Finite and at least 0.

Input C<dark_rate>. Type: Number. Unit: electrons. Electrons for each pixel for each time unit from the camera heat. Limits: Finite and at least 0.

Input C<read_noise>. Type: Number. Unit: electrons. Electrons (rms) for each pixel from the camera read-out. Limits: Finite and at least 0.

Input C<pixels>. Type: Number. Unit: see meaning. Number of pixels in the aperture. A part of a pixel is allowed. Limits: Finite and above 0.

B<Result:> Type: Perl number. The source rate, in electrons for each time unit from the whole source.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its range. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(limiting_source_rate);
    printf "%.8g\n", limiting_source_rate( 20, 60, 5, 0.1, 3, 9 );

Output:

    21.39188

B<Method:> It solves the signal-to-noise equation, which is a quadratic, for the source rate.

=head2 limiting_source_rate_f32

Single-precision twin of L</limiting_source_rate>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<limiting_source_rate>.

=head2 signal_to_noise_ccd

B<In plain words:> Tells you how clean a picture is, with the extra noise of a real CCD camera: the noise from the sky estimate and from the digitisation. It is a fuller form of C<signal_to_noise>.

B<Call:> C<my $result = signal_to_noise_ccd( $source_rate, $sky_rate, $dark_rate, $read_noise, $digitization_noise, $pixels, $sky_pixels, $exposure );>

Single precision: C<signal_to_noise_ccd_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<source_rate>. Type: Number. Unit: electrons/time. electrons from the whole source for each time unit Limits: Finite and at least 0.

Input C<sky_rate>. Type: Number. Unit: electrons/pixel/time. electrons for each pixel for each time unit from the sky Limits: Finite and at least 0.

Input C<dark_rate>. Type: Number. Unit: electrons/pixel/time. electrons for each pixel for each time unit from the camera heat Limits: Finite and at least 0.

Input C<read_noise>. Type: Number. Unit: electrons rms. noise of the read-out for each pixel Limits: Finite and at least 0.

Input C<digitization_noise>. Type: Number. Unit: electrons rms. noise of the digitisation (gain times the rms of the ADU rounding) Limits: Finite and at least 0.

Input C<pixels>. Type: Number. Unit: none. number of pixels in the aperture Limits: Finite and above 0.

Input C<sky_pixels>. Type: Number. Unit: none. number of pixels used to estimate the sky Limits: Finite and above 0.

Input C<exposure>. Type: Number. Unit: same time unit as the rates. exposure time Limits: Finite and above 0.

B<Result:> Type: Perl number. The signal-to-noise ratio. It has no unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its limits. The inputs are checked in argument order. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the noise or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(signal_to_noise_ccd);
    printf "%.8g\n", signal_to_noise_ccd( 100, 5, 0.1, 3, 0.5, 9, 100, 60 );

Output:

    62.922671

B<Method:> It uses the C<signal_to_noise> equation with the noise of the sky estimate and of the digitisation added.

=head2 signal_to_noise_ccd_f32

Single-precision twin of L</signal_to_noise_ccd>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<signal_to_noise_ccd>.

=head2 exposure_time_ccd

B<In plain words:> Tells you how long to expose to reach a wanted signal-to-noise ratio, with the extra noise of a real CCD camera. It is a fuller form of C<exposure_time>.

B<Call:> C<my $result = exposure_time_ccd( $snr, $source_rate, $sky_rate, $dark_rate, $read_noise, $digitization_noise, $pixels, $sky_pixels );>

Single precision: C<exposure_time_ccd_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<snr>. Type: Number. Unit: none. wanted signal-to-noise ratio Limits: Finite and above 0.

Input C<source_rate>. Type: Number. Unit: electrons/time. electrons from the whole source for each time unit Limits: Finite and above 0.

Input C<sky_rate>. Type: Number. Unit: electrons/pixel/time. electrons for each pixel for each time unit from the sky Limits: Finite and at least 0.

Input C<dark_rate>. Type: Number. Unit: electrons/pixel/time. electrons for each pixel for each time unit from the camera heat Limits: Finite and at least 0.

Input C<read_noise>. Type: Number. Unit: electrons rms. noise of the read-out for each pixel Limits: Finite and at least 0.

Input C<digitization_noise>. Type: Number. Unit: electrons rms. noise of the digitisation (gain times the rms of the ADU rounding) Limits: Finite and at least 0.

Input C<pixels>. Type: Number. Unit: none. number of pixels in the aperture Limits: Finite and above 0.

Input C<sky_pixels>. Type: Number. Unit: none. number of pixels used to estimate the sky Limits: Finite and above 0.

B<Result:> Type: Perl number. The exposure time, in the time unit of the rates.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its limits. The inputs are checked in argument order. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the noise or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(exposure_time_ccd);
    printf "%.8g\n", exposure_time_ccd( 20, 100, 5, 0.1, 3, 0.5, 9, 100 );

Output:

    6.5549723

B<Method:> It solves the C<signal_to_noise_ccd> equation for the exposure time.

=head2 exposure_time_ccd_f32

Single-precision twin of L</exposure_time_ccd>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<exposure_time_ccd>.

=head2 limiting_source_rate_ccd

B<In plain words:> Tells you the faintest source that you can measure at a wanted signal-to-noise ratio, with the extra noise of a real CCD camera. It is a fuller form of C<limiting_source_rate>.

B<Call:> C<my $result = limiting_source_rate_ccd( $snr, $exposure, $sky_rate, $dark_rate, $read_noise, $digitization_noise, $pixels, $sky_pixels );>

Single precision: C<limiting_source_rate_ccd_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<snr>. Type: Number. Unit: none. wanted signal-to-noise ratio Limits: Finite and above 0.

Input C<exposure>. Type: Number. Unit: same time unit as the rates. exposure time Limits: Finite and above 0.

Input C<sky_rate>. Type: Number. Unit: electrons/pixel/time. electrons for each pixel for each time unit from the sky Limits: Finite and at least 0.

Input C<dark_rate>. Type: Number. Unit: electrons/pixel/time. electrons for each pixel for each time unit from the camera heat Limits: Finite and at least 0.

Input C<read_noise>. Type: Number. Unit: electrons rms. noise of the read-out for each pixel Limits: Finite and at least 0.

Input C<digitization_noise>. Type: Number. Unit: electrons rms. noise of the digitisation (gain times the rms of the ADU rounding) Limits: Finite and at least 0.

Input C<pixels>. Type: Number. Unit: none. number of pixels in the aperture Limits: Finite and above 0.

Input C<sky_pixels>. Type: Number. Unit: none. number of pixels used to estimate the sky Limits: Finite and above 0.

B<Result:> Type: Perl number. The source rate, in electrons for each time unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is not finite or is outside its limits. The inputs are checked in argument order. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the noise or the result is not finite. To correct it: Use inputs that give a finite result, and check the limits in the table.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(limiting_source_rate_ccd);
    printf "%.8g\n", limiting_source_rate_ccd( 20, 60, 5, 0.1, 3, 0.5, 9, 100 );

Output:

    22.167706

B<Method:> It solves the C<signal_to_noise_ccd> equation for the source rate.

=head2 limiting_source_rate_ccd_f32

Single-precision twin of L</limiting_source_rate_ccd>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<limiting_source_rate_ccd>.


=head2 ozone_column_from_dobson

B<In plain words:> Changes an ozone column in Dobson units into molecules for each square centimetre.

B<Call:> C<my $result = ozone_column_from_dobson( $dobson );>

Single precision: C<ozone_column_from_dobson_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<dobson>. Type: Number. Unit: Dobson unit. ozone column. Limits: Finite and at least 0.

B<Result:> Type: Perl number. The column in molecules per cm^2.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<dobson> is not finite or is below 0. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(ozone_column_from_dobson);
    printf "%.8g\n", ozone_column_from_dobson( 300 );

Output:

    8.0603403e+18

B<Method:> It multiplies by 101325e22 divided by (1380649 times 27315).

=head2 ozone_column_from_dobson_f32

Single-precision twin of L</ozone_column_from_dobson>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<ozone_column_from_dobson>.

=head2 ozone_optical_depth

B<In plain words:> Gives the optical depth of ozone for one wavelength from the cross section and the column.

B<Call:> C<my $result = ozone_optical_depth( $cross_section, $dobson );>

Single precision: C<ozone_optical_depth_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<cross_section>. Type: Number. Unit: cm^2 per molecule. ozone cross section at the wavelength. Limits: Finite and at least 0.

Input C<dobson>. Type: Number. Unit: Dobson unit. ozone column. Limits: Finite and at least 0.

B<Result:> Type: Perl number. The optical depth. It has no unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<cross_section> or C<dobson> is outside its limits. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(ozone_optical_depth);
    printf "%.8g\n", ozone_optical_depth( 2e-19, 300 );

Output:

    1.6120681

B<Method:> It multiplies the cross section by the column in molecules per cm^2.

=head2 ozone_optical_depth_f32

Single-precision twin of L</ozone_optical_depth>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<ozone_optical_depth>.

=head2 ozone_extinction_magnitude

B<In plain words:> Gives the extinction by ozone in magnitudes, from its optical depth and the airmass.

B<Call:> C<my $result = ozone_extinction_magnitude( $optical_depth, $airmass );>

Single precision: C<ozone_extinction_magnitude_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<optical_depth>. Type: Number. Unit: none. ozone optical depth. Limits: Finite and at least 0.

Input C<airmass>. Type: Number. Unit: none. airmass of the line of sight. Limits: Finite and at least 0.

B<Result:> Type: Perl number. The extinction in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<optical_depth> or C<airmass> is outside its limits. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(ozone_extinction_magnitude);
    printf "%.8g\n", ozone_extinction_magnitude( 0.02, 1.5 );

Output:

    0.032572086

B<Method:> It multiplies 2.5 over the natural logarithm of 10 by the depth and the airmass.

=head2 ozone_extinction_magnitude_f32

Single-precision twin of L</ozone_extinction_magnitude>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<ozone_extinction_magnitude>.

=head2 ozone_cross_section_interpolated

B<In plain words:> Reads the ozone cross section at one wavelength from a table, by linear interpolation.

B<Call:> C<my $result = ozone_cross_section_interpolated( $wavelengths, $cross_sections, $wavelength );>

Single precision: C<ozone_cross_section_interpolated_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<wavelengths>. Type: Array reference of numbers. Unit: same unit as `wavelength`. table wavelengths. Limits: Finite, rising, at least two points.

Input C<cross_sections>. Type: Array reference of numbers. Unit: cm^2 per molecule. table cross sections. Limits: Same length as `wavelengths`; finite and at least 0.

Input C<wavelength>. Type: Number. Unit: same unit as `wavelengths`. wavelength to read. Limits: Inside the table range.

B<Result:> Type: Perl number. The cross section in cm^2 per molecule.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is outside its limits; C<field> names it. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(ozone_cross_section_interpolated);
    printf "%.8g\n", ozone_cross_section_interpolated( [ 300, 400, 500 ], [ 4e-19, 2e-19, 1e-19 ], 450 );

Output:

    1.5e-19

B<Method:> It finds the two table points around the wavelength and interpolates in a straight line.

=head2 ozone_cross_section_interpolated_f32

Single-precision twin of L</ozone_cross_section_interpolated>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<ozone_cross_section_interpolated>.

=head2 ozone_optical_depth_from_table

B<In plain words:> Gives the optical depth of ozone at one wavelength from a cross-section table and the column.

B<Call:> C<my $result = ozone_optical_depth_from_table( $wavelengths, $cross_sections, $wavelength, $dobson );>

Single precision: C<ozone_optical_depth_from_table_f32> takes the same inputs. It rounds each input to a C float. It gives the f32 result as a Perl number.

B<Inputs:>

Input C<wavelengths>. Type: Array reference of numbers. Unit: same unit as `wavelength`. table wavelengths. Limits: Finite, rising, at least two points.

Input C<cross_sections>. Type: Array reference of numbers. Unit: cm^2 per molecule. table cross sections. Limits: Same length as `wavelengths`; finite and at least 0.

Input C<wavelength>. Type: Number. Unit: same unit as `wavelengths`. wavelength to find the depth at. Limits: Inside the table range.

Input C<dobson>. Type: Number. Unit: Dobson unit. ozone column. Limits: Finite and at least 0.

B<Result:> Type: Perl number. The optical depth. It has no unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: an input is outside its limits; C<field> names it. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(ozone_optical_depth_from_table);
    printf "%.8g\n", ozone_optical_depth_from_table( [ 300, 400, 500 ], [ 4e-19, 2e-19, 1e-19 ], 450, 300 );

Output:

    1.2090511

B<Method:> It interpolates the cross section, then multiplies it by the column in molecules per cm^2.

=head2 ozone_optical_depth_from_table_f32

Single-precision twin of L</ozone_optical_depth_from_table>. It takes the same inputs. It rounds each input to a C float, computes in single precision and returns the result as a Perl number. Its errors are the same as the errors of C<ozone_optical_depth_from_table>.

=head2 dust_extinction_ratio

B<In plain words:> Gives the ratio A(lambda)/A(V) of a dust curve at one wavelength.

B<Call:> C<my $result = dust_extinction_ratio( $curve, $wavelength_um, $r_v );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<curve>. Type: Whole number. Unit: none. 0 CCM 1989, 1 CCM with O'Donnell 1994, 2 Calzetti 2000, 3 SMC bar of Gordon 2003. Limits: One of 0 to 3.

Input C<wavelength_um>. Type: Number. Unit: micrometre. wavelength. Limits: Inside the range of the curve.

Input C<r_v>. Type: Number. Unit: none. total to selective extinction. Limits: Finite and positive.

B<Result:> Type: Perl number. The ratio of the extinction at the wavelength to the extinction in V.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<curve> or C<wavelength_um> or C<r_v> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(dust_extinction_ratio);
    printf "%.8g\n", dust_extinction_ratio( 0, 1/1.82, 3.1 );

Output:

    1

B<Method:> It calls the Rust function C<dust_extinction_ratio> through the C library.

=head2 dust_extinction_coefficient

B<In plain words:> Gives A(lambda)/E(B-V) of a dust curve at one wavelength.

B<Call:> C<my $result = dust_extinction_coefficient( $curve, $wavelength_um, $r_v );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<curve>. Type: Whole number. Unit: none. curve number, as for dust_extinction_ratio. Limits: One of 0 to 3.

Input C<wavelength_um>. Type: Number. Unit: micrometre. wavelength. Limits: Inside the range of the curve.

Input C<r_v>. Type: Number. Unit: none. total to selective extinction. Limits: Finite and positive.

B<Result:> Type: Perl number. Magnitudes of extinction for each magnitude of E(B-V).

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<curve> or C<wavelength_um> or C<r_v> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(dust_extinction_coefficient);
    printf "%.8g\n", dust_extinction_coefficient( 0, 0.55, 3.1 );

Output:

    3.096435

B<Method:> It calls the Rust function C<dust_extinction_coefficient> through the C library.

=head2 dust_extinction_magnitude

B<In plain words:> Gives the extinction in magnitudes at one wavelength for a colour excess.

B<Call:> C<my $result = dust_extinction_magnitude( $curve, $wavelength_um, $r_v, $colour_excess );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<curve>. Type: Whole number. Unit: none. curve number, as for dust_extinction_ratio. Limits: One of 0 to 3.

Input C<wavelength_um>. Type: Number. Unit: micrometre. wavelength. Limits: Inside the range of the curve.

Input C<r_v>. Type: Number. Unit: none. total to selective extinction. Limits: Finite and positive.

Input C<colour_excess>. Type: Number. Unit: magnitude. E(B-V). Limits: Finite.

B<Result:> Type: Perl number. The extinction in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<curve> or C<wavelength_um> or C<r_v> or C<colour_excess> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(dust_extinction_magnitude);
    printf "%.8g\n", dust_extinction_magnitude( 0, 0.55, 3.1, 0.3 );

Output:

    0.9289305

B<Method:> It calls the Rust function C<dust_extinction_magnitude> through the C library.

=head2 flux_corrected_for_extinction

B<In plain words:> Gives the flux that a source would have without dust extinction.

B<Call:> C<my $result = flux_corrected_for_extinction( $flux, $extinction_magnitude );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<flux>. Type: Number. Unit: any flux unit. observed flux. Limits: Finite.

Input C<extinction_magnitude>. Type: Number. Unit: magnitude. extinction. Limits: Finite.

B<Result:> Type: Perl number. The corrected flux in the unit of the input.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<flux> or C<extinction_magnitude> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(flux_corrected_for_extinction);
    printf "%.8g\n", flux_corrected_for_extinction( 10, 0.5 );

Output:

    15.848932

B<Method:> It calls the Rust function C<flux_corrected_for_extinction> through the C library.

=head2 colour_excess_from_line_ratio

B<In plain words:> Gives E(B-V) from an observed line ratio, for example the Balmer decrement.

B<Call:> C<my $result = colour_excess_from_line_ratio( $observed_ratio, $intrinsic_ratio, $k_numerator, $k_denominator );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<observed_ratio>. Type: Number. Unit: none. observed line ratio. Limits: Finite and positive.

Input C<intrinsic_ratio>. Type: Number. Unit: none. intrinsic line ratio. Limits: Finite and positive.

Input C<k_numerator>. Type: Number. Unit: none. curve value at the first line. Limits: Finite.

Input C<k_denominator>. Type: Number. Unit: none. curve value at the second line. Limits: Finite and different from k_numerator.

B<Result:> Type: Perl number. The colour excess E(B-V) in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<observed_ratio> or C<intrinsic_ratio> or C<k_numerator> or C<k_denominator> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(colour_excess_from_line_ratio);
    printf "%.8g\n", colour_excess_from_line_ratio( 3.5, 2.86, 3.33, 2.53 );

Output:

    -0.27406879

B<Method:> It calls the Rust function C<colour_excess_from_line_ratio> through the C library.

=head2 stellar_colour_excess

B<In plain words:> Gives the stellar colour excess from the nebular one.

B<Call:> C<my $result = stellar_colour_excess( $nebular_colour_excess, $stellar_to_nebular );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<nebular_colour_excess>. Type: Number. Unit: magnitude. nebular E(B-V). Limits: Finite.

Input C<stellar_to_nebular>. Type: Number. Unit: none. ratio of stellar to nebular excess. Limits: Finite.

B<Result:> Type: Perl number. The stellar E(B-V) in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<nebular_colour_excess> or C<stellar_to_nebular> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(stellar_colour_excess);
    printf "%.8g\n", stellar_colour_excess( 0.4, 0.44 );

Output:

    0.176

B<Method:> It calls the Rust function C<stellar_colour_excess> through the C library.

=head2 air_refractivity

B<In plain words:> Gives n - 1 of air for a vacuum wavelength.

B<Call:> C<my $result = air_refractivity( $air_set, $vacuum_wavelength );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<air_set>. Type: Whole number. Unit: none. 0 Ciddor 1996, 1 Peck and Reeder, 2 Edlen 1953, 3 IUGG 1999. Limits: One of 0 to 3.

Input C<vacuum_wavelength>. Type: Number. Unit: angstrom. vacuum wavelength. Limits: Inside the range of the set.

B<Result:> Type: Perl number. The value n - 1, without unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<air_set> or C<vacuum_wavelength> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(air_refractivity);
    printf "%.8g\n", air_refractivity( 0, 5500 );

Output:

    0.00027783764

B<Method:> It calls the Rust function C<air_refractivity> through the C library.

=head2 air_wavelength_from_vacuum

B<In plain words:> Changes a vacuum wavelength into the wavelength in air.

B<Call:> C<my $result = air_wavelength_from_vacuum( $air_set, $vacuum_wavelength );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<air_set>. Type: Whole number. Unit: none. air set, as for air_refractivity. Limits: One of 0 to 3.

Input C<vacuum_wavelength>. Type: Number. Unit: angstrom. vacuum wavelength. Limits: Inside the range of the set.

B<Result:> Type: Perl number. The wavelength in air, in angstrom.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<air_set> or C<vacuum_wavelength> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(air_wavelength_from_vacuum);
    printf "%.8g\n", air_wavelength_from_vacuum( 0, 5500 );

Output:

    5498.4723

B<Method:> It calls the Rust function C<air_wavelength_from_vacuum> through the C library.

=head2 vacuum_wavelength_from_air

B<In plain words:> Changes a wavelength in air into the vacuum wavelength.

B<Call:> C<my $result = vacuum_wavelength_from_air( $air_set, $air_wavelength );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<air_set>. Type: Whole number. Unit: none. air set, as for air_refractivity. Limits: One of 0 to 3.

Input C<air_wavelength>. Type: Number. Unit: angstrom. wavelength in air. Limits: Inside the range of the set.

B<Result:> Type: Perl number. The vacuum wavelength in angstrom.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<air_set> or C<air_wavelength> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(vacuum_wavelength_from_air);
    printf "%.8g\n", vacuum_wavelength_from_air( 0, 5500 );

Output:

    5501.5281

B<Method:> It calls the Rust function C<vacuum_wavelength_from_air> through the C library.

=head2 velocity_from_redshift

B<In plain words:> Gives a velocity from a redshift in one of three conventions.

B<Call:> C<my $result = velocity_from_redshift( $convention, $redshift );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<convention>. Type: Whole number. Unit: none. 0 radio, 1 optical, 2 relativistic. Limits: One of 0 to 2.

Input C<redshift>. Type: Number. Unit: none. redshift. Limits: Finite and inside the range of the convention.

B<Result:> Type: Perl number. The velocity in km/s.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<convention> or C<redshift> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(velocity_from_redshift);
    printf "%.8g\n", velocity_from_redshift( 2, 0.1 );

Output:

    28487.066

B<Method:> It calls the Rust function C<velocity_from_redshift> through the C library.

=head2 redshift_from_velocity

B<In plain words:> Gives a redshift from a velocity in one of three conventions.

B<Call:> C<my $result = redshift_from_velocity( $convention, $velocity_km_s );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<convention>. Type: Whole number. Unit: none. 0 radio, 1 optical, 2 relativistic. Limits: One of 0 to 2.

Input C<velocity_km_s>. Type: Number. Unit: km/s. velocity. Limits: Finite and inside the range of the convention.

B<Result:> Type: Perl number. The redshift, without unit.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<convention> or C<velocity_km_s> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(redshift_from_velocity);
    printf "%.8g\n", redshift_from_velocity( 2, 1000 );

Output:

    0.0033412228

B<Method:> It calls the Rust function C<redshift_from_velocity> through the C library.

=head2 velocity_from_wavelength

B<In plain words:> Gives a velocity from an observed and a rest wavelength.

B<Call:> C<my $result = velocity_from_wavelength( $convention, $wavelength, $rest_wavelength );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<convention>. Type: Whole number. Unit: none. 0 radio, 1 optical, 2 relativistic. Limits: One of 0 to 2.

Input C<wavelength>. Type: Number. Unit: angstrom. observed wavelength. Limits: Finite and positive.

Input C<rest_wavelength>. Type: Number. Unit: angstrom. rest wavelength. Limits: Finite and positive.

B<Result:> Type: Perl number. The velocity in km/s.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<convention> or C<wavelength> or C<rest_wavelength> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(velocity_from_wavelength);
    printf "%.8g\n", velocity_from_wavelength( 1, 6570, 6562.8 );

Output:

    328.90012

B<Method:> It calls the Rust function C<velocity_from_wavelength> through the C library.

=head2 line_width_km_s

B<In plain words:> Changes a line width into km/s.

B<Call:> C<my $result = line_width_km_s( $width, $wavelength );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<width>. Type: Number. Unit: any length unit. line width. Limits: Finite and not negative.

Input C<wavelength>. Type: Number. Unit: same unit as width. line centre. Limits: Finite and positive.

B<Result:> Type: Perl number. The width in km/s.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<width> or C<wavelength> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(line_width_km_s);
    printf "%.8g\n", line_width_km_s( 2, 6562.8 );

Output:

    91.361144

B<Method:> It calls the Rust function C<line_width_km_s> through the C library.

=head2 line_width_intrinsic

B<In plain words:> Removes the width of the instrument from an observed line width.

B<Call:> C<my $result = line_width_intrinsic( $observed_width, $instrumental_width );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<observed_width>. Type: Number. Unit: any unit. observed width. Limits: Not smaller than instrumental_width.

Input C<instrumental_width>. Type: Number. Unit: same unit. instrument width. Limits: Finite and not negative.

B<Result:> Type: Perl number. The intrinsic width in the unit of the inputs.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<observed_width> or C<instrumental_width> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(line_width_intrinsic);
    printf "%.8g\n", line_width_intrinsic( 5, 3 );

Output:

    4

B<Method:> It calls the Rust function C<line_width_intrinsic> through the C library.

=head2 k_correction_power_law

B<In plain words:> Gives the K-correction of a power-law spectrum.

B<Call:> C<my $result = k_correction_power_law( $redshift, $spectral_index );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<redshift>. Type: Number. Unit: none. redshift. Limits: Finite and greater than -1.

Input C<spectral_index>. Type: Number. Unit: none. spectral index. Limits: Finite.

B<Result:> Type: Perl number. The K-correction in magnitudes.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<redshift> or C<spectral_index> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(k_correction_power_law);
    printf "%.8g\n", k_correction_power_law( 0.5, -0.7 );

Output:

    -0.13206844

B<Method:> It calls the Rust function C<k_correction_power_law> through the C library.

=head2 log10_nu_l_nu

B<In plain words:> Gives log10 of nu L_nu in erg/s from a flux density.

B<Call:> C<my $result = log10_nu_l_nu( $flux_density_jy, $wavelength, $luminosity_distance_pc );>

This function has no C<_f32> twin. It computes in double precision.

B<Inputs:>

Input C<flux_density_jy>. Type: Number. Unit: Jy. flux density. Limits: Finite and positive.

Input C<wavelength>. Type: Number. Unit: angstrom. wavelength. Limits: Finite and positive.

Input C<luminosity_distance_pc>. Type: Number. Unit: parsec. luminosity distance. Limits: Finite and positive.

B<Result:> Type: Perl number. The log10 of nu L_nu in erg/s.

B<Errors:> The call throws an error object (see Errors). These errors can happen:

C<InvalidInput>: C<flux_density_jy> or C<wavelength> or C<luminosity_distance_pc> is outside its limits, or a whole-number selector is unknown. To correct it: Give the input that C<field> names a value inside its limits.

C<NoValue>: the result is not finite. To correct it: Use inputs that give a finite result.

B<Example:> The inputs are examples. They are not calibration data.

    use Math::RiceMath::AstroObs qw(log10_nu_l_nu);
    printf "%.8g\n", log10_nu_l_nu( 1e-3, 5500, 1e8 );

Output:

    42.814369

B<Method:> It calls the Rust function C<log10_nu_l_nu> through the C library.

=head1 ERRORS

A call that fails throws an error object. Catch it with C<eval>. Save C<$@> at
once, then check C<ref> and C<isa> before you use the accessors.

    my $success = eval { airmass_spherical( 0.5, 0 ); 1 };
    if ( !$success ) {
        my $error = $@;
        die $error if !ref $error;
        printf "error: %s field %s\n", $error->kind_name, $error->field;
    }

All error classes inherit from L<Math::RiceMath::AstroObs::Error>. The object
turns into a message when you print it. The classes are under
C<Math::RiceMath::AstroObs::Error::>:

=over 4

=item C<InvalidInput>

An input is not finite, or it breaks a rule of its limits.

=item C<NoValue>

The inputs are valid, but no finite result or no solution exists.

=item C<NullPointer>

A required C pointer is null.

=item C<Panic>

The native library caught an unwinding panic.

=item C<UnknownError>

Another native failure.

=item C<LibraryNotFound>

The chosen shared-library file does not exist. It has no native-call fields.
Its message names the chosen path, the platform file names and the prebuilt
archive URL.

=back

An error object has these methods. Each one has the name of its field:

=over 4

=item C<status>

The numeric status code of the C library.

=item C<kind>, C<kind_name>

The class of the error, as a number and as a name.

=item C<field>

The name of the input that is wrong.

=item C<reason>

The cause.

=item C<position>

The place of the input in the C argument list, from 0. It is undef when no
input is named.

=item C<set>

Bits that tell which of the next fields hold a value.

=item C<expected>, C<found>, C<index>, C<expected_value>, C<found_value>

Numeric details. Each one is undef unless its bit is in C<set>.

=back

A wrong number of arguments, or a value that is not an array reference for an
array input, throws a plain string. So not every exception is an error object.

=head1 NUMBER TYPES AND ACCURACY

A plain name computes in f64, double precision. A name that ends in C<_f32>
rounds each input to a C float, computes in single precision and widens the
result to a Perl number. Use a Perl with double-precision numbers (the usual
build) to keep all bits of an f64 result. Scalar functions return a Perl
number. C<langley_fit> returns a hash reference with C<slope> and C<intercept>.
C<langley_fit> takes two array references of equal length with at least two
points. C<magnitude_total> takes one array reference that is not empty.

The Perl binding calls the C library, and the C library calls the Rust core.
The Rust core computes every result. The binding does no maths of its own.
The tests of the core check each function against values that the tests did
not make by themselves: C<mpmath> values at 60 digits, a second check with
other formulas, and C<numpy> and C<scipy> values in float64. The validation
report is at
L<https://github.com/ricemath/ricemath-astro-obs/blob/main/docs/validation-report.json>.
Its measure is the error divided by machine epsilon times a scale set by the
condition of the case. A value of 1 means about one rounding step.

=head2 dawes_limit

Returns the Dawes double-star resolution limit in radians for an aperture diameter in millimetres. The rule is 116 arcseconds divided by the diameter.

=head2 dawes_limit_f32

Single-precision twin of L</dawes_limit>.

=head2 seeing_fwhm_fried

Returns long-exposure seeing FWHM in radians as 0.98 times wavelength divided by the Fried parameter. Lengths use one common unit.

=head2 seeing_fwhm_fried_f32

Single-precision twin of L</seeing_fwhm_fried>.

=head2 seeing_fwhm_power

Scales a reference seeing FWHM in radians by the wavelength ratio to power -1/5. Wavelengths use one common unit.

=head2 seeing_fwhm_power_f32

Single-precision twin of L</seeing_fwhm_power>.

=head1 SEE ALSO

L<Math::RiceMath::AstroObs::Error>, L<Math::RiceMath::AstroObs::FFI>,
L<Math::RiceMath>,
L<https://github.com/ricemath/ricemath-astro-obs/blob/HEAD/docs/perl.md>,
L<https://ricemath.com/>.

=head1 SUPPORT

Report bugs at L<https://github.com/ricemath/ricemath-astro-obs/issues>. The
documentation is at L<https://metacpan.org/pod/Math::RiceMath::AstroObs>.

=head1 AUTHOR

Kevin J. Rice E<lt>info@ricemath.comE<gt>

=head1 COPYRIGHT AND LICENSE

Copyright (c) Kevin J. Rice. All rights reserved.

This library is licensed under MIT OR Apache-2.0.
See L<https://justanyone.com>.

=cut
