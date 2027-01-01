package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::AstroObs ();
use Math::RiceMath::AstroObs::Settings;

# Given the settings class, when ABI queries run, then they describe its native block.
my $class = 'Math::RiceMath::AstroObs::Settings';
ok( $class->can('align'), 'settings alignment query exists' );
ok( $class->can('key_count'), 'settings key count query exists' );

# Given a measured colour excess, when a settings call runs, then it returns propagation data.
my $settings = $class->new;
my $got = Math::RiceMath::AstroObs::stellar_colour_excess(
    { value => 1, std_dev => 0 }, { settings => $settings }
);
ok( ref $got eq 'HASH', 'settings call accepts measured colour excess' );
done_testing;
1;
