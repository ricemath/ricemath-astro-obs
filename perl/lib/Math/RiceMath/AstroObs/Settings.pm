package Math::RiceMath::AstroObs::Settings;
use strict;
use warnings;
use Carp                  qw(croak);
use FFI::Platypus::Buffer ();
use Math::RiceMath::AstroObs::FFI;
use Math::RiceMath::AstroObs::Error;
use Exporter 'import';
our @EXPORT_OK = qw(settings_from_process);
my ( $api, %fn, $size );
my $PREFIX = 'RICEMATH_ASTROOBS_';

# Every call has its own detail record. The C library parses the text; Perl has no parser.
sub _bind {
    return if $api;
    $api = Math::RiceMath::AstroObs::FFI::instance();
    my %types = (
        default        => [ 'opaque', 'detail' ],
        get            => [ 'opaque', 'string',  'double*', 'detail' ],
        set            => [ 'opaque', 'string',  'double',  'detail' ],
        set_named      => [ 'opaque', 'string',  'string',  'detail' ],
        get_named      => [ 'opaque', 'string',  'opaque',  'size_t', 'size_t*', 'detail' ],
        apply_yaml     => [ 'opaque', 'string',  'size_t*', 'detail' ],
        apply_env_text => [ 'opaque', 'string',  'size_t*', 'detail' ],
        apply_env_var  => [ 'opaque', 'string',  'string',  'sint32*', 'detail' ],
        write_yaml     => [ 'opaque', 'opaque',  'size_t',  'size_t*', 'detail' ],
        fingerprint    => [ 'opaque', 'uint64*', 'detail' ],
        validate       => [ 'opaque', 'detail' ],
    );
    for my $name ( keys %types ) {
        $fn{$name}
            = $api->function( "rm_astroobs_settings_$name", $types{$name}, 'sint32' );
    }
    $size = $api->function( 'rm_astroobs_settings_size', [], 'size_t' )->call;
    return;
}

sub align {
    _bind();
    return $api->function( 'rm_astroobs_settings_align', [], 'size_t' )->call;
}

sub key_count {
    _bind();
    return $api->function( 'rm_astroobs_settings_key_count', [], 'size_t' )->call;
}

sub _check {
    my ( $status, $detail ) = @_;
    Math::RiceMath::AstroObs::Error->from_detail($detail)->throw if $status;
    return;
}

sub _call {
    my ( $name, @args ) = @_;
    my $detail = Math::RiceMath::AstroObs::FFI::Detail->new;
    _check( $fn{$name}->call( @args, $detail ), $detail );
    return;
}

sub pointer_of {
    my ($text) = @_;
    return ( FFI::Platypus::Buffer::scalar_to_buffer($text) )[0];
}

sub new {
    my ($class) = @_;
    _bind();
    my $self = bless { block => "\0" x $size, source => {} }, $class;
    _call( 'default', pointer_of( $self->{block} ) );
    return $self;
}

sub _read_file {
    my ($path) = @_;
    open my $in, '<:raw', $path or croak "Cannot read $path";
    local $/ = undef;
    my $text = <$in>;
    close $in or croak "Cannot close $path";
    return $text;
}

sub from_file {
    my ( $class, $path ) = @_;
    my $self = $class->new;
    $self->apply_file($path);
    return $self;
}

sub apply_file {
    my ( $self, $path ) = @_;
    my $text = _read_file($path);
    if ( $path =~ m{(?:\A|/)(?:\.env(?:\..*)?|[^/]*\.env)\z}xms ) {
        $self->apply_env_text( $text, 'file' );
    }
    else {
        $self->apply_yaml( $text, 'file' );
    }
    return $self;
}

sub from_env {
    my ( $class, $environ ) = @_;
    my $self = $class->new;
    $self->apply_environ( $environ // \%ENV );
    return $self;
}

sub apply_environ {
    my ( $self, $environ ) = @_;
    for my $name ( sort keys %{$environ} ) {
        next if index( $name, $PREFIX ) != 0;
        $self->apply_env_var( $name, $environ->{$name}, 'environment' );
    }
    return $self;
}

sub _mark {
    my ( $self, $before, $source ) = @_;
    my %was = _lines($before);
    my %now = _lines( $self->yaml );
    for my $key ( keys %now ) {
        next if defined $was{$key} && $was{$key} eq $now{$key};
        ( my $base = $key ) =~ s/_sd\z//xms;
        $self->{source}{$base} = $source;
    }
    return;
}

sub _lines {
    my ($text) = @_;
    my %out;
    for my $line ( split /\n/xms, $text ) {
        $out{$1} = $2 if $line =~ /\A\s+([\w.]+):\s*(.*)\z/xms;
    }
    return %out;
}

sub get {
    my ( $self, $key ) = @_;
    my $out    = 0;
    my $number = eval { _call( 'get', pointer_of( $self->{block} ), $key, \$out ); 1 };
    return $out if $number;
    my $error  = $@;
    my $buffer = "\0" x 64;
    my $length = 0;
    eval {
        _call( 'get_named', pointer_of( $self->{block} ), $key, pointer_of($buffer), 64, \$length );
        1;
    }
        or croak $error;
    return substr $buffer, 0, $length;
}

## no critic (NamingConventions::ProhibitAmbiguousNames) -- set is the name of the API.
sub set {
    my ( $self, $key, $value, $source ) = @_;
    my $before = $self->yaml;
    _call( 'set', pointer_of( $self->{block} ), $key, $value + 0 );
    $self->_mark( $before, $source // 'program' );
    return $self;
}

sub set_named {
    my ( $self, $key, $name, $source ) = @_;
    my $before = $self->yaml;
    _call( 'set_named', pointer_of( $self->{block} ), $key, $name );
    $self->_mark( $before, $source // 'program' );
    return $self;
}

sub _apply {
    my ( $self, $name, $text, $source ) = @_;
    my $before = $self->yaml;
    my $count  = 0;
    _call( $name, pointer_of( $self->{block} ), $text, \$count );
    $self->_mark( $before, $source // 'program' );
    return $count;
}

sub apply_yaml     { my ( $s, $t, $src ) = @_; return $s->_apply( 'apply_yaml',     $t, $src ) }
sub apply_env_text { my ( $s, $t, $src ) = @_; return $s->_apply( 'apply_env_text', $t, $src ) }

sub apply_env_var {
    my ( $self, $name, $value, $source ) = @_;
    my $before = $self->yaml;
    my $hit    = 0;
    _call( 'apply_env_var', pointer_of( $self->{block} ), $name, $value, \$hit );
    $self->_mark( $before, $source // 'program' );
    return $hit ? 1 : 0;
}

sub yaml {
    my ($self) = @_;
    my $capacity = 4096;
    while (1) {
        my $buffer = "\0" x $capacity;
        my $length = 0;
        my $detail = Math::RiceMath::AstroObs::FFI::Detail->new;
        my $status = $fn{write_yaml}->call( pointer_of( $self->{block} ),
            pointer_of($buffer), $capacity, \$length, $detail );
        return substr $buffer, 0, $length if !$status;
        if ( !( $detail->set & 1 ) || $detail->expected <= $capacity ) {
            _check( $status, $detail );
        }
        $capacity = $detail->expected;
    }
    return;
}

sub fingerprint {
    my ($self) = @_;
    my $out = 0;
    _call( 'fingerprint', pointer_of( $self->{block} ), \$out );
    return $out;
}

sub validate {
    my ($self) = @_;
    _call( 'validate', pointer_of( $self->{block} ) );
    return $self;
}

sub describe {
    my ($self) = @_;
    my %now = _lines( $self->yaml );
    my %out;
    for my $key ( grep { !/_sd\z/xms } keys %now ) {
        $out{$key} = {
            value   => $now{$key},
            source  => $self->{source}{$key} // 'default',
            std_dev => $now{ $key . '_sd' },
        };
    }
    return \%out;
}

sub copy {
    my ($self) = @_;
    my $other = ref($self)->new;
    $other->apply_yaml( $self->yaml );
    $other->{source} = { %{ $self->{source} } };
    return $other;
}

sub block {
    my ($self) = @_;
    return $self->{block};
}

# Defaults, then the file named by RICEMATH_CONFIG, then the environment. No search for a file.
sub settings_from_process {
    my $self  = __PACKAGE__->new;
    my $named = $ENV{RICEMATH_CONFIG};
    $self->apply_file($named) if defined $named && length $named;
    $self->apply_environ( \%ENV );
    return $self;
}
1;
__END__

=encoding utf-8

=head1 NAME

Math::RiceMath::AstroObs::Settings - the settings record of the C library with config text

=head1 SYNOPSIS

    my $s = Math::RiceMath::AstroObs::Settings->new;
    $s->apply_yaml("astroobs:\n  dawes_coefficient: 110\n");
    my $value = Math::RiceMath::AstroObs::dawes_limit( 100, { settings => $s } );

=head1 DESCRIPTION

The C library parses the config text; this module reads files and the environment only.
Order of the layers: defaults, file (C<RICEMATH_CONFIG>), environment
(C<RICEMATH_ASTROOBS_*>), program calls, the C<settings> option of a call. No search for a
file. An error is a L<Math::RiceMath::AstroObs::Error>: C<field> is the key and C<index> is
the line.

=head1 METHODS

C<new>, C<from_file>, C<from_env>, C<get>, C<set>, C<set_named>, C<apply_yaml>,
C<apply_env_text>, C<apply_env_var>, C<yaml> (the written text), C<fingerprint>, C<validate>,
C<describe>, C<copy>, C<align> (native block alignment in bytes) and
C<key_count> (number of settings keys). The last two are class or instance methods.

=cut
