# ricemath-astro-obs

Observational astronomy in Rust for `f32` and `f64`: the airmass of plane-parallel, homogeneous and
exponential spherical atmospheres; the refraction of a plane-parallel atmosphere from its refractive
index and the differential refraction of two wavelengths; extinction (Bouguer's law, optical depth, the
Langley fit); magnitudes, the distance modulus and surface brightness; the AB and ST systems and the
`f_nu` / `f_lambda` conversion; the CCD signal-to-noise equation with the exposure time and the limiting
source rate; plate scale, field angles and the diffraction limit; and the zenith distance, the
parallactic angle and the hour angle of a given zenith distance. `no_std`, no allocation, no unsafe
code, results bit-identical on every platform (all transcendental math through `libm`).

## Status: started, nothing published

The repository is seeded: the shared API (the `Float` trait, the error type, the `LineFit` type), the
airmass of the plane-parallel and the homogeneous spherical atmosphere, the oracle fixtures of every
planned function and the gate. The SkyBuild factory writes the other functions row by row (`PLAN.md`).
Nothing is on crates.io; the crate has `publish = false`.

Every function is checked against an mpmath oracle at 60 digits and a second, independent mpmath route
(another formula, a quadrature of another integral, the root of the inverse relation, or the vector
geometry of the sphere), against numpy or scipy in float64, and by properties (inverse pairs, limits,
symmetries). Each tolerance is a small multiple of the rounding unit times the condition scale of the
row; the textbook forms fail it where their cancellation is larger than the condition of the problem
(the spherical chord near the zenith, `asin(n sin z) - z` for the index of air, the `acos` form of the
zenith distance near the zenith; `PLAN.md` lists the cases). There is no comparison with another
astronomy package yet.

```rust
use ricemath_astro_obs::{airmass_plane_parallel, airmass_spherical};

let z = 1.2_f64; // zenith distance in radians
let flat = airmass_plane_parallel(z).unwrap(); // 2.7597...
let round = airmass_spherical(z, 6371.0 / 8.4).unwrap(); // a little less
assert!(round < flat);
```

Angles are in radians. The spherical airmass takes the ratio of the planet radius to the height of the
atmosphere; the other units are in `PLAN.md` (design point C2) and in each module doc.

## Functions

The release row fills this table (function, what it gives, stated range, measured agreement).

## Licence

MIT OR Apache-2.0. See `NOTICE` for the third-party material used to design and check it.
