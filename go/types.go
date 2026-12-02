package astroobs

// LineFit is y = Intercept + Slope*x; its plain-data construction cannot fail.
// Slope is dy/dx (magnitudes per airmass for Langley fits); Intercept is y at x=0
// (magnitudes above the atmosphere for Langley fits).
type LineFit[T Float] struct{ Slope, Intercept T }
