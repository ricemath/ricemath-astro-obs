package astroobs

import "math"

// The U and Propagate forms of the flux density, plate scale and signal-to-noise functions. They use the shared
// core of uncertain_photometry.go. Value bits are those of the plain call; the standard deviation comes from the
// exact partial derivatives, calculated in float64. A Propagate form keeps a derivative that is not finite as an
// error; a U form leaves it out when its input is exact (the tolerant copy of the spec).

const (
	jyPerFlambdaA2 = 1e13 / 299792458
	airyFirstZero  = 1.2196698912665045
)

func rateLimits(names ...string) []limit {
	out := make([]limit, len(names))
	for i, n := range names {
		out[i] = positiveLimit(n)
	}
	return out
}

// tolerantForm returns a copy of s that leaves out a derivative that is not finite when its input is exact.
func tolerantForm(s *uSpec) *uSpec {
	c := *s
	c.tolerant = true
	return &c
}

// uInputs splits measured inputs into the value and standard deviation slices of the shared core.
func uInputs[T Float](in ...Measured[T]) (value, stdDev []float64) {
	value, stdDev = make([]float64, len(in)), make([]float64, len(in))
	for i, m := range in {
		value[i], stdDev[i] = float64(m.value), float64(m.stdDev)
	}
	return value, stdDev
}

// diffractionEdge gives the near_limit warning of the wavelength when 1.22 lambda / D + 2 sigma leaves the domain.
func diffractionEdge(value, stdDev []float64) *Warning {
	sine := airyFirstZero * (value[0] / value[1])
	spread := math.Abs(airyFirstZero/value[1])*stdDev[0] + math.Abs(airyFirstZero*value[0]/(value[1]*value[1]))*stdDev[1]
	if sine+2*spread > 1 {
		return &Warning{Kind: WarningNearLimit, Input: "wavelength"}
	}
	return nil
}

// snrDerivatives: d(signal to noise) by source rate, sky rate, dark rate, squared read noise, pixels, exposure.
func snrDerivatives(s, sky, dark, q, p, t float64) [6]float64 {
	variance := float64(s*t) + float64(p*(float64((sky+dark)*t)+q))
	w := variance * math.Sqrt(variance)
	e := s * t * p * t / (2 * w)
	return [6]float64{
		t * (2*variance - s*t) / (2 * w),
		-e,
		-e,
		-s * t * p / (2 * w),
		-s * t * (float64((sky+dark)*t) + q) / (2 * w),
		s * (2*variance - t*(s+p*(sky+dark))) / (2 * w),
	}
}

// exposureDerivatives: d(exposure time) by ratio, source rate, sky rate, dark rate, squared read noise, pixels.
func exposureDerivatives(r, s, sky, dark, q, p, t float64) [6]float64 {
	a := r * r * (s + p*(sky+dark))
	h := math.Hypot(a, 2*s*r*math.Sqrt(p*q))
	r2 := r * r
	return [6]float64{
		(float64(2*r*(s+p*(sky+dark))*t) + 2*r*p*q) / h,
		-(float64(2*s*t*t) - r2*t) / h,
		r2 * p * t / h,
		r2 * p * t / h,
		r2 * p / h,
		(float64(r2*(sky+dark)*t) + r2*q) / h,
	}
}

// limitingDerivatives: d(limiting source rate) by ratio, exposure, sky rate, dark rate, squared read noise, pixels.
func limitingDerivatives(r, t, sky, dark, q, p, x float64) [6]float64 {
	n := p * (float64((sky+dark)*t) + q)
	h := math.Hypot(r, 2*math.Sqrt(n))
	kk := r / (h * t)
	return [6]float64{
		(float64(2*r) + h + r*r/h) / (2 * t),
		-x/t + kk*p*(sky+dark),
		kk * p * t,
		kk * p * t,
		kk * p,
		kk * (float64((sky+dark)*t) + q),
	}
}

// noiseGradient turns the six derivatives (squared read noise at index noise) into the gradient by read noise.
func noiseGradient(g [6]float64, noise int, rd float64) []float64 {
	out := append([]float64(nil), g[:noise]...)
	out = append(out, 2*rd*g[noise])
	return append(out, g[noise+1:]...)
}

// ccdGradient turns the six derivatives into the gradient of the CCD forms (read noise, digitization noise,
// pixels and sky pixels replace the read noise and pixels of the simple forms).
func ccdGradient(g [6]float64, noise int, rd, dg, p, sp float64) []float64 {
	m, m2 := 1+2*p/sp, -p*p/(sp*sp)
	out := append([]float64(nil), g[:noise]...)
	out = append(out, 2*rd*g[noise], 2*dg*g[noise], g[noise+1]*m, g[noise+1]*m2)
	return append(out, g[noise+2:]...)
}

var (
	specAbMagnitude = &uSpec{
		[]limit{positiveLimit("flux_density")},
		false,
		func(v []float64) (float64, error) { return AbMagnitude(v[0]) },
		func(v []float64, _ float64) []float64 { return []float64{-2.5 / (v[0] * magLn)} },
	}
	specFluxDensityFromAb = &uSpec{
		[]limit{anyLimit("magnitude")},
		false,
		func(v []float64) (float64, error) { return FluxDensityFromAb(v[0]) },
		func(_ []float64, x float64) []float64 { return []float64{-magC * x} },
	}
	specStMagnitude = &uSpec{
		[]limit{positiveLimit("flux_density")},
		false,
		func(v []float64) (float64, error) { return StMagnitude(v[0]) },
		func(v []float64, _ float64) []float64 { return []float64{-2.5 / (v[0] * magLn)} },
	}
	specFluxDensityFromSt = &uSpec{
		[]limit{anyLimit("magnitude")},
		false,
		func(v []float64) (float64, error) { return FluxDensityFromSt(v[0]) },
		func(_ []float64, x float64) []float64 { return []float64{-magC * x} },
	}
	specFluxNuFromLambda = &uSpec{
		[]limit{anyLimit("flux_density"), positiveLimit("wavelength")},
		false,
		func(v []float64) (float64, error) { return FluxNuFromLambda(v[0], v[1]) },
		func(v []float64, _ float64) []float64 {
			return []float64{v[1] * v[1] * jyPerFlambdaA2, 2 * v[0] * v[1] * jyPerFlambdaA2}
		},
	}
	specFluxLambdaFromNu = &uSpec{
		[]limit{anyLimit("flux_density"), positiveLimit("wavelength")},
		false,
		func(v []float64) (float64, error) { return FluxLambdaFromNu(v[0], v[1]) },
		func(v []float64, _ float64) []float64 {
			return []float64{1 / (v[1] * v[1] * jyPerFlambdaA2), -2 * v[0] / (v[1] * v[1] * v[1] * jyPerFlambdaA2)}
		},
	}
	tolFluxNuFromLambda = tolerantForm(specFluxNuFromLambda)
	tolFluxLambdaFromNu = tolerantForm(specFluxLambdaFromNu)

	specPlateScale = &uSpec{
		[]limit{positiveLimit("focal_length")},
		false,
		func(v []float64) (float64, error) { return PlateScale(v[0]) },
		func(v []float64, _ float64) []float64 { return []float64{-1 / (v[0] * v[0])} },
	}
	specAngularSize = &uSpec{
		[]limit{positiveLimit("size"), positiveLimit("focal_length")},
		false,
		func(v []float64) (float64, error) { return AngularSize(v[0], v[1]) },
		func(v []float64, _ float64) []float64 {
			w := v[0] / (v[1] + v[1])
			d := 1 + w*w
			return []float64{1 / (v[1] * d), -v[0] / (v[1] * v[1] * d)}
		},
	}
	specSizeFromAngle = &uSpec{
		[]limit{{name: "angle", lo: 0, hi: math.Pi}, positiveLimit("focal_length")},
		false,
		func(v []float64) (float64, error) { return SizeFromAngle(v[0], v[1]) },
		func(v []float64, _ float64) []float64 {
			t := math.Tan(v[0] * 0.5)
			return []float64{v[1] * (1 + t*t), 2 * t}
		},
	}
	specFocalPlaneAngle = &uSpec{
		[]limit{anyLimit("offset"), positiveLimit("focal_length")},
		false,
		func(v []float64) (float64, error) { return FocalPlaneAngle(v[0], v[1]) },
		func(v []float64, _ float64) []float64 {
			d := float64(v[0]*v[0]) + float64(v[1]*v[1])
			return []float64{v[1] / d, -v[0] / d}
		},
	}
	specFocalPlaneOffset = &uSpec{
		[]limit{{name: "angle", lo: -math.Pi / 2, hi: math.Pi / 2}, positiveLimit("focal_length")},
		false,
		func(v []float64) (float64, error) { return FocalPlaneOffset(v[0], v[1]) },
		func(v []float64, _ float64) []float64 {
			t := math.Tan(v[0])
			return []float64{v[1] * (1 + t*t), t}
		},
	}
	specDiffractionLimit = &uSpec{
		rateLimits("wavelength", "aperture"),
		false,
		func(v []float64) (float64, error) { return DiffractionLimit(v[0], v[1]) },
		func(v []float64, _ float64) []float64 {
			r := sqrtComplement(airyFirstZero * (v[0] / v[1]))
			return []float64{(airyFirstZero / v[1]) / r, -(airyFirstZero * v[0] / (v[1] * v[1])) / r}
		},
	}
	tolPlateScale       = tolerantForm(specPlateScale)
	tolAngularSize      = tolerantForm(specAngularSize)
	tolSizeFromAngle    = tolerantForm(specSizeFromAngle)
	tolFocalPlaneAngle  = tolerantForm(specFocalPlaneAngle)
	tolFocalPlaneOffset = tolerantForm(specFocalPlaneOffset)
	tolDiffractionLimit = tolerantForm(specDiffractionLimit)
	snrNames            = []string{"source_rate", "sky_rate", "dark_rate", "read_noise", "pixels", "exposure"}
	snrCcdNames         = []string{"source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels", "exposure"}
	exposureNames       = []string{"snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "pixels"}
	exposureCcdNames    = []string{"snr", "source_rate", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels"}
	limitingNames       = []string{"snr", "exposure", "sky_rate", "dark_rate", "read_noise", "pixels"}
	limitingCcdNames    = []string{"snr", "exposure", "sky_rate", "dark_rate", "read_noise", "digitization_noise", "pixels", "sky_pixels"}
	specSignalToNoise   = snrSpec(snrNames, func(v []float64) (float64, error) { return SignalToNoise(v[0], v[1], v[2], v[3], v[4], v[5]) }, func(v []float64, _ float64) []float64 {
		return noiseGradient(snrDerivatives(v[0], v[1], v[2], v[3]*v[3], v[4], v[5]), 3, v[3])
	})
	specExposureTime = snrSpec(exposureNames, func(v []float64) (float64, error) { return ExposureTime(v[0], v[1], v[2], v[3], v[4], v[5]) }, func(v []float64, x float64) []float64 {
		return noiseGradient(exposureDerivatives(v[0], v[1], v[2], v[3], v[4]*v[4], v[5], x), 4, v[4])
	})
	specLimitingSourceRate = snrSpec(limitingNames, func(v []float64) (float64, error) { return LimitingSourceRate(v[0], v[1], v[2], v[3], v[4], v[5]) }, func(v []float64, x float64) []float64 {
		return noiseGradient(limitingDerivatives(v[0], v[1], v[2], v[3], v[4]*v[4], v[5], x), 4, v[4])
	})
	specSignalToNoiseCcd = snrSpec(snrCcdNames, func(v []float64) (float64, error) {
		return SignalToNoiseCcd(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
	}, func(v []float64, _ float64) []float64 {
		n := v[5] * (1 + v[5]/v[6])
		return ccdGradient(snrDerivatives(v[0], v[1], v[2], float64(v[3]*v[3])+float64(v[4]*v[4]), n, v[7]), 3, v[3], v[4], v[5], v[6])
	})
	specExposureTimeCcd = snrSpec(exposureCcdNames, func(v []float64) (float64, error) {
		return ExposureTimeCcd(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
	}, func(v []float64, x float64) []float64 {
		n := v[6] * (1 + v[6]/v[7])
		return ccdGradient(exposureDerivatives(v[0], v[1], v[2], v[3], float64(v[4]*v[4])+float64(v[5]*v[5]), n, x), 4, v[4], v[5], v[6], v[7])
	})
	specLimitingSourceRateCcd = snrSpec(limitingCcdNames, func(v []float64) (float64, error) {
		return LimitingSourceRateCcd(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7])
	}, func(v []float64, x float64) []float64 {
		n := v[6] * (1 + v[6]/v[7])
		return ccdGradient(limitingDerivatives(v[0], v[1], v[2], v[3], float64(v[4]*v[4])+float64(v[5]*v[5]), n, x), 4, v[4], v[5], v[6], v[7])
	})
	tolSignalToNoise         = tolerantForm(specSignalToNoise)
	tolExposureTime          = tolerantForm(specExposureTime)
	tolLimitingSourceRate    = tolerantForm(specLimitingSourceRate)
	tolSignalToNoiseCcd      = tolerantForm(specSignalToNoiseCcd)
	tolExposureTimeCcd       = tolerantForm(specExposureTimeCcd)
	tolLimitingSourceRateCcd = tolerantForm(specLimitingSourceRateCcd)
)

// snrSpec builds the spec of a signal-to-noise function: every input is at least 0.
func snrSpec(names []string, plain func([]float64) (float64, error), grad func([]float64, float64) []float64) *uSpec {
	return &uSpec{rateLimits(names...), false, plain, grad}
}

// AbMagnitudePropagate returns the AB magnitude with its gradient; the input is flux_density.
func AbMagnitudePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specAbMagnitude.run(value, stdDev, corr)
}

// AbMagnitudeU returns the AB magnitude with its standard deviation.
func AbMagnitudeU[T Float](fluxDensity Measured[T]) (Uncertain[T], error) {
	x, err := AbMagnitude(fluxDensity.value)
	return uForm(specAbMagnitude, x, err, fluxDensity)
}

// FluxDensityFromAbPropagate returns the flux density of an AB magnitude with its gradient; the input is magnitude.
func FluxDensityFromAbPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specFluxDensityFromAb.run(value, stdDev, corr)
}

// FluxDensityFromAbU returns the flux density of an AB magnitude with its standard deviation.
func FluxDensityFromAbU[T Float](magnitude Measured[T]) (Uncertain[T], error) {
	x, err := FluxDensityFromAb(magnitude.value)
	return uForm(specFluxDensityFromAb, x, err, magnitude)
}

// StMagnitudePropagate returns the ST magnitude with its gradient; the input is flux_density.
func StMagnitudePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specStMagnitude.run(value, stdDev, corr)
}

// StMagnitudeU returns the ST magnitude with its standard deviation.
func StMagnitudeU[T Float](fluxDensity Measured[T]) (Uncertain[T], error) {
	x, err := StMagnitude(fluxDensity.value)
	return uForm(specStMagnitude, x, err, fluxDensity)
}

// FluxDensityFromStPropagate returns the flux density of an ST magnitude with its gradient; the input is magnitude.
func FluxDensityFromStPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specFluxDensityFromSt.run(value, stdDev, corr)
}

// FluxDensityFromStU returns the flux density of an ST magnitude with its standard deviation.
func FluxDensityFromStU[T Float](magnitude Measured[T]) (Uncertain[T], error) {
	x, err := FluxDensityFromSt(magnitude.value)
	return uForm(specFluxDensityFromSt, x, err, magnitude)
}

// FluxNuFromLambdaPropagate returns the flux density per frequency with its gradient; inputs are flux_density, wavelength.
func FluxNuFromLambdaPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specFluxNuFromLambda.run(value, stdDev, corr)
}

// FluxNuFromLambdaU returns the flux density per frequency with its standard deviation.
func FluxNuFromLambdaU[T Float](fluxDensity, wavelength Measured[T]) (Uncertain[T], error) {
	x, err := FluxNuFromLambda(fluxDensity.value, wavelength.value)
	return uForm(tolFluxNuFromLambda, x, err, fluxDensity, wavelength)
}

// FluxLambdaFromNuPropagate returns the flux density per wavelength with its gradient; inputs are flux_density, wavelength.
func FluxLambdaFromNuPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specFluxLambdaFromNu.run(value, stdDev, corr)
}

// FluxLambdaFromNuU returns the flux density per wavelength with its standard deviation.
func FluxLambdaFromNuU[T Float](fluxDensity, wavelength Measured[T]) (Uncertain[T], error) {
	x, err := FluxLambdaFromNu(fluxDensity.value, wavelength.value)
	return uForm(tolFluxLambdaFromNu, x, err, fluxDensity, wavelength)
}

// PlateScalePropagate returns the plate scale with its gradient; the input is focal_length.
func PlateScalePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specPlateScale.run(value, stdDev, corr)
}

// PlateScaleU returns the plate scale with its standard deviation.
func PlateScaleU[T Float](focalLength Measured[T]) (Uncertain[T], error) {
	x, err := PlateScale(focalLength.value)
	return uForm(tolPlateScale, x, err, focalLength)
}

// AngularSizePropagate returns the angle of a size with its gradient; inputs are size, focal_length.
func AngularSizePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specAngularSize.run(value, stdDev, corr)
}

// AngularSizeU returns the angle of a size with its standard deviation.
func AngularSizeU[T Float](size, focalLength Measured[T]) (Uncertain[T], error) {
	x, err := AngularSize(size.value, focalLength.value)
	return uForm(tolAngularSize, x, err, size, focalLength)
}

// SizeFromAnglePropagate returns the size of an angle with its gradient; inputs are angle, focal_length.
func SizeFromAnglePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specSizeFromAngle.run(value, stdDev, corr)
}

// SizeFromAngleU returns the size of an angle with its standard deviation.
func SizeFromAngleU[T Float](angle, focalLength Measured[T]) (Uncertain[T], error) {
	x, err := SizeFromAngle(angle.value, focalLength.value)
	return uForm(tolSizeFromAngle, x, err, angle, focalLength)
}

// FocalPlaneAnglePropagate returns the angle of an offset with its gradient; inputs are offset, focal_length.
func FocalPlaneAnglePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specFocalPlaneAngle.run(value, stdDev, corr)
}

// FocalPlaneAngleU returns the angle of an offset with its standard deviation.
func FocalPlaneAngleU[T Float](offset, focalLength Measured[T]) (Uncertain[T], error) {
	x, err := FocalPlaneAngle(offset.value, focalLength.value)
	return uForm(tolFocalPlaneAngle, x, err, offset, focalLength)
}

// FocalPlaneOffsetPropagate returns the offset of an angle with its gradient; inputs are angle, focal_length.
func FocalPlaneOffsetPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specFocalPlaneOffset.run(value, stdDev, corr)
}

// FocalPlaneOffsetU returns the offset of an angle with its standard deviation.
func FocalPlaneOffsetU[T Float](angle, focalLength Measured[T]) (Uncertain[T], error) {
	x, err := FocalPlaneOffset(angle.value, focalLength.value)
	return uForm(tolFocalPlaneOffset, x, err, angle, focalLength)
}

// diffractionPropagate runs a diffraction spec and adds the seam warning: the sine of the angle may exceed one
// within two standard deviations (the wavelength is named when no other input has a warning).
func diffractionPropagate(s *uSpec, value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	p, err := s.run(value, stdDev, corr)
	if err == nil && p.Output.Warning == nil {
		p.Output.Warning = diffractionEdge(value, stdDev)
	}
	return p, err
}

// DiffractionLimitPropagate returns the diffraction limit angle with its gradient; inputs are wavelength, aperture.
// A near_limit warning on wavelength also marks 1.22 lambda / D within two standard deviations of 1, where the
// plain call fails.
func DiffractionLimitPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return diffractionPropagate(specDiffractionLimit, value, stdDev, corr)
}

// DiffractionLimitU returns the diffraction limit angle with its standard deviation.
func DiffractionLimitU[T Float](wavelength, aperture Measured[T]) (Uncertain[T], error) {
	x, err := DiffractionLimit(wavelength.value, aperture.value)
	if err != nil {
		return Uncertain[T]{}, err
	}
	value, stdDev := uInputs(wavelength, aperture)
	p, err := diffractionPropagate(tolDiffractionLimit, value, stdDev, nil)
	return finish(x, p, err)
}

// SignalToNoisePropagate returns the signal to noise with its gradient; inputs are source_rate, sky_rate,
// dark_rate, read_noise, pixels, exposure.
func SignalToNoisePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specSignalToNoise.run(value, stdDev, corr)
}

// SignalToNoiseU returns the signal to noise with its standard deviation.
func SignalToNoiseU[T Float](sourceRate, skyRate, darkRate, readNoise, pixels, exposure Measured[T]) (Uncertain[T], error) {
	x, err := SignalToNoise(sourceRate.value, skyRate.value, darkRate.value, readNoise.value, pixels.value, exposure.value)
	return uForm(tolSignalToNoise, x, err, sourceRate, skyRate, darkRate, readNoise, pixels, exposure)
}

// ExposureTimePropagate returns the exposure time with its gradient; inputs are snr, source_rate, sky_rate,
// dark_rate, read_noise, pixels.
func ExposureTimePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specExposureTime.run(value, stdDev, corr)
}

// ExposureTimeU returns the exposure time with its standard deviation.
func ExposureTimeU[T Float](snr, sourceRate, skyRate, darkRate, readNoise, pixels Measured[T]) (Uncertain[T], error) {
	x, err := ExposureTime(snr.value, sourceRate.value, skyRate.value, darkRate.value, readNoise.value, pixels.value)
	return uForm(tolExposureTime, x, err, snr, sourceRate, skyRate, darkRate, readNoise, pixels)
}

// LimitingSourceRatePropagate returns the limiting source rate with its gradient; inputs are snr, exposure,
// sky_rate, dark_rate, read_noise, pixels.
func LimitingSourceRatePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specLimitingSourceRate.run(value, stdDev, corr)
}

// LimitingSourceRateU returns the limiting source rate with its standard deviation.
func LimitingSourceRateU[T Float](snr, exposure, skyRate, darkRate, readNoise, pixels Measured[T]) (Uncertain[T], error) {
	x, err := LimitingSourceRate(snr.value, exposure.value, skyRate.value, darkRate.value, readNoise.value, pixels.value)
	return uForm(tolLimitingSourceRate, x, err, snr, exposure, skyRate, darkRate, readNoise, pixels)
}

// SignalToNoiseCcdPropagate returns the CCD signal to noise with its gradient; inputs are source_rate, sky_rate,
// dark_rate, read_noise, digitization_noise, pixels, sky_pixels, exposure.
func SignalToNoiseCcdPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specSignalToNoiseCcd.run(value, stdDev, corr)
}

// SignalToNoiseCcdU returns the CCD signal to noise with its standard deviation.
func SignalToNoiseCcdU[T Float](sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure Measured[T]) (Uncertain[T], error) {
	x, err := SignalToNoiseCcd(sourceRate.value, skyRate.value, darkRate.value, readNoise.value, digitizationNoise.value, pixels.value, skyPixels.value, exposure.value)
	return uForm(tolSignalToNoiseCcd, x, err, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels, exposure)
}

// ExposureTimeCcdPropagate returns the CCD exposure time with its gradient; inputs are snr, source_rate, sky_rate,
// dark_rate, read_noise, digitization_noise, pixels, sky_pixels.
func ExposureTimeCcdPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specExposureTimeCcd.run(value, stdDev, corr)
}

// ExposureTimeCcdU returns the CCD exposure time with its standard deviation.
func ExposureTimeCcdU[T Float](snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels Measured[T]) (Uncertain[T], error) {
	x, err := ExposureTimeCcd(snr.value, sourceRate.value, skyRate.value, darkRate.value, readNoise.value, digitizationNoise.value, pixels.value, skyPixels.value)
	return uForm(tolExposureTimeCcd, x, err, snr, sourceRate, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)
}

// LimitingSourceRateCcdPropagate returns the CCD limiting source rate with its gradient; inputs are snr, exposure,
// sky_rate, dark_rate, read_noise, digitization_noise, pixels, sky_pixels.
func LimitingSourceRateCcdPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return specLimitingSourceRateCcd.run(value, stdDev, corr)
}

// LimitingSourceRateCcdU returns the CCD limiting source rate with its standard deviation.
func LimitingSourceRateCcdU[T Float](snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels Measured[T]) (Uncertain[T], error) {
	x, err := LimitingSourceRateCcd(snr.value, exposure.value, skyRate.value, darkRate.value, readNoise.value, digitizationNoise.value, pixels.value, skyPixels.value)
	return uForm(tolLimitingSourceRateCcd, x, err, snr, exposure, skyRate, darkRate, readNoise, digitizationNoise, pixels, skyPixels)
}
