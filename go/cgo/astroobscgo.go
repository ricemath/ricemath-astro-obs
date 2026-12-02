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

// call owns output and detail storage for the duration of one C call.
func call[T astroobs.Float, N interface{ ~float32 | ~float64 }](f func(*N, *C.rm_astroobs_error_detail) C.int32_t) (T, error) {
	var out N
	var detail C.rm_astroobs_error_detail
	code := f(&out, &detail)
	return T(out), callError(code, &detail)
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
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_airmass_plane_parallel(C.double(zenith), out, detail)
	})
}

// AirmassPlaneParallelF32 calls Rust airmass_plane_parallel with float32 precision.
func AirmassPlaneParallelF32(zenith float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_airmass_plane_parallel_f32(C.float(zenith), out, detail)
	})
}

// AirmassSpherical calls Rust airmass_spherical with float64 precision.
func AirmassSpherical(zenith, radius_ratio float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_airmass_spherical(C.double(zenith), C.double(radius_ratio), out, detail)
	})
}

// AirmassSphericalF32 calls Rust airmass_spherical with float32 precision.
func AirmassSphericalF32(zenith, radius_ratio float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_airmass_spherical_f32(C.float(zenith), C.float(radius_ratio), out, detail)
	})
}

// AirmassExponential calls Rust airmass_exponential with float64 precision.
func AirmassExponential(zenith, radius_ratio float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_airmass_exponential(C.double(zenith), C.double(radius_ratio), out, detail)
	})
}

// AirmassExponentialF32 calls Rust airmass_exponential with float32 precision.
func AirmassExponentialF32(zenith, radius_ratio float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_airmass_exponential_f32(C.float(zenith), C.float(radius_ratio), out, detail)
	})
}

// RefractionFromApparent calls Rust refraction_from_apparent with float64 precision.
func RefractionFromApparent(apparent_zenith, index float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_refraction_from_apparent(C.double(apparent_zenith), C.double(index), out, detail)
	})
}

// RefractionFromApparentF32 calls Rust refraction_from_apparent with float32 precision.
func RefractionFromApparentF32(apparent_zenith, index float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_refraction_from_apparent_f32(C.float(apparent_zenith), C.float(index), out, detail)
	})
}

// RefractionFromTrue calls Rust refraction_from_true with float64 precision.
func RefractionFromTrue(true_zenith, index float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_refraction_from_true(C.double(true_zenith), C.double(index), out, detail)
	})
}

// RefractionFromTrueF32 calls Rust refraction_from_true with float32 precision.
func RefractionFromTrueF32(true_zenith, index float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_refraction_from_true_f32(C.float(true_zenith), C.float(index), out, detail)
	})
}

// DifferentialRefraction calls Rust differential_refraction with float64 precision.
func DifferentialRefraction(true_zenith, index_1, index_2 float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_differential_refraction(C.double(true_zenith), C.double(index_1), C.double(index_2), out, detail)
	})
}

// DifferentialRefractionF32 calls Rust differential_refraction with float32 precision.
func DifferentialRefractionF32(true_zenith, index_1, index_2 float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_differential_refraction_f32(C.float(true_zenith), C.float(index_1), C.float(index_2), out, detail)
	})
}

// RefractionTanSeries calls Rust refraction_tan_series with float64 precision.
func RefractionTanSeries(apparent_zenith, a, b float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_refraction_tan_series(C.double(apparent_zenith), C.double(a), C.double(b), out, detail)
	})
}

// RefractionTanSeriesF32 calls Rust refraction_tan_series with float32 precision.
func RefractionTanSeriesF32(apparent_zenith, a, b float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_refraction_tan_series_f32(C.float(apparent_zenith), C.float(a), C.float(b), out, detail)
	})
}

// ZenithDistance calls Rust zenith_distance with float64 precision.
func ZenithDistance(hour_angle, declination, latitude float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_zenith_distance(C.double(hour_angle), C.double(declination), C.double(latitude), out, detail)
	})
}

// ZenithDistanceF32 calls Rust zenith_distance with float32 precision.
func ZenithDistanceF32(hour_angle, declination, latitude float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_zenith_distance_f32(C.float(hour_angle), C.float(declination), C.float(latitude), out, detail)
	})
}

// ParallacticAngle calls Rust parallactic_angle with float64 precision.
func ParallacticAngle(hour_angle, declination, latitude float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_parallactic_angle(C.double(hour_angle), C.double(declination), C.double(latitude), out, detail)
	})
}

// ParallacticAngleF32 calls Rust parallactic_angle with float32 precision.
func ParallacticAngleF32(hour_angle, declination, latitude float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_parallactic_angle_f32(C.float(hour_angle), C.float(declination), C.float(latitude), out, detail)
	})
}

// HourAngleAtZenithDistance calls Rust hour_angle_at_zenith_distance with float64 precision.
func HourAngleAtZenithDistance(zenith, declination, latitude float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_hour_angle_at_zenith_distance(C.double(zenith), C.double(declination), C.double(latitude), out, detail)
	})
}

// HourAngleAtZenithDistanceF32 calls Rust hour_angle_at_zenith_distance with float32 precision.
func HourAngleAtZenithDistanceF32(zenith, declination, latitude float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_hour_angle_at_zenith_distance_f32(C.float(zenith), C.float(declination), C.float(latitude), out, detail)
	})
}

// ObservedMagnitude calls Rust observed_magnitude with float64 precision.
func ObservedMagnitude(magnitude, coefficient, airmass float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_observed_magnitude(C.double(magnitude), C.double(coefficient), C.double(airmass), out, detail)
	})
}

// ObservedMagnitudeF32 calls Rust observed_magnitude with float32 precision.
func ObservedMagnitudeF32(magnitude, coefficient, airmass float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_observed_magnitude_f32(C.float(magnitude), C.float(coefficient), C.float(airmass), out, detail)
	})
}

// ExtraAtmosphericMagnitude calls Rust extra_atmospheric_magnitude with float64 precision.
func ExtraAtmosphericMagnitude(magnitude, coefficient, airmass float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_extra_atmospheric_magnitude(C.double(magnitude), C.double(coefficient), C.double(airmass), out, detail)
	})
}

// ExtraAtmosphericMagnitudeF32 calls Rust extra_atmospheric_magnitude with float32 precision.
func ExtraAtmosphericMagnitudeF32(magnitude, coefficient, airmass float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_extra_atmospheric_magnitude_f32(C.float(magnitude), C.float(coefficient), C.float(airmass), out, detail)
	})
}

// Transmission calls Rust transmission with float64 precision.
func Transmission(optical_depth, airmass float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_transmission(C.double(optical_depth), C.double(airmass), out, detail)
	})
}

// TransmissionF32 calls Rust transmission with float32 precision.
func TransmissionF32(optical_depth, airmass float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_transmission_f32(C.float(optical_depth), C.float(airmass), out, detail)
	})
}

// ExtinctionFromOpticalDepth calls Rust extinction_from_optical_depth with float64 precision.
func ExtinctionFromOpticalDepth(optical_depth float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_extinction_from_optical_depth(C.double(optical_depth), out, detail)
	})
}

// ExtinctionFromOpticalDepthF32 calls Rust extinction_from_optical_depth with float32 precision.
func ExtinctionFromOpticalDepthF32(optical_depth float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_extinction_from_optical_depth_f32(C.float(optical_depth), out, detail)
	})
}

// OpticalDepthFromExtinction calls Rust optical_depth_from_extinction with float64 precision.
func OpticalDepthFromExtinction(coefficient float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_optical_depth_from_extinction(C.double(coefficient), out, detail)
	})
}

// OpticalDepthFromExtinctionF32 calls Rust optical_depth_from_extinction with float32 precision.
func OpticalDepthFromExtinctionF32(coefficient float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_optical_depth_from_extinction_f32(C.float(coefficient), out, detail)
	})
}

// MagnitudeFromFluxRatio calls Rust magnitude_from_flux_ratio with float64 precision.
func MagnitudeFromFluxRatio(ratio float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_magnitude_from_flux_ratio(C.double(ratio), out, detail)
	})
}

// MagnitudeFromFluxRatioF32 calls Rust magnitude_from_flux_ratio with float32 precision.
func MagnitudeFromFluxRatioF32(ratio float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_magnitude_from_flux_ratio_f32(C.float(ratio), out, detail)
	})
}

// FluxRatioFromMagnitude calls Rust flux_ratio_from_magnitude with float64 precision.
func FluxRatioFromMagnitude(magnitude_difference float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_ratio_from_magnitude(C.double(magnitude_difference), out, detail)
	})
}

// FluxRatioFromMagnitudeF32 calls Rust flux_ratio_from_magnitude with float32 precision.
func FluxRatioFromMagnitudeF32(magnitude_difference float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_ratio_from_magnitude_f32(C.float(magnitude_difference), out, detail)
	})
}

// MagnitudeSum calls Rust magnitude_sum with float64 precision.
func MagnitudeSum(magnitude_1, magnitude_2 float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_magnitude_sum(C.double(magnitude_1), C.double(magnitude_2), out, detail)
	})
}

// MagnitudeSumF32 calls Rust magnitude_sum with float32 precision.
func MagnitudeSumF32(magnitude_1, magnitude_2 float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_magnitude_sum_f32(C.float(magnitude_1), C.float(magnitude_2), out, detail)
	})
}

// DistanceModulus calls Rust distance_modulus with float64 precision.
func DistanceModulus(distance_pc float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_distance_modulus(C.double(distance_pc), out, detail)
	})
}

// DistanceModulusF32 calls Rust distance_modulus with float32 precision.
func DistanceModulusF32(distance_pc float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_distance_modulus_f32(C.float(distance_pc), out, detail)
	})
}

// DistanceFromModulus calls Rust distance_from_modulus with float64 precision.
func DistanceFromModulus(modulus float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_distance_from_modulus(C.double(modulus), out, detail)
	})
}

// DistanceFromModulusF32 calls Rust distance_from_modulus with float32 precision.
func DistanceFromModulusF32(modulus float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_distance_from_modulus_f32(C.float(modulus), out, detail)
	})
}

// AbsoluteMagnitude calls Rust absolute_magnitude with float64 precision.
func AbsoluteMagnitude(magnitude, distance_pc float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_absolute_magnitude(C.double(magnitude), C.double(distance_pc), out, detail)
	})
}

// AbsoluteMagnitudeF32 calls Rust absolute_magnitude with float32 precision.
func AbsoluteMagnitudeF32(magnitude, distance_pc float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_absolute_magnitude_f32(C.float(magnitude), C.float(distance_pc), out, detail)
	})
}

// MagnitudePerPixel calls Rust magnitude_per_pixel with float64 precision.
func MagnitudePerPixel(surface_brightness, pixel_area float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_magnitude_per_pixel(C.double(surface_brightness), C.double(pixel_area), out, detail)
	})
}

// MagnitudePerPixelF32 calls Rust magnitude_per_pixel with float32 precision.
func MagnitudePerPixelF32(surface_brightness, pixel_area float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_magnitude_per_pixel_f32(C.float(surface_brightness), C.float(pixel_area), out, detail)
	})
}

// CountRate calls Rust count_rate with float64 precision.
func CountRate(magnitude, zero_point float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_count_rate(C.double(magnitude), C.double(zero_point), out, detail)
	})
}

// CountRateF32 calls Rust count_rate with float32 precision.
func CountRateF32(magnitude, zero_point float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_count_rate_f32(C.float(magnitude), C.float(zero_point), out, detail)
	})
}

// AbMagnitude calls Rust ab_magnitude with float64 precision.
func AbMagnitude(flux_density float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_ab_magnitude(C.double(flux_density), out, detail)
	})
}

// AbMagnitudeF32 calls Rust ab_magnitude with float32 precision.
func AbMagnitudeF32(flux_density float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_ab_magnitude_f32(C.float(flux_density), out, detail)
	})
}

// FluxDensityFromAb calls Rust flux_density_from_ab with float64 precision.
func FluxDensityFromAb(magnitude float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_density_from_ab(C.double(magnitude), out, detail)
	})
}

// FluxDensityFromAbF32 calls Rust flux_density_from_ab with float32 precision.
func FluxDensityFromAbF32(magnitude float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_density_from_ab_f32(C.float(magnitude), out, detail)
	})
}

// StMagnitude calls Rust st_magnitude with float64 precision.
func StMagnitude(flux_density float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_st_magnitude(C.double(flux_density), out, detail)
	})
}

// StMagnitudeF32 calls Rust st_magnitude with float32 precision.
func StMagnitudeF32(flux_density float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_st_magnitude_f32(C.float(flux_density), out, detail)
	})
}

// FluxDensityFromSt calls Rust flux_density_from_st with float64 precision.
func FluxDensityFromSt(magnitude float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_density_from_st(C.double(magnitude), out, detail)
	})
}

// FluxDensityFromStF32 calls Rust flux_density_from_st with float32 precision.
func FluxDensityFromStF32(magnitude float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_density_from_st_f32(C.float(magnitude), out, detail)
	})
}

// FluxNuFromLambda calls Rust flux_nu_from_lambda with float64 precision.
func FluxNuFromLambda(flux_density, wavelength float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_nu_from_lambda(C.double(flux_density), C.double(wavelength), out, detail)
	})
}

// FluxNuFromLambdaF32 calls Rust flux_nu_from_lambda with float32 precision.
func FluxNuFromLambdaF32(flux_density, wavelength float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_nu_from_lambda_f32(C.float(flux_density), C.float(wavelength), out, detail)
	})
}

// FluxLambdaFromNu calls Rust flux_lambda_from_nu with float64 precision.
func FluxLambdaFromNu(flux_density, wavelength float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_lambda_from_nu(C.double(flux_density), C.double(wavelength), out, detail)
	})
}

// FluxLambdaFromNuF32 calls Rust flux_lambda_from_nu with float32 precision.
func FluxLambdaFromNuF32(flux_density, wavelength float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_flux_lambda_from_nu_f32(C.float(flux_density), C.float(wavelength), out, detail)
	})
}

// PlateScale calls Rust plate_scale with float64 precision.
func PlateScale(focal_length float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_plate_scale(C.double(focal_length), out, detail)
	})
}

// PlateScaleF32 calls Rust plate_scale with float32 precision.
func PlateScaleF32(focal_length float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_plate_scale_f32(C.float(focal_length), out, detail)
	})
}

// AngularSize calls Rust angular_size with float64 precision.
func AngularSize(size, focal_length float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_angular_size(C.double(size), C.double(focal_length), out, detail)
	})
}

// AngularSizeF32 calls Rust angular_size with float32 precision.
func AngularSizeF32(size, focal_length float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_angular_size_f32(C.float(size), C.float(focal_length), out, detail)
	})
}

// SizeFromAngle calls Rust size_from_angle with float64 precision.
func SizeFromAngle(angle, focal_length float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_size_from_angle(C.double(angle), C.double(focal_length), out, detail)
	})
}

// SizeFromAngleF32 calls Rust size_from_angle with float32 precision.
func SizeFromAngleF32(angle, focal_length float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_size_from_angle_f32(C.float(angle), C.float(focal_length), out, detail)
	})
}

// FocalPlaneAngle calls Rust focal_plane_angle with float64 precision.
func FocalPlaneAngle(offset, focal_length float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_focal_plane_angle(C.double(offset), C.double(focal_length), out, detail)
	})
}

// FocalPlaneAngleF32 calls Rust focal_plane_angle with float32 precision.
func FocalPlaneAngleF32(offset, focal_length float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_focal_plane_angle_f32(C.float(offset), C.float(focal_length), out, detail)
	})
}

// FocalPlaneOffset calls Rust focal_plane_offset with float64 precision.
func FocalPlaneOffset(angle, focal_length float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_focal_plane_offset(C.double(angle), C.double(focal_length), out, detail)
	})
}

// FocalPlaneOffsetF32 calls Rust focal_plane_offset with float32 precision.
func FocalPlaneOffsetF32(angle, focal_length float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_focal_plane_offset_f32(C.float(angle), C.float(focal_length), out, detail)
	})
}

// DiffractionLimit calls Rust diffraction_limit with float64 precision.
func DiffractionLimit(wavelength, aperture float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_diffraction_limit(C.double(wavelength), C.double(aperture), out, detail)
	})
}

// DiffractionLimitF32 calls Rust diffraction_limit with float32 precision.
func DiffractionLimitF32(wavelength, aperture float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_diffraction_limit_f32(C.float(wavelength), C.float(aperture), out, detail)
	})
}

// SignalToNoise calls Rust signal_to_noise with float64 precision.
func SignalToNoise(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_signal_to_noise(C.double(source_rate), C.double(sky_rate), C.double(dark_rate), C.double(read_noise), C.double(pixels), C.double(exposure), out, detail)
	})
}

// SignalToNoiseF32 calls Rust signal_to_noise with float32 precision.
func SignalToNoiseF32(source_rate, sky_rate, dark_rate, read_noise, pixels, exposure float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_signal_to_noise_f32(C.float(source_rate), C.float(sky_rate), C.float(dark_rate), C.float(read_noise), C.float(pixels), C.float(exposure), out, detail)
	})
}

// ExposureTime calls Rust exposure_time with float64 precision.
func ExposureTime(snr, source_rate, sky_rate, dark_rate, read_noise, pixels float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_exposure_time(C.double(snr), C.double(source_rate), C.double(sky_rate), C.double(dark_rate), C.double(read_noise), C.double(pixels), out, detail)
	})
}

// ExposureTimeF32 calls Rust exposure_time with float32 precision.
func ExposureTimeF32(snr, source_rate, sky_rate, dark_rate, read_noise, pixels float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_exposure_time_f32(C.float(snr), C.float(source_rate), C.float(sky_rate), C.float(dark_rate), C.float(read_noise), C.float(pixels), out, detail)
	})
}

// LimitingSourceRate calls Rust limiting_source_rate with float64 precision.
func LimitingSourceRate(snr, exposure, sky_rate, dark_rate, read_noise, pixels float64) (float64, error) {
	return call[float64](func(out *C.double, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_limiting_source_rate(C.double(snr), C.double(exposure), C.double(sky_rate), C.double(dark_rate), C.double(read_noise), C.double(pixels), out, detail)
	})
}

// LimitingSourceRateF32 calls Rust limiting_source_rate with float32 precision.
func LimitingSourceRateF32(snr, exposure, sky_rate, dark_rate, read_noise, pixels float32) (float32, error) {
	return call[float32](func(out *C.float, detail *C.rm_astroobs_error_detail) C.int32_t {
		return C.rm_astroobs_limiting_source_rate_f32(C.float(snr), C.float(exposure), C.float(sky_rate), C.float(dark_rate), C.float(read_noise), C.float(pixels), out, detail)
	})
}

// LangleyFit fits magnitudes against airmass through Rust, copying slices into C scalar storage.
func LangleyFit(airmass, magnitude []float64) (astroobs.LineFit[float64], error) {
	a, m := cSlice[double](airmass), cSlice[double](magnitude)
	var out C.rm_astroobs_line_fit
	var detail C.rm_astroobs_error_detail
	code := C.rm_astroobs_langley_fit(&a[0], C.size_t(len(airmass)), &m[0], C.size_t(len(magnitude)), &out, &detail)
	return astroobs.LineFit[float64]{Slope: float64(out.slope), Intercept: float64(out.intercept)}, callError(code, &detail)
}

// LangleyFitF32 fits magnitudes against airmass through Rust, copying slices into C scalar storage.
func LangleyFitF32(airmass, magnitude []float32) (astroobs.LineFit[float32], error) {
	a, m := cSlice[float](airmass), cSlice[float](magnitude)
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
