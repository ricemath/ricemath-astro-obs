use strict;
use warnings;

# name => [file, usage, see also, imports, example lines]
my %d = (
    text => ['src/config.rs', 'Call it on a kind to show the text of an error.', '[`ConfigError`]: the error that holds the kind.', 'ricemath_astro_obs::config::ConfigErrorKind', 'assert_eq!(ConfigErrorKind::UnknownKey.text(), "unknown key");'],
    apply_yaml => ['src/config.rs', 'Pass the text of a `.yml` file; the result is the number of lines applied.', '[`Settings::from_yaml`]: the defaults, then this.', 'ricemath_astro_obs::settings::Settings', "let mut s = Settings::DEFAULT;\n    assert_eq!(s.apply_yaml(\"astroobs:\\n  st_zero_point: 21.2\\n\"), Ok(1));"],
    apply_env_text => ['src/config.rs', 'Pass the text of a `.env` file.', '[`Settings::apply_env_var`]: one variable.', 'ricemath_astro_obs::settings::Settings', "let mut s = Settings::DEFAULT;\n    assert_eq!(s.apply_env_text(\"RICEMATH_ASTROOBS_ST_ZERO_POINT=21.2\\n\"), Ok(1));"],
    apply_env_var => ['src/config.rs', 'Pass the name and the value of one environment variable.', '[`Settings::apply_env_text`]: a `.env` text.', 'ricemath_astro_obs::settings::Settings', "let mut s = Settings::DEFAULT;\n    assert_eq!(s.apply_env_var(\"HOME\", \"x\"), Ok(false));"],
    from_yaml => ['src/config.rs', 'Pass the text of a `.yml` file; the result starts from the defaults.', '[`Settings::apply_yaml`]: applies to settings that exist.', 'ricemath_astro_obs::settings::Settings', 'assert_eq!(Settings::from_yaml("").unwrap(), Settings::DEFAULT);'],
    info => ['src/settings.rs', 'Read the table to show or check the keys.', '[`Settings::get`]: the value of a key.', 'ricemath_astro_obs::settings::Settings', 'assert_eq!(Settings::info().len(), 11);'],
    r_v => ['src/settings.rs', 'Read the `R_V` that the `_with` functions of the dust module use.', '[`Settings::r_v_std_dev`]: its standard deviation.', 'ricemath_astro_obs::settings::Settings', 'assert_eq!(Settings::DEFAULT.r_v(), 3.1);'],
    r_v_std_dev => ['src/settings.rs', 'Read the standard deviation of `R_V`.', '[`Settings::r_v`]: the value.', 'ricemath_astro_obs::settings::Settings', 'assert_eq!(Settings::DEFAULT.r_v_std_dev(), 0.0);'],
    get => ['src/settings.rs', 'Pass a key of the table, a coefficient key or an `_sd` key.', '[`Settings::set`]: the write.', 'ricemath_astro_obs::settings::Settings', 'assert_eq!(Settings::DEFAULT.get("ab_zero_point"), Ok(48.60));'],
    set => ['src/settings.rs', 'Pass a key and a number.', '[`Settings::get`]: the read.', 'ricemath_astro_obs::settings::Settings', "let mut s = Settings::DEFAULT;\n    s.set(\"st_zero_point\", 21.2).unwrap();\n    assert_eq!(s.st_zero_point, 21.2);"],
    set_named => ['src/settings.rs', 'Pass a set field and the name of a set.', '[`Settings::get_named`]: the read.', 'ricemath_astro_obs::settings::Settings', "let mut s = Settings::DEFAULT;\n    s.set_named(\"velocity_convention\", \"radio\").unwrap();\n    assert_eq!(s.get_named(\"velocity_convention\"), Ok(\"radio\"));"],
    get_named => ['src/settings.rs', 'Pass a set field.', '[`Settings::set_named`]: the write.', 'ricemath_astro_obs::settings::Settings', 'assert_eq!(Settings::DEFAULT.get_named("air_index"), Ok("ciddor1996"));'],
    validate => ['src/settings.rs', 'Call it after a change by attribute.', '[`Settings::set`]: checks one number when it writes it.', 'ricemath_astro_obs::settings::Settings', 'assert!(Settings::DEFAULT.validate().is_ok());'],
    yaml => ['src/settings.rs', 'Format the result with `to_string()` or `write!`.', '[`Settings::from_yaml`]: reads the text back.', 'ricemath_astro_obs::settings::Settings', 'assert!(Settings::DEFAULT.yaml().to_string().starts_with("astroobs:"));'],
    fingerprint => ['src/settings.rs', 'Log it with a result, so that the settings can be found again.', '[`Settings::yaml`]: the text that it hashes.', 'ricemath_astro_obs::settings::Settings', 'assert_eq!(Settings::DEFAULT.fingerprint(), Settings::default().fingerprint());'],
);

for my $name (sort keys %d) {
    my ($file, $usage, $see, $use, $ex) = @{ $d{$name} };
    local $/;
    open my $in, '<', $file or die "$file: $!";
    my $t = <$in>;
    close $in;
    my $block = "    ///\n    /// # Usage\n    ///\n    /// $usage\n    ///\n    /// # See also\n    ///\n    /// $see\n    ///\n    /// # Examples\n    ///\n    /// ```\n    /// use $use;\n    /// $ex\n    /// ```\n";
    $block =~ s/\n    \/\/\/ (?=[^\n]*\n)/\n    \/\/\/ /g;
    # indent continuation lines of the example inside the doc comment
    $block =~ s/\n    ([a-z!])/\n    \/\/\/ $1/g;
    $t =~ s/\n((?:    #\[must_use\]\n)?    pub (?:const )?fn \Q$name\E\b)/\n$block$1/ or die "no $name";
    open my $out, '>', $file or die;
    print $out $t;
    close $out;
}
