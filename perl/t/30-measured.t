package main;
use strict;
use warnings;
use Test2::V0;
use Math::RiceMath::AstroObs::Measured ();

# The native call is a stand-in: this test needs no native library.
my @names = qw(magnitude coefficient airmass);
my $seen;
my $native = sub {
    my ( $values, $deviations ) = @_;
    $seen = [ $values, $deviations ];
    return { value => 1.5, std_dev => 0.25, note => 0, gradient => [ 1, 2, 3 ] };
};
my $call = sub {
    return Math::RiceMath::AstroObs::Measured::evaluate( 'observed_magnitude', \@names, $native,
        @_ );
};

my $result = $call->( { value => 10, std_dev => 0.1 }, 0.2, { value => 1.5, std_dev => 0 } );
is( $seen,
    [ [ 10, 0.2, 1.5 ], [ 0.1, 0, 0 ] ],
    'mixed arguments keep their order, plain ones are exact'
);
is( [ @{$result}{qw(value std_dev gradient)} ],
    [ 1.5, 0.25, [ 1, 2, 3 ] ],
    'value, std_dev and gradient'
);
is( $result->{unavailable}, {}, 'nothing unavailable' );

for my $bad ( -1, 9**9**9, -9**9**9, 'NaN', 'x', undef ) {
    my $error = dies { $call->( { value => 10, std_dev => $bad }, 1, 1 ) };
    isa_ok( $error, ['Math::RiceMath::AstroObs::Error::InvalidInput'] );
    is( $error->field, 'std_dev', 'bad deviation names std_dev' );
    like( "$error", qr/std_dev/xms, 'message names std_dev' );
}

{
    my $object = bless { value => 1, std_dev => 0.1 }, 'Math::RiceMath::Uncertain';
    my $error  = dies { $call->( $object, 1, 1 ) };
    like( "$error", qr/lose\ correlations/xms, 'Uncertain object is rejected' );
}
like( dies { $call->( { value => 1 }, 1, 1 ) }, qr/std_dev/xms, 'missing std_dev' );
like(
    dies { $call->( { value => 1, std_dev => 0, extra => 1 }, 1, 1 ) },
    qr/unknown\ key/xms,
    'unknown key'
);
like( dies { $call->( [], 1, 1 ) }, qr/expected\ a\ number/xms, 'array reference' );

{
    my @warnings;
    local $SIG{__WARN__} = sub { push @warnings, @_ };
    my $near
        = Math::RiceMath::AstroObs::Measured::evaluate( 'observed_magnitude', \@names,
        sub { return { value => 2, std_dev => 0, note => 1 + 256 * 3, gradient => [ 0, 0, 0 ] } },
        1, 1, { value => 1, std_dev => 0 } );
    is( scalar @warnings, 1, 'one warning' );
    like( $warnings[0], qr/near_limit.*airmass/xms, 'warning names the input' );
    is( $near->{warnings},
        [ { kind => 'near_limit', input => 'airmass' } ],
        'warning in the result'
    );
    is( $near->{std_dev}, 0, 'zero deviation is safe' );
}

{
    my $jump = Math::RiceMath::AstroObs::Measured::evaluate(
        'observed_magnitude', \@names,
        sub { return { value => 2, std_dev => 7, note => 2 + 256 * 1, gradient => [ 1, 1, 1 ] } },
        { value => 1, std_dev => 1 },
        1, 1
    );
    is( $jump->{value},                          2,                'value stays' );
    is( [ $jump->{std_dev}, $jump->{gradient} ], [ undef, undef ], 'affected outputs are undef' );
    like( $jump->{unavailable}{std_dev}, qr/magnitude/xms, 'reason names the input' );
    ok( exists $jump->{unavailable}{gradient}, 'gradient reason' );
}
done_testing;
1;
