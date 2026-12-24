package Math::RiceMath::AstroObs::Measured;
use strict;
use warnings;
use Carp         qw(carp);
use Scalar::Util qw(blessed looks_like_number);
use Math::RiceMath::AstroObs::Error;

# This file has no native code. It checks measured arguments, calls a native
# routine through a code reference, and builds the result hash. It loads on a
# bare CPAN tester.

sub _invalid {
    my ( $field, $reason ) = @_;
    Math::RiceMath::AstroObs::Error::InvalidInput->throw(
        status    => 1,
        kind      => 1,
        kind_name => 'invalid_input',
        field     => $field,
        reason    => $reason,
        message   => "invalid_input: $field: $reason",
    );
    return;
}

sub _is_bad_deviation {
    my ($sd) = @_;
    return 1 if !looks_like_number($sd);
    return 1 if $sd != $sd;                   # NaN
    return 1 if $sd < 0 || $sd == 9**9**9;    # negative or infinite
    return 0;
}

# Split mixed arguments (original order) into values and deviations.
sub split_arguments {
    my ( $names, @args ) = @_;
    my ( @values, @deviations );
    for my $i ( 0 .. $#args ) {
        my $name = $names->[$i] // "argument $i";
        my $arg  = $args[$i];
        if ( ref $arg ) {
            if ( blessed $arg ) {
                _invalid( $name,
                          'RiceMath Uncertain objects lose correlations when converted; '
                        . 'pass { value => ..., std_dev => ... } instead' );
            }
            _invalid( $name, 'expected a number or { value => ..., std_dev => ... }' )
                if ref $arg ne 'HASH';
            my @extra = grep { $_ ne 'value' && $_ ne 'std_dev' } keys %{$arg};
            _invalid( $name, "unknown key $extra[0]; use value and std_dev" ) if @extra;
            _invalid( $name, 'value is missing or not a number' )
                if !defined $arg->{value} || !looks_like_number( $arg->{value} );
            _invalid( 'std_dev', "std_dev is negative, infinite or NaN ($name)" )
                if !defined $arg->{std_dev} || _is_bad_deviation( $arg->{std_dev} );
            push @values,     0 + $arg->{value};
            push @deviations, 0 + $arg->{std_dev};
        }
        else {
            _invalid( $name, 'expected a number or { value => ..., std_dev => ... }' )
                if !defined $arg || !looks_like_number($arg);
            push @values,     0 + $arg;
            push @deviations, 0;
        }
    }
    return ( \@values, \@deviations );
}

# Decode a native note: 0, or kind + 256 * (position + 1).
sub decode_note {
    my ( $note, $names ) = @_;
    return if !$note;
    my $kind     = $note & 255;
    my $position = ( $note >> 8 ) - 1;
    my $input    = $position >= 0 && $position < @{$names} ? $names->[$position] : 'unknown';
    return ( $kind == 1 ? 'near_limit' : $kind == 2 ? 'unavailable' : 'unknown', $input );
}

# $native->(\@values, \@deviations) returns { value, std_dev, note, gradient }.
sub evaluate {
    my ( $public, $names, $native, @args ) = @_;
    my ( $values, $deviations ) = split_arguments( $names, @args );
    my $raw = $native->( $values, $deviations );
    my ( $kind, $input ) = decode_note( $raw->{note} // 0, $names );
    my %result = (
        value       => $raw->{value},
        std_dev     => $raw->{std_dev},
        gradient    => $raw->{gradient},
        warnings    => [],
        unavailable => {},
    );
    if ( defined $kind && $kind eq 'unavailable' ) {
        my $reason = "a jump at a seam near input $input; no reliable result";
        @result{qw(std_dev gradient)} = ( undef, undef );
        $result{unavailable} = { std_dev => $reason, gradient => $reason };
    }
    elsif ( defined $kind ) {
        push @{ $result{warnings} }, { kind => $kind, input => $input };
        carp "$public: $kind: input $input";
    }
    return \%result;
}
1;
__END__

=head1 NAME

Math::RiceMath::AstroObs::Measured - measured arguments (internal)

Checks hash references of the form C<< { value => ..., std_dev => ... } >>
mixed with plain numbers, calls the native routine through a code reference,
and returns a hash reference with C<value>, C<std_dev>, C<gradient>,
C<warnings> and C<unavailable>. This module has no public interface.

=cut
