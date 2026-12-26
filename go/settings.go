package astroobs

import (
	"math"
	"strconv"
	"strings"
)

const (
	abZeroPoint    = 243.0 / 5.0  // 48.60, the zero point of the AB system as the module fluxdensity gives it
	stZeroPoint    = 211.0 / 10.0 // 21.10, the zero point of the ST system as the module fluxdensity gives it
	seeingExponent = -1.0 / 5.0   // the exponent of SeeingFWHMPower
)

// Settings is the record of the library settings with cited defaults. Change a field as an
// attribute, or with config text (ApplyYAML, ApplyEnvText). The package reads no file when it
// starts: a program calls SettingsFromFile or SettingsFromEnv itself.
type Settings struct {
	// DustCurve is a CcmCurve, a CalzettiCurve or a UvCurve (a value, not a pointer).
	DustCurve DustCurve
	// StellarToNebular and StellarToNebularStdDev: Calzetti et al. 2000, Eq. 3.
	StellarToNebular, StellarToNebularStdDev float64
	// AirIndex is the air index set.
	AirIndex AirIndexSet
	// VelocityConvention is the velocity convention.
	VelocityConvention VelocityConvention
	// AbZeroPoint and StZeroPoint are the zero points of the AB and ST magnitudes.
	AbZeroPoint, StZeroPoint float64
	// SeeingFriedFactor is the factor of the Fried form of the seeing FWHM.
	SeeingFriedFactor float64
	// SeeingWavelengthExponent is the exponent of the wavelength in SeeingFWHMPower.
	SeeingWavelengthExponent float64
	// DawesCoefficient is the coefficient of the Dawes limit.
	DawesCoefficient float64
	// RayleighExponent is the exponent of the wavelength in the Rayleigh optical depth.
	RayleighExponent float64
}

// DefaultSettings returns the defaults: each field has the value of its documentation.
func DefaultSettings() Settings {
	return Settings{
		DustCurve:                Ccm89ODonnell94,
		StellarToNebular:         StellarToNebularCalzetti00,
		StellarToNebularStdDev:   StellarToNebularCalzetti00StdDev,
		AirIndex:                 AirCiddor1996,
		VelocityConvention:       Optical,
		AbZeroPoint:              abZeroPoint,
		StZeroPoint:              stZeroPoint,
		SeeingFriedFactor:        49.0 / 50.0,
		SeeingWavelengthExponent: seeingExponent,
		DawesCoefficient:         116.0,
		RayleighExponent:         4.0,
	}
}

// Info returns the table of keys: unit, citation, locator, default, range and one line of text.
func Info() []KeyInfo {
	out := make([]KeyInfo, len(keyTable))
	copy(out, keyTable[:])
	return out
}

type layoutRow struct {
	stem string
	n    int
}

var (
	ccmLayout      = []layoutRow{{"ir_a", 0}, {"ir_b", 0}, {"ir_power", 0}, {"opt_a", 9}, {"opt_b", 9}, {"uv_a", 7}, {"uv_b", 7}, {"fuv_a", 4}, {"fuv_b", 4}}
	calzettiLayout = []layoutRow{{"scale", 0}, {"red", 2}, {"blue", 4}, {"lambda_min", 0}, {"lambda_join", 0}, {"lambda_max", 0}}
	uvLayout       = []layoutRow{{"c1", 0}, {"c2", 0}, {"c3", 0}, {"c4", 0}, {"x0", 0}, {"gamma", 0}, {"f_form", 3}}
)

func dustLayout(c DustCurve) []layoutRow {
	switch c.(type) {
	case CcmCurve:
		return ccmLayout
	case CalzettiCurve:
		return calzettiLayout
	}
	return uvLayout
}

func at(a []float64, i int, indexed bool) *float64 {
	if !indexed || i < 0 || i >= len(a) {
		return nil
	}
	return &a[i]
}

func ccmPtr(c *CcmCurve, stem string, i int, ix bool) *float64 {
	switch {
	case stem == "ir_a" && !ix:
		return &c.IrA
	case stem == "ir_b" && !ix:
		return &c.IrB
	case stem == "ir_power" && !ix:
		return &c.IrPower
	case stem == "opt_a":
		return at(c.OptA[:], i, ix)
	case stem == "opt_b":
		return at(c.OptB[:], i, ix)
	case stem == "uv_a":
		return at(c.UvA[:], i, ix)
	case stem == "uv_b":
		return at(c.UvB[:], i, ix)
	case stem == "fuv_a":
		return at(c.FuvA[:], i, ix)
	case stem == "fuv_b":
		return at(c.FuvB[:], i, ix)
	}
	return nil
}

func calzettiPtr(c *CalzettiCurve, stem string, i int, ix bool) *float64 {
	switch {
	case stem == "scale" && !ix:
		return &c.Scale
	case stem == "red":
		return at(c.Red[:], i, ix)
	case stem == "blue":
		return at(c.Blue[:], i, ix)
	case stem == "lambda_min" && !ix:
		return &c.LambdaMin
	case stem == "lambda_join" && !ix:
		return &c.LambdaJoin
	case stem == "lambda_max" && !ix:
		return &c.LambdaMax
	}
	return nil
}

func uvPtr(c *UvCurve, stem string, i int, ix bool) *float64 {
	switch {
	case ix && stem == "f_form":
		return at(c.FForm[:], i, true)
	case ix:
		return nil
	case stem == "c1":
		return &c.C1
	case stem == "c2":
		return &c.C2
	case stem == "c3":
		return &c.C3
	case stem == "c4":
		return &c.C4
	case stem == "x0":
		return &c.X0
	case stem == "gamma":
		return &c.Gamma
	}
	return nil
}

// editCoef finds the coefficient stem[i] of the curve and calls f on it; it reports whether it exists.
func editCoef(c DustCurve, stem string, i int, ix bool, f func(p *float64)) (DustCurve, bool) {
	switch k := c.(type) {
	case CcmCurve:
		p := ccmPtr(&k, stem, i, ix)
		if p == nil {
			return c, false
		}
		f(p)
		c = k
	case CalzettiCurve:
		p := calzettiPtr(&k, stem, i, ix)
		if p == nil {
			return c, false
		}
		f(p)
		c = k
	case UvCurve:
		p := uvPtr(&k, stem, i, ix)
		if p == nil {
			return c, false
		}
		f(p)
		c = k
	default:
		return c, false
	}
	return c, true
}

// editRV calls f on the R_V and its standard deviation of the curve.
func editRV(c DustCurve, f func(v, sd *float64)) DustCurve {
	switch k := c.(type) {
	case CcmCurve:
		f(&k.RV, &k.RVStdDev)
		c = k
	case CalzettiCurve:
		f(&k.RV, &k.RVStdDev)
		c = k
	case UvCurve:
		f(&k.RV, &k.RVStdDev)
		c = k
	}
	return c
}

func rvOf(c DustCurve) (v, sd float64) {
	switch k := c.(type) {
	case CcmCurve:
		return k.RV, k.RVStdDev
	case CalzettiCurve:
		return k.RV, k.RVStdDev
	case UvCurve:
		return k.RV, k.RVStdDev
	}
	return 0, 0
}

// RV returns the R_V of the selected dust curve.
func (s *Settings) RV() float64 { v, _ := rvOf(s.DustCurve); return v }

// RVStdDev returns the standard deviation of the R_V of the selected dust curve.
func (s *Settings) RVStdDev() float64 { _, sd := rvOf(s.DustCurve); return sd }

func airNames(f AirFormula) []string {
	if _, ok := f.(VacuumTwoTerm); ok {
		return []string{"a", "b1", "c1", "b2", "c2"}
	}
	return []string{"a0", "a2", "a4"}
}

func editAir(f AirFormula, name string, fn func(p *float64)) (AirFormula, bool) {
	switch k := f.(type) {
	case VacuumTwoTerm:
		var p *float64
		switch name {
		case "a":
			p = &k.A
		case "b1":
			p = &k.B1
		case "c1":
			p = &k.C1
		case "b2":
			p = &k.B2
		case "c2":
			p = &k.C2
		}
		if p == nil {
			return f, false
		}
		fn(p)
		f = k
	case AirInversePowers:
		var p *float64
		switch name {
		case "a0":
			p = &k.A0
		case "a2":
			p = &k.A2
		case "a4":
			p = &k.A4
		}
		if p == nil {
			return f, false
		}
		fn(p)
		f = k
	default:
		return f, false
	}
	return f, true
}

func splitIndex(name string) (stem string, idx int, indexed bool) {
	i := strings.LastIndexByte(name, '_')
	if i < 0 || i == len(name)-1 {
		return name, 0, false
	}
	tail := name[i+1:]
	for k := 0; k < len(tail); k++ {
		if tail[k] < '0' || tail[k] > '9' {
			return name, 0, false
		}
	}
	n, err := strconv.Atoi(tail)
	if err != nil {
		return name[:i], 0, false
	}
	return name[:i], n, true
}

// slot calls f on the number of the key (base without `_sd`); it reports whether the key exists.
func (s *Settings) slot(base string, sd bool, f func(p *float64)) bool {
	if rest, ok := strings.CutPrefix(base, "dust_curve."); ok {
		if rest == "r_v" {
			s.DustCurve = editRV(s.DustCurve, func(v, d *float64) {
				if sd {
					f(d)
				} else {
					f(v)
				}
			})
			return true
		}
		if sd {
			return false
		}
		stem, i, ix := splitIndex(rest)
		nc, ok := editCoef(s.DustCurve, stem, i, ix, f)
		s.DustCurve = nc
		return ok
	}
	if rest, ok := strings.CutPrefix(base, "air_index."); ok {
		if sd {
			return false
		}
		nf, ok := editAir(s.AirIndex.Formula, rest, f)
		s.AirIndex.Formula = nf
		return ok
	}
	if sd {
		return false
	}
	switch base {
	case "ab_zero_point":
		f(&s.AbZeroPoint)
	case "st_zero_point":
		f(&s.StZeroPoint)
	case "seeing_fried_factor":
		f(&s.SeeingFriedFactor)
	case "seeing_wavelength_exponent":
		f(&s.SeeingWavelengthExponent)
	case "dawes_coefficient":
		f(&s.DawesCoefficient)
	case "rayleigh_exponent":
		f(&s.RayleighExponent)
	default:
		return false
	}
	return true
}

func isSetKey(key string) bool {
	return key == "dust_curve" || key == "air_index" || key == "velocity_convention"
}

func splitSD(key string) (string, bool) {
	if b, ok := strings.CutSuffix(key, "_sd"); ok {
		return b, true
	}
	return key, false
}

func (s *Settings) getKind(key string) (float64, bool) {
	base, sd := splitSD(key)
	if base == "stellar_to_nebular" {
		if sd {
			return s.StellarToNebularStdDev, true
		}
		return s.StellarToNebular, true
	}
	c := *s
	var out float64
	if !c.slot(base, sd, func(p *float64) { out = *p }) {
		return 0, false
	}
	return out, true
}

func limits(base string) (lo, hi float64, open bool) {
	switch base {
	case "dust_curve.r_v", "stellar_to_nebular":
		return 0, math.Inf(1), true
	case "seeing_fried_factor":
		return 0, 2, true
	}
	for i := range keyTable {
		k := &keyTable[i]
		if k.Key == base {
			return k.Min, k.Max, false
		}
	}
	return math.Inf(-1), math.Inf(1), false
}

func isFiniteF(v float64) bool { return !math.IsNaN(v) && !math.IsInf(v, 0) }

func (s *Settings) setNumKind(key string, v float64) (kind ConfigErrorKind, ok bool) {
	base, sd := splitSD(key)
	known := base == "stellar_to_nebular"
	if !known {
		c := *s
		known = c.slot(base, sd, func(*float64) {})
	}
	if !known {
		return UnknownKey, false
	}
	lo, hi, open := limits(base)
	if sd {
		if v < 0 {
			return NegativeStdDev, false
		}
		if !isFiniteF(v) {
			return OutOfRange, false
		}
	} else if !isFiniteF(v) || v < lo || v > hi || (open && v <= lo) {
		return OutOfRange, false
	}
	if base == "stellar_to_nebular" {
		if sd {
			s.StellarToNebularStdDev = v
		} else {
			s.StellarToNebular, s.StellarToNebularStdDev = v, 0
		}
		return 0, true
	}
	s.slot(base, sd, func(p *float64) { *p = v })
	if base == "dust_curve.r_v" && !sd {
		s.DustCurve = editRV(s.DustCurve, func(_, d *float64) { *d = 0 })
	}
	return 0, true
}

func dustByName(name string) (DustCurve, bool) {
	switch name {
	case "ccm89":
		return Ccm89, true
	case "ccm89_odonnell94":
		return Ccm89ODonnell94, true
	case "calzetti00":
		return Calzetti00, true
	case "smc_bar_g03":
		return SmcBarG03, true
	}
	return nil, false
}

func dustName(c DustCurve) string {
	switch k := c.(type) {
	case CcmCurve:
		if k.OptA == Ccm89.OptA {
			return "ccm89"
		}
		return "ccm89_odonnell94"
	case CalzettiCurve:
		return "calzetti00"
	}
	return "smc_bar_g03"
}

func dustCite(c DustCurve) string {
	switch c.(type) {
	case CcmCurve:
		return "ccm89, odonnell94"
	case CalzettiCurve:
		return "calzetti00"
	}
	return "gordon03"
}

func velocityName(v VelocityConvention) string {
	switch v {
	case Radio:
		return "radio"
	case Relativistic:
		return "relativistic"
	case Optical:
		return "optical"
	}
	return "optical"
}

func (s *Settings) setNamedKind(key, name string) (ConfigErrorKind, bool) {
	switch key {
	case "dust_curve":
		c, ok := dustByName(name)
		if !ok {
			return UnknownSet, false
		}
		s.DustCurve = c
	case "air_index":
		for _, a := range []AirIndexSet{AirCiddor1996, AirPeckReeder, AirEdlen1953, AirIugg1999} {
			if a.Key == name {
				s.AirIndex = a
				return 0, true
			}
		}
		return UnknownSet, false
	case "velocity_convention":
		switch name {
		case "radio":
			s.VelocityConvention = Radio
		case "optical":
			s.VelocityConvention = Optical
		case "relativistic":
			s.VelocityConvention = Relativistic
		default:
			return UnknownSet, false
		}
	default:
		return UnknownKey, false
	}
	return 0, true
}

// Get returns the number of a key: a numeric key of the table, a coefficient key such as
// dust_curve.opt_a_3 or air_index.b1, or the _sd key of dust_curve.r_v or stellar_to_nebular.
// It returns a *ConfigError (UnknownKey, line 0) for any other key.
func (s *Settings) Get(key string) (float64, error) {
	v, ok := s.getKind(key)
	if !ok {
		return 0, callError(UnknownKey)
	}
	return v, nil
}

// Set sets a number with the rules of the text `key: value`. A value without its _sd key makes the
// standard deviation 0. An error (UnknownKey, OutOfRange or NegativeStdDev) changes nothing.
func (s *Settings) Set(key string, value float64) error {
	if kind, ok := s.setNumKind(key, value); !ok {
		return callError(kind)
	}
	return nil
}

// SetNamed selects a named set: dust_curve, air_index or velocity_convention.
func (s *Settings) SetNamed(key, name string) error {
	if kind, ok := s.setNamedKind(key, name); !ok {
		return callError(kind)
	}
	return nil
}

// GetNamed returns the name of the selected set of a set key.
func (s *Settings) GetNamed(key string) (string, error) {
	switch key {
	case "dust_curve":
		return dustName(s.DustCurve), nil
	case "air_index":
		return s.AirIndex.Key, nil
	case "velocity_convention":
		return velocityName(s.VelocityConvention), nil
	}
	return "", callError(UnknownKey)
}

// Validate checks every number of the record against its range.
func (s *Settings) Validate() error {
	c := *s
	for i := range keyTable {
		k := &keyTable[i]
		if k.Kind != KeyNumber {
			continue
		}
		v, ok := s.getKind(k.Key)
		if !ok {
			return callError(UnknownKey)
		}
		if kind, ok := c.setNumKind(k.Key, v); !ok {
			return callError(kind)
		}
	}
	for _, sd := range []string{"dust_curve.r_v_sd", "stellar_to_nebular_sd"} {
		v, _ := s.getKind(sd)
		if kind, ok := c.setNumKind(sd, v); !ok {
			return callError(kind)
		}
	}
	for _, r := range dustLayout(s.DustCurve) {
		for j := 0; j < max(r.n, 1); j++ {
			cc := s.DustCurve
			bad := false
			_, _ = editCoef(cc, r.stem, j, r.n != 0, func(p *float64) { bad = !isFiniteF(*p) })
			if bad {
				return callError(OutOfRange)
			}
		}
	}
	return nil
}

// Fingerprint returns the FNV-1a 64 bit hash of the written text (YAML).
func (s *Settings) Fingerprint() uint64 {
	h := uint64(0xcbf29ce484222325)
	for _, b := range []byte(s.YAML()) {
		h ^= uint64(b)
		h *= 0x100000001b3
	}
	return h
}

const writtenDenominatorLimit = 100_000

// numText writes a number as the Rust Display does; a number with 16 or more digits that is a
// fraction p/q (q up to 100000) with the same bits is written as the fraction.
func numText(v float64, fractionOK bool) string {
	if fractionOK && isFiniteF(v) && math.Floor(v) != v {
		digits := 0
		for _, c := range strconv.FormatFloat(v, 'e', -1, 64) {
			if c == 'e' {
				break
			}
			if c >= '0' && c <= '9' {
				digits++
			}
		}
		if digits > 15 {
			for q := 1; q <= writtenDenominatorLimit; q++ {
				qf := float64(q)
				p := math.Round(v * qf)
				if math.Abs(p) <= 9_007_199_254_740_992.0 && math.Float64bits(p/qf) == math.Float64bits(v) {
					return strconv.FormatFloat(p, 'f', -1, 64) + "/" + strconv.Itoa(q)
				}
			}
		}
	}
	return strconv.FormatFloat(v, 'f', -1, 64)
}

// YAML returns the settings as `.yml` text: every key with its number and its citation. Reading it
// with FromYAML gives an equal record.
func (s *Settings) YAML() string {
	var b strings.Builder
	line := func(f string, a ...string) { b.WriteString(f + strings.Join(a, "") + "\n") }
	b.WriteString("astroobs:\n")
	cite := dustCite(s.DustCurve)
	line("  dust_curve:   # ", cite)
	line("    set: ", dustName(s.DustCurve), "   # ", cite)
	rv, rsd := s.RV(), s.RVStdDev()
	line("    r_v: ", numText(rv, rsd == 0), "   # ", cite)
	if rsd != 0 {
		line("    r_v_sd: ", numText(rsd, false), "   # ", cite)
	}
	for _, r := range dustLayout(s.DustCurve) {
		for j := 0; j < max(r.n, 1); j++ {
			cc := s.DustCurve
			name := r.stem
			if r.n != 0 {
				name += "_" + strconv.Itoa(j)
			}
			_, _ = editCoef(cc, r.stem, j, r.n != 0, func(p *float64) {
				line("    ", name, ": ", numText(*p, true), "   # ", cite)
			})
		}
	}
	line("  stellar_to_nebular: ", numText(s.StellarToNebular, s.StellarToNebularStdDev == 0), "   # calzetti00")
	if s.StellarToNebularStdDev != 0 {
		line("  stellar_to_nebular_sd: ", numText(s.StellarToNebularStdDev, false), "   # calzetti00")
	}
	airCite := "greisen2006"
	if _, ok := s.AirIndex.Formula.(VacuumTwoTerm); ok {
		airCite = "shetrone2015"
	}
	line("  air_index:   # ", airCite)
	line("    set: ", s.AirIndex.Key, "   # ", airCite)
	f := s.AirIndex.Formula
	for _, n := range airNames(f) {
		_, _ = editAir(f, n, func(p *float64) { line("    ", n, ": ", numText(*p, true), "   # ", airCite) })
	}
	line("  velocity_convention: ", velocityName(s.VelocityConvention), "   # greisen2006")
	for _, kv := range []struct {
		k string
		v float64
	}{
		{"ab_zero_point", s.AbZeroPoint},
		{"st_zero_point", s.StZeroPoint},
		{"seeing_fried_factor", s.SeeingFriedFactor},
		{"seeing_wavelength_exponent", s.SeeingWavelengthExponent},
		{"dawes_coefficient", s.DawesCoefficient},
		{"rayleigh_exponent", s.RayleighExponent},
	} {
		line("  ", kv.k, ": ", numText(kv.v, true), "   # library_choice")
	}
	return b.String()
}

// Fraction returns num/den as the float64 nearest to it; ok is false for den below 1 or a value
// above 2^53.
func Fraction(num, den int64) (v float64, ok bool) {
	if den < 1 {
		return 0, false
	}
	return fractionParts(num < 0, absU64(num), uint64(den))
}

func absU64(n int64) uint64 {
	if n >= 0 {
		return uint64(n)
	}
	if m := -(n + 1); m >= 0 {
		return uint64(m) + 1
	}
	return 0
}

func fractionParts(negative bool, num, den uint64) (float64, bool) {
	const limit = 1 << 53
	if den < 1 || num > limit || den > limit {
		return 0, false
	}
	v := float64(num) / float64(den)
	if negative {
		v = -v
	}
	return v, true
}
