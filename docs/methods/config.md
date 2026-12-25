# Methods of src/config.rs

Each section says what the function calculates, the equation, the steps of the code, the range and the errors, and the derivation or the source.

## ConfigErrorKind::text

- What it calculates: the fixed English text of each kind of configuration error.
- Equation: a table from the 10 kinds to 10 texts, for example `UnknownKey` -> "unknown key".
- Steps in the code: one `match` on the kind; each arm returns a `&'static str`; no allocation.
- Range and errors: every input is valid; no error.
- **Definition**: the function is a lookup table that names each error kind; there is nothing to derive.

## Settings::apply_yaml

- What it calculates: apply a YAML text (the supported subset) to the settings and return how many keys it set.
- Equation: none; this is a parser and not a formula.
- Steps in the code: builds a `YamlIter` over the text and calls the shared `apply_entries`. That function first reads every entry and counts it, refuses a key that occurs two times (DuplicateKey) and a set line with a key that is not a set key (UnknownKey); it then works on a copy in three phases (named-set keys, then number keys that do not end in `_sd`, then the `_sd` keys) and replaces the settings only when all phases pass, so a failure changes nothing.
- Range and errors: `ConfigError` with a kind (UnknownKey, UnknownSet, BadNumber, OutOfRange, NegativeStdDev, BadSyntax, TooDeep, DuplicateKey, DuplicateSection, NotSupported), a line and a column range. A value is a quoted text or an unquoted token of letters, digits and `_ . + - /`; flow collections, anchors, tags and block scalars give NotSupported.
- **Definition**: the behaviour is the one stated in the steps: the function is a thin helper over `apply_entries` and defines no formula.

## Settings::apply_env_text

- What it calculates: apply a text of `RICEMATH_ASTROOBS_<KEY>=value` lines to the settings and return how many keys it set.
- Equation: none; this is a parser and not a formula.
- Steps in the code: builds an `EnvIter` over the text and calls the same `apply_entries`; the all-or-nothing rule and the three phases are those of apply_yaml.
- Range and errors: `ConfigError` with a kind (UnknownKey, UnknownSet, BadNumber, OutOfRange, NegativeStdDev, BadSyntax, TooDeep, DuplicateKey, DuplicateSection, NotSupported), a line and a column range. A value is a quoted text or an unquoted token of letters, digits and `_ . + - /`; flow collections, anchors, tags and block scalars give NotSupported.
- **Definition**: the behaviour is the one stated in the steps: the function is a thin helper over `apply_entries` and defines no formula.

## Settings::apply_env_var

- What it calculates: apply one environment variable (name and value) and return whether it was one of ours.
- Equation: none; this is a parser and not a formula.
- Steps in the code: returns Ok(false) when the name does not start with `RICEMATH_ASTROOBS_`; otherwise `env_entry` strips the prefix, maps the rest to a key (UnknownKey when it has none), removes one pair of matching quotes around the value, and the single entry goes through `apply_entries`; returns Ok(true).
- Range and errors: `ConfigError` with a kind (UnknownKey, UnknownSet, BadNumber, OutOfRange, NegativeStdDev, BadSyntax, TooDeep, DuplicateKey, DuplicateSection, NotSupported), a line and a column range. A value is a quoted text or an unquoted token of letters, digits and `_ . + - /`; flow collections, anchors, tags and block scalars give NotSupported.
- **Definition**: the behaviour is the one stated in the steps: the function is a thin helper over `apply_entries` and defines no formula.

## Settings::from_yaml

- What it calculates: make new settings from a YAML text.
- Equation: none; this is a parser and not a formula.
- Steps in the code: starts from `Settings::DEFAULT`, calls apply_yaml and returns the result; on an error the default is dropped and the error is returned.
- Range and errors: `ConfigError` with a kind (UnknownKey, UnknownSet, BadNumber, OutOfRange, NegativeStdDev, BadSyntax, TooDeep, DuplicateKey, DuplicateSection, NotSupported), a line and a column range. A value is a quoted text or an unquoted token of letters, digits and `_ . + - /`; flow collections, anchors, tags and block scalars give NotSupported.
- **Definition**: the behaviour is the one stated in the steps: the function is a thin helper over `apply_entries` and defines no formula.
