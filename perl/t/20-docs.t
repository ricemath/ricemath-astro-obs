package main;

use strict;
use warnings;
use Test2::V0;
use Carp                     qw(croak);
use File::Spec               ();
use FindBin                  ();
use Math::RiceMath::AstroObs ();

my $root   = File::Spec->rel2abs( File::Spec->catdir( $FindBin::Bin, '..', '..' ) );
my $script = File::Spec->catfile( $root, 'perl', 'examples', 'example.pl' );
my $guide  = File::Spec->catfile( $root, 'docs', 'perl.md' );

sub read_text {
    my ($path) = @_;
    open my $file, '<', $path or bail_out("Cannot read $path: $!");
    local $/ = undef;
    my $text = <$file>;
    close $file or croak "Cannot close $path: $!";
    return $text;
}

my $document = read_text($guide);
my @examples = $document =~ m{^```perl\n(.*?)^```$}gxms;
is( scalar @examples, 1,                  'one complete Perl example in the guide' );
is( $examples[0],     read_text($script), 'documented Perl block equals example.pl' );

my $marker  = '<!-- expected output of perl/examples/example.pl -->';
my @outputs = $document =~ m{^\Q$marker\E\n```text\n(.*?)^```$}gxms;
is( scalar @outputs, 1, 'one marked expected-output block' );
ok( length( $outputs[0] // q{} ), 'expected output is not empty' );

open my $child, '-|', $^X, '-I' . File::Spec->catdir( $root, 'perl', 'lib' ), $script
    or croak "Cannot run example: $!";
my @actual  = <$child>;
my $success = close $child;
ok( $success, 'example exits successfully' );
my @expected = split /\n/xms, $outputs[0] // q{};
is( scalar @actual, scalar @expected, 'example output line count' );
for my $index ( 0 .. $#actual ) {
    chomp $actual[$index];
    is( $actual[$index], $expected[$index], 'example output line ' . ( $index + 1 ) );
}

for my $name (@Math::RiceMath::AstroObs::EXPORT_OK) {
    like( $document, qr/`\Q$name\E`/xms, "$name is documented" );
}

done_testing;

1;
