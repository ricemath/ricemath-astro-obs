Feature: Python functions accept uncertain scalar inputs
  Plain calls stay as they are. A value with numeric nominal and std_dev attributes is accepted
  only after the plain call meets a non-number. The C _propagate functions give the gradient,
  the note and the availability.

  Scenario: Plain Python compatibility
    Given plain inputs for every in-scope Python function
    When the existing calls and invalid-input cases run
    Then signatures, annotations, errors and result bits are unchanged
    And no uncertainty attribute is probed on the numeric path

  Scenario: Python reference propagation
    Given mixed plain and measured arguments in each supported position
    When the existing Python names are called
    Then each field has the plain nominal bits and the gradient of tests/data/uncertain_reference.tsv

  Scenario: Python preserves shared inputs
    Given a shared measured input and a test type exposing covariance
    When two call results are subtracted and correlated arguments are propagated
    Then the difference has the combined derivative and the C call receives the correlation matrix

  Scenario: Python rejects invalid measurements
    Given a negative, infinite or NaN deviation, an out-of-range nominal or a C error
    When Python evaluates the call
    Then the binding raises its error class naming std_dev or the affected input

  Scenario: Python limits and corners
    Given an input within two deviations of a limit
    When Python propagates the measurement
    Then it returns the result with NearLimitWarning naming the input

  Scenario: Python jump availability
    Given a nearby jump larger than 1 percent of the deviation
    When Python evaluates the function
    Then a single-output result raises NoValueError with a printable reason

  Scenario: Python overloads and batch boundaries
    Given the Python stubs and the batch functions
    When their interfaces are checked
    Then the plain overload comes first and an uncertain array element raises TypeError

  Scenario: Python change guardrails
    Given the Python changes
    When the tests run
    Then they finish in under one minute and the Petri net is unchanged
