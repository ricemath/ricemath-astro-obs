package main;

use strict;
use warnings;
use Test2::V0;
use Archive::Tar ();
use Carp         qw(croak);
use Cwd          qw(getcwd);
use File::Copy   qw(copy);
use File::Path   qw(make_path);
use File::Spec   ();
use File::Temp   qw(tempdir);
use FindBin      ();

plan skip_all => 'repository checkout required'
    if !-e "$FindBin::Bin/../../.git";

my ($make) = grep { -f $_ && -x _ }
    map { File::Spec->catfile( $_, 'make' ) } File::Spec->path;
plan skip_all => 'make is not installed; cannot check the distribution' if !defined $make;
$make = File::Spec->rel2abs($make);

my $dist = File::Spec->rel2abs( File::Spec->catdir( $FindBin::Bin, '..' ) );
open my $manifest, '<', File::Spec->catfile( $dist, 'MANIFEST' ) or croak "MANIFEST: $!";
my @files = <$manifest>;
close $manifest or croak "MANIFEST: $!";
chomp @files;
my %listed = map { $_ => 1 } @files;
for my $required (qw(examples/example.pl t/20-docs.t t/21-dist.t)) {
    ok( $listed{$required}, "$required is shipped" );
}

# All MakeMaker products, including the archive and staging tree, stay outside the checkout.
my $temporary = tempdir( CLEANUP => 1, TMPDIR => 1 );
for my $file (@files) {
    my @parts = split m{/}xms, $file;
    pop @parts;
    make_path( File::Spec->catdir( $temporary, @parts ) ) if @parts;
    copy( File::Spec->catfile( $dist, $file ), File::Spec->catfile( $temporary, $file ) )
        or croak "Cannot copy $file: $!";
}
my $original = getcwd();
chdir $temporary or croak "Cannot enter temporary distribution: $!";

sub run_command {
    my (@command) = @_;
    open my $child, '-|', @command or croak "Cannot run @command: $!";
    my @output  = <$child>;
    my $success = close $child;
    ok( $success, "@command succeeds" ) or diag @output;
    return;
}

run_command( $^X,   'Makefile.PL' );
run_command( $make, 'distcheck' );
run_command( $make, 'dist' );
require Math::RiceMath::AstroObs;
my $prefix  = 'Math-RiceMath-AstroObs-' . $Math::RiceMath::AstroObs::VERSION;
my $archive = "$prefix.tar.gz";
ok( -s $archive, 'make dist creates a nonempty tarball' );
my $tar = Archive::Tar->new;
ok( $tar->read( $archive, 1 ), 'distribution tarball is readable' );
my @members  = sort $tar->list_files;
my @expected = sort map {"$prefix/$_"} @files;

# MakeMaker also adds generated metadata and directory entries.
my %members = map { $_ => 1 } @members;
for my $file (@expected) {
    ok( $members{$file}, "$file is in the tarball" );
}
chdir $original or croak "Cannot restore working directory: $!";

done_testing;

1;
