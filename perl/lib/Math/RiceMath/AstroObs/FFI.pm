package Math::RiceMath::AstroObs::FFI;
use strict;
use warnings;
use Carp qw(croak);
use Math::RiceMath::AstroObs::Error;
use Math::RiceMath::AstroObs::Measured;
my $ffi;
my $records_ready;

# FFI::Platypus loads on first use, so this file compiles where it is absent.
sub _define_records {
    return if $records_ready;
    require FFI::Platypus;
    FFI::Platypus->VERSION('2.00');
    require FFI::Platypus::Record;
    {
        ## no critic (Modules::ProhibitMultiplePackages) -- C layouts remain internal to the loader.
        package Math::RiceMath::AstroObs::FFI::Detail;
        FFI::Platypus::Record::record_layout_1(
            qw(sint32 code uint32 set uint64 expected uint64 found uint64 index
                double expected_value double found_value string(32) field string(128) reason)
        );
    }
    {
        ## no critic (Modules::ProhibitMultiplePackages) -- C layouts remain internal to the loader.
        package Math::RiceMath::AstroObs::FFI::Line64;
        FFI::Platypus::Record::record_layout_1(qw(double slope double intercept));
    }
    {
        ## no critic (Modules::ProhibitMultiplePackages) -- C layouts remain internal to the loader.
        package Math::RiceMath::AstroObs::FFI::Line32;
        FFI::Platypus::Record::record_layout_1(qw(float slope float intercept));
    }
    {
        ## no critic (Modules::ProhibitMultiplePackages) -- C layouts remain internal to the loader.
        package Math::RiceMath::AstroObs::FFI::Meas32;
        FFI::Platypus::Record::record_layout_1(qw(float value float std_dev));
    }
    {
        ## no critic (Modules::ProhibitMultiplePackages) -- C layouts remain internal to the loader.
        package Math::RiceMath::AstroObs::FFI::MeasOut32;
        FFI::Platypus::Record::record_layout_1(qw(float value float std_dev sint32 note));
    }
    $records_ready = 1;
    return;
}

sub instance {
    return $ffi if $ffi;
    require Math::RiceMath::AstroObs;
    my $path = Math::RiceMath::AstroObs::library_path();
    _define_records();
    my $candidate = FFI::Platypus->new( api => 2 );
    $candidate->lib($path);
    $candidate->type( 'record(Math::RiceMath::AstroObs::FFI::Detail)*' => 'detail' );
    $candidate->type( 'record(Math::RiceMath::AstroObs::FFI::Line64)*' => 'line64' );
    $candidate->type( 'record(Math::RiceMath::AstroObs::FFI::Line32)*' => 'line32' );
    $ffi = $candidate;
    return $ffi;
}

sub bind_function {
    my ( $cname, $arity, $kind ) = @_;
    my $plain_call = _bind_plain( $cname, $arity, $kind );
    return $plain_call if $kind->{fit} || $kind->{array} || $kind->{leading};
    my $measured;
    my $public = $kind->{public} // $cname;
    my $names  = $kind->{names}  // [];
    return sub {
        for my $argument (@_) {
            next if !ref $argument || @_ != $arity;
            $measured ||= _bind_measured( $cname, $arity, $kind );
            return Math::RiceMath::AstroObs::Measured::evaluate( $public, $names, $measured, @_ );
        }
        return $plain_call->(@_);
    };
}

# Native routine for measured arguments: value, deviation, note and gradient.
sub _bind_measured {
    my ( $cname, $arity, $kind ) = @_;
    my $api = instance();
    require FFI::Platypus::Buffer;
    my $propagate = $api->function( $cname . '_propagate',
        [ ('opaque') x 3, 'double*', 'double*', 'sint32*', 'opaque', 'detail' ], 'sint32' );
    my $run_double = sub {
        my ( $values, $deviations ) = @_;
        my $n  = scalar @{$values};
        my $vb = pack "d$n", @{$values};
        my $sb = pack "d$n", @{$deviations};
        my $gb = "\0" x ( 8 * $n );
        my ( $vp, $sp, $gp )
            = map { ( FFI::Platypus::Buffer::scalar_to_buffer($_) )[0] } ( $vb, $sb, $gb );
        my $detail = Math::RiceMath::AstroObs::FFI::Detail->new;
        my ( $value, $std_dev, $note ) = ( 0, 0, 0 );
        my $status = $propagate->call( $vp, $sp, undef, \$value, \$std_dev, \$note, $gp, $detail );
        Math::RiceMath::AstroObs::Error->from_detail($detail)->throw if $status;
        return {
            value    => $value,
            std_dev  => $std_dev,
            note     => $note,
            gradient => [ unpack "d$n", $gb ]
        };
    };
    return $run_double if !$kind->{single};
    my $single = $api->function(
        $cname . '_f32_u',
        [   ('record(Math::RiceMath::AstroObs::FFI::Meas32)') x $arity,
            'record(Math::RiceMath::AstroObs::FFI::MeasOut32)*',
            'detail'
        ],
        'sint32'
    );
    return sub {
        my ( $values, $deviations ) = @_;
        my @inputs = map {
            Math::RiceMath::AstroObs::FFI::Meas32->new(
                value   => $values->[$_],
                std_dev => $deviations->[$_]
            )
        } 0 .. $#{$values};
        my $out    = Math::RiceMath::AstroObs::FFI::MeasOut32->new;
        my $detail = Math::RiceMath::AstroObs::FFI::Detail->new;
        my $status = $single->call( @inputs, $out, $detail );
        Math::RiceMath::AstroObs::Error->from_detail($detail)->throw if $status;

        # The gradient comes from the double routine on inputs rounded to float.
        my @rounded = map { unpack 'f', pack 'f', $_ } @{$values};
        my $grad    = eval { $run_double->( \@rounded, $deviations )->{gradient} };
        return {
            value    => $out->value,
            std_dev  => $out->std_dev,
            note     => $out->note,
            gradient => $grad
        };
    };
}

sub _input_types {
    my ( $kind, $arity, $type ) = @_;
    my $leading = $kind->{leading} || 0;
    my @inputs
        = ( $kind->{fit} || $kind->{array} )
        ? ( ( $type . '[]', 'size_t' ) x $arity )
        : ( ($type) x $arity );

    # A selector (curve, air set or convention) is a leading whole number.
    if ( $kind->{ints} ) { splice @inputs, 0, $kind->{ints}, ('sint32') x $kind->{ints} }
    if ($leading) {
        @inputs
            = ( ( ( $type . '[]', 'size_t' ) x $leading ), ( ($type) x ( $arity - $leading ) ) );
    }
    return @inputs;
}

sub _bind_plain {
    my ( $cname, $arity, $kind ) = @_;
    my $single  = $kind->{single};
    my $fit     = $kind->{fit};
    my $array   = $kind->{array};
    my $leading = $kind->{leading} || 0;
    my $api     = instance();
    my $type    = $single ? 'float' : 'double';
    my $result_class
        = $single
        ? 'Math::RiceMath::AstroObs::FFI::Line32'
        : 'Math::RiceMath::AstroObs::FFI::Line64';
    my $arrays   = $fit || $array;
    my @inputs   = _input_types( $kind, $arity, $type );
    my $out_type = $fit ? ( $single ? 'line32' : 'line64' ) : "$type*";
    my $function = $api->function( $cname, [ @inputs, $out_type, 'detail' ], 'sint32' );
    return sub {
        croak "Expected $arity arguments" if @_ != $arity;
        my @args = @_;
        if ($leading) {
            my @lead = splice @args, 0, $leading;
            croak 'Expected array references' if grep { ref $_ ne 'ARRAY' } @lead;
            @args = ( ( map { ( [ @{$_}, ( @{$_} ? () : (0) ) ], scalar @{$_} ) } @lead ), @args );
        }
        elsif ($arrays) {
            croak 'Expected array references' if grep { ref $_ ne 'ARRAY' } @args;
            @args = map { ( [ @{$_}, ( @{$_} ? () : (0) ) ], scalar @{$_} ) } @args;
        }
        my $detail = Math::RiceMath::AstroObs::FFI::Detail->new;
        my $out    = $fit ? $result_class->new : 0;
        my $status = $function->call( @args, ( $fit ? $out : \$out ), $detail );
        Math::RiceMath::AstroObs::Error->from_detail($detail)->throw if $status;
        return $fit ? { slope => $out->slope, intercept => $out->intercept } : $out;
    };
}
1;
__END__
=head1 NAME

Math::RiceMath::AstroObs::FFI - internal C library loader and records

Uses the main module to find the native library. Each call owns
its output and error detail records. This module has no public interface.

=cut
