# Replays the result stream that the Rust fixture program writes (RICEMATH_ASTRO_OBS_RESULTS).
# No value is typed here: arguments and results come from the stream, made from the fixtures.

native_names <- c(
  "airmass_plane_parallel", "airmass_spherical", "airmass_exponential",
  "refraction_from_apparent", "refraction_from_true", "differential_refraction",
  "refraction_tan_series", "zenith_distance", "parallactic_angle",
  "hour_angle_at_zenith_distance", "observed_magnitude", "extra_atmospheric_magnitude",
  "transmission", "extinction_from_optical_depth", "optical_depth_from_extinction",
  "magnitude_from_flux_ratio", "flux_ratio_from_magnitude", "magnitude_sum",
  "distance_modulus", "distance_from_modulus", "absolute_magnitude",
  "magnitude_per_pixel", "count_rate", "ab_magnitude", "flux_density_from_ab",
  "st_magnitude", "flux_density_from_st", "flux_nu_from_lambda", "flux_lambda_from_nu",
  "plate_scale", "angular_size", "size_from_angle", "focal_plane_angle",
  "focal_plane_offset", "diffraction_limit", "signal_to_noise", "exposure_time",
  "limiting_source_rate", "langley_fit", "optical_depth_power_law", "angstrom_exponent",
  "rayleigh_optical_depth", "zenith_distance_rate", "parallactic_angle_rate",
  "magnitude_total", "surface_brightness", "apparent_magnitude",
  "magnitude_error_from_snr", "refraction_shell_from_apparent",
  "refraction_shell_from_true", "signal_to_noise_ccd", "exposure_time_ccd",
  "limiting_source_rate_ccd", "dawes_limit", "seeing_fwhm_fried", "seeing_fwhm_power"
)

hex_of <- function(x) paste(format(as.hexmode(as.integer(writeBin(x, raw(), size = 8, endian = "big"))), width = 2), collapse = "")
value_of <- function(h) {
  bytes <- as.raw(strtoi(substring(h, seq(1, 15, 2), seq(2, 16, 2)), 16L))
  readBin(bytes, "double", size = 8, endian = "big")
}
split_list <- function(s) if (identical(s, "-")) character() else strsplit(s, ",", fixed = TRUE)[[1]]

results_path <- Sys.getenv("RICEMATH_ASTRO_OBS_RESULTS")
skip_if(results_path == "", "RICEMATH_ASTRO_OBS_RESULTS is not set")

lines <- readLines(results_path)
end_line <- lines[length(lines)]
lines <- lines[-length(lines)]

test_that("the stream ends with a count that equals the line count", {
  expect_match(end_line, "^END [0-9]+$")
  expect_equal(as.integer(sub("END ", "", end_line)), length(lines))
})

replay <- function(line) {
  f <- strsplit(line, "\t", fixed = TRUE)[[1]]
  lane <- f[2]
  name <- native_names[as.integer(f[3]) + 1L]
  args <- vapply(split_list(f[5]), value_of, numeric(1), USE.NAMES = FALSE)
  if (name == "langley_fit") {
    n <- as.integer(args[1])
    args <- list(args[seq_len(n) + 1L], args[-seq_len(n + 1L)])
  } else if (name == "magnitude_total") {
    args <- list(args)
  } else {
    args <- as.list(args)
  }
  fn <- get(name, envir = asNamespace("ricemathastroobs"))
  got <- tryCatch(
    {
      v <- do.call(fn, c(args, list(single = lane == "f32")))
      c("0", paste(vapply(unname(v), hex_of, ""), collapse = ","), "-")
    },
    ricemath_error = function(e) c(as.character(e$status), "", if (nzchar(e$field)) e$field else "-")
  )
  want <- c(f[7], if (f[7] == "0") f[6] else "", f[8])
  if (identical(got, want)) NA_character_ else paste(f[4], lane, name, "got", paste(got, collapse = " "), "want", paste(want, collapse = " "))
}

test_that("every function has a line in both lanes", {
  tags <- strsplit(lines, "\t", fixed = TRUE)
  for (lane in c("f64", "f32")) {
    seen <- unique(vapply(tags[vapply(tags, function(t) t[2] == lane, NA)], function(t) native_names[as.integer(t[3]) + 1L], ""))
    expect_setequal(seen, native_names)
  }
})

test_that("every line replays with equal status, result bits and field", {
  diffs <- Filter(Negate(is.na), vapply(lines, replay, "", USE.NAMES = FALSE))
  expect_equal(length(diffs), 0L, info = paste(head(diffs, 10), collapse = "\n"))
})

# Given generated replay rows, when default settings are explicit, then results and errors match.
test_that("R settings forms replay the generated numerical cases", {
  wanted <- c("ab_magnitude", "flux_density_from_ab", "st_magnitude", "flux_density_from_st",
              "dawes_limit", "seeing_fwhm_fried", "seeing_fwhm_power", "rayleigh_optical_depth")
  settings <- settings_new()
  seen <- character()
  for (line in lines) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    name <- native_names[as.integer(f[3]) + 1L]
    if (f[2] != "f64" || !name %in% wanted) next
    seen <- c(seen, name)
    args <- as.list(vapply(split_list(f[5]), value_of, numeric(1), USE.NAMES = FALSE))
    fn <- get(name, envir = asNamespace("ricemathastroobs"))
    actual <- tryCatch({
      value <- do.call(fn, c(args, list(settings = settings)))
      c("0", hex_of(value), "-")
    }, ricemath_error = function(e) {
      c(as.character(e$status), "", if (nzchar(e$field)) e$field else "-")
    })
    # Settings is C argument one, so an InvalidInput argument position moves by one.
    status <- as.integer(f[7])
    if (bitwAnd(status, 255L) == 1L) status <- status + 256L
    expected <- c(as.character(status), if (f[7] == "0") f[6] else "", f[8])
    expect_identical(actual, expected, info = paste(name, f[4]))
  }
  expect_setequal(seen, wanted)
})
