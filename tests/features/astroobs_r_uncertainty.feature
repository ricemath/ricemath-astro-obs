Feature: R functions accept uncertain S3 inputs
  Plain calls stay as they are. An object of class "uncertain" with the accessors nominal() and
  std_dev() is accepted only when an argument has a class attribute. The C _propagate functions give
  the gradient, the note and the availability; the caller's S3 operators build the result.

  Scenario: Plain R compatibility
    Given plain inputs for every in-scope R function
    When the existing calls and invalid-input cases run
    Then signatures, error messages, result types and result bits are unchanged
    And no Imports entry is required

  Scenario: R reference propagation
    Given plain numbers mixed with S3 uncertain objects in each supported position
    When the same R functions run
    Then each field has the plain nominal bits and the gradient of tests/data/uncertain_reference.tsv

  Scenario: R preserves shared inputs
    Given a shared uncertain input and a test class exposing covariance
    When two call results are subtracted and correlated inputs are propagated
    Then the difference cancels exactly and the correlation matrix is built for C

  Scenario: R rejects invalid measurements
    Given a negative, infinite or NaN deviation or an out-of-range nominal
    When the R binding evaluates the call
    Then it signals a ricemath_error naming std_dev or the affected input

  Scenario: R limits and corners
    Given an input within two deviations of a limit
    When R propagates the measurement
    Then warning() signals a near_limit condition naming the input and the result is returned

  Scenario: R jump availability
    Given a note of kind unavailable from C
    When R finishes the call
    Then a ricemath_no_value error carries a printable reason mapping

  Scenario: R batch boundaries
    Given an uncertain number in a batch array
    When the R batch function runs
    Then it raises a ricemath_type_error identifying the unsupported input

  Scenario: R change guardrails
    Given the R changes
    When the tests run
    Then they finish in under one minute and the Petri net is unchanged
