# Methods of src/settings.rs

Each section says what the function does, the steps of the code, the range and the errors, and the definition or the source. The record `Settings` holds numbers (each with a range in the table of keys) and three set fields (`dust_curve`, `air_index`, `velocity_convention`). A key that ends in `_sd` names the standard deviation of `dust_curve.r_v` or `stellar_to_nebular`. Every error of these methods has the line number 0 (the call, not a text line).

## Settings::info

- What it calculates: the table of the keys of the settings, a slice of `KeyInfo` (key, kind, default, range and citation key of each).
- Equation: none.
- Steps in the code: returns a reference to the constant table `KEYS` (11 entries).
- Range and errors: none.
- **Definition**: the function is the accessor of a constant table; the table is the definition of the keys, their ranges and defaults, as it is written in the source.

## Settings::r_v

- What it calculates: the R_V (the ratio of the total to the selective extinction) of the dust curve that is selected.
- Equation: none.
- Steps in the code: copies the dust curve and reads the value member that `r_v_mut` returns for it.
- Range and errors: none.
- **Definition**: the accessor of the R_V field of the selected curve.

## Settings::r_v_std_dev

- What it calculates: the standard deviation of the R_V of the selected dust curve.
- Equation: none.
- Steps in the code: copies the dust curve and reads the standard deviation member that `r_v_mut` returns.
- Range and errors: none.
- **Definition**: the accessor of the standard deviation field of R_V.

## Settings::get

- What it calculates: the number of a key.
- Equation: none.
- Steps in the code: strips a suffix `_sd`; `stellar_to_nebular` and its `_sd` are read from the `Measured`; every other key is found by `slot_mut` in a copy of the record (the numeric keys, the coefficient keys `dust_curve.<name>` and `air_index.<name>`, and `dust_curve.r_v_sd`); a key that is not found gives an error.
- Range and errors: `UnknownKey` for any other key (also the key of a set field).
- **Definition**: a lookup of the field that the key names; no number is calculated.

## Settings::set

- What it calculates: writes a number to a key.
- Equation: none.
- Steps in the code: strips `_sd`; `UnknownKey` when the key has no slot; takes the range of the key (`limits`); for an `_sd` key requires a value >= 0 (`NegativeStdDev`) and finite (`OutOfRange`); for a value requires finite and inside the closed range, or above the lower end when the range is open (`OutOfRange`); then writes. A value of `stellar_to_nebular` or of `dust_curve.r_v` sets its standard deviation to 0. The record does not change when there is an error.
- Range and errors: `UnknownKey`, `OutOfRange`, `NegativeStdDev`.
- **Definition**: a checked write of a field; the ranges are the ones of the table of keys (`seeing_fried_factor` is in (0, 2], `dust_curve.r_v` and `stellar_to_nebular` above 0).

## Settings::set_fraction

- What it calculates: writes the number num / den to a key, the f64 nearest to the fraction.
- Equation: value = num / den (see `fraction`).
- Steps in the code: calls `fraction(num, den)`; `BadNumber` when it has no value; then calls `Settings::set`.
- Range and errors: `BadNumber` for a refused fraction; `UnknownKey`, `OutOfRange` as `set`.
- **Definition**: `set` with the value of `fraction`; it lets the caller give an exact value as two integers.

## Settings::set_named

- What it calculates: selects a named set for a set field.
- Equation: none.
- Steps in the code: for `dust_curve` looks up the name (this sets the curve with its R_V and standard deviation); for `air_index` finds the set of that key among the sets of the code; for `velocity_convention` accepts `radio`, `optical` or `relativistic`; every other key gives `UnknownKey`.
- Range and errors: `UnknownSet` for a name that the field does not have; `UnknownKey` for a key that is not a set field. The record does not change when there is an error.
- **Definition**: a lookup in the list of the named sets of the code.

## Settings::get_named

- What it calculates: the name of the selected set of a set field.
- Equation: none.
- Steps in the code: returns the name of the dust curve (`ccm89` when the optical part of the curve is that of CCM89, else `ccm89_odonnell94`, for a Ccm form; a changed coefficient is not part of the name), the key of the air index set, or the name of the velocity convention.
- Range and errors: `UnknownKey` for a key that is not a set field.
- **Definition**: a lookup of the name of the selected set.

## Settings::validate

- What it calculates: checks every number of the record against the range of its key.
- Equation: none.
- Steps in the code: on a copy, for each numeric key in the order of the table calls the write of `set` with its current value (so the range check of `set` is the check); does the same for `dust_curve.r_v_sd` and `stellar_to_nebular_sd`; then checks that every coefficient of the dust curve is finite.
- Range and errors: `OutOfRange` or `NegativeStdDev`, for the first key that fails.
- **Definition**: the check is the range check of `set`, applied to each field; it adds no range of its own.

## Settings::yaml

- What it calculates: the text form of the whole record (`astroobs:` and the keys, in the order of the table), as a value that implements `Display`.
- Equation: none.
- Steps in the code: returns a wrapper; its `fmt` writes the dust curve with `set`, `r_v` (and `r_v_sd` when it is not 0) and each coefficient, then `stellar_to_nebular` (and its `_sd`), the air index set with its coefficients, the velocity convention, and the six numeric keys. Each line ends with a comment that holds the citation key of the field (`calzetti00`, `shetrone2015`, `greisen2006`, `library_choice` or the key of the dust curve).
- Range and errors: none.
- **Definition**: the text is the definition of the format that `Settings::from_yaml` reads (see docs/methods/config.md). The citation keys in the comments are text of the record; they are not the keys of docs/bibliography/works.toml.

## Settings::fingerprint

- What it calculates: a 64-bit number that identifies a set of settings.
- Equation: FNV-1a over the bytes of the text of `Settings::yaml`: h = 14695981039346656037; for each byte b: h = (h xor b) times 1099511628211, modulo 2^64.
- Steps in the code: writes the yaml text into a hasher with the offset basis 0xcbf29ce484222325 and the prime 0x100000001b3 and returns it.
- Range and errors: none. It is not a security hash.
- Gap: the offset basis and the prime of FNV-1a are not traced to a source that was read, so the function stays in the gap list. The result changes with any change of the yaml text.

## fraction

- What it calculates: the f64 nearest to the fraction num / den of two integers.
- Equation: `num / den`.
- Steps in the code: returns `None` when den < 1; takes the sign and the absolute values; returns `None` when an absolute value is above 2^53; builds the two numbers as exact f64 from the bits (`exact_integer`); divides.
- Range and errors: `None` for den < 1 or a number above 2^53 in size.
- **Derivation**: every integer up to 2^53 has an exact f64. The assumption is that the division of two f64 is rounded to the nearest f64 of the exact quotient (the rule of the arithmetic of the target machine). The one division then gives the nearest f64 to num / den. The sign is applied after the division, which is exact.
