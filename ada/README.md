# Ada settings

See [the Ada guide](../docs/ada.md) for installation and the numerical API.

`Ricemath_Astro_Obs.Settings` provides `Default`, `Get_Value`, `Set`,
`Set_Named`, `Apply_Yaml`, `Apply_Env_Text`, `Read_File`, `Yaml`, and
`Fingerprint`. `Get_Named (Item, Key, Name, Result)` reads the selected
`dust_curve`, `air_index`, or `velocity_convention` as an
`Ada.Strings.Unbounded.Unbounded_String`. An unknown or numeric key gives
`Unknown_Key` with an empty name. A successful read has `Result.Count = 0`.

Ada owns a typed `Settings_Record`; its alignment and fields come from the
compiler. It has no opaque C handle or C key metadata registry. Assign values
through the setters or text parsers to check their ranges; direct field edits
bypass these checks. Apply one environment assignment by passing a `NAME=value`
line to `Apply_Env_Text`. `Yaml` returns the serialized settings as a string.
See [language coverage](../docs/language-coverage.md) for the C API mappings.

The settings replay test is `tests/settings_check.adb`. It reads
`tools/settings_cases/cases.tsv` and the Rust-generated answers, including
named selection and lookup. The project gate builds and runs it.
