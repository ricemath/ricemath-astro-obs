package Math::RiceMath::AstroObs::Error;
use strict;
use warnings;
use Carp   qw(croak);
use Symbol qw(qualify_to_ref);
use overload q{""} => sub { return $_[0]->{message} }, fallback => 1;
my @classes = qw(UnknownError InvalidInput NoValue NullPointer Panic UnknownError);
my @names   = qw(ok invalid_input no_value null_pointer panic unknown_error);

for my $field (
    qw(status kind kind_name field reason position set expected found index
    expected_value found_value)
    )
{
    *{ qualify_to_ref( $field, __PACKAGE__ ) } = sub { return $_[0]->{$field} };
}

sub throw {
    my ( $self, %fields ) = @_;
    croak ref $self ? $self : bless \%fields, $self;
}

sub from_detail {
    my ( $class, $detail ) = @_;
    my $status = $detail->code;
    my $kind   = $status & 255;
    my %fields = (
        status    => $status,
        kind      => $kind,
        kind_name => $names[$kind] // 'unknown',
        position  => ( $status >> 8 ) ? ( $status >> 8 ) - 1 : undef,
        field     => $detail->field,
        reason    => $detail->reason,
        set       => $detail->set
    );
    for my $text (qw(field reason)) {
        $fields{$text} =~ s/\x00.*\z//xms;
    }
    my $bit = 1;
    for my $field (qw(expected found index expected_value found_value)) {
        $fields{$field} = $detail->$field() if $detail->set & $bit;
        $bit <<= 1;
    }
    $fields{message} = "$fields{kind_name}: $fields{field}: $fields{reason} (status $status)";
    return bless \%fields, __PACKAGE__ . '::' . ( $classes[$kind] // 'UnknownError' );
}
## no critic (Modules::ProhibitMultiplePackages) -- Error classes share the same implementation.
{

    package Math::RiceMath::AstroObs::Error::InvalidInput;
    use parent -norequire, 'Math::RiceMath::AstroObs::Error';
}
## no critic (Modules::ProhibitMultiplePackages) -- Error classes share the same implementation.
{

    package Math::RiceMath::AstroObs::Error::NoValue;
    use parent -norequire, 'Math::RiceMath::AstroObs::Error';
}
## no critic (Modules::ProhibitMultiplePackages) -- Error classes share the same implementation.
{

    package Math::RiceMath::AstroObs::Error::NullPointer;
    use parent -norequire, 'Math::RiceMath::AstroObs::Error';
}
## no critic (Modules::ProhibitMultiplePackages) -- Error classes share the same implementation.
{

    package Math::RiceMath::AstroObs::Error::Panic;
    use parent -norequire, 'Math::RiceMath::AstroObs::Error';
}
## no critic (Modules::ProhibitMultiplePackages) -- Error classes share the same implementation.
{

    package Math::RiceMath::AstroObs::Error::UnknownError;
    use parent -norequire, 'Math::RiceMath::AstroObs::Error';
}
## no critic (Modules::ProhibitMultiplePackages) -- Error classes share the same implementation.
{

    package Math::RiceMath::AstroObs::Error::LibraryNotFound;
    use parent -norequire, 'Math::RiceMath::AstroObs::Error';
}
1;
__END__
=head1 NAME

Math::RiceMath::AstroObs::Error - typed C error details

=head1 DESCRIPTION

Errors stringify to a message. Accessors: status, kind, kind_name, field, reason,
position (zero-based, or undef), set, expected, found, index, expected_value,
and found_value. Numeric details return undef unless their set bit is present.
Subclasses: InvalidInput, NoValue, NullPointer, Panic, UnknownError and
LibraryNotFound in this namespace. C<throw> dies with an error object.
LibraryNotFound has a message naming the override and repository paths.

=cut
