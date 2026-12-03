package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::AstroObs qw(airmass_plane_parallel airmass_spherical airmass_exponential observed_magnitude ab_magnitude zenith_distance);
is(airmass_plane_parallel(0), 1, "zenith airmass");
for my $case (
    [airmass_spherical => [0.5, 0], "radius_ratio", 513],
    [airmass_exponential => [0.5, 0], "radius_ratio", 513],
    [observed_magnitude => [10, -1, 2], "coefficient", 513],
    [ab_magnitude => [0], "flux_density", 257],
    [zenith_distance => [0, 2, 0], "declination", 513],
) {
    my ($name, $args, $field, $status) = @{$case};
    my $error = dies { Math::RiceMath::AstroObs->can($name)->(@{$args}) };
    isa_ok($error, ["Math::RiceMath::AstroObs::Error::InvalidInput"]);
    is($error->field, $field, "$name field");
    is($error->status, $status, "$name status");
    is($error->kind, 1, "$name kind");
    is($error->kind_name, "invalid_input", "$name kind name");
    is($error->position, ($status >> 8) - 1, "$name position");
    ok(length($error->reason), "$name reason");
    is($error->expected, undef, "$name unset number");
}
done_testing;
1;
