use strict;
use warnings;
use Math::RiceMath::AstroObs qw(dawes_limit seeing_fwhm_fried seeing_fwhm_power);
printf "%.8g\n", dawes_limit(200);
printf "%.8g\n", seeing_fwhm_fried( 5.5e-07, 0.1 );
printf "%.8g\n", seeing_fwhm_power( 2e-05, 5.5e-07, 1.0e-06 );
