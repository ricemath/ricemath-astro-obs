package main;
use strict;
use warnings;
use Test2::V0;
use Carp                     qw(croak);
use FindBin                  ();
use Math::RiceMath::AstroObs ();

plan skip_all => 'repository checkout required' if !-e "$FindBin::Bin/../../.git";

my $data  = "$FindBin::Bin/../../tests/data";
my $eps   = { q{} => 2**-52, '_f32' => 2**-23 };
my @ozone = qw(ozone_column_from_dobson ozone_optical_depth ozone_cross_section_interpolated
    ozone_optical_depth_from_table ozone_extinction_magnitude);

sub list_or_number {
    my ($text) = @_;
    return $text =~ /,/xms ? [ split /,/xms, $text ] : $text;
}

for my $suffix ( q{}, '_f32' ) {
    my $file = "$data/ozone" . ( $suffix ? '_f32' : q{} ) . '.tsv';
    open my $in, '<', $file or croak "Cannot read $file";
    my @lines = <$in>;
    chomp @lines;
    my @rows = grep { !/^\#|^function\t/xms } @lines;
    close $in or croak "Cannot close $file";
    my ( %valid, %invalid );
    for my $row (@rows) {
        my ( $function, @a ) = split /\t/xms, $row;
        next if !grep { $_ eq $function } @ozone;
        my ( $error, $want, $scale ) = @a[ 4, 5, 6 ];
        my $code = Math::RiceMath::AstroObs->can( $function . $suffix ) or croak $function;
        my @args = map { list_or_number($_) } grep { $_ ne q{-} } @a[ 0 .. 3 ];
        if ( $function =~ /cross_section_interpolated|from_table/xms ) {
            @args[ 0, 1 ] = map { ref $_ ? $_ : [ split /,/xms, $_ ] } @args[ 0, 1 ];
        }
        if ( $error ne q{-} ) {
            my ($field) = $error =~ /^InvalidInput:(\w+)/xms;
            my $got = dies { $code->(@args) };
            if ( defined $field ) {
                isa_ok( $got, ['Math::RiceMath::AstroObs::Error::InvalidInput'],
                    "$function$suffix" );
                is( $got->field, $field, "$function$suffix field $field" );
            }
            else {
                isa_ok( $got, ['Math::RiceMath::AstroObs::Error::NoValue'], "$function$suffix" );
            }
            $invalid{$function}++;
            next;
        }
        my $got   = $code->(@args);
        my $bound = 16 * $eps->{$suffix} * $scale;
        ok( abs( $got - $want ) <= $bound, "$function$suffix value within the Rust tolerance" )
            or diag("got $got want $want");
        $valid{$function}++;
    }
    for my $function (@ozone) {
        cmp_ok( $valid{$function},   '>=', 2, "$function$suffix has valid rows" );
        cmp_ok( $invalid{$function}, '>=', 1, "$function$suffix has an invalid row" );
    }
}

done_testing;
1;
