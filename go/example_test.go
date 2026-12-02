package astroobs_test

import (
	"errors"
	"fmt"

	astroobs "github.com/ricemath/ricemath-astro-obs-rust/go"
)

func ExampleAirmassPlaneParallel() {
	// docs:start
	airmass, err := astroobs.AirmassPlaneParallel(0.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("airmass_plane_parallel: %.10g\n", airmass)
	// docs:end

	// Output:
	// airmass_plane_parallel: 1
}

func ExampleAirmassExponential() {
	airmass, err := astroobs.AirmassExponential(0.0, 1.0)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("airmass_exponential: %.10g\n", airmass)
	// Output:
	// airmass_exponential: 1
}

func ExampleAbMagnitude() {
	magnitude, err := astroobs.AbMagnitude(1e-9)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("ab_magnitude: %.10g\n", magnitude)
	// Output:
	// ab_magnitude: 31.4
}

func ExampleMagnitudeFromFluxRatio() {
	magnitude, err := astroobs.MagnitudeFromFluxRatio(1e-30)
	if err != nil {
		fmt.Printf("error: %v\n", err)
		return
	}
	fmt.Printf("magnitude_from_flux_ratio: %.10g\n", magnitude)
	// Output:
	// magnitude_from_flux_ratio: 75
}

func Example_errors() {
	// docs:start
	_, err := astroobs.AirmassPlaneParallel(-0.1)
	fmt.Printf("invalid input: %t\n", errors.Is(err, astroobs.ErrInvalidInput))
	var detail *astroobs.InvalidInputError
	if errors.As(err, &detail) {
		fmt.Printf("field: %s\nreason: %s\n", detail.Name, detail.Reason)
	}
	fmt.Printf("error: %v\n", err)
	// docs:end

	// Output:
	// invalid input: true
	// field: zenith
	// reason: must be finite, at least 0 and less than pi/2
	// error: invalid input zenith: must be finite, at least 0 and less than pi/2
}
