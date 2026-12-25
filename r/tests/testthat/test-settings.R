# Given settings text, when applied, then the config cases of the Rust test hold in R.
good <- c(
  "astroobs:\n  dust_curve: calzetti00\n  dust_curve.r_v: 4.05\n  dust_curve.r_v_sd: 0.80\n  stellar_to_nebular: 0.44\n  velocity_convention: radio\n  ab_zero_point: 48.60\n",
  "astroobs:\r\n  dawes_coefficient: '1.2e2'\r\n",
  "",
  "astroobs:\n  air_index: edlen1953\n  seeing_fried_factor: 0.9\n"
)

test_that("accepted text round trips through the written text", {
  for (text in good) {
    first <- settings_new()
    settings_apply_yaml(first, text)
    settings_validate(first)
    again <- settings_new()
    settings_apply_yaml(again, settings_yaml(first))
    expect_equal(settings_yaml(again), settings_yaml(first))
    expect_equal(settings_fingerprint(again), settings_fingerprint(first))
  }
})

test_that("refused text gives the line and the key and changes nothing", {
  bad <- list(
    list("astroobs:\n  no_such_key: 1\n", 2L),
    list("astroobs:\n  ab_zero_point: abc\n", 2L),
    list("astroobs:\n  ab_zero_point: 70\n", 2L),
    list("astroobs:\n  ab_zero_point: 1\n  ab_zero_point: 2\n", 3L)
  )
  for (case in bad) {
    s <- settings_new()
    before <- settings_yaml(s)
    err <- tryCatch(settings_apply_yaml(s, case[[1]]), ricemath_error = function(e) e)
    expect_s3_class(err, "ricemath_error")
    expect_equal(err$line, case[[2]])
    expect_true(nzchar(err$key))
    expect_equal(settings_yaml(s), before)
  }
})

test_that("order of the sources: file, environment, program", {
  path <- tempfile(fileext = ".yml")
  writeLines(c("astroobs:", "  dawes_coefficient: 100", "  seeing_fried_factor: 0.9"), path)
  s <- settings_from_file(path)
  expect_equal(settings_get(s, "dawes_coefficient"), 100)
  settings_apply_env_var(s, "RICEMATH_ASTROOBS_DAWES_COEFFICIENT", "110", "environment")
  expect_equal(settings_get(s, "dawes_coefficient"), 110)
  expect_equal(settings_get(s, "seeing_fried_factor"), 0.9)
  expect_equal(settings_describe(s)$dawes_coefficient$source, "environment")
  settings_set(s, "dawes_coefficient", 120)
  expect_equal(settings_get(s, "dawes_coefficient"), 120)
  Sys.setenv(RICEMATH_CONFIG = path, RICEMATH_ASTROOBS_DAWES_COEFFICIENT = "105")
  p <- settings_from_process()
  Sys.unsetenv(c("RICEMATH_CONFIG", "RICEMATH_ASTROOBS_DAWES_COEFFICIENT"))
  expect_equal(settings_get(p, "dawes_coefficient"), 105)
  settings_set_named(s, "velocity_convention", "radio")
  expect_equal(settings_get(s, "velocity_convention"), "radio")
})

test_that("one function with a changed setting; no argument gives the old bits", {
  d <- settings_new()
  expect_identical(dawes_limit(100, settings = d), dawes_limit(100))
  c2 <- settings_new()
  settings_set(c2, "dawes_coefficient", 120)
  expect_equal(dawes_limit(100, settings = c2), dawes_limit(100) * 120 / settings_get(d, "dawes_coefficient"))
  expect_error(dawes_limit(-1, settings = c2), class = "ricemath_error")
})
