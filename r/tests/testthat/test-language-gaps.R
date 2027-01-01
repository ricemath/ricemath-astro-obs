# Given the C metadata API, when queried through R, then its records and bounds are preserved.
test_that("R exposes version and settings metadata", {
  expect_identical(astroobs_version(), as.character(packageVersion("ricemathastroobs")))
  expect_gt(settings_align(), 0L)
  n <- settings_key_count()
  expect_gt(n, 0L)
  entries <- lapply(seq_len(n) - 1L, settings_info)
  expect_length(unique(vapply(entries, `[[`, "", "key")), n)
  expect_true(all(vapply(entries, function(x) nzchar(x$text), logical(1))))
  expect_error(settings_info(n), class = "ricemath_error")
  expect_error(settings_info(-1), "index")
  expect_error(settings_info(0.5), "index")
  expect_error(settings_info(NA_real_), "index")
})

# Given oracle spectrum rows, when settings select their convention, then R replays each result.
test_that("R settings spectrum names replay the oracle table", {
  path <- file.path("..", "..", "..", "tests", "data", "spectrum.tsv")
  rows <- read.delim(path, comment.char = "#", check.names = FALSE)
  wanted <- c("air_refractivity", "air_wavelength_from_vacuum", "vacuum_wavelength_from_air",
              "velocity_from_redshift", "redshift_from_velocity", "velocity_from_wavelength")
  rows <- rows[rows[["function"]] %in% wanted, ]
  expect_setequal(unique(rows[["function"]]), setdiff(wanted, "redshift_from_velocity"))
  for (i in seq_len(nrow(rows))) {
    row <- rows[i, ]
    s <- settings_new()
    air <- startsWith(row[["function"]], "air_") || startsWith(row[["function"]], "vacuum_")
    set <- if (air) switch(row$set, ciddor = "ciddor1996", peck = "peck_reeder1972",
                           edlen = "edlen1953", iugg = "iugg1999") else row$set
    settings_set_named(s, if (air) "air_index" else "velocity_convention", set)
    fn <- get(row[["function"]])
    formal <- names(formals(fn))
    args <- list(row$a1)
    if (row[["function"]] == "velocity_from_wavelength") args <- c(args, list(row$a2))
    names(args) <- formal[seq_along(args) + 1L]
    actual <- do.call(fn, c(args, list(settings = s)))
    expect_lte(abs(actual - row$expected), 1e-10 * max(1, abs(row$expected)))
    # At extreme relativistic redshifts, rounding velocity near c loses inverse precision.
    # The forward oracle replay above still covers those rows.
    if (row[["function"]] == "velocity_from_redshift" && abs(row$a1) <= 10) {
      expect_lte(abs(redshift_from_velocity(velocity_km_s = actual, settings = s) - row$a1),
                 1e-10 * max(1, abs(row$a1)))
    }
  }
})

# Given generated wavelengths, when each dust selector is in settings, then both call forms agree.
test_that("R dust settings names retain the explicit curve results", {
  path <- file.path("..", "..", "..", "tests", "data", "spectrum.tsv")
  rows <- read.delim(path, comment.char = "#", check.names = FALSE)
  wavelengths <- rows$a1[rows[["function"]] == "air_refractivity" & rows$set == "ciddor"] / 10000
  # Use the common wavelength domain of all three curves.
  wavelengths <- wavelengths[wavelengths >= 0.12 & wavelengths <= 2.20]
  expect_gt(length(wavelengths), 0L)
  for (curve in c(0, 1, 2)) {
    s <- settings_new()
    settings_set_named(s, "dust_curve", c("ccm89", "ccm89_odonnell94", "calzetti00")[[curve + 1L]])
    r_v <- settings_get(s, "dust_curve.r_v")
    for (wave in wavelengths) {
      expect_identical(dust_extinction_ratio(wavelength_um = wave, settings = s),
                       dust_extinction_ratio(curve, wave, r_v))
      expect_identical(dust_extinction_coefficient(wavelength_um = wave, settings = s),
                       dust_extinction_coefficient(curve, wave, r_v))
      expect_identical(dust_extinction_magnitude(wavelength_um = wave, colour_excess = wave,
                                                settings = s),
                       dust_extinction_magnitude(curve, wave, r_v, wave))
    }
  }
})

# Given replay inputs, when uncertainty records use settings, then the measured and gradient forms agree.
test_that("R settings uncertainty records preserve value variance and gradient", {
  path <- file.path("..", "..", "..", "tests", "data", "spectrum.tsv")
  rows <- read.delim(path, comment.char = "#", check.names = FALSE)
  inputs <- rows$a1[rows[["function"]] == "air_refractivity" & rows$set == "ciddor"]
  expect_gt(length(inputs), 0L)
  s <- settings_new()
  for (input in inputs) {
    # Reuse generated wavelengths (angstrom to micrometre) and dimensionless test inputs.
    wavelength <- input / 10000
    value <- input / 10000
    sd <- value / 100
    dust <- dust_extinction_magnitude_with_u(s, wavelength, value, sd)
    prop <- dust_extinction_magnitude_with_propagate(s, wavelength, value, sd, 1)
    expect_identical(dust, prop[c("value", "std_dev", "note")])
    expect_identical(dust$value, dust_extinction_magnitude(wavelength_um = wavelength,
                                                         colour_excess = value, settings = s))
    k <- dust_extinction_coefficient(wavelength_um = wavelength, settings = s)
    expect_identical(prop$grad, k)
    expect_equal(dust$std_dev, abs(k * sd), tolerance = 1e-12)
    star <- stellar_colour_excess_with_u(s, value, sd)
    pstar <- stellar_colour_excess_with_propagate(s, value, sd, 1)
    expect_identical(star, pstar[c("value", "std_dev", "note")])
    expect_identical(star$value, stellar_colour_excess(nebular_colour_excess = value, settings = s))
    expect_identical(pstar$grad, settings_get(s, "stellar_to_nebular"))
    expect_equal(star$std_dev, sqrt((pstar$grad * sd)^2 +
                 (value * settings_get(s, "stellar_to_nebular_sd"))^2), tolerance = 1e-12)
  }
  settings_set(s, "dust_curve.r_v_sd", 0.5)
  wave <- inputs[[1]] / 10000
  k <- dust_extinction_coefficient(wavelength_um = wave, settings = s)
  up <- settings_copy(s)
  settings_set(up, "dust_curve.r_v", settings_get(s, "dust_curve.r_v") + 1)
  dk <- dust_extinction_coefficient(wavelength_um = wave, settings = up) - k
  p <- dust_extinction_magnitude_with_propagate(s, wave, value, sd)
  expect_equal(p$std_dev, sqrt((k * sd)^2 + (value * dk * 0.5)^2), tolerance = 1e-12)
  expect_identical(dust_extinction_magnitude_with_u(s, wave, value, sd)$std_dev, p$std_dev)
  settings_set(s, "stellar_to_nebular", 0.6)
  settings_set(s, "stellar_to_nebular_sd", 0.02)
  star <- stellar_colour_excess_with_u(s, value, sd)
  expect_equal(star$value, value * 0.6)
  expect_equal(star$std_dev, sqrt((0.6 * sd)^2 + (value * 0.02)^2))
  expect_identical(star, stellar_colour_excess_with_propagate(s, value, sd)[names(star)])
  settings_set(s, "stellar_to_nebular_sd", 0)
  expect_identical(stellar_colour_excess_with_u(s, value, 0)$std_dev, 0)
  expect_identical(stellar_colour_excess_with_propagate(s, value, 0)$std_dev, 0)
})

# Given malformed measurements, when either C form is called, then R reports an error without aborting.
test_that("R settings uncertainty checks dimensions deviations and correlation", {
  s <- settings_new()
  for (bad in c(-1, Inf, NaN)) {
    expect_error(stellar_colour_excess_with_u(s, 1, bad), class = "ricemath_error")
    expect_error(stellar_colour_excess_with_propagate(s, 1, bad), class = "ricemath_error")
    expect_error(dust_extinction_magnitude_with_u(s, 0.55, 1, bad), class = "ricemath_error")
    expect_error(dust_extinction_magnitude_with_propagate(s, 0.55, 1, bad), class = "ricemath_error")
  }
  expect_error(stellar_colour_excess_with_propagate(s, 1, 0, 0), class = "ricemath_error")
  expect_error(stellar_colour_excess_with_propagate(s, c(1, 2), 0), "one numeric")
  expect_error(stellar_colour_excess_with_propagate(s, 1, 0, c(1, 1)), "one numeric")
  expect_error(dust_extinction_magnitude_with_u(s, -1, 1, 0), class = "ricemath_error")
  expect_error(dust_extinction_magnitude_with_propagate(s, -1, 1, 0), class = "ricemath_error")
  expect_error(stellar_colour_excess_with_u(NULL, 1, 0), "settings_new")
})
