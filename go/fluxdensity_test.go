package astroobs

import (
	"errors"
	"math"
	"testing"
)

func TestAbMagnitudeFluxDensityReplay(t *testing.T) {
	fluxReplay[float64](t)
	fluxReplay[float32](t)
}

func fluxReplay[T Float](t *testing.T) {
	t.Helper()
	check := func(name string, rows, errorRows int) func(replayReport, error) {
		return func(r replayReport, err error) {
			t.Helper()
			t.Logf("%s %T: %+v", name, T(0), r)
			reject(t, err != nil || r.Rows != rows || r.ErrorRows != errorRows, "%s: %v; %+v", name, err, r)
		}
	}
	check("ab_magnitude", 10, 4)(replay1("ab_magnitude", AbMagnitude[T]))
	check("flux_density_from_ab", 10, 3)(replay1("flux_density_from_ab", FluxDensityFromAb[T]))
	check("st_magnitude", 8, 4)(replay1("st_magnitude", StMagnitude[T]))
	check("flux_density_from_st", 8, 3)(replay1("flux_density_from_st", FluxDensityFromSt[T]))
	check("flux_nu_from_lambda", 19, 7)(replay2("flux_nu_from_lambda", FluxNuFromLambda[T]))
	check("flux_lambda_from_nu", 23, 7)(replay2("flux_lambda_from_nu", FluxLambdaFromNu[T]))
}

func TestFluxDensityFromAbFluxDensityFromStPairsAreInverse(t *testing.T) {
	for _, pair := range []struct {
		name            string
		magnitude, flux func(float64) (float64, error)
		values          []float64
	}{
		{"AB", AbMagnitude[float64], FluxDensityFromAb[float64], []float64{1e-6, 1, 3631}},
		{"ST", StMagnitude[float64], FluxDensityFromSt[float64], []float64{1e-17, 3.6e-9}},
	} {
		for _, f := range pair.values {
			back := must(pair.flux(must(pair.magnitude(f))))
			reject(t, math.Abs(back-f) > 32*epsilon[float64]()*f, "%s f=%g: %g", pair.name, f, back)
			m, m10 := must(pair.magnitude(f)), must(pair.magnitude(f*10))
			// Bound the subtraction by the magnitudes: Go Log10 can differ from Rust libm.
			bound := 16 * epsilon[float64]() * math.Max(1, math.Max(math.Abs(m), math.Abs(m10)))
			reject(t, math.Abs(m-m10-2.5) > bound, "%s tenfold f=%g: %g %g", pair.name, f, m, m10)
		}
	}
	for _, f := range []float64{-2e-16, -0.5, 0, 1e-6, 1, 3631} {
		for _, l := range []float64{1, 912, 5500, 22000, 1e8} {
			back := must(FluxLambdaFromNu(must(FluxNuFromLambda(f, l)), l))
			reject(t, math.Abs(back-f) > 8*epsilon[float64]()*math.Abs(f), "f=%g l=%g: %g", f, l, back)
		}
	}
}

func TestAbMagnitudeNearZeroAndFluxNuFromLambdaNegative(t *testing.T) {
	reject(t, math.Abs(must(AbMagnitude(3630.78))) > 1e-5, "AB zero point")
	reject(t, must(FluxNuFromLambda(-2e-16, 5500)) >= 0, "negative wavelength density")
	reject(t, must(FluxLambdaFromNu(-0.5, 5500)) >= 0, "negative frequency density")
}

func TestAbMagnitudeInputErrorsAndFluxDensityFromAbOverflow(t *testing.T) {
	fluxErrors[float64](t)
	fluxErrors[float32](t)
}

func fluxErrors[T Float](t *testing.T) {
	t.Helper()
	nan, inf := T(math.NaN()), T(math.Inf(1))
	for _, bad := range []T{0, -1, nan, inf, -inf} {
		for _, f := range []func(T) (T, error){AbMagnitude[T], StMagnitude[T]} {
			_, err := f(bad)
			assertFluxInput(t, err, "flux_density")
		}
	}
	for _, f := range []func(T, T) (T, error){FluxNuFromLambda[T], FluxLambdaFromNu[T]} {
		_, err := f(1, -1)
		assertFluxInput(t, err, "wavelength")
		_, err = f(nan, -1)
		assertFluxInput(t, err, "flux_density")
	}
	for _, f := range []func(T) (T, error){FluxDensityFromAb[T], FluxDensityFromSt[T]} {
		for _, bad := range []T{nan, inf, -inf} {
			_, err := f(bad)
			assertFluxInput(t, err, "magnitude")
		}
		_, err := f(-800)
		reject(t, !errors.Is(err, ErrNoValue), "overflow: %v", err)
	}
	maximum := T(math.MaxFloat32)
	if !is32[T]() {
		maximum = fromF64[T](math.MaxFloat64)
	}
	_, err := FluxNuFromLambda(maximum, maximum)
	reject(t, !errors.Is(err, ErrNoValue), "conversion overflow: %v", err)
}

func assertFluxInput(t *testing.T, err error, name string) {
	t.Helper()
	var input *InvalidInputError
	reject(t, !errors.As(err, &input) || input.Name != name, "want InvalidInput:%s, got %v", name, err)
}
