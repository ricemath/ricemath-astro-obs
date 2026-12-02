//go:build cgo

package astroobscgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_astro_obs_capi.a -ldl -lpthread -lm
#include "ricemath_astroobs.h"
*/
import "C"

import (
	"fmt"

	astroobs "github.com/ricemath/ricemath-astro-obs-rust/go"
)

// result owns output and detail storage for one C call.
type result[N interface{ ~float32 | ~float64 }] struct {
	value  N
	detail C.rm_astroobs_error_detail
}

func finish[T astroobs.Float, N interface{ ~float32 | ~float64 }](code C.int32_t, r *result[N]) (T, error) {
	return T(r.value), callError(code, &r.detail)
}

func callError(code C.int32_t, detail *C.rm_astroobs_error_detail) error {
	if code == C.RM_ASTROOBS_OK {
		return nil
	}
	reason := C.GoString(&detail.reason[0])
	switch code & 255 {
	case C.RM_ASTROOBS_INVALID_INPUT:
		return &astroobs.InvalidInputError{Name: C.GoString(&detail.field[0]), Reason: reason}
	case C.RM_ASTROOBS_NO_VALUE:
		return &astroobs.NoValueError{Reason: reason}
	default:
		return fmt.Errorf("astroobscgo: C status %d: %s", int32(code), reason)
	}
}

// AirmassPlaneParallel calls Rust airmass_plane_parallel with float64 precision.
func AirmassPlaneParallel(zenith float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_airmass_plane_parallel(C.double(zenith), &r.value, &r.detail), &r)
}

// AirmassPlaneParallelF32 calls Rust airmass_plane_parallel with float32 precision.
func AirmassPlaneParallelF32(zenith float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_airmass_plane_parallel_f32(C.float(zenith), &r.value, &r.detail), &r)
}

// AirmassSpherical calls Rust airmass_spherical with float64 precision.
func AirmassSpherical(zenith, radiusRatio float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_airmass_spherical(C.double(zenith), C.double(radiusRatio), &r.value, &r.detail), &r)
}

// AirmassSphericalF32 calls Rust airmass_spherical with float32 precision.
func AirmassSphericalF32(zenith, radiusRatio float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_airmass_spherical_f32(C.float(zenith), C.float(radiusRatio), &r.value, &r.detail), &r)
}

// AirmassExponential calls Rust airmass_exponential with float64 precision.
func AirmassExponential(zenith, radiusRatio float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_airmass_exponential(C.double(zenith), C.double(radiusRatio), &r.value, &r.detail), &r)
}

// AirmassExponentialF32 calls Rust airmass_exponential with float32 precision.
func AirmassExponentialF32(zenith, radiusRatio float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_airmass_exponential_f32(C.float(zenith), C.float(radiusRatio), &r.value, &r.detail), &r)
}

// RefractionFromApparent calls Rust refraction_from_apparent with float64 precision.
func RefractionFromApparent(apparentZenith, index float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_refraction_from_apparent(C.double(apparentZenith), C.double(index), &r.value, &r.detail), &r)
}

// RefractionFromApparentF32 calls Rust refraction_from_apparent with float32 precision.
func RefractionFromApparentF32(apparentZenith, index float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_refraction_from_apparent_f32(C.float(apparentZenith), C.float(index), &r.value, &r.detail), &r)
}

// RefractionFromTrue calls Rust refraction_from_true with float64 precision.
func RefractionFromTrue(trueZenith, index float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_refraction_from_true(C.double(trueZenith), C.double(index), &r.value, &r.detail), &r)
}

// RefractionFromTrueF32 calls Rust refraction_from_true with float32 precision.
func RefractionFromTrueF32(trueZenith, index float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_refraction_from_true_f32(C.float(trueZenith), C.float(index), &r.value, &r.detail), &r)
}

// DifferentialRefraction calls Rust differential_refraction with float64 precision.
func DifferentialRefraction(trueZenith, index1, index2 float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_differential_refraction(C.double(trueZenith), C.double(index1), C.double(index2), &r.value, &r.detail), &r)
}

// DifferentialRefractionF32 calls Rust differential_refraction with float32 precision.
func DifferentialRefractionF32(trueZenith, index1, index2 float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_differential_refraction_f32(C.float(trueZenith), C.float(index1), C.float(index2), &r.value, &r.detail), &r)
}

// RefractionTanSeries calls Rust refraction_tan_series with float64 precision.
func RefractionTanSeries(apparentZenith, a, b float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_refraction_tan_series(C.double(apparentZenith), C.double(a), C.double(b), &r.value, &r.detail), &r)
}

// RefractionTanSeriesF32 calls Rust refraction_tan_series with float32 precision.
func RefractionTanSeriesF32(apparentZenith, a, b float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_refraction_tan_series_f32(C.float(apparentZenith), C.float(a), C.float(b), &r.value, &r.detail), &r)
}

// ZenithDistance calls Rust zenith_distance with float64 precision.
func ZenithDistance(hourAngle, declination, latitude float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_zenith_distance(C.double(hourAngle), C.double(declination), C.double(latitude), &r.value, &r.detail), &r)
}

// ZenithDistanceF32 calls Rust zenith_distance with float32 precision.
func ZenithDistanceF32(hourAngle, declination, latitude float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_zenith_distance_f32(C.float(hourAngle), C.float(declination), C.float(latitude), &r.value, &r.detail), &r)
}

// ParallacticAngle calls Rust parallactic_angle with float64 precision.
func ParallacticAngle(hourAngle, declination, latitude float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_parallactic_angle(C.double(hourAngle), C.double(declination), C.double(latitude), &r.value, &r.detail), &r)
}

// ParallacticAngleF32 calls Rust parallactic_angle with float32 precision.
func ParallacticAngleF32(hourAngle, declination, latitude float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_parallactic_angle_f32(C.float(hourAngle), C.float(declination), C.float(latitude), &r.value, &r.detail), &r)
}

// HourAngleAtZenithDistance calls Rust hour_angle_at_zenith_distance with float64 precision.
func HourAngleAtZenithDistance(zenith, declination, latitude float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_hour_angle_at_zenith_distance(C.double(zenith), C.double(declination), C.double(latitude), &r.value, &r.detail), &r)
}

// HourAngleAtZenithDistanceF32 calls Rust hour_angle_at_zenith_distance with float32 precision.
func HourAngleAtZenithDistanceF32(zenith, declination, latitude float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_hour_angle_at_zenith_distance_f32(C.float(zenith), C.float(declination), C.float(latitude), &r.value, &r.detail), &r)
}

// ObservedMagnitude calls Rust observed_magnitude with float64 precision.
func ObservedMagnitude(magnitude, coefficient, airmass float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_observed_magnitude(C.double(magnitude), C.double(coefficient), C.double(airmass), &r.value, &r.detail), &r)
}

// ObservedMagnitudeF32 calls Rust observed_magnitude with float32 precision.
func ObservedMagnitudeF32(magnitude, coefficient, airmass float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_observed_magnitude_f32(C.float(magnitude), C.float(coefficient), C.float(airmass), &r.value, &r.detail), &r)
}

// ExtraAtmosphericMagnitude calls Rust extra_atmospheric_magnitude with float64 precision.
func ExtraAtmosphericMagnitude(magnitude, coefficient, airmass float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_extra_atmospheric_magnitude(C.double(magnitude), C.double(coefficient), C.double(airmass), &r.value, &r.detail), &r)
}

// ExtraAtmosphericMagnitudeF32 calls Rust extra_atmospheric_magnitude with float32 precision.
func ExtraAtmosphericMagnitudeF32(magnitude, coefficient, airmass float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_extra_atmospheric_magnitude_f32(C.float(magnitude), C.float(coefficient), C.float(airmass), &r.value, &r.detail), &r)
}

// Transmission calls Rust transmission with float64 precision.
func Transmission(opticalDepth, airmass float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_transmission(C.double(opticalDepth), C.double(airmass), &r.value, &r.detail), &r)
}

// TransmissionF32 calls Rust transmission with float32 precision.
func TransmissionF32(opticalDepth, airmass float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_transmission_f32(C.float(opticalDepth), C.float(airmass), &r.value, &r.detail), &r)
}

// ExtinctionFromOpticalDepth calls Rust extinction_from_optical_depth with float64 precision.
func ExtinctionFromOpticalDepth(opticalDepth float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_extinction_from_optical_depth(C.double(opticalDepth), &r.value, &r.detail), &r)
}

// ExtinctionFromOpticalDepthF32 calls Rust extinction_from_optical_depth with float32 precision.
func ExtinctionFromOpticalDepthF32(opticalDepth float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_extinction_from_optical_depth_f32(C.float(opticalDepth), &r.value, &r.detail), &r)
}

// OpticalDepthFromExtinction calls Rust optical_depth_from_extinction with float64 precision.
func OpticalDepthFromExtinction(coefficient float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_optical_depth_from_extinction(C.double(coefficient), &r.value, &r.detail), &r)
}

// OpticalDepthFromExtinctionF32 calls Rust optical_depth_from_extinction with float32 precision.
func OpticalDepthFromExtinctionF32(coefficient float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_optical_depth_from_extinction_f32(C.float(coefficient), &r.value, &r.detail), &r)
}

// MagnitudeFromFluxRatio calls Rust magnitude_from_flux_ratio with float64 precision.
func MagnitudeFromFluxRatio(ratio float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_magnitude_from_flux_ratio(C.double(ratio), &r.value, &r.detail), &r)
}

// MagnitudeFromFluxRatioF32 calls Rust magnitude_from_flux_ratio with float32 precision.
func MagnitudeFromFluxRatioF32(ratio float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_magnitude_from_flux_ratio_f32(C.float(ratio), &r.value, &r.detail), &r)
}

// FluxRatioFromMagnitude calls Rust flux_ratio_from_magnitude with float64 precision.
func FluxRatioFromMagnitude(magnitudeDifference float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_flux_ratio_from_magnitude(C.double(magnitudeDifference), &r.value, &r.detail), &r)
}

// FluxRatioFromMagnitudeF32 calls Rust flux_ratio_from_magnitude with float32 precision.
func FluxRatioFromMagnitudeF32(magnitudeDifference float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_flux_ratio_from_magnitude_f32(C.float(magnitudeDifference), &r.value, &r.detail), &r)
}

// MagnitudeSum calls Rust magnitude_sum with float64 precision.
func MagnitudeSum(magnitude1, magnitude2 float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_magnitude_sum(C.double(magnitude1), C.double(magnitude2), &r.value, &r.detail), &r)
}

// MagnitudeSumF32 calls Rust magnitude_sum with float32 precision.
func MagnitudeSumF32(magnitude1, magnitude2 float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_magnitude_sum_f32(C.float(magnitude1), C.float(magnitude2), &r.value, &r.detail), &r)
}

// DistanceModulus calls Rust distance_modulus with float64 precision.
func DistanceModulus(distancePc float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_distance_modulus(C.double(distancePc), &r.value, &r.detail), &r)
}

// DistanceModulusF32 calls Rust distance_modulus with float32 precision.
func DistanceModulusF32(distancePc float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_distance_modulus_f32(C.float(distancePc), &r.value, &r.detail), &r)
}

// DistanceFromModulus calls Rust distance_from_modulus with float64 precision.
func DistanceFromModulus(modulus float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_distance_from_modulus(C.double(modulus), &r.value, &r.detail), &r)
}

// DistanceFromModulusF32 calls Rust distance_from_modulus with float32 precision.
func DistanceFromModulusF32(modulus float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_distance_from_modulus_f32(C.float(modulus), &r.value, &r.detail), &r)
}

// AbsoluteMagnitude calls Rust absolute_magnitude with float64 precision.
func AbsoluteMagnitude(magnitude, distancePc float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_absolute_magnitude(C.double(magnitude), C.double(distancePc), &r.value, &r.detail), &r)
}

// AbsoluteMagnitudeF32 calls Rust absolute_magnitude with float32 precision.
func AbsoluteMagnitudeF32(magnitude, distancePc float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_absolute_magnitude_f32(C.float(magnitude), C.float(distancePc), &r.value, &r.detail), &r)
}

// MagnitudePerPixel calls Rust magnitude_per_pixel with float64 precision.
func MagnitudePerPixel(surfaceBrightness, pixelArea float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_magnitude_per_pixel(C.double(surfaceBrightness), C.double(pixelArea), &r.value, &r.detail), &r)
}

// MagnitudePerPixelF32 calls Rust magnitude_per_pixel with float32 precision.
func MagnitudePerPixelF32(surfaceBrightness, pixelArea float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_magnitude_per_pixel_f32(C.float(surfaceBrightness), C.float(pixelArea), &r.value, &r.detail), &r)
}

// CountRate calls Rust count_rate with float64 precision.
func CountRate(magnitude, zeroPoint float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_count_rate(C.double(magnitude), C.double(zeroPoint), &r.value, &r.detail), &r)
}

// CountRateF32 calls Rust count_rate with float32 precision.
func CountRateF32(magnitude, zeroPoint float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_count_rate_f32(C.float(magnitude), C.float(zeroPoint), &r.value, &r.detail), &r)
}

// AbMagnitude calls Rust ab_magnitude with float64 precision.
func AbMagnitude(fluxDensity float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_ab_magnitude(C.double(fluxDensity), &r.value, &r.detail), &r)
}

// AbMagnitudeF32 calls Rust ab_magnitude with float32 precision.
func AbMagnitudeF32(fluxDensity float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_ab_magnitude_f32(C.float(fluxDensity), &r.value, &r.detail), &r)
}

// FluxDensityFromAb calls Rust flux_density_from_ab with float64 precision.
func FluxDensityFromAb(magnitude float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_flux_density_from_ab(C.double(magnitude), &r.value, &r.detail), &r)
}

// FluxDensityFromAbF32 calls Rust flux_density_from_ab with float32 precision.
func FluxDensityFromAbF32(magnitude float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_flux_density_from_ab_f32(C.float(magnitude), &r.value, &r.detail), &r)
}

// StMagnitude calls Rust st_magnitude with float64 precision.
func StMagnitude(fluxDensity float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_st_magnitude(C.double(fluxDensity), &r.value, &r.detail), &r)
}

// StMagnitudeF32 calls Rust st_magnitude with float32 precision.
func StMagnitudeF32(fluxDensity float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_st_magnitude_f32(C.float(fluxDensity), &r.value, &r.detail), &r)
}

// FluxDensityFromSt calls Rust flux_density_from_st with float64 precision.
func FluxDensityFromSt(magnitude float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_flux_density_from_st(C.double(magnitude), &r.value, &r.detail), &r)
}

// FluxDensityFromStF32 calls Rust flux_density_from_st with float32 precision.
func FluxDensityFromStF32(magnitude float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_flux_density_from_st_f32(C.float(magnitude), &r.value, &r.detail), &r)
}

// FluxNuFromLambda calls Rust flux_nu_from_lambda with float64 precision.
func FluxNuFromLambda(fluxDensity, wavelength float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_flux_nu_from_lambda(C.double(fluxDensity), C.double(wavelength), &r.value, &r.detail), &r)
}

// FluxNuFromLambdaF32 calls Rust flux_nu_from_lambda with float32 precision.
func FluxNuFromLambdaF32(fluxDensity, wavelength float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_flux_nu_from_lambda_f32(C.float(fluxDensity), C.float(wavelength), &r.value, &r.detail), &r)
}

// FluxLambdaFromNu calls Rust flux_lambda_from_nu with float64 precision.
func FluxLambdaFromNu(fluxDensity, wavelength float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_flux_lambda_from_nu(C.double(fluxDensity), C.double(wavelength), &r.value, &r.detail), &r)
}

// FluxLambdaFromNuF32 calls Rust flux_lambda_from_nu with float32 precision.
func FluxLambdaFromNuF32(fluxDensity, wavelength float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_flux_lambda_from_nu_f32(C.float(fluxDensity), C.float(wavelength), &r.value, &r.detail), &r)
}

// PlateScale calls Rust plate_scale with float64 precision.
func PlateScale(focalLength float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_plate_scale(C.double(focalLength), &r.value, &r.detail), &r)
}

// PlateScaleF32 calls Rust plate_scale with float32 precision.
func PlateScaleF32(focalLength float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_plate_scale_f32(C.float(focalLength), &r.value, &r.detail), &r)
}

// AngularSize calls Rust angular_size with float64 precision.
func AngularSize(size, focalLength float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_angular_size(C.double(size), C.double(focalLength), &r.value, &r.detail), &r)
}

// AngularSizeF32 calls Rust angular_size with float32 precision.
func AngularSizeF32(size, focalLength float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_angular_size_f32(C.float(size), C.float(focalLength), &r.value, &r.detail), &r)
}

// SizeFromAngle calls Rust size_from_angle with float64 precision.
func SizeFromAngle(angle, focalLength float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_size_from_angle(C.double(angle), C.double(focalLength), &r.value, &r.detail), &r)
}

// SizeFromAngleF32 calls Rust size_from_angle with float32 precision.
func SizeFromAngleF32(angle, focalLength float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_size_from_angle_f32(C.float(angle), C.float(focalLength), &r.value, &r.detail), &r)
}

// FocalPlaneAngle calls Rust focal_plane_angle with float64 precision.
func FocalPlaneAngle(offset, focalLength float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_focal_plane_angle(C.double(offset), C.double(focalLength), &r.value, &r.detail), &r)
}

// FocalPlaneAngleF32 calls Rust focal_plane_angle with float32 precision.
func FocalPlaneAngleF32(offset, focalLength float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_focal_plane_angle_f32(C.float(offset), C.float(focalLength), &r.value, &r.detail), &r)
}

// FocalPlaneOffset calls Rust focal_plane_offset with float64 precision.
func FocalPlaneOffset(angle, focalLength float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_focal_plane_offset(C.double(angle), C.double(focalLength), &r.value, &r.detail), &r)
}

// FocalPlaneOffsetF32 calls Rust focal_plane_offset with float32 precision.
func FocalPlaneOffsetF32(angle, focalLength float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_focal_plane_offset_f32(C.float(angle), C.float(focalLength), &r.value, &r.detail), &r)
}

// DiffractionLimit calls Rust diffraction_limit with float64 precision.
func DiffractionLimit(wavelength, aperture float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_diffraction_limit(C.double(wavelength), C.double(aperture), &r.value, &r.detail), &r)
}

// DiffractionLimitF32 calls Rust diffraction_limit with float32 precision.
func DiffractionLimitF32(wavelength, aperture float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_diffraction_limit_f32(C.float(wavelength), C.float(aperture), &r.value, &r.detail), &r)
}

// SignalToNoise calls Rust signal_to_noise with float64 precision.
func SignalToNoise(sourceRate, skyRate, darkRate, readNoise, pixels, exposure float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_signal_to_noise(C.double(sourceRate), C.double(skyRate), C.double(darkRate), C.double(readNoise), C.double(pixels), C.double(exposure), &r.value, &r.detail), &r)
}

// SignalToNoiseF32 calls Rust signal_to_noise with float32 precision.
func SignalToNoiseF32(sourceRate, skyRate, darkRate, readNoise, pixels, exposure float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_signal_to_noise_f32(C.float(sourceRate), C.float(skyRate), C.float(darkRate), C.float(readNoise), C.float(pixels), C.float(exposure), &r.value, &r.detail), &r)
}

// ExposureTime calls Rust exposure_time with float64 precision.
func ExposureTime(snr, sourceRate, skyRate, darkRate, readNoise, pixels float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_exposure_time(C.double(snr), C.double(sourceRate), C.double(skyRate), C.double(darkRate), C.double(readNoise), C.double(pixels), &r.value, &r.detail), &r)
}

// ExposureTimeF32 calls Rust exposure_time with float32 precision.
func ExposureTimeF32(snr, sourceRate, skyRate, darkRate, readNoise, pixels float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_exposure_time_f32(C.float(snr), C.float(sourceRate), C.float(skyRate), C.float(darkRate), C.float(readNoise), C.float(pixels), &r.value, &r.detail), &r)
}

// LimitingSourceRate calls Rust limiting_source_rate with float64 precision.
func LimitingSourceRate(snr, exposure, skyRate, darkRate, readNoise, pixels float64) (float64, error) {
	var r result[C.double]
	return finish[float64](C.rm_astroobs_limiting_source_rate(C.double(snr), C.double(exposure), C.double(skyRate), C.double(darkRate), C.double(readNoise), C.double(pixels), &r.value, &r.detail), &r)
}

// LimitingSourceRateF32 calls Rust limiting_source_rate with float32 precision.
func LimitingSourceRateF32(snr, exposure, skyRate, darkRate, readNoise, pixels float32) (float32, error) {
	var r result[C.float]
	return finish[float32](C.rm_astroobs_limiting_source_rate_f32(C.float(snr), C.float(exposure), C.float(skyRate), C.float(darkRate), C.float(readNoise), C.float(pixels), &r.value, &r.detail), &r)
}

// LangleyFit fits magnitudes against airmass through Rust, copying slices into C scalar storage.
func LangleyFit(airmass, magnitude []float64) (astroobs.LineFit[float64], error) {
	a, m := cSlice[C.double](airmass), cSlice[C.double](magnitude)
	var out C.rm_astroobs_line_fit
	var detail C.rm_astroobs_error_detail
	code := C.rm_astroobs_langley_fit(&a[0], C.size_t(len(airmass)), &m[0], C.size_t(len(magnitude)), &out, &detail)
	return astroobs.LineFit[float64]{Slope: float64(out.slope), Intercept: float64(out.intercept)}, callError(code, &detail)
}

// LangleyFitF32 fits magnitudes against airmass through Rust, copying slices into C scalar storage.
func LangleyFitF32(airmass, magnitude []float32) (astroobs.LineFit[float32], error) {
	a, m := cSlice[C.float](airmass), cSlice[C.float](magnitude)
	var out C.rm_astroobs_line_fit_f32
	var detail C.rm_astroobs_error_detail
	code := C.rm_astroobs_langley_fit_f32(&a[0], C.size_t(len(airmass)), &m[0], C.size_t(len(magnitude)), &out, &detail)
	return astroobs.LineFit[float32]{Slope: float32(out.slope), Intercept: float32(out.intercept)}, callError(code, &detail)
}

// cSlice ensures a nonnull pointer even for an empty input, as required by the ABI.
func cSlice[N interface{ ~float32 | ~float64 }, T astroobs.Float](values []T) []N {
	out := make([]N, len(values)+1)
	for i, v := range values {
		out[i] = N(v)
	}
	return out
}
