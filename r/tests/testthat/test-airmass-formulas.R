# The six interpolative air mass formulas against the reference table, and one invalid input.

table_path <- file.path("..", "..", "..", "tests", "data", "airmass_formulas.tsv")

test_that("the reference table is replayed in both precisions", {
  skip_if_not(file.exists(table_path))
  rows <- Filter(function(l) nzchar(l) && !startsWith(l, "#"), readLines(table_path))
  expect_equal(length(rows), 111L)
  for (line in rows) {
    f <- strsplit(line, "\t", fixed = TRUE)[[1]]
    z <- as.numeric(f[2]) * pi / 180
    want <- as.numeric(f[3])
    fn <- get(f[1])
    expect_lte(abs(fn(z) - want), 1e-12 * max(abs(want), 1))
    expect_lte(abs(fn(z, single = TRUE) - want), 1e-4 * max(abs(want), 1))
  }
})

test_that("an invalid zenith stops with ricemath_error", {
  err <- tryCatch(airmass_hardie(NaN), error = function(e) e)
  expect_s3_class(err, "ricemath_error")
  expect_equal(err$field, "zenith")
})
