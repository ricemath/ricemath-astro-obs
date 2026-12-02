package astroobs

import "math"

func haversine[T Float](angle T) T {
	sine := sin(angle * T(0.5))
	return sine * sine
}

func checkLatitudeLike[T Float](name string, angle T) error {
	return checkClosed(name, angle, -T(math.Pi/2), T(math.Pi/2), "must be finite and in [-pi/2, pi/2]")
}

func checkSky[T Float](hourAngle, declination, latitude T) error {
	if err := checkFinite("hour_angle", hourAngle); err != nil {
		return err
	}
	if err := checkLatitudeLike("declination", declination); err != nil {
		return err
	}
	return checkLatitudeLike("latitude", latitude)
}

// ZenithDistance returns 2 asin(sqrt(min(hav(latitude-declination) + cos(latitude)
// cos(declination) hav(hourAngle), 1))), with hav(x) = sin²(x/2). Angles are radians;
// hourAngle is positive westward. InvalidInputError names the first invalid input:
// hour_angle must be finite, declination and latitude finite in [-pi/2, pi/2].
// NoValueError indicates a nonfinite result.
func ZenithDistance[T Float](hourAngle T, declination T, latitude T) (T, error) {
	if err := checkSky(hourAngle, declination, latitude); err != nil {
		return 0, err
	}
	havZ := haversine(latitude-declination) + T(cos(latitude)*cos(declination)*haversine(hourAngle))
	return value(T(2) * asin(sqrt(fmin(havZ, T(1)))))
}

// ParallacticAngle returns atan2(sin(hourAngle) cos(latitude), sin(latitude-declination)
// + 2 cos(latitude) sin(declination) hav(hourAngle)) in radians, westward positive.
// InvalidInputError names the first invalid input: hour_angle must be finite,
// declination and latitude finite in [-pi/2, pi/2]. NoValueError indicates
// both direction components zero or a nonfinite result.
func ParallacticAngle[T Float](hourAngle T, declination T, latitude T) (T, error) {
	if err := checkSky(hourAngle, declination, latitude); err != nil {
		return 0, err
	}
	y := sin(hourAngle) * cos(latitude)
	x := sin(latitude-declination) + T(T(2)*cos(latitude)*sin(declination)*haversine(hourAngle))
	if abs(x) <= 0 && abs(y) <= 0 {
		return 0, &NoValueError{Reason: "the object is at the zenith or at a pole, so the parallactic angle has no direction"}
	}
	return value(atan2(y, x))
}

// HourAngleAtZenithDistance returns 2 asin(sqrt(sin((zenith+d)/2) sin((zenith-d)/2)
// / (cos(latitude) cos(declination)))), d = latitude-declination, in [0, pi] radians.
// InvalidInputError names the first invalid input: zenith must be finite in [0, pi],
// declination and latitude finite in [-pi/2, pi/2]. NoValueError indicates
// an unreachable zenith distance or a nonfinite result.
func HourAngleAtZenithDistance[T Float](zenith T, declination T, latitude T) (T, error) {
	if err := checkClosed("zenith", zenith, T(0), T(math.Pi), "must be finite and in [0, pi]"); err != nil {
		return 0, err
	}
	if err := checkLatitudeLike("declination", declination); err != nil {
		return 0, err
	}
	if err := checkLatitudeLike("latitude", latitude); err != nil {
		return 0, err
	}
	d := latitude - declination
	denominator := cos(latitude) * cos(declination)
	havH := sin((zenith+d)*T(0.5)) * sin((zenith-d)*T(0.5)) / denominator
	if havH < 0 || havH > 1 {
		return 0, &NoValueError{Reason: "the object never reaches this zenith distance, or is always beyond it"}
	}
	return value(T(2) * asin(sqrt(havH)))
}

// ZenithDistanceRate returns cos(latitude) cos(declination) sin(hourAngle/2)
// cos(hourAngle/2) / sqrt(v(1-v)), where v = min(hav(latitude-declination)
// + cos(latitude) cos(declination) sin²(hourAngle/2), 1). Units are radians
// per radian of westward hour angle. InvalidInputError checks finite hour_angle,
// then declination and latitude in [-pi/2, pi/2]. NoValueError indicates
// a singular zenith distance derivative or a nonfinite result.
func ZenithDistanceRate[T Float](hourAngle T, declination T, latitude T) (T, error) {
	if err := checkSky(hourAngle, declination, latitude); err != nil {
		return 0, err
	}
	cosineProduct := cos(latitude) * cos(declination)
	halfHour := hourAngle * T(0.5)
	sine := sin(halfHour)
	havZ := fmin(haversine(latitude-declination)+T(cosineProduct*sine*sine), T(1))
	if abs(havZ) <= 0 {
		return 0, &NoValueError{Reason: "the zenith distance rate is undefined at the zenith"}
	}
	return value(cosineProduct * sine * cos(halfHour) / sqrt(havZ*(T(1)-havZ)))
}

// ParallacticAngleRate returns (x dy - y dx)/(x²+y²), the derivative of
// ParallacticAngle, in radians per radian of westward hour angle. Here y = sin(h)
// cos(lat), x = sin(lat-dec) + 2 cos(lat) sin(dec) sin²(h/2); dx and dy
// are derivatives in h. InvalidInputError checks finite hour_angle, then declination
// and latitude in [-pi/2, pi/2]. NoValueError indicates no direction or a nonfinite result.
func ParallacticAngleRate[T Float](hourAngle T, declination T, latitude T) (T, error) {
	if err := checkSky(hourAngle, declination, latitude); err != nil {
		return 0, err
	}
	cosLat := cos(latitude)
	halfHour := hourAngle * T(0.5)
	sine := sin(halfHour)
	factor := T(2) * cosLat * sin(declination)
	y := sin(hourAngle) * cosLat
	x := sin(latitude-declination) + T(factor*sine*sine)
	if abs(x) <= 0 && abs(y) <= 0 {
		return 0, &NoValueError{Reason: "the parallactic angle rate has no direction"}
	}
	dy := cos(hourAngle) * cosLat
	dx := factor * sine * cos(halfHour)
	return value((T(x*dy) - T(y*dx)) / (T(x*x) + T(y*y)))
}
