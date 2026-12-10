// Package astroobs calculates observational astronomy quantities for float32
// and float64. It ports the Rust crate ricemath-astro-obs of this repository.
//
// The package is pure Go. It uses the standard library only. It needs no cgo
// and no other module.
//
// # Calculations
//
// The package has functions for airmass, atmospheric refraction, extinction
// and the Langley fit, magnitudes and flux densities, horizon geometry, plate
// scale and diffraction limit, and signal-to-noise ratio for CCD exposures.
//
// Angles are radians. Atmospheric radius ratios use the planet radius divided
// by the atmosphere height or scale height. Plate-scale lengths share a caller
// chosen unit. CCD rates are electrons per unit time, read noise is electrons,
// and exposure uses that same time unit. Flux densities are jansky (f_nu) or
// erg s^-1 cm^-2 A^-1 (f_lambda); wavelengths are angstrom.
//
// # Types
//
// The type set [Float] is ~float32 | ~float64. Choose the precision with a
// typed argument, for example float32(0), or with an explicit type argument.
// [LineFit] holds the result of [LangleyFit].
//
// # Errors
//
// Each function returns a value and an error. Check the error before you use
// the value. [InvalidInputError] reports an input that is not finite or is
// outside its domain. [NoValueError] reports valid input with no finite
// result. Use [errors.Is] with [ErrInvalidInput] or [ErrNoValue] to classify
// an error. Use [errors.As] to read its fields.
//
// # Examples
//
// See the examples of this package, for example [AirmassPlaneParallel], and
// the file example_test.go.
package astroobs
