package main;
use strict;
use warnings;
use Test2::V0;
use Carp                     qw(croak);
use FindBin                  ();
use Math::RiceMath::AstroObs qw(
    airmass_young_irvine airmass_hardie airmass_rozenberg
    airmass_kasten_young airmass_young airmass_pickering
    airmass_young_irvine_f32 airmass_hardie_f32 airmass_rozenberg_f32
    airmass_kasten_young_f32 airmass_young_f32 airmass_pickering_f32
);

my $table = "$FindBin::Bin/../../tests/data/airmass_formulas.tsv";
plan skip_all => 'repository checkout required' if !-e $table;

my %f64 = (
    airmass_young_irvine => \&airmass_young_irvine,
    airmass_hardie       => \&airmass_hardie,
    airmass_rozenberg    => \&airmass_rozenberg,
    airmass_kasten_young => \&airmass_kasten_young,
    airmass_young        => \&airmass_young,
    airmass_pickering    => \&airmass_pickering,
);
my %f32 = (
    airmass_young_irvine => \&airmass_young_irvine_f32,
    airmass_hardie       => \&airmass_hardie_f32,
    airmass_rozenberg    => \&airmass_rozenberg_f32,
    airmass_kasten_young => \&airmass_kasten_young_f32,
    airmass_young        => \&airmass_young_f32,
    airmass_pickering    => \&airmass_pickering_f32,
);
my $pi = 4 * atan2( 1, 1 );
open my $in, '<', $table or croak "cannot open table: $!";
my @lines = <$in>;
close $in or croak "cannot close table: $!";
chomp @lines;
my $rows = 0;

for my $line (@lines) {
    next if $line =~ /^\#/xms;
    my ( $name, $deg, $want ) = split /\t/xms, $line;
    my $z   = $deg * $pi / 180;
    my $tol = 1e-12 * ( abs($want) > 1 ? abs($want) : 1 );
    ok( abs( $f64{$name}->($z) - $want ) <= $tol, "$name $deg" );
    ok( abs( $f32{$name}->($z) - $want ) <= 1e-4 * ( abs($want) > 1 ? abs($want) : 1 ),
        "$name f32 $deg" );
    $rows++;
}
is( $rows, 111, 'all reference rows' );
my $error = dies { airmass_hardie( 'nan' + 0 ) };
isa_ok( $error, ['Math::RiceMath::AstroObs::Error::InvalidInput'] );
done_testing;
1;
