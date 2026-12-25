package main;
use strict;
use warnings;
use Test2::V0;
use Carp                     qw(croak);
use File::Temp               qw(tempdir);
use Math::RiceMath::AstroObs qw(dawes_limit dust_extinction_ratio stellar_colour_excess);
use Math::RiceMath::AstroObs::Settings;

my $class = 'Math::RiceMath::AstroObs::Settings';
my @good  = (
    "astroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n  dust_curve.r_v_sd: 0.80\n"
        . "  stellar_to_nebular: 0.44\n  velocity_convention: radio\n  ab_zero_point: 48.60\n",
    "astroobs:\r\n  dawes_coefficient: '1.2e2'\r\n",
    q{},
    "astroobs:\n  air_index: edlen1953\n  seeing_fried_factor: 0.9\n",
);

for my $text (@good) {
    my $first = $class->new;
    $first->apply_yaml($text);
    $first->validate;
    my $again = $class->new;
    $again->apply_yaml( $first->yaml );
    is( $again->yaml,        $first->yaml,        'written text applied again is equal' );
    is( $again->fingerprint, $first->fingerprint, 'fingerprint' );
}
my @bad = (
    [ "astroobs:\n  no_such_key: 1\n",                       2, 'no_such_key' ],
    [ "astroobs:\n  ab_zero_point: abc\n",                   2, 'ab_zero_point' ],
    [ "astroobs:\n  ab_zero_point: 70\n",                    2, 'ab_zero_point' ],
    [ "astroobs:\n  ab_zero_point: 1\n  ab_zero_point: 2\n", 3, 'ab_zero_point' ],
);
for my $case (@bad) {
    my ( $text, $line ) = @{$case};
    my $s      = $class->new;
    my $before = $s->yaml;
    my $error  = dies { $s->apply_yaml($text) };
    isa_ok( $error, ['Math::RiceMath::AstroObs::Error'] );
    is( $error->index, $line, "line $line" );
    like( $error->field, qr/\S/xms, 'key' );
    is( $s->yaml, $before, 'an error changes nothing' );
}

# Order of the sources: file, environment, program.
my $dir = tempdir( CLEANUP => 1 );
open my $out, '>', "$dir/ricemath.yml" or croak("io");
print {$out} "astroobs:\n  dawes_coefficient: 100\n  seeing_fried_factor: 0.9\n";
close $out or croak("io");
my $file = $class->from_file("$dir/ricemath.yml");
is( $file->get('dawes_coefficient'), 100, 'file' );
my $env = $class->from_file("$dir/ricemath.yml");
$env->apply_environ( { RICEMATH_ASTROOBS_DAWES_COEFFICIENT => '110', OTHER => 'x' } );
is( $env->get('dawes_coefficient'),              110,           'environment over file' );
is( $env->get('seeing_fried_factor'),            0.9,           'file value kept' );
is( $env->describe->{dawes_coefficient}{source}, 'environment', 'source' );
$env->set( 'dawes_coefficient', 120 );
is( $env->get('dawes_coefficient'), 120, 'program over environment' );
{
    local $ENV{RICEMATH_CONFIG}                     = "$dir/ricemath.yml";
    local $ENV{RICEMATH_ASTROOBS_DAWES_COEFFICIENT} = '105';
    is( Math::RiceMath::AstroObs::Settings::settings_from_process()->get('dawes_coefficient'),
        105, 'process settings: file then environment' );
}
$env->set_named( 'velocity_convention', 'radio' );
is( $env->get('velocity_convention'), 'radio', 'named' );

# One function with a changed setting; a call without the option keeps the old bits.
my $default = $class->new;
is( dawes_limit( 100, { settings => $default } ), dawes_limit(100), 'default settings, same bits' );
is( dust_extinction_ratio( 1, 0.55, 3.1 ), dust_extinction_ratio( 1, 0.55, 3.1 ), 'plain call' );
my $changed = $class->new;
$changed->set( 'dawes_coefficient', 120 );
my $got = dawes_limit( 100, { settings => $changed } );
is( $got, dawes_limit(100) * 120 / $default->get('dawes_coefficient'), 'changed setting' );
my $bad = dies { dawes_limit( -1, { settings => $changed } ) };
isa_ok( $bad, ['Math::RiceMath::AstroObs::Error'] );
done_testing;
1;
