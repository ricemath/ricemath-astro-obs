// Package astroobscgo calls the Rust astronomy library through its C ABI.
// It covers float64 and float32 scalar functions and Langley line fits in the
// C header. Float32 entry points have the suffix F32; line fits use astroobs.LineFit.
// Build the Rust static library first; a C compiler and enabled cgo are required.
// The pure Go package astroobs is the default for portable builds without Rust.
// Functions available only in pure Go are:
// OpticalDepthPowerLaw, AngstromExponent, RayleighOpticalDepth.
// ZenithDistanceRate, ParallacticAngleRate, MagnitudeTotal.
// SurfaceBrightness, ApparentMagnitude, MagnitudeErrorFromSnr.
// RefractionShellFromApparent, RefractionShellFromTrue, SignalToNoiseCcd.
// ExposureTimeCcd, LimitingSourceRateCcd.
// With cgo disabled this package contains documentation only.
//
// This package is for tests in a clone of the repository. The Go files need the build tag ricemath_capi.
// Build the C library first: run cargo build --release for the capi crate, as tools/gate.sh does.
// Then run go test -tags ricemath_capi ./cgo/... in the folder go/.
// It does not work from the module cache.
package astroobscgo
