package astroobs

// LineFit is y=Intercept+Slope*x; construction cannot fail. For Langley fits,
// Slope is magnitudes per airmass; Intercept is magnitudes above the atmosphere.
type LineFit[T Float] struct{ Slope, Intercept T }
