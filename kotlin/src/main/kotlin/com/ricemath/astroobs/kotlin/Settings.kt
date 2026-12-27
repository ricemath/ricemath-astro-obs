// DO NOT EDIT: written by tools/gen_kotlin.py from the Java sources and the C headers.
package com.ricemath.astroobs.kotlin


/**
 * Make settings that hold the default value of each key.
 *
 * C function: rm_astroobs_settings_default
 */
fun defaultSettings(): Settings = Settings()

/**
 * Read the value of a key: a number, or the name of a named key.
 *
 * C function: rm_astroobs_settings_get, rm_astroobs_settings_get_named
 */
fun Settings.value(key: String): Any = get(key)

/**
 * Set a number key.
 *
 * C function: rm_astroobs_settings_set
 */
fun Settings.setNumber(key: String, value: Double) = set(key, value)

/**
 * Set a named key, for example a curve name.
 *
 * C function: rm_astroobs_settings_set_named
 */
fun Settings.setName(key: String, name: String) = setNamed(key, name)

/**
 * Apply settings text in YAML form and return the count of keys set.
 *
 * C function: rm_astroobs_settings_apply_yaml
 */
fun Settings.applyYamlText(text: String): Long = applyYaml(text)

/**
 * Apply settings text in environment form and return the count of keys set.
 *
 * C function: rm_astroobs_settings_apply_env_text
 */
fun Settings.applyEnvironmentText(text: String): Long = applyEnvText(text)

/**
 * Apply one environment variable; return true when the library knows its name.
 *
 * C function: rm_astroobs_settings_apply_env_var
 */
fun Settings.applyEnvironmentVariable(name: String, value: String): Boolean =
    applyEnvVar(name, value)

/**
 * Write the settings as YAML text.
 *
 * C function: rm_astroobs_settings_write_yaml
 */
fun Settings.toYaml(): String = yaml()

/**
 * Return the fingerprint of the settings.
 *
 * C function: rm_astroobs_settings_fingerprint
 */
fun Settings.fingerprintValue(): Long = fingerprint()

/**
 * Check the settings and throw an error when they are not valid.
 *
 * C function: rm_astroobs_settings_validate
 */
fun Settings.validateSettings() = validate()

/**
 * Describe each key: its value, its standard deviation and its source.
 *
 * C function: rm_astroobs_settings_info
 */
fun Settings.describeKeys(): Map<String, com.ricemath.astroobs.Settings.Entry> =
    describe()
