# astroobs: settings record, config text and `_with` functions (Rust)

Task `ASTROOBS-SETTINGS-AND-CONFIG-TEXT-RS`. Modules `settings` and `config`, all `f64`, no allocation, no new dependency. No present function and no present result changed. The user page is `docs/pages/settings.md`.

The new functions are not re-exported at the crate root (as the functions of `dust` and `spectrum`), so the page check of the gate needs no section in the language pages and no line `Not in this language:`.

## Signatures

Module `settings`:

```rust
pub struct Settings { pub dust_curve: DustCurve, pub stellar_to_nebular: Measured<f64>,
    pub air_index: AirIndexSet, pub velocity_convention: VelocityConvention,
    pub ab_zero_point: f64, pub st_zero_point: f64, pub seeing_fried_factor: f64,
    pub seeing_wavelength_exponent: f64, pub dawes_coefficient: f64, pub rayleigh_exponent: f64 }
impl Settings {
    pub const DEFAULT: Self;                      // Default gives it
    pub const fn info() -> &'static [KeyInfo];
    pub fn r_v(&self) -> f64;
    pub fn r_v_std_dev(&self) -> f64;
    pub fn get(&self, key: &str) -> Result<f64, ConfigError>;
    pub fn set(&mut self, key: &str, value: f64) -> Result<(), ConfigError>;
    pub fn set_named(&mut self, key: &str, name: &str) -> Result<(), ConfigError>;
    pub fn get_named(&self, key: &str) -> Result<&'static str, ConfigError>;
    pub fn validate(&self) -> Result<(), ConfigError>;
    pub fn yaml(&self) -> impl core::fmt::Display + '_;
    pub fn fingerprint(&self) -> u64;
}
pub struct KeyInfo { pub key, pub kind: KeyKind, pub unit, pub citation, pub locator,
    pub default: f64, pub default_name, pub min: f64, pub max: f64, pub text }
pub enum KeyKind { Number, Set }                  // non_exhaustive
```

Module `config`:

```rust
pub struct ConfigError { pub kind: ConfigErrorKind, pub line: u32, pub start: u32, pub end: u32 }
pub enum ConfigErrorKind { UnknownKey, UnknownSet, BadNumber, OutOfRange, NegativeStdDev,
    BadSyntax, TooDeep, DuplicateKey, DuplicateSection, NotSupported }   // non_exhaustive
impl ConfigErrorKind { pub const fn text(self) -> &'static str; }
impl Settings {
    pub fn apply_yaml(&mut self, text: &str) -> Result<usize, ConfigError>;
    pub fn apply_env_text(&mut self, text: &str) -> Result<usize, ConfigError>;
    pub fn apply_env_var(&mut self, name: &str, value: &str) -> Result<bool, ConfigError>;
    pub fn from_yaml(text: &str) -> Result<Self, ConfigError>;
}
```

Functions that use the settings (each in the module of the plain function):

```rust
// dust
pub fn dust_extinction_ratio_with(s: &Settings, wavelength_um: f64) -> Result<f64, Error>;
pub fn dust_extinction_coefficient_with(s: &Settings, wavelength_um: f64) -> Result<f64, Error>;
pub fn dust_extinction_magnitude_with(s: &Settings, wavelength_um: f64, colour_excess: f64) -> Result<f64, Error>;
pub fn stellar_colour_excess_with(s: &Settings, nebular_colour_excess: f64) -> Result<f64, Error>;
pub fn dust_extinction_magnitude_with_u(s: &Settings, wavelength_um: f64, colour_excess: Measured<f64>) -> Result<Uncertain<f64>, UncertainError>;
pub fn stellar_colour_excess_with_u(s: &Settings, nebular_colour_excess: Measured<f64>) -> Result<Uncertain<f64>, UncertainError>;
// spectrum
pub fn air_refractivity_with(s: &Settings, vacuum_wavelength: f64) -> Result<f64, Error>;
pub fn air_wavelength_from_vacuum_with(s: &Settings, vacuum_wavelength: f64) -> Result<f64, Error>;
pub fn vacuum_wavelength_from_air_with(s: &Settings, air_wavelength: f64) -> Result<f64, Error>;
pub fn velocity_from_redshift_with(s: &Settings, redshift: f64) -> Result<f64, Error>;
pub fn redshift_from_velocity_with(s: &Settings, velocity_km_s: f64) -> Result<f64, Error>;
pub fn velocity_from_wavelength_with(s: &Settings, wavelength: f64, rest_wavelength: f64) -> Result<f64, Error>;
// fluxdensity
pub fn ab_magnitude_with(s: &Settings, flux_density: f64) -> Result<f64, Error>;
pub fn flux_density_from_ab_with(s: &Settings, magnitude: f64) -> Result<f64, Error>;
pub fn st_magnitude_with(s: &Settings, flux_density: f64) -> Result<f64, Error>;
pub fn flux_density_from_st_with(s: &Settings, magnitude: f64) -> Result<f64, Error>;
// seeing
pub fn dawes_limit_with(s: &Settings, aperture: f64) -> Result<f64, Error>;
pub fn seeing_fwhm_fried_with(s: &Settings, wavelength: f64, r0: f64) -> Result<f64, Error>;
pub fn seeing_fwhm_power_with(s: &Settings, fwhm_ref: f64, wavelength: f64, reference_wavelength: f64) -> Result<f64, Error>;
// extinction
pub fn rayleigh_optical_depth_with(s: &Settings, tau_ref: f64, wavelength: f64, wavelength_ref: f64, pressure: f64, pressure_ref: f64) -> Result<f64, Error>;
```

## Choices and differences from the task text

- **Present numbers.** AB: the present function uses `8.9` for jansky; the zero point of the settings is for erg/s/cm^2/Hz (48.60). It is converted once as `8.9 + (48.60 - zero point)`, so the default adds exactly 0 and gives the present bits. ST: 21.10 is the present number. Fried factor: `49/50` is the same `f64` as 0.98. Dawes: 116. Rayleigh: the present code multiplies `(r r)(r r)`. Seeing power: the present code divides `-ln(ratio)` by 5. No present number differs from the text of the task.
- **Default bits for a changed exponent.** `seeing_fwhm_power_with` and `rayleigh_optical_depth_with` use the expression of the plain function when the exponent has the bits of the default (-0.2, 4). Another exponent `e` gives `exp(e ln(ratio))` and `pow(ratio, e)` (libm). A product by the `f64` 0.2 is not always the bits of a division by 5, so the branch keeps the bits of the default.
- **Coefficient keys.** The arrays of a curve have the key `name_index`: `opt_a_0` to `opt_a_8`, `uv_a_0` to `uv_a_6`, `fuv_a_0` to `fuv_a_3`, `red_0`, `blue_3`, `f_form_2`. The fields `valid_min` and `valid_max` of an air set are not coefficients and have no key.
- **Name of the dust curve in written text.** `DustCurve` has no key. A curve of the Ccm form is written as `ccm89` when its optical part is that of `CCM89`, else as `ccm89_odonnell94`; the lines of all coefficients that follow give the exact curve, so `from_yaml` of the text gives an equal record.
- **Standard deviation.** Only `dust_curve.r_v` and `stellar_to_nebular` have an `_sd` key (the record holds no other standard deviation). Any other `_sd` key is `UnknownKey`.
- **Order of errors.** The text is read in three passes: set names, then numbers, then `_sd` lines. A syntax error stops the first pass; the error of a value is found in the pass of its key, so with two errors the one of the earlier pass is reported.
- **Quoted numbers.** A number in quotes is accepted as a number (rule 4 allows quotes). A full YAML parser reads it as a string.
- **Tabs.** A tab in the indentation is an error in any section, also in a section that this library ignores.
- **Allocation.** Keys are built in a 64 byte buffer on the stack; a longer key is `UnknownKey`.

## Forms with uncertainty

- `dust_extinction_magnitude_with_u` and `stellar_colour_excess_with_u`: first-order rule. For `A = k E`, `k` is linear in `R_V` in all three curve forms, so `dk/dR_V = k(R_V + 1) - k(R_V)`; the wavelength is exact. For the product `n f` the two terms add in quadrature.
- No `_with_u` form for the other functions. Reason: their settings have no standard deviation in the record (the zero points, exponents, coefficients, the air set and the convention are exact choices). A caller who needs the uncertainty of such a function uses the `_u` form of the plain function.

## Not built

Nothing of the task text is left out. `flux_corrected_for_extinction` and `colour_excess_from_line_ratio` have no setting (the intrinsic Balmer ratio stays an argument).

## Tests

`tests/settings.rs`: every function with `Settings::DEFAULT` against the plain function (bits); named sets; attribute, `.yml` and `.env` give the same settings and results; each accepted and each refused form with kind, line and byte range; an error changes nothing; written text and fingerprint; the table of keys; the forms with uncertainty.
