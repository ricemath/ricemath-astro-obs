Feature: The first half of the missing Ada uncertainty forms
  The Measured overloads of the first half of the alphabetical list of missing functions.

  Scenario: The first half has uncertainty forms
    Given the alphabetical list of missing functions at the start of this task
    When the coverage check runs after the change
    Then no function of the first half of that list is in its result

  Scenario: New forms agree with the reference data
    Given the uncertainty reference data
    When the Ada test program runs each new form of the first half
    Then the value, the standard deviation and the gradient agree with the reference data

  Scenario: The uncertain value has the bits of the plain value
    Given the same inputs for a plain call and its uncertain call
    When the Ada test program runs both
    Then the two values have the same bits

  Scenario: Correlated, seam and near-limit cases agree
    Given one correlated case, one seam case and one near-limit case for the first half
    When the Ada test program runs them
    Then the standard deviation and the note agree with the Rust core
