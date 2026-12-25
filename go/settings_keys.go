package astroobs

import "math"

// KeyKind says what a key holds.
type KeyKind int

// The two kinds of key.
const (
	// KeyNumber is a number.
	KeyNumber KeyKind = iota
	// KeySet is a choice of a named set.
	KeySet
)

// KeyInfo holds the facts about one key of the table of keys.
type KeyInfo struct {
	Key                     string
	Kind                    KeyKind
	Unit, Citation, Locator string
	Default                 float64
	DefaultName             string
	Min, Max                float64
	Text                    string
}

const noneRead = "library choice; no source text was read"

// keyTable is the table of keys; Info returns a copy.
var keyTable = [11]KeyInfo{
	{
		Key: "dust_curve", Kind: KeySet, Unit: "", Citation: "Cardelli, Clayton & Mathis 1989; O'Donnell 1994; Calzetti et al. 2000; Gordon et al. 2003", Locator: "Eq. 1 to 5; Section 2; Eq. 4 and 5; Table A3 (as in the module dust)",
		Default: math.NaN(), DefaultName: "ccm89_odonnell94", Min: math.NaN(), Max: math.NaN(),
		Text: "The dust curve: ccm89, ccm89_odonnell94, calzetti00 or smc_bar_g03.",
	},
	{
		Key: "dust_curve.r_v", Kind: KeyNumber, Unit: "magnitude per magnitude", Citation: "the source of the selected curve", Locator: "as in the module dust",
		Default: 31.0 / 10.0, DefaultName: "", Min: 0.0, Max: math.Inf(1),
		Text: "R_V = A(V) / E(B-V) of the selected curve; above 0. Selecting a curve sets it.",
	},
	{
		Key: "stellar_to_nebular", Kind: KeyNumber, Unit: "ratio", Citation: "Calzetti et al. 2000", Locator: "Eq. 3",
		Default: StellarToNebularCalzetti00, DefaultName: "", Min: 0.0, Max: math.Inf(1),
		Text: "Stellar to nebular colour excess; above 0.",
	},
	{
		Key: "air_index", Kind: KeySet, Unit: "", Citation: "Shetrone et al. 2015; Greisen et al. 2006", Locator: "Appendix A, Eq. A1, Table 10; Eq. 65",
		Default: math.NaN(), DefaultName: "ciddor1996", Min: math.NaN(), Max: math.NaN(),
		Text: "The air index set: ciddor1996, peck_reeder1972, edlen1953 or iugg1999.",
	},
	{
		Key: "velocity_convention", Kind: KeySet, Unit: "", Citation: "Greisen et al. 2006", Locator: "Tables 3 and 4",
		Default: math.NaN(), DefaultName: "optical", Min: math.NaN(), Max: math.NaN(),
		Text: "The velocity convention: radio, optical or relativistic.",
	},
	{
		Key: "ab_zero_point", Kind: KeyNumber, Unit: "magnitude, for erg/s/cm^2/Hz", Citation: noneRead, Locator: "missing",
		Default: abZeroPoint, DefaultName: "", Min: 40.0, Max: 60.0,
		Text: "Zero point of the AB magnitude for a flux density per frequency.",
	},
	{
		Key: "st_zero_point", Kind: KeyNumber, Unit: "magnitude, for erg/s/cm^2/A", Citation: noneRead, Locator: "missing",
		Default: stZeroPoint, DefaultName: "", Min: 10.0, Max: 30.0,
		Text: "Zero point of the ST magnitude for a flux density per wavelength.",
	},
	{
		Key: "seeing_fried_factor", Kind: KeyNumber, Unit: "ratio", Citation: noneRead, Locator: "missing",
		Default: 49.0 / 50.0, DefaultName: "", Min: 0.0, Max: 2.0,
		Text: "Factor of the Fried form of the seeing FWHM; above 0.",
	},
	{
		Key: "seeing_wavelength_exponent", Kind: KeyNumber, Unit: "ratio", Citation: noneRead, Locator: "missing",
		Default: seeingExponent, DefaultName: "", Min: -2.0, Max: 2.0,
		Text: "Exponent of the wavelength in the power form of the seeing FWHM.",
	},
	{
		Key: "dawes_coefficient", Kind: KeyNumber, Unit: "arcsecond times millimetre", Citation: noneRead, Locator: "missing",
		Default: 116.0, DefaultName: "", Min: 50.0, Max: 300.0,
		Text: "Coefficient of the Dawes limit.",
	},
	{
		Key: "rayleigh_exponent", Kind: KeyNumber, Unit: "ratio", Citation: noneRead, Locator: "missing",
		Default: 4.0, DefaultName: "", Min: 3.0, Max: 5.0,
		Text: "Exponent of the wavelength in the Rayleigh optical depth.",
	},
}
