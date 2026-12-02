package astroobs

import (
	"errors"
	"math"
	"testing"
)

func TestPlateScaleReplay(t *testing.T) { plateReplay[float64](t); plateReplay[float32](t) }
func plateReplay[T Float](t *testing.T) {
	t.Helper()
	r, err := replay1("plate_scale", PlateScale[T])
	t.Logf("plate_scale %T: %+v", T(0), r)
	reject(t, err != nil || r.Rows != 8 || r.ErrorRows != 4, "%v: %+v", err, r)
	for _, tc := range []struct {
		name         string
		f            func(T, T) (T, error)
		rows, errors int
	}{
		{"angular_size", AngularSize[T], 22, 7},
		{"size_from_angle", SizeFromAngle[T], 21, 7},
		{"focal_plane_angle", FocalPlaneAngle[T], 17, 7},
		{"focal_plane_offset", FocalPlaneOffset[T], 21, 7},
		{"diffraction_limit", DiffractionLimit[T], 20, 10},
	} {
		r, err := replay2(tc.name, tc.f)
		t.Logf("%s %T: %+v", tc.name, T(0), r)
		reject(t, err != nil || r.Rows != tc.rows || r.ErrorRows != tc.errors, "%s: %v %+v", tc.name, err, r)
	}
}

func TestAngularSizeFocalPlaneAngleInversePairs(t *testing.T) {
	plateInverse[float64](t)
	plateInverse[float32](t)
}

func plateInverse[T Float](t *testing.T) {
	t.Helper()
	for _, s := range []T{1e-6, 36, 2000} {
		back := must(SizeFromAngle(must(AngularSize(s, T(2000))), T(2000)))
		reject(t, abs(back-s) > 16*epsilon[T]()*s, "size %g: %g", s, back)
	}
	for _, o := range []T{-50, 10} {
		back := must(FocalPlaneOffset(must(FocalPlaneAngle(o, T(2000))), T(2000)))
		reject(t, abs(back-o) > 16*epsilon[T]()*abs(o), "offset %g: %g", o, back)
	}
}

func TestPlateScaleAngularSizeSmallAngleAndAxisScale(t *testing.T) {
	reject(t, math.Abs(must(AngularSize(1e-6, 1.0))-1e-6) > 1e-18, "small angle")
	for _, f := range []float64{1, 2000} {
		reject(t, math.Float64bits(must(PlateScale(f))) != math.Float64bits(1/f), "axis scale")
	}
}

func TestDiffractionLimitSmallAngleAndNoRing(t *testing.T) {
	expected := 1.2196698912665045 * 5.5e-7 / 8.2
	reject(t, math.Abs(must(DiffractionLimit(5.5e-7, 8.2))-expected) > 1e-12*expected, "small angle")
	_, err := DiffractionLimit(0.21, 0.1)
	reject(t, !errors.Is(err, ErrNoValue), "no ring: %v", err)
}

func TestPlateScaleInputErrorsFollowArgumentOrder(t *testing.T) {
	for _, bad := range []float64{0, -1, math.NaN(), math.Inf(1), math.Inf(-1)} {
		_, err := PlateScale(bad)
		checkInvalid(t, err, "focal_length")
	}
	for _, tc := range []struct {
		f    func(float64, float64) (float64, error)
		a    float64
		name string
	}{
		{AngularSize[float64], -1, "size"},
		{SizeFromAngle[float64], math.NaN(), "angle"},
		{FocalPlaneAngle[float64], math.Inf(1), "offset"},
		{FocalPlaneOffset[float64], math.NaN(), "angle"},
		{FocalPlaneOffset[float64], -math.Pi / 2, "angle"},
		{FocalPlaneOffset[float64], math.Pi / 2, "angle"},
		{DiffractionLimit[float64], 0, "wavelength"},
	} {
		_, err := tc.f(tc.a, 0)
		checkInvalid(t, err, tc.name)
	}
}
