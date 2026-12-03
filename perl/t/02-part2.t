package main;
use strict;
use warnings;
use Test2::V0;
use Carp qw(croak);
use Math::RiceMath::AstroObs
    qw(airmass_plane_parallel airmass_spherical airmass_exponential observed_magnitude ab_magnitude zenith_distance);
{
    local $ENV{RICEMATH_ASTRO_OBS_LIB} = '/nonexistent/astroobs-library';
    my $missing = dies { airmass_plane_parallel(0) };
    isa_ok( $missing, ['Math::RiceMath::AstroObs::Error::LibraryNotFound'] );
    like(
        "$missing",
        qr/RICEMATH_ASTRO_OBS_LIB=.*repository\s+path\s+.*target.*release/xms,
        'missing library names both locations'
    );
}
is( airmass_plane_parallel(0), 1, "zenith airmass" );
for my $case (
    [ airmass_spherical   => [ 0.5, 0 ],  "radius_ratio",  513 ],
    [ airmass_exponential => [ 0.5, 0 ],  "radius_ratio",  513 ],
    [ transmission        => [ -1, 2 ],   "optical_depth", 257 ],
    [ ab_magnitude        => [0],         "flux_density",  257 ],
    [ zenith_distance     => [ 0, 2, 0 ], "declination",   513 ],
    )
{
    my ( $name, $args, $field, $status ) = @{$case};
    my $error = dies { Math::RiceMath::AstroObs->can($name)->( @{$args} ) };
    isa_ok( $error, ["Math::RiceMath::AstroObs::Error::InvalidInput"] );
    is( $error->field,     $field,               "$name field" );
    is( $error->status,    $status,              "$name status" );
    is( $error->kind,      1,                    "$name kind" );
    is( $error->kind_name, "invalid_input",      "$name kind name" );
    is( $error->position,  ( $status >> 8 ) - 1, "$name position" );
    ok( length( $error->reason ), "$name reason" );
    is( $error->expected, undef, "$name unset number" );
}

# Reference bits come from one native Rust core run, the gate fixture_results example.
# These are replay results, not independently computed oracle fixture values.
my @numbers = qw(0 1 2 10 11 12 13 14 38 39 40 41 23 24 25 26 27 28 7 8 9 42 43);
my %names;
for my $i ( 0 .. $#numbers ) {
    $names{ $numbers[$i] } = $Math::RiceMath::AstroObs::EXPORT_OK[ 2 * $i ];
}
open my $results, '<', $ENV{RICEMATH_ASTRO_OBS_RESULTS}
    or croak 'Run tools/gate.sh for Rust results';
my %seen;
while ( my $line = <$results> ) {
    chomp $line;
    my ( $tag, $lane, $number, $case, $args, $values, $status ) = split /\t/xms, $line;
    next if $tag ne 'R' || !exists $names{$number} || $status;
    my $name = $names{$number} . ( $lane eq 'f32' ? '_f32' : q{} );
    my @args = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $args;
    if ( $number == 38 ) {
        my $length = shift @args;
        @args = ( [ splice @args, 0, $length ], [@args] );
    }
    my $got    = Math::RiceMath::AstroObs->can($name)->(@args);
    my @got    = ref $got ? @{$got}{qw(slope intercept)} : ($got);
    my @want   = map { unpack 'd>', pack 'H*', $_ } split /,/xms, $values;
    my $format = $lane eq 'f32' ? 'f' : 'd';
    is( [ map { unpack 'H*', pack $format, $_ } @got ],
        [ map { unpack 'H*', pack $format, $_ } @want ],
        "$name $case Rust bits"
    );
    $seen{$name}{$args} = 1;
}
close $results or croak 'Cannot close Rust results';
for my $name (@Math::RiceMath::AstroObs::EXPORT_OK) {
    cmp_ok( scalar keys %{ $seen{$name} }, '>=', 2, "$name has two distinct valid inputs" );
}
open my $pod, '<', 'perl/lib/Math/RiceMath/AstroObs.pm' or croak 'Cannot read POD';
my $text = do { local $/; <$pod> };
close $pod or croak 'Cannot close POD';
for my $name (@Math::RiceMath::AstroObs::EXPORT_OK) {
    like( $text, qr/^=head2 [^\n]*\b\Q$name\E\b/mxs, "$name has POD" );
}
done_testing;
1;
