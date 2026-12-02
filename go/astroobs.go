// Package astroobs provides observational astronomy for float32 and float64,
// porting this repository's Rust crate ricemath-astro-obs.
//
// Angles are radians. Atmospheric radius ratios use the planet radius divided
// by the atmosphere height or scale height. Plate-scale lengths share a caller
// chosen unit. CCD rates are electrons per unit time, read noise is electrons,
// and exposure uses that same time unit. Flux densities are jansky (f_nu) or
// erg s^-1 cm^-2 A^-1 (f_lambda); wavelengths are angstrom.
package astroobs

// Version is the version of the corresponding Rust crate.
const Version = "0.1.0"

// Float permits the floating-point types supported by the astronomy functions.
type Float interface {
	~float32 | ~float64
}
