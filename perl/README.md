# Math::RiceMath::AstroObs

Calculate airmass, refraction, extinction, magnitudes, flux densities,
camera exposure times, plate scales and observer geometry from Perl.
Angles are in radians. The module calls the RiceMath C library.
It needs Perl 5.20 and FFI::Platypus 2.00 or later.

Download a native C archive for your platform from the
[release page](https://github.com/ricemath/ricemath-astro-obs/releases).
Extract the archive. Install the Perl module when it is available on CPAN:

```sh
cpanm Math::RiceMath::AstroObs
```

Set `RICEMATH_ASTRO_OBS_LIB` to the full path of the native library.
Use `.so` on Linux, `.dylib` on macOS, or `.dll` on Windows.
For example, on Linux:

```sh
export RICEMATH_ASTRO_OBS_LIB=/absolute/path/libricemath_astro_obs_capi.so
```

```perl
use strict;
use warnings;
use Math::RiceMath::AstroObs qw(airmass_plane_parallel);
printf "Zenith airmass: %.1f\n", airmass_plane_parallel(0);
```

The loader checks the explicit path first. If that path is missing, it fails.
With no explicit path, it checks optional Alien::RiceMath, installed share
directories, optional FFI::CheckLib, system library paths, and a checkout build.
No native library is included in the Perl archive.

See the [Perl guide](https://github.com/ricemath/ricemath-astro-obs/blob/HEAD/docs/perl.md)
for function details. See `LICENSE` for the MIT OR Apache-2.0 terms.
