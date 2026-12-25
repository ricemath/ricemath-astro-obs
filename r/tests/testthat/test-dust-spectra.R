# Given the dust and spectrum functions, when called, then identities hold and a bad selector is an error.
test_that("CCM ratio is 1 at x = 1.82 per micron", {
  expect_lt(abs(dust_extinction_ratio(0, 1 / 1.82, 3.1) - 1), 1e-12)
})

test_that("magnitude is the coefficient times the colour excess", {
  k <- dust_extinction_coefficient(0, 0.55, 3.1)
  expect_lt(abs(dust_extinction_magnitude(0, 0.55, 3.1, 0.3) - k * 0.3), 1e-12)
})

test_that("velocity and redshift round trip", {
  z <- redshift_from_velocity(2, 1000)
  expect_lt(abs(velocity_from_redshift(2, z) - 1000), 1e-9)
})

test_that("air and vacuum wavelengths round trip", {
  air <- air_wavelength_from_vacuum(0, 5500)
  expect_lt(abs(vacuum_wavelength_from_air(0, air) - 5500), 1e-3)
})

test_that("an unknown curve is an invalid input error", {
  expect_error(dust_extinction_ratio(99, 0.55, 3.1), "curve", class = "ricemath_error")
  expect_error(dust_extinction_ratio(0.5, 0.55, 3.1), "curve", class = "ricemath_error")
})
