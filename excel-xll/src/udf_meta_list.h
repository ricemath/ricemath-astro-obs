/* Stateless metadata: C suffix, Excel ID, argument shape, help, argument names. */
UDFM(version, VERSION, 0, "Version of the linked astroobs C library as text.", "")
UDFM(settings_align, SETTINGS_ALIGN, 0, "Alignment in bytes of a C settings block; no block is created.", "")
UDFM(settings_key_count, SETTINGS_KEY_COUNT, 0, "Number of keys in the C settings schema.", "")
UDFM(settings_info, SETTINGS_INFO, 1, "Zero-based key index; spills kind, default value, min, max, key, default name, unit, citation, locator, text.", "index")
