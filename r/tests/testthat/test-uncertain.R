# Offline tests of uncertain S3 inputs. The test class below is a linear form over independent
# atoms. It has the class name "uncertain" and the accessors nominal(), std_dev(), covariance().
unc <- function(nominal, sd, atom) {
  structure(list(nominal = nominal, atoms = stats::setNames(1, atom),
                 devs = stats::setNames(sd, atom), forced = NULL), class = "uncertain")
}
lin <- function(e) {
  if (inherits(e, "uncertain")) return(e)
  structure(list(nominal = e, atoms = numeric(0), devs = numeric(0), forced = NULL), class = "uncertain")
}
nominal <- function(x) x$nominal
std_dev <- function(x) {
  if (!is.null(x$forced)) return(x$forced)
  sqrt(sum((x$atoms * x$devs[names(x$atoms)])^2))
}
covariance <- function(x, y) {
  common <- intersect(names(x$atoms), names(y$atoms))
  sum(x$atoms[common] * y$atoms[common] * x$devs[common]^2)
}
Ops.uncertain <- function(e1, e2) {
  a <- lin(e1)
  b <- lin(e2)
  if (.Generic == "*") {
    plain_a <- length(a$atoms) == 0L
    k <- if (plain_a) a$nominal else b$nominal
    z <- if (plain_a) b else a
    return(structure(list(nominal = k * z$nominal, atoms = z$atoms * k, devs = z$devs, forced = NULL),
                     class = "uncertain"))
  }
  sign <- if (.Generic == "+") 1 else if (.Generic == "-") -1 else stop("unsupported operator")
  nm <- union(names(a$atoms), names(b$atoms))
  at <- stats::setNames(numeric(length(nm)), nm)
  at[names(a$atoms)] <- a$atoms
  at[names(b$atoms)] <- at[names(b$atoms)] + sign * b$atoms
  devs <- c(a$devs, b$devs)
  devs <- devs[!duplicated(names(devs))]
  value <- if (sign > 0) a$nominal + b$nominal else a$nominal - b$nominal
  structure(list(nominal = value, atoms = at, devs = devs, forced = NULL), class = "uncertain")
}

reference_rows <- function(name) {
  path <- file.path("..", "..", "..", "tests", "data", "uncertain_reference.tsv")
  if (!file.exists(path)) path <- file.path("tests", "data", "uncertain_reference.tsv")
  lines <- readLines(path)
  lines <- lines[!startsWith(lines, "#")]
  rows <- list()
  for (line in lines) {
    cells <- strsplit(line, "\t", fixed = TRUE)[[1]]
    if (cells[[1]] != name) next
    n <- as.integer(cells[[2]])
    rows[[length(rows) + 1L]] <- list(values = as.numeric(cells[3:(2 + n)]),
                                      grads = as.numeric(cells[11:(10 + n)]))
  }
  rows
}

quiet <- function(expr) withCallingHandlers(expr, near_limit = function(w) invokeRestart("muffleWarning"))

test_that("Plain R compatibility", {
  expect_identical(names(formals(airmass_spherical)), c("zenith", "radius_ratio", "single"))
  expect_type(airmass_spherical(0.5, 758), "double")
  expect_error(airmass_plane_parallel("a"), "one numeric value")
  expect_error(airmass_plane_parallel(NaN), class = "ricemath_error")
  expect_error(airmass_plane_parallel(c(1, 2)), "one numeric value")
  # A plain number that carries a class attribute takes the plain path.
  expect_identical(airmass_plane_parallel(structure(0.5, class = "foo")), airmass_plane_parallel(0.5))
  expect_false("Imports" %in% colnames(read.dcf(system.file("DESCRIPTION", package = "ricemathastroobs"))))
  t0 <- Sys.time()
  for (i in 1:2000) airmass_plane_parallel(0.5)
  expect_lt(as.numeric(Sys.time() - t0, units = "secs"), 5)
})

test_that("R reference propagation", {
  checked <- 0L
  for (name in c("airmass_spherical", "observed_magnitude", "signal_to_noise", "magnitude_sum")) {
    f <- get(name)
    for (row in reference_rows(name)) {
      args <- lapply(seq_along(row$values), function(i) unc(row$values[[i]], 1e-3, paste0("a", i)))
      plain <- tryCatch(do.call(f, as.list(row$values)), ricemath_error = function(e) NULL)
      res <- tryCatch(quiet(do.call(f, args)), ricemath_error = function(e) NULL)
      if (is.null(plain) || is.null(res)) next
      expect_identical(nominal(res), plain)
      for (i in seq_along(row$grads)) {
        got <- if (paste0("a", i) %in% names(res$atoms)) res$atoms[[paste0("a", i)]] else 0
        expect_equal(got, row$grads[[i]], tolerance = 1e-9)
      }
      checked <- checked + 1L
    }
  }
  expect_gt(checked, 0L)
  mixed <- airmass_spherical(unc(0.5, 1e-3, "z"), 758)
  expect_identical(nominal(mixed), airmass_spherical(0.5, 758))
  expect_equal(std_dev(mixed), abs(mixed$atoms[["z"]]) * 1e-3)
  expect_identical(std_dev(airmass_spherical(unc(0.5, 0, "z"), 758)), 0)
})

test_that("R preserves shared inputs", {
  x <- unc(0.5, 1e-3, "x")
  a <- airmass_plane_parallel(x)
  b <- airmass_plane_parallel(x)
  expect_identical(std_dev(a - b), 0)
  y <- unc(1.0, 1e-3, "x") * 0.5
  corr <- ricemathastroobs:::.rm_correlation(list(x, y), c(TRUE, TRUE), c(1e-3, 5e-4), environment())
  expect_equal(corr, c(1, 1, 1, 1))
  z <- unc(1.0, 1e-3, "z")
  expect_null(ricemathastroobs:::.rm_correlation(list(x, z), c(TRUE, TRUE), c(1e-3, 1e-3), environment()))
  # Both inputs share the atom: the combined derivative is the sum of the partial ones (1 + 0.2).
  res <- observed_magnitude(x, 0.2, x)
  expect_equal(res$atoms[["x"]], 1.2, tolerance = 1e-12)
})

test_that("R rejects invalid measurements", {
  for (bad in c(-1, Inf, NaN)) {
    broken <- unc(0.5, 1e-3, "x")
    broken$forced <- bad
    expect_error(airmass_plane_parallel(broken), "std_dev", class = "ricemath_error")
  }
  expect_error(airmass_plane_parallel(unc(-0.5, 1e-3, "x")), "zenith", class = "ricemath_error")
})

test_that("R limits and corners", {
  w <- tryCatch(airmass_plane_parallel(unc(1.57, 1e-3, "x")), near_limit = function(w) w)
  expect_s3_class(w, "near_limit")
  expect_identical(w$input, "zenith")
  expect_match(conditionMessage(w), "zenith")
  res <- suppressWarnings(airmass_plane_parallel(unc(1.57, 1e-3, "x")))
  expect_s3_class(res, "uncertain")
})

test_that("R jump availability", {
  canned <- list(status = 0L, value = 10, std_dev = 0.5, note = 2L + 256L, grad = 2)
  x <- unc(0.5, 1e-3, "x")
  err <- tryCatch(
    ricemathastroobs:::.rm_finish(canned, "airmass_plane_parallel", "zenith", list(x), 0.5, TRUE, environment()),
    ricemath_no_value = function(e) e
  )
  expect_s3_class(err, "ricemath_no_value")
  expect_match(conditionMessage(err), "unavailable: input zenith")
  expect_identical(err$reasons$value, "unavailable: input zenith")
})

test_that("R batch boundaries", {
  m <- unc(2, 0.1, "m")
  expect_error(magnitude_total(list(1, m)), "element 2", class = "ricemath_type_error")
  expect_error(langley_fit(c(1, 2), list(m, 1)), "plain numbers only", class = "ricemath_type_error")
  expect_type(magnitude_total(c(1, 2)), "double")
})
