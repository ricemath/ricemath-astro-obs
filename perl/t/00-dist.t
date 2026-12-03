use strict;
use warnings;

use Test2::V0;
use File::Find ();
use File::Spec ();
use FindBin ();

my $dist = File::Spec->catdir( $FindBin::Bin, File::Spec->updir );

my %on_disk;
File::Find::find(
    {   no_chdir => 1,
        wanted   => sub {
            return if -d $File::Find::name;
            my $rel = File::Spec->abs2rel( $File::Find::name, $dist );
            $rel =~ s{\\}{/}gxms;
            $on_disk{$rel} = 1;
        },
    },
    $dist,
);

my %listed;
open my $mf, '<', File::Spec->catfile( $dist, 'MANIFEST' ) or die "MANIFEST: $!";
while ( my $line = <$mf> ) {
    chomp $line;
    next if $line eq q{};
    $listed{$line} = 1;
}
close $mf or die "MANIFEST: $!";

# Build output of a local make run is not part of the dist.
my @missing = grep { !$listed{$_} } grep { !m{\A(?:blib|pm_to_blib|Makefile(?:\.old)?|MYMETA|\.git)}xms } sort keys %on_disk;
is( \@missing, [], 'every file of perl/ is in MANIFEST' );

my @dangling = grep { !$on_disk{$_} } sort keys %listed;
is( \@dangling, [], 'every MANIFEST line exists' );

my $cargo = File::Spec->catfile( $dist, File::Spec->updir, 'Cargo.toml' );
open my $cf, '<', $cargo or die "Cargo.toml: $!";
my $version;
while ( my $line = <$cf> ) {
    if ( $line =~ m{\A version \s* = \s* "([^"]+)"}xms ) { $version = $1; last }
}
close $cf or die "Cargo.toml: $!";

use lib File::Spec->catdir( $FindBin::Bin, File::Spec->updir, 'lib' );
require_ok('Math::RiceMath::AstroObs');
is( $Math::RiceMath::AstroObs::VERSION, $version, 'VERSION equals Cargo.toml' );

done_testing;
