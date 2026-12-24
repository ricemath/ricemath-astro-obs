package astroobs

import "math"

// The U and Propagate forms of the horizon and refraction functions, the ones with formula seams. The derivatives and
// the seam decisions are written from the mathematics of the plain functions. Value bits are those of the plain call;
// the standard deviation comes from the exact partial derivatives, calculated in float64.
//
// A seam is decided at run time from the nominal value and the standard deviations of the quantity that picks the
// branch: the zenith guard (no single slope within two standard deviations of the zenith or of its opposite point)
// gives UnavailableError, and an edge check (a clamp or a root reaches its range edge within two standard deviations)
// gives a near_limit warning with the result, the clamp or edge being a corner in the sense of the scope document.

// seamSpec is a uSpec with the two optional seam hooks.
type seamSpec struct {
	base *uSpec
	// guard returns an error when no single slope exists near the nominal point.
	guard func(v, s []float64) error
	// edge returns the name of the input to warn about, or "".
	edge func(v, s []float64, x float64, g []float64) string
}

func (s *seamSpec) run(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	b := s.base
	if err := checkLen(value, stdDev, len(b.limits)); err != nil {
		return Propagated[float64]{}, err
	}
	x, err := b.plain(value)
	if err != nil {
		return Propagated[float64]{}, err
	}
	if s.guard != nil {
		if gerr := s.guard(value, stdDev); gerr != nil {
			return Propagated[float64]{}, gerr
		}
	}
	var reasons []string
	if b.tolerant {
		for _, l := range b.limits {
			reasons = append(reasons, "no single finite slope with respect to "+l.name)
		}
	}
	g := b.grad(value, x)
	p, err := propagateCore(b.limits, reasons, x, g, value, stdDev, corr, b.tolerant)
	if err != nil {
		return p, err
	}
	if s.edge != nil && p.Output.Warning == nil {
		if name := s.edge(value, stdDev, x, g); name != "" {
			p.Output.Warning = &Warning{Kind: WarningNearLimit, Input: name}
		}
	}
	return p, nil
}

func (s *seamSpec) tolerant() *seamSpec {
	c := *s
	c.base = tolerantForm(s.base)
	return &c
}

func seamU[T Float](s *seamSpec, x T, err error, in ...Measured[T]) (Uncertain[T], error) {
	if err != nil {
		return Uncertain[T]{}, err
	}
	value, stdDev := make([]float64, len(in)), make([]float64, len(in))
	for i, m := range in {
		value[i], stdDev[i] = float64(m.value), float64(m.stdDev)
	}
	p, err := s.run(value, stdDev, nil)
	return finish(x, p, err)
}

func hav64(x float64) float64 {
	s := math.Sin(x * 0.5)
	return s * s
}

func skyLimits(first limit) []limit {
	half := math.Pi / 2
	return []limit{first, {"declination", -half, half}, {"latitude", -half, half}}
}

func hourLimits() []limit { return skyLimits(anyLimit("hour_angle")) }

// zenithGuard: the slope of the zenith distance, the parallactic angle and their rates depends on the direction at the
// zenith and at its opposite point, so no single slope exists within 2 standard deviations of the position of either.
func zenithGuard(v, s []float64) error {
	pos := math.Cos(v[2])*math.Cos(v[1])*math.Abs(s[0]) + math.Abs(s[1]) + math.Abs(s[2])
	if !(pos > 0 && finite64(pos)) {
		return nil
	}
	// a point without a plain zenith distance has no guard; the plain call reports its own error
	if z, err := ZenithDistance(v[0], v[1], v[2]); err == nil && (z <= 2*pos || math.Pi-z <= 2*pos) {
		return &UnavailableError{Reason: "no single slope for hour_angle, declination, latitude within 2 standard deviations of the zenith or of its opposite point"}
	}
	return nil
}

// paraXY returns the two terms (y, x) of the parallactic angle and their partial derivatives.
func paraXY(v []float64) (y, x float64, yt, xt [3]float64) {
	sh, ch := math.Sin(v[0]), math.Cos(v[0])
	sd, cd := math.Sin(v[1]), math.Cos(v[1])
	sl, cl := math.Sin(v[2]), math.Cos(v[2])
	cdiff := math.Cos(v[2] - v[1])
	hh := hav64(v[0])
	y = sh * cl
	x = math.Sin(v[2]-v[1]) + 2*cl*sd*hh
	yt = [3]float64{ch * cl, 0, -sh * sl}
	xt = [3]float64{cl * sd * sh, -cdiff + 2*cl*cd*hh, cdiff - 2*sl*sd*hh}
	return
}

// hourHav returns the haversine of the hour angle at a zenith distance and its partial derivatives.
func hourHav(v []float64) (hav float64, grad [3]float64) {
	d := v[2] - v[1]
	bigD := math.Cos(v[2]) * math.Cos(v[1])
	hh := math.Sin((v[0]+d)/2) * math.Sin((v[0]-d)/2) / bigD
	return hh, [3]float64{
		math.Sin(v[0]) / (2 * bigD),
		math.Sin(d)/(2*bigD) + hh*math.Cos(v[2])*math.Sin(v[1])/bigD,
		-math.Sin(d)/(2*bigD) + hh*math.Sin(v[2])*math.Cos(v[1])/bigD,
	}
}

// hourEdge: the slope of the hour angle is infinite where the haversine reaches 0 or 1, the edge of its range.
func hourEdge(v, s []float64, _ float64, _ []float64) string {
	hh, dh := hourHav(v)
	sig := math.Abs(dh[0]*s[0]) + math.Abs(dh[1]*s[1]) + math.Abs(dh[2]*s[2])
	if sig > 0 && (hh-2*sig < 0 || hh+2*sig > 1) {
		return "zenith"
	}
	return ""
}

func zenithDistanceGrad(v []float64, _ float64) []float64 {
	d := v[2] - v[1]
	cc := math.Cos(v[2]) * math.Cos(v[1])
	hh := hav64(v[0])
	h := hav64(d) + cc*hh
	q := 1 / math.Sqrt(h*(1-h))
	return []float64{
		q * cc * math.Sin(v[0]) * 0.5,
		q * (-math.Sin(d)*0.5 - math.Cos(v[2])*math.Sin(v[1])*hh),
		q * (math.Sin(d)*0.5 - math.Sin(v[2])*math.Cos(v[1])*hh),
	}
}

func parallacticAngleGrad(v []float64, _ float64) []float64 {
	y, x, yt, xt := paraXY(v)
	r2 := x*x + y*y
	out := make([]float64, 3)
	for a := range out {
		out[a] = (x*yt[a] - y*xt[a]) / r2
	}
	return out
}

func hourAngleGrad(v []float64, _ float64) []float64 {
	hh, dh := hourHav(v)
	q := 1 / math.Sqrt(hh*(1-hh))
	return []float64{q * dh[0], q * dh[1], q * dh[2]}
}

func zenithDistanceRateGrad(v []float64, _ float64) []float64 {
	cc := math.Cos(v[2]) * math.Cos(v[1])
	d := v[2] - v[1]
	hh := hav64(v[0])
	h := math.Min(hav64(d)+cc*hh, 1)
	q := math.Sqrt(h * (1 - h))
	sh, ch := math.Sin(v[0]), math.Cos(v[0])
	dh := [3]float64{
		cc * sh * 0.5,
		-math.Sin(d)*0.5 - math.Cos(v[2])*math.Sin(v[1])*hh,
		math.Sin(d)*0.5 - math.Sin(v[2])*math.Cos(v[1])*hh,
	}
	dc := [3]float64{0, -math.Cos(v[2]) * math.Sin(v[1]), -math.Sin(v[2]) * math.Cos(v[1])}
	dsc := [3]float64{ch * 0.5, 0, 0}
	r := cc * sh * 0.5 / q
	out := make([]float64, 3)
	for a := range out {
		out[a] = (dc[a]*sh*0.5+cc*dsc[a])/q - r*(1-2*h)/(2*q*q)*dh[a]
	}
	return out
}

func parallacticAngleRateGrad(v []float64, _ float64) []float64 {
	y, x, yt, xt := paraXY(v)
	cl, sl := math.Cos(v[2]), math.Sin(v[2])
	sh, ch := math.Sin(v[0]), math.Cos(v[0])
	sd, cd := math.Sin(v[1]), math.Cos(v[1])
	yp := ch * cl
	xp := cl * sd * sh
	ypt := [3]float64{-sh * cl, 0, -ch * sl}
	xpt := [3]float64{cl * sd * ch, cl * cd * sh, -sl * sd * sh}
	n := x*yp - y*xp
	r2 := x*x + y*y
	out := make([]float64, 3)
	for i := range out {
		nt := xt[i]*yp + x*ypt[i] - yt[i]*xp - y*xpt[i]
		dt := 2 * (x*xt[i] + y*yt[i])
		out[i] = nt/r2 - n*dt/(r2*r2)
	}
	return out
}

var (
	seamZenithDistance = &seamSpec{&uSpec{
		hourLimits(), false,
		func(v []float64) (float64, error) { return ZenithDistance(v[0], v[1], v[2]) }, zenithDistanceGrad,
	}, zenithGuard, nil}
	seamParallacticAngle = &seamSpec{&uSpec{
		hourLimits(), false,
		func(v []float64) (float64, error) { return ParallacticAngle(v[0], v[1], v[2]) }, parallacticAngleGrad,
	}, zenithGuard, nil}
	seamHourAngle = &seamSpec{&uSpec{
		skyLimits(limit{"zenith", 0, math.Pi}), false,
		func(v []float64) (float64, error) { return HourAngleAtZenithDistance(v[0], v[1], v[2]) }, hourAngleGrad,
	}, nil, hourEdge}
	seamZenithDistanceRate = &seamSpec{&uSpec{
		hourLimits(), false,
		func(v []float64) (float64, error) { return ZenithDistanceRate(v[0], v[1], v[2]) }, zenithDistanceRateGrad,
	}, zenithGuard, nil}
	seamParallacticAngleRate = &seamSpec{&uSpec{
		hourLimits(), false,
		func(v []float64) (float64, error) { return ParallacticAngleRate(v[0], v[1], v[2]) }, parallacticAngleRateGrad,
	}, zenithGuard, nil}

	tolZenithDistance       = seamZenithDistance.tolerant()
	tolParallacticAngle     = seamParallacticAngle.tolerant()
	tolHourAngle            = seamHourAngle.tolerant()
	tolZenithDistanceRate   = seamZenithDistanceRate.tolerant()
	tolParallacticAngleRate = seamParallacticAngleRate.tolerant()
)

// ZenithDistancePropagate returns the zenith distance with its gradient; inputs are hour_angle, declination, latitude.
// It returns UnavailableError within 2 standard deviations of the zenith or of its opposite point.
func ZenithDistancePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamZenithDistance.run(value, stdDev, corr)
}

// ZenithDistanceU returns the zenith distance with its standard deviation.
func ZenithDistanceU[T Float](hourAngle, declination, latitude Measured[T]) (Uncertain[T], error) {
	x, err := ZenithDistance(hourAngle.value, declination.value, latitude.value)
	return seamU(tolZenithDistance, x, err, hourAngle, declination, latitude)
}

// ParallacticAnglePropagate returns the parallactic angle with its gradient; inputs are hour_angle, declination, latitude.
// It returns UnavailableError within 2 standard deviations of the zenith or of its opposite point.
func ParallacticAnglePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamParallacticAngle.run(value, stdDev, corr)
}

// ParallacticAngleU returns the parallactic angle with its standard deviation.
func ParallacticAngleU[T Float](hourAngle, declination, latitude Measured[T]) (Uncertain[T], error) {
	x, err := ParallacticAngle(hourAngle.value, declination.value, latitude.value)
	return seamU(tolParallacticAngle, x, err, hourAngle, declination, latitude)
}

// HourAngleAtZenithDistancePropagate returns the hour angle with its gradient; inputs are zenith, declination, latitude.
// Within 2 standard deviations of the edge of the haversine range the result has a near_limit warning.
func HourAngleAtZenithDistancePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamHourAngle.run(value, stdDev, corr)
}

// HourAngleAtZenithDistanceU returns the hour angle at a zenith distance with its standard deviation.
func HourAngleAtZenithDistanceU[T Float](zenith, declination, latitude Measured[T]) (Uncertain[T], error) {
	x, err := HourAngleAtZenithDistance(zenith.value, declination.value, latitude.value)
	return seamU(tolHourAngle, x, err, zenith, declination, latitude)
}

// ZenithDistanceRatePropagate returns the zenith distance rate with its gradient; inputs are hour_angle, declination, latitude.
// It returns UnavailableError within 2 standard deviations of the zenith or of its opposite point.
func ZenithDistanceRatePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamZenithDistanceRate.run(value, stdDev, corr)
}

// ZenithDistanceRateU returns the zenith distance rate with its standard deviation.
func ZenithDistanceRateU[T Float](hourAngle, declination, latitude Measured[T]) (Uncertain[T], error) {
	x, err := ZenithDistanceRate(hourAngle.value, declination.value, latitude.value)
	return seamU(tolZenithDistanceRate, x, err, hourAngle, declination, latitude)
}

// ParallacticAngleRatePropagate returns the parallactic angle rate with its gradient; inputs are hour_angle, declination, latitude.
// It returns UnavailableError within 2 standard deviations of the zenith or of its opposite point.
func ParallacticAngleRatePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamParallacticAngleRate.run(value, stdDev, corr)
}

// ParallacticAngleRateU returns the parallactic angle rate with its standard deviation.
func ParallacticAngleRateU[T Float](hourAngle, declination, latitude Measured[T]) (Uncertain[T], error) {
	x, err := ParallacticAngleRate(hourAngle.value, declination.value, latitude.value)
	return seamU(tolParallacticAngleRate, x, err, hourAngle, declination, latitude)
}

// rootQ is sqrt(index^2 - sin^2 z) by the stable form of the plain call.
func rootQ(index, s, c float64) float64 {
	if index < 2 {
		return math.Sqrt((index-1)*(index+1) + c*c)
	}
	return index * sqrtComplement(s/index)
}

func indexLimit(name string) limit { return limit{name, 1, math.Inf(1)} }

func refractionApparentGrad(v []float64, _ float64) []float64 {
	s, c := math.Sin(v[0]), math.Cos(v[0])
	r := sqrtComplement(v[1] * s)
	return []float64{(v[1] - 1) * (v[1] + 1) / (r * (v[1]*c + r)), s / r}
}

func refractionApparentEdge(v, sd []float64, _ float64, _ []float64) string {
	s, c := math.Sin(v[0]), math.Cos(v[0])
	if v[1]*s+2*(math.Abs(v[1]*c)*sd[0]+math.Abs(s)*sd[1]) > 1 {
		return "apparent_zenith"
	}
	return ""
}

func refractionTrueGrad(v []float64, _ float64) []float64 {
	s, c := math.Sin(v[0]), math.Cos(v[0])
	q := rootQ(v[1], s, c)
	return []float64{(v[1] - 1) * (v[1] + 1) / (q * (q + c)), s / (v[1] * q)}
}

func differentialRefractionGrad(v []float64, _ float64) []float64 {
	s, c := math.Sin(v[0]), math.Cos(v[0])
	q1, q2 := rootQ(v[1], s, c), rootQ(v[2], s, c)
	return []float64{c * (v[2] - v[1]) * (v[1] + v[2]) / ((q1 + q2) * q1 * q2), -s / (v[1] * q1), s / (v[2] * q2)}
}

func tanSeriesGrad(v []float64, _ float64) []float64 {
	t := math.Tan(v[0])
	t2 := t * t
	return []float64{(1 + t2) * (v[1] + 3*v[2]*t2), t, t * t2}
}

func shellApparentGrad(v []float64, _ float64) []float64 {
	z, n, k := v[0], v[1], v[2]
	s, c := math.Sin(z), math.Cos(z)
	rho := k / (k + 1)
	vv := s * rho
	u := n * vv
	a := math.Sqrt((1 - u) * (1 + u))
	b := math.Sqrt((1 - vv) * (1 + vv))
	br := (n - 1) * (n + 1) / (a * b * (n*b + a))
	return []float64{rho * c * br, vv / a, s / ((k + 1) * (k + 1)) * br}
}

func shellApparentEdge(v, sd []float64, _ float64, _ []float64) string {
	z, n, k := v[0], v[1], v[2]
	rho := k / (k + 1)
	s, c := math.Sin(z), math.Cos(z)
	k1 := (k + 1) * (k + 1)
	sdU := math.Abs(n*rho*c)*sd[0] + math.Abs(rho*s)*sd[1] + math.Abs(n*s/k1)*sd[2]
	if n*rho*s+2*sdU > 1 {
		return "apparent_zenith"
	}
	return ""
}

func shellTrueGrad(v []float64, x float64) []float64 {
	zt, n, k := v[0], v[1], v[2]
	s, c := math.Sin(zt-x), math.Cos(zt-x)
	rho := k / (k + 1)
	vv := s * rho
	u := n * vv
	a := math.Sqrt((1 - u) * (1 + u))
	b := math.Sqrt((1 - vv) * (1 + vv))
	cb := (n - 1) * (n + 1)
	nb := n*b + a
	w := rho * c * cb / (b * nb)
	den := a + w
	return []float64{w / den, vv / den, s / ((k + 1) * (k + 1)) * cb / (b * nb) / den}
}

func shellTrueEdge(v, sd []float64, x float64, g []float64) string {
	zt, n, k := v[0], v[1], v[2]
	rho := k / (k + 1)
	s, c := math.Sin(zt-x), math.Cos(zt-x)
	k1 := (k + 1) * (k + 1)
	e := [3]float64{n * rho * c * (1 - g[0]), rho*s - n*rho*c*g[1], n*s/k1 - n*rho*c*g[2]}
	sdU := math.Abs(e[0])*sd[0] + math.Abs(e[1])*sd[1] + math.Abs(e[2])*sd[2]
	if n*rho*s+2*sdU > 1 {
		return "true_zenith"
	}
	return ""
}

var (
	zLimit = func(name string) limit { return limit{name, 0, math.Pi / 2} }

	seamRefractionApparent = &seamSpec{&uSpec{
		[]limit{zLimit("apparent_zenith"), indexLimit("index")},
		false,
		func(v []float64) (float64, error) { return RefractionFromApparent(v[0], v[1]) }, refractionApparentGrad,
	}, nil, refractionApparentEdge}
	seamRefractionTrue = &seamSpec{&uSpec{
		[]limit{zLimit("true_zenith"), indexLimit("index")},
		false,
		func(v []float64) (float64, error) { return RefractionFromTrue(v[0], v[1]) }, refractionTrueGrad,
	}, nil, nil}
	seamDifferential = &seamSpec{&uSpec{
		[]limit{zLimit("true_zenith"), indexLimit("index_1"), indexLimit("index_2")},
		false,
		func(v []float64) (float64, error) { return DifferentialRefraction(v[0], v[1], v[2]) }, differentialRefractionGrad,
	}, nil, nil}
	seamTanSeries = &seamSpec{&uSpec{
		[]limit{zLimit("apparent_zenith"), anyLimit("a"), anyLimit("b")},
		false,
		func(v []float64) (float64, error) { return RefractionTanSeries(v[0], v[1], v[2]) }, tanSeriesGrad,
	}, nil, nil}
	seamShellApparent = &seamSpec{&uSpec{
		[]limit{zLimit("apparent_zenith"), indexLimit("index"), positiveLimit("radius_ratio")},
		false,
		func(v []float64) (float64, error) { return RefractionShellFromApparent(v[0], v[1], v[2]) }, shellApparentGrad,
	}, nil, shellApparentEdge}
	seamShellTrue = &seamSpec{&uSpec{
		[]limit{zLimit("true_zenith"), indexLimit("index"), positiveLimit("radius_ratio")},
		false,
		func(v []float64) (float64, error) { return RefractionShellFromTrue(v[0], v[1], v[2]) }, shellTrueGrad,
	}, nil, shellTrueEdge}

	tolRefractionApparent = seamRefractionApparent.tolerant()
	tolRefractionTrue     = seamRefractionTrue.tolerant()
	tolDifferential       = seamDifferential.tolerant()
	tolTanSeries          = seamTanSeries.tolerant()
	tolShellApparent      = seamShellApparent.tolerant()
	tolShellTrue          = seamShellTrue.tolerant()
)

// RefractionFromApparentPropagate returns the refraction with its gradient; inputs are apparent_zenith, index.
// Where index sin(z) reaches 1 within 2 standard deviations the result has a near_limit warning.
func RefractionFromApparentPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamRefractionApparent.run(value, stdDev, corr)
}

// RefractionFromApparentU returns the refraction from the apparent zenith distance with its standard deviation.
func RefractionFromApparentU[T Float](apparentZenith, index Measured[T]) (Uncertain[T], error) {
	x, err := RefractionFromApparent(apparentZenith.value, index.value)
	return seamU(tolRefractionApparent, x, err, apparentZenith, index)
}

// RefractionFromTruePropagate returns the refraction with its gradient; inputs are true_zenith, index.
func RefractionFromTruePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamRefractionTrue.run(value, stdDev, corr)
}

// RefractionFromTrueU returns the refraction from the true zenith distance with its standard deviation.
// At index 2 the root formula changes with equal slopes on both sides: a corner without a kink.
func RefractionFromTrueU[T Float](trueZenith, index Measured[T]) (Uncertain[T], error) {
	x, err := RefractionFromTrue(trueZenith.value, index.value)
	return seamU(tolRefractionTrue, x, err, trueZenith, index)
}

// DifferentialRefractionPropagate returns the refraction difference with its gradient; inputs are true_zenith, index_1, index_2.
func DifferentialRefractionPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamDifferential.run(value, stdDev, corr)
}

// DifferentialRefractionU returns the refraction difference at two indices with its standard deviation.
func DifferentialRefractionU[T Float](trueZenith, index1, index2 Measured[T]) (Uncertain[T], error) {
	x, err := DifferentialRefraction(trueZenith.value, index1.value, index2.value)
	return seamU(tolDifferential, x, err, trueZenith, index1, index2)
}

// RefractionTanSeriesPropagate returns the tangent-series refraction with its gradient; inputs are apparent_zenith, a, b.
func RefractionTanSeriesPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamTanSeries.run(value, stdDev, corr)
}

// RefractionTanSeriesU returns the tangent-series refraction with its standard deviation.
func RefractionTanSeriesU[T Float](apparentZenith, a, b Measured[T]) (Uncertain[T], error) {
	x, err := RefractionTanSeries(apparentZenith.value, a.value, b.value)
	return seamU(tolTanSeries, x, err, apparentZenith, a, b)
}

// RefractionShellFromApparentPropagate returns the shell refraction with its gradient; inputs are apparent_zenith, index, radius_ratio.
// Where the ratio before the arcsine reaches 1 (the clamp) within 2 standard deviations the result has a near_limit warning.
func RefractionShellFromApparentPropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamShellApparent.run(value, stdDev, corr)
}

// RefractionShellFromApparentU returns the shell refraction from the apparent zenith distance with its standard deviation.
func RefractionShellFromApparentU[T Float](apparentZenith, index, radiusRatio Measured[T]) (Uncertain[T], error) {
	x, err := RefractionShellFromApparent(apparentZenith.value, index.value, radiusRatio.value)
	return seamU(tolShellApparent, x, err, apparentZenith, index, radiusRatio)
}

// RefractionShellFromTruePropagate returns the shell refraction with its gradient; inputs are true_zenith, index, radius_ratio.
func RefractionShellFromTruePropagate(value, stdDev []float64, corr [][]float64) (Propagated[float64], error) {
	return seamShellTrue.run(value, stdDev, corr)
}

// RefractionShellFromTrueU returns the shell refraction from the true zenith distance with its standard deviation.
func RefractionShellFromTrueU[T Float](trueZenith, index, radiusRatio Measured[T]) (Uncertain[T], error) {
	x, err := RefractionShellFromTrue(trueZenith.value, index.value, radiusRatio.value)
	return seamU(tolShellTrue, x, err, trueZenith, index, radiusRatio)
}
