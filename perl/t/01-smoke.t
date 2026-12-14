package main;
use strict;
use warnings;
use Test2::V0;
use File::Spec               ();
use File::Temp               qw(tempdir);
use Carp                     qw(croak);
use version                  ();
use Math::RiceMath::AstroObs qw(airmass_plane_parallel distance_modulus flux_ratio_from_magnitude);

ok( version::is_strict($Math::RiceMath::AstroObs::VERSION), 'strict CPAN version' );
is( $Math::RiceMath::AstroObs::VERSION, 'v0.1.1', 'release version' );
for my $case (
    [ linux   => ['libricemath_astro_obs_capi.so'] ],
    [ darwin  => ['libricemath_astro_obs_capi.dylib'] ],
    [ MSWin32 => [qw(ricemath_astro_obs_capi.dll libricemath_astro_obs_capi.dll)] ],
    )
{
    my ( $platform, $names ) = @{$case};
    is( [ Math::RiceMath::AstroObs::_library_names($platform) ], $names, "$platform filenames" );
}
{
    local $ENV{RICEMATH_ASTRO_OBS_LIB} = '/nonexistent/astroobs-library';
    my $error = dies { Math::RiceMath::AstroObs::_library_path() };
    isa_ok( $error, ['Math::RiceMath::AstroObs::Error::LibraryNotFound'] );
    like( "$error", qr/RICEMATH_ASTRO_OBS_LIB/xms, 'missing override is named' );
    like(
        "$error",
        qr{https://github.com/ricemath/ricemath-astro-obs/releases}xms,
        'error gives prebuilt archive URL'
    );
}
my $directory  = tempdir( CLEANUP => 1, TMPDIR => 1 );
my ($filename) = Math::RiceMath::AstroObs::_library_names($^O);
my $file       = File::Spec->catfile( $directory, $filename );
open my $handle, '>', $file or croak "Cannot create library probe: $!";
close $handle or croak "Cannot close library probe: $!";
{
    local $ENV{RICEMATH_ASTRO_OBS_LIB} = $file;
    is( Math::RiceMath::AstroObs::_library_path(), $file, 'existing override wins' );
}

my $path;
my $error = dies { $path = Math::RiceMath::AstroObs::_library_path() };
SKIP: {
    if ($error) {
        die $error if ref $error ne 'Math::RiceMath::AstroObs::Error::LibraryNotFound';
        die $error if $ENV{RICEMATH_ASTRO_OBS_LIB};
        diag "$error";
        skip 'native library is not installed', 3;
    }
    is( airmass_plane_parallel(0),    1, 'zenith airmass' );
    is( distance_modulus(10),         0, 'ten parsec distance modulus' );
    is( flux_ratio_from_magnitude(0), 1, 'equal magnitude flux ratio' );
}
done_testing;
1;
