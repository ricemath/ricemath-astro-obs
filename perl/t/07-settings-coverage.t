package main;
use strict;
use warnings;
use Test2::V0;
use Carp                     qw(croak);
use FindBin                  ();
use Math::RiceMath::AstroObs ();
use Math::RiceMath::AstroObs::Settings;

my $class    = 'Math::RiceMath::AstroObs::Settings';
my $settings = $class->new;
my $api      = Math::RiceMath::AstroObs::FFI::instance();

# Given the settings class, when ABI queries run, then they match the C library.
for my $query (qw(align key_count)) {
    my $want = $api->function( "rm_astroobs_settings_$query", [], 'size_t' )->call;
    is( $class->$query(),    $want, "$query class method matches C" );
    is( $settings->$query(), $want, "$query instance method matches C" );
    cmp_ok( $want, '>', 0, "$query is positive" );
}

sub bits {
    my ($value) = @_;
    return unpack 'H*', pack 'd>', $value;
}

sub read_rows {
    my ($name) = @_;
    open my $in, '<', "$FindBin::Bin/../../tests/data/$name" or croak "Cannot read $name";
    my @rows = <$in>;
    close $in or croak "Cannot close $name";
    chomp @rows;
    return @rows;
}

# Given measured inputs, when settings add uncertainty, then value and gradient stay correct.
sub measured_case {
    my ( $name, $s, $plain, $value ) = @_;
    my $call   = Math::RiceMath::AstroObs->can($name);
    my $sd     = abs($value) / 10;
    my $got    = $call->( @{$plain}, { value => $value, std_dev => $sd }, { settings => $s } );
    my $scalar = $call->( @{$plain}, $value, { settings => $s } );
    is( bits( $got->{value} ), bits($scalar), "$name measured value keeps scalar bits" );
    my $gradient
        = $name eq 'stellar_colour_excess'
        ? $s->get('stellar_to_nebular')
        : Math::RiceMath::AstroObs::dust_extinction_coefficient( @{$plain}, { settings => $s } );
    is( bits( $got->{gradient}[0] ), bits($gradient), "$name gradient" );
    is( $got->{warnings},            [],              "$name has no warning" );
    is( $got->{unavailable},         {},              "$name outputs available" );
    my $exact = $s->copy;
    $exact->set( 'dust_curve.r_v_sd',     0 );
    $exact->set( 'stellar_to_nebular_sd', 0 );
    my $without = $call->( @{$plain}, { value => $value, std_dev => $sd }, { settings => $exact } );
    my $expected = abs( $gradient * $sd );
    ok( abs( $without->{std_dev} - $expected ) <= 16 * 2**-52 * ( 1 + $expected ),
        "$name exact settings leave only input uncertainty" );
    cmp_ok( $got->{std_dev}, '>=', $without->{std_dev}, "$name settings add in quadrature" );

    if ($value
        && (   $name eq 'stellar_colour_excess'
            || $s->get('dust_curve') eq 'calzetti00' )
        )
    {
        cmp_ok( $got->{std_dev}, '>', $without->{std_dev},
            "$name nonzero settings uncertainty affects the result" );
    }
    return;
}

# Replay data is optional in a shipped CPAN distribution, which has no repository data folder.
sub replay_data {
    my %seen;
    my %simple = map { $_ => 1 } qw(ab_magnitude flux_density_from_ab st_magnitude
        flux_density_from_st dawes_limit seeing_fwhm_fried seeing_fwhm_power rayleigh_optical_depth);

    # Given stored native bits, when scalar settings calls replay, then they keep those bits.
    for my $line ( read_rows('plain_api.txt') ) {
        my ( $tag, $lane, $name, @hex ) = split /\s+/xms, $line;
        next if $tag ne 'val' || $lane ne 'f64' || !$simple{$name};
        my $want = pop @hex;
        pop @hex;    # equals sign
        my @args = map { unpack 'd>', pack 'H*', $_ } @hex;
        my $got  = Math::RiceMath::AstroObs->can($name)->( @args, { settings => $settings } );
        is( bits($got), $want, "$name settings replay bits" );
        $seen{$name}++;
    }
    my %selectors = (
        ciddor       => 'ciddor1996',
        peck         => 'peck_reeder1972',
        edlen        => 'edlen1953',
        iugg         => 'iugg1999',
        radio        => 'radio',
        optical      => 'optical',
        relativistic => 'relativistic'
    );

    # Given spectrum reference rows, when each named selector is set, then the wrapper replays it.
    for my $line ( read_rows('spectrum.tsv') ) {
        next if $line =~ /\A(?:\#|function\t)/xms;
        my ( $name, $selector, $a, $b, undef, $want ) = split /\t/xms, $line;
        next if $selector eq q{-};
        my $s = $class->new;
        my $key
            = $selector =~ /\A(?:radio|optical|relativistic)\z/xms
            ? 'velocity_convention'
            : 'air_index';
        $s->set_named( $key, $selectors{$selector} );
        my @args = $name eq 'velocity_from_wavelength' ? ( $a, $b ) : ($a);
        my $got  = Math::RiceMath::AstroObs->can($name)->( @args, { settings => $s } );
        ok( abs( $got - $want ) <= 128 * 2**-52 * ( 1 + abs($want) ), "$name spectrum replay" );
        $seen{$name}++;

        if ( $name eq 'velocity_from_redshift' ) {
            my $back = Math::RiceMath::AstroObs::redshift_from_velocity( $got, { settings => $s } );
            my %convention = ( radio => 0, optical => 1, relativistic => 2 );
            my $plain
                = Math::RiceMath::AstroObs::redshift_from_velocity( $convention{$selector}, $got );
            is( bits($back), bits($plain), 'inverse velocity settings replay bits' );
            $seen{redshift_from_velocity}++;
            measured_case( 'stellar_colour_excess', $settings, [], $a );
            $seen{stellar_colour_excess}++;
        }
        next if $name ne 'air_refractivity' || $selector ne 'ciddor' || $a > 10_000;
        my $wavelength = $a / 10_000;
        for my $curve ( 0 .. 3 ) {
            next if $curve == 3 && $wavelength > 1 / 3.3;
            my $s_dust = $class->new;
            my @curves = qw(ccm89 ccm89_odonnell94 calzetti00 smc_bar_g03);
            $s_dust->set_named( 'dust_curve', $curves[$curve] );
            my $r_v = $s_dust->get('dust_curve.r_v');
            for my $dust (
                qw(dust_extinction_ratio dust_extinction_coefficient dust_extinction_magnitude))
            {
                my @extra = $dust eq 'dust_extinction_magnitude' ? ($wavelength) : ();
                my $fn    = Math::RiceMath::AstroObs->can($dust);
                is( bits( $fn->( $wavelength, @extra, { settings => $s_dust } ) ),
                    bits( $fn->( $curve, $wavelength, $r_v, @extra ) ),
                    "$dust selector replay bits"
                );
                $seen{$dust}++;
            }
            measured_case( 'dust_extinction_magnitude', $s_dust, [$wavelength], $wavelength );
        }
    }
    for my $name (
        keys %simple, qw(air_refractivity air_wavelength_from_vacuum
        vacuum_wavelength_from_air velocity_from_redshift redshift_from_velocity velocity_from_wavelength
        dust_extinction_ratio dust_extinction_coefficient dust_extinction_magnitude stellar_colour_excess)
        )
    {
        cmp_ok( $seen{$name} // 0, '>=', 2, "$name has multiple replay cases" );
    }
    return;
}

SKIP: {
    skip 'repository replay data is absent', 1
        if !-f "$FindBin::Bin/../../tests/data/plain_api.txt";
    replay_data();
}

# Given invalid measured calls, when dispatched, then structured errors or arity errors survive.
for my $name (qw(dust_extinction_magnitude stellar_colour_excess)) {
    my @plain = $name eq 'dust_extinction_magnitude' ? (1) : ();
    my $fn    = Math::RiceMath::AstroObs->can($name);
    for my $bad ( -1, 'NaN', 9**9**9, undef ) {
        my $error = dies {
            $fn->( @plain, { value => 1, std_dev => $bad }, { settings => $settings } )
        };
        isa_ok( $error, ['Math::RiceMath::AstroObs::Error::InvalidInput'] );
        is( $error->field, 'std_dev', "$name invalid deviation field" );
    }
    like( dies { $fn->( { settings => $settings } ) }, qr/numbers/xms, "$name checks arity" );
}
my $error = dies {
    Math::RiceMath::AstroObs::dust_extinction_magnitude(
        -1,
        { value    => 1, std_dev => 0 },
        { settings => $settings }
    );
};
isa_ok( $error, ['Math::RiceMath::AstroObs::Error::InvalidInput'] );
is( $error->field, 'wavelength_um', 'native wavelength error survives propagation' );
like(
    dies {
        Math::RiceMath::AstroObs::ab_magnitude( { value => 1, std_dev => 0 },
            { settings => $settings } )
    },
    qr/no\ measured\ settings\ form/xms,
    'unsupported measured form is explicit'
);
done_testing;
1;
