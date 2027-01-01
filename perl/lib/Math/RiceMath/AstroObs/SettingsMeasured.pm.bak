package Math::RiceMath::AstroObs::SettingsMeasured;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::AstroObs::FFI;
use Math::RiceMath::AstroObs::Measured;
use Math::RiceMath::AstroObs::Settings;

# Settings contribute their own uncertainty. Only the colour excess is a measured input.
sub evaluate {
    my ( $name, $settings, @args ) = @_;
    croak "$name has no measured settings form"
        if $name ne 'dust_extinction_magnitude' && $name ne 'stellar_colour_excess';
    my @plain = $name eq 'dust_extinction_magnitude' ? ( shift @args ) : ();
    croak 'wavelength_um must be a plain number' if grep { ref $_ } @plain;
    my @names = ( $name eq 'dust_extinction_magnitude' ? 'colour_excess' : 'nebular_colour_excess' );
    my $api = Math::RiceMath::AstroObs::FFI::instance();
    my $bound = $api->function(
        "rm_astroobs_${name}_with_propagate",
        [ 'opaque', ('double') x @plain, ('double*') x 3,
            'double*', 'double*', 'sint32*', 'double*', 'detail' ],
        'sint32'
    );
    my $native = sub {
        my ( $values, $deviations ) = @_;
        my ( $value, $std_dev, $note, $gradient ) = ( 0, 0, 0, 0 );
        my $detail = Math::RiceMath::AstroObs::FFI::Detail->new;
        my $status = $bound->call(
            Math::RiceMath::AstroObs::Settings::pointer_of( $settings->block ),
            @plain, $values, $deviations, undef,
            \$value, \$std_dev, \$note, \$gradient, $detail
        );
        Math::RiceMath::AstroObs::Error->from_detail($detail)->throw if $status;
        return { value => $value, std_dev => $std_dev, note => $note, gradient => [$gradient] };
    };
    return Math::RiceMath::AstroObs::Measured::evaluate( $name, \@names, $native, @args );
}
1;
__END__

=head1 NAME

Math::RiceMath::AstroObs::SettingsMeasured - internal measured settings calls

=head1 DESCRIPTION

Uses the C propagation forms for measured colour excess with a settings record.
The public dust and stellar colour-excess functions accept a measured hash and
C<< { settings => $settings } >>. The result has C<value>, C<std_dev>,
C<gradient>, C<warnings> and C<unavailable>, as in the other measured calls.
The settings record supplies the uncertainty of its constants. Wavelength is
exact, and the single colour-excess input has no correlation with other inputs.

=cut
