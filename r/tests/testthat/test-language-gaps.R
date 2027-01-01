# Given the C metadata API, when queried through R, then its records and bounds are preserved.
test_that("R exposes version and settings metadata", {
  expect_identical(astroobs_version(), as.character(packageVersion("ricemathastroobs")))
  expect_gt(settings_align(), 0L)
  n <- settings_key_count()
  expect_gt(n, 0L)
  entries <- lapply(seq_len(n) - 1L, settings_info)
  expect_length(unique(vapply(entries, `[[`, "", "key")), n)
  expect_true(all(vapply(entries, function(x) nzchar(x$description), logical(1))))
  expect_error(settings_info(n), class = "ricemath_error")
  expect_error(settings_info(-1), "index")
  expect_error(settings_info(0.5), "index")
  expect_error(settings_info(NA_real_), "index")
})
