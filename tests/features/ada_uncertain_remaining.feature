Feature: The remaining Ada uncertainty forms
  The Measured overloads of every function that the first half did not cover.

  Scenario: No function is missing
    Given the C header in capi/include/ and the finished ada/
    When the coverage check runs
    Then its list of missing functions is empty

  Scenario: Each exception has a reason
    Given the short list of functions that cannot have a form
    When the test reads it
    Then each entry names a function that is in the C header and has a reason that is not empty and is not "Not written yet"

  Scenario: Remaining forms agree with the reference data
    Given the uncertainty reference data
    When the Ada test program runs each form that this task adds
    Then the value, the standard deviation and the gradient agree with the reference data

  Scenario: The uncertain value has the bits of the plain value
    Given the same inputs for a plain call and its uncertain call
    When the Ada test program runs both
    Then the two values have the same bits

  Scenario: Correlated, seam and near-limit cases agree
    Given one correlated case, one seam case and one near-limit case that the library has for these functions
    When the Ada test program runs them
    Then the standard deviation and the note agree with the Rust core

  Scenario: Unavailable output is kept
    Given a case for which the Rust core gives the unavailable output
    When the Ada test program runs the uncertain form
    Then the Ada result gives the same unavailable output
