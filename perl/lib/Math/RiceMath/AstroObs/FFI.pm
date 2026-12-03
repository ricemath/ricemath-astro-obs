package Math::RiceMath::AstroObs::FFI;
use strict;
use warnings;
use Carp           qw(croak);
use File::Basename qw(dirname);
use File::Spec     ();
use Math::RiceMath::AstroObs::Error;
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
    $records_ready = 1;
    return;
}
my $root = dirname( File::Spec->rel2abs(__FILE__) );
$root = dirname($root) for 1 .. 5;

sub instance {
    return $ffi if $ffi;
    my $suffix = $^O eq 'darwin' ? 'dylib' : 'so';
    my $fallback
        = File::Spec->catfile( $root, 'target', 'release', "libricemath_astro_obs_capi.$suffix" );
    my $override = $ENV{RICEMATH_ASTRO_OBS_LIB};
    my $path     = defined $override ? $override : $fallback;
    if ( !-f $path ) {
        Math::RiceMath::AstroObs::Error::LibraryNotFound->throw(
                  message => 'Library not found: RICEMATH_ASTRO_OBS_LIB='
                . ( defined $override ? $override : '(unset)' )
                . "; repository path $fallback" );
    }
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
    my ( $cname, $arity, $single, $fit, $array ) = @_;
    my $api  = instance();
    my $type = $single ? 'float' : 'double';
    my $result_class
        = $single
        ? 'Math::RiceMath::AstroObs::FFI::Line32'
        : 'Math::RiceMath::AstroObs::FFI::Line64';
    my $arrays   = $fit || $array;
    my @inputs   = $arrays ? ( ( $type . '[]', 'size_t' ) x $arity ) : ( ($type) x $arity );
    my $out_type = $fit    ? ( $single ? 'line32' : 'line64' )       : "$type*";
    my $function = $api->function( $cname, [ @inputs, $out_type, 'detail' ], 'sint32' );
    return sub {
        croak "Expected $arity arguments" if @_ != $arity;
        my @args = @_;
        if ($arrays) {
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

Loads RICEMATH_ASTRO_OBS_LIB or the repository release library. Each call owns
its output and error detail records. This module has no public interface.

=cut
