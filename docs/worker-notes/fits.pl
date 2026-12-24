use strict;
use warnings;

for my $file (qw(src/dust.rs src/spectrum.rs src/fluxdensity.rs src/seeing.rs src/extinction.rs)) {
    local $/;
    open my $in, '<', $file or die "$file: $!";
    my $t = <$in>;
    close $in;
    $t =~ s{(/// \# See also\n)((?:///[^\n]*\n)*?pub fn (\w+_with(?:_u)?)\()}{
        my ($see, $rest, $name) = ($1, $2, $3);
        (my $base = $name) =~ s/_u$//;
        $base =~ s/_with$// if $name !~ /_with_u$/;
        "/// \# How it fits\n///\n/// The record `Settings` holds the numbers that the function [`$base`] takes as arguments or fixes in its code; this function reads them from the record, so that one record serves all calls.\n///\n$see$rest"
    }ge;
    open my $out, '>', $file or die;
    print $out $t;
    close $out;
}
