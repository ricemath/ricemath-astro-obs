package astroobs_test

import (
	"fmt"

	astroobs "ricemath.com/astro-obs"
)

func ExampleDustExtinctionRatio() {
	r, err := astroobs.DustExtinctionRatio(astroobs.Ccm89, 0.5, 3.1)
	fmt.Println(r, err)
	// Output: 1.1222468788993019 <nil>
}

func ExampleDustExtinctionMagnitude() {
	a, err := astroobs.DustExtinctionMagnitude(astroobs.Ccm89, 0.5, 3.1, 0.3)
	fmt.Println(a, err)
	// Output: 1.0436895973763507 <nil>
}

func ExampleAirWavelengthFromVacuum() {
	w, err := astroobs.AirWavelengthFromVacuum(&astroobs.AirCiddor1996, 5000.0)
	fmt.Println(w, err)
	// Output: 4998.605519970397 <nil>
}

func ExampleVelocityFromRedshift() {
	v, err := astroobs.VelocityFromRedshift(astroobs.Optical, 0.1)
	fmt.Println(v, err)
	// Output: 29979.2458 <nil>
}

func ExampleKCorrectionPowerLaw() {
	k, err := astroobs.KCorrectionPowerLaw(0.5, 0.0)
	fmt.Println(k, err)
	// Output: -0.44022814763920315 <nil>
}
