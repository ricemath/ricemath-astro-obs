package astroobs

// LineFit is the plain-data line y = Intercept + Slope*x; construction cannot fail.
// For a Langley fit, Slope is magnitudes per airmass and Intercept is magnitudes.
type LineFit[T Float] struct {
	// Slope is dy/dx, in output units per input unit.
	Slope T
	// Intercept is y at x = 0, in output units.
	Intercept T
}
