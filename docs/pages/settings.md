# Settings

Researchers can have their own opinion about some numbers and choices of this library. The record `Settings` (module `settings`) holds them in one place. Each default is a choice of the library and no judgment about the papers.

There are three ways to set a value. All three give the same result.

1. **As an attribute:** `let mut s = Settings::DEFAULT; s.ab_zero_point = 48.5;`, or `s.set("ab_zero_point", 48.5)`, or `s.set_named("velocity_convention", "radio")`.
2. **With `.yml` text:** `s.apply_yaml(text)` or `Settings::from_yaml(text)`.
3. **With `.env` text or environment variables:** `s.apply_env_text(text)` or `s.apply_env_var(name, value)`.

The core crate has no file access and does not read the environment, and it allocates nothing. It parses text that the caller gives it. The packages of the other languages read the file and the environment and call these functions, so that all languages accept the same text. The example `examples/settings_file.rs` reads a file `ricemath.yml` with the standard library.

The functions that use the settings are the `_with` functions; see [the function page](functions.md). With `Settings::DEFAULT` each gives the same bits as the plain function.

The native Excel XLL exposes schema metadata through `ASTROOBS.VERSION()`,
`ASTROOBS.SETTINGS_ALIGN()`, `ASTROOBS.SETTINGS_KEY_COUNT()` and
`ASTROOBS.SETTINGS_INFO(index)`. The index is zero based; the last function spills ten fields
(kind, default value, min, max, key, default name, unit, citation, locator, text).
Worksheet cells cannot own the opaque C settings block, so these calls do not create or mutate
settings. See [the XLL reference](../excel-xll.md#settings) and
[the technical exclusions](../language-coverage.md).

## The keys

The ranges are wide limits against a typing error, not measured limits. A value outside its range is an error.

| Key | Default | Unit | Range | Source |
|---|---|---|---|---|
| `dust_curve` | `ccm89_odonnell94` | a named set: `ccm89`, `ccm89_odonnell94`, `calzetti00`, `smc_bar_g03` | | Cardelli, Clayton and Mathis 1989; O'Donnell 1994; Calzetti et al. 2000; Gordon et al. 2003 (as in the module `dust`) |
| `dust_curve.r_v` | 3.1 (the value of the curve) | magnitude per magnitude | above 0 | the source of the curve |
| `dust_curve.<name>` | the value of the curve | | finite | the number fields of the selected curve, for example `opt_a_3`, `scale`, `c1` |
| `stellar_to_nebular` | 0.44, standard deviation 0.03 | ratio | above 0 | Calzetti et al. 2000, Eq. 3 |
| `air_index` | `ciddor1996` | a named set: `ciddor1996`, `peck_reeder1972`, `edlen1953`, `iugg1999` | | Shetrone et al. 2015; Greisen et al. 2006 (as in the module `spectrum`) |
| `air_index.<name>` | the value of the set | | finite | the coefficients of the selected set (`a`, `b1`, `c1`, `b2`, `c2` or `a0`, `a2`, `a4`) |
| `velocity_convention` | `optical` | `radio`, `optical`, `relativistic` | | Greisen et al. 2006 |
| `ab_zero_point` | 48.60 | magnitude, for erg/s/cm^2/Hz | 40 to 60 | library choice (`read: none`) |
| `st_zero_point` | 21.10 | magnitude, for erg/s/cm^2/A | 10 to 30 | library choice (`read: none`) |
| `seeing_fried_factor` | 0.98 | ratio | above 0, at most 2 | library choice (`read: none`) |
| `seeing_wavelength_exponent` | -1/5 | ratio | -2 to 2 | library choice (`read: none`) |
| `dawes_coefficient` | 116 | arcsecond times millimetre | 50 to 300 | library choice (`read: none`) |
| `rayleigh_exponent` | 4 | ratio | 3 to 5 | library choice (`read: none`) |

`Settings::info()` gives the same table in code (unit, citation, locator, default, range and one line of text). The intrinsic Balmer ratio and a spectral index have no setting: each stays an argument.

Selecting a curve also sets `dust_curve.r_v` and its standard deviation to the values of that curve; a line `dust_curve.r_v` after it changes them. Selecting a named set replaces the whole set. Lines that change one coefficient of the same field apply after the selection, in any order of the lines in the text.

A key `key_sd` sets the standard deviation of `key` (only `dust_curve.r_v` and `stellar_to_nebular` have one). When a text sets `key` and not `key_sd`, the standard deviation becomes 0: a user who replaces a measured default with their own number gets an exact number until they give its standard deviation.

## The `.yml` form

The accepted text is a small subset of YAML 1.2. A file that this parser accepts has the same meaning for a full YAML parser.

```yaml
# ricemath.yml: one file can hold the sections of more than one library
astroobs:
  dust_curve: calzetti00             # a named curve
  dust_curve.r_v: 4.05               # one number of the selected curve; exact without an _sd line
  dust_curve.r_v_sd: 0.80            # its standard deviation
  stellar_to_nebular: 0.44           # a number
  stellar_to_nebular_sd: 0.03
  velocity_convention: radio         # a choice by name
  air_index:                         # a set as a nested block
    set: ciddor1996
  ab_zero_point: 48.60
cosmo:
  parameters: planck2018_ttteee_lowe_lensing   # a section of another library: ignored here
```

Rules:

1. Lines end with LF or CR LF. A `#` at the start of a line or after a space starts a comment. Empty lines are ignored. Indentation is spaces only; a tab in the indentation is an error. A document start line `---` is allowed once at the top.
2. A top-level key is a section. This library reads the section `astroobs` and ignores every other section with all of its lines. A file without the section `astroobs` sets nothing and is not an error. A file where the section appears two times is an error.
3. In the section, a line is `key: value` or `key:` followed by a block that is indented more. A block has only `key: value` lines: at most two levels below the section name. A deeper level is an error; the error names the first line of the deeper block. In a block of a set field, the line `set: name` selects a named set.
4. A value is a number in decimal or scientific notation (the text that Rust `str::parse::<f64>` accepts, but not `inf`, `infinity` or `nan`), or a word of letters, digits, `_`, `.`, `+` and `-`. A value can be in single or double quotes; a quoted value has no escape characters. Lists (`- item`, `[a, b]`), flow mappings (`{a: 1}`), anchors, aliases, tags, multi-line strings and a key that occurs two times are errors.
5. `key_sd` sets the standard deviation of `key`; see above.
6. Selecting a named set replaces the whole set; see above.
7. An unknown key in the section `astroobs`, an unknown set name, a value outside its range and a negative standard deviation are errors. A spelling mistake never changes a result silently.

`apply_yaml` returns the number of `key: value` lines that it applied. A `set:` line counts as one line. An `apply` function changes nothing when it returns an error.

## The `.env` form and environment variables

One line for each value. The name is `RICEMATH_ASTROOBS_` and the key in capitals; a `.` of a key is written as two underscores.

```sh
RICEMATH_ASTROOBS_DUST_CURVE=calzetti00
RICEMATH_ASTROOBS_DUST_CURVE__R_V=4.05
RICEMATH_ASTROOBS_DUST_CURVE__R_V_SD=0.80
RICEMATH_ASTROOBS_VELOCITY_CONVENTION=radio
```

Rules for `.env` text: one `NAME=value` on a line; empty lines and lines that start with `#` are ignored; `export ` before the name is allowed; the value can be in single or double quotes; spaces around the value are removed; no variable expansion and no escape characters. A line whose name does not start with `RICEMATH_ASTROOBS_` is ignored (the file can hold the values of other programs). A name with this start and an unknown key is an error. Rules 5 to 7 of the `.yml` form apply. `apply_env_var` returns `false` when the name is not for this library; for a single variable the line is 0 and the byte ranges are in the name and in the value.

## Written text and the fingerprint

`Settings::yaml()` writes the section `astroobs` with every numeric field (and its `_sd` line when it is not 0) and every set field as a nested block with `set:` (the key of the set) and all coefficients, in the order of the table of keys. Each line ends with a comment that holds the citation key. `Settings::from_yaml` of the written text gives a `Settings` that is equal to the first one. `Settings::fingerprint()` is FNV-1a (64 bit) of the bytes of that text: it identifies a set of settings in a paper or a log. It is not a security hash.

## Fractions

A number can be a fraction `p/q` of two integers, in the `.yml` form and in the `.env` form, for a value and for a `_sd` line. Write an exact number (1/3, 743/336) as a fraction, not as rounded decimal text: the value is the `f64` nearest to the fraction. The form is an optional sign, digits, `/`, digits, with no space, no decimal point and no exponent. `q` is 1 or more, and `p` and `q` are at most 2^53 in size. Quotes work as for each other number. Another text with a `/` in a numeric key is `BadNumber`, and the settings do not change.

```yaml
astroobs:
  stellar_to_nebular: 1/3
  stellar_to_nebular_sd: 1/8
```

```sh
RICEMATH_ASTROOBS_STELLAR_TO_NEBULAR=1/3
RICEMATH_ASTROOBS_STELLAR_TO_NEBULAR_SD=1/8
```

`Settings::set_fraction(key, num, den)` sets a key from two integers, and `settings::fraction(num, den)` gives the value. `Settings::yaml()` writes a value as `p/q` when it has no standard deviation (or 0), is not an integer, its shortest decimal text has more than 15 digits, and a fraction with `q` of at most 100000 gives the same `f64`; the text gives the same settings back, bit for bit.

## Errors

`ConfigError { kind, line, start, end }`: the line number (first line 1; 0 for a call of `set`) and the byte range in the text of the key or value that is wrong. Display: `line {line}: {text of the kind}`.

| Kind | When |
|---|---|
| `UnknownKey` | a key that this library does not have (range: the key) |
| `UnknownSet` | a name that the set field does not have (range: the value) |
| `BadNumber` | a value that is not a finite number (range: the value) |
| `OutOfRange` | a value outside the range of its key (range: the value) |
| `NegativeStdDev` | a standard deviation below 0 (range: the value) |
| `BadSyntax` | text that the grammar does not accept |
| `TooDeep` | more than two levels below the section name (range: the key of the first deeper line) |
| `DuplicateKey` | a key that occurs two times (range: the second key) |
| `DuplicateSection` | the section `astroobs` occurs two times (range: the second name) |
| `NotSupported` | correct YAML outside the subset: a list, a flow mapping, an anchor, an alias, a tag, a multi-line string |

## Ada names

In `Ricemath_Astro_Obs.Settings`, `Get_Value` reads a number and `Get_Named`
reads the selected dust curve, air index or velocity convention into an
`Ada.Strings.Unbounded.Unbounded_String`. Both return a `Config_Result`.
`Yaml` returns the serialized settings. Pass a `NAME=value` line to
`Apply_Env_Text` to apply an environment assignment. Use setters and text
parsers to check values before use; direct record edits bypass those checks.
The native `Settings_Record` supplies typed fields and compiler alignment
instead of the C handle and key registry. See [the Ada settings guide](../../ada/README.md).
