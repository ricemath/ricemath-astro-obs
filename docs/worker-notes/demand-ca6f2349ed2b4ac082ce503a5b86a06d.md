# Worker notes: ASTROOBS-X15-SEEING-DAWES-LIMIT-RS

- Search of src/ found no seeing and no Dawes limit function; only diffraction_limit (Airy) exists.
- Plan: add src/seeing.rs with dawes_limit (116/D arcsec, D in mm, returns radians), seeing_fwhm_fried (0.98 lambda/r0) and seeing_fwhm_power (FWHM scaling lambda^(-1/5)); register in lib.rs.
- Tests in tests/seeing.rs with mpmath reference values (route O), citations read: none.
- Write docs/expansion/x15-seeing-dawes-limit.md, then run tools/gate.sh.
