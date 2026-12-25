Feature: The gate runs the Ada uncertainty coverage test
  The gate fails when a C function with an uncertainty form has none in ada/.

  Scenario: The gate runs the coverage test
    Given tools/gate.sh
    When the test examines the steps that the gate runs
    Then the Ada uncertainty coverage test is one of them and its failure makes the gate fail

  Scenario: The gate command fails when a form is removed
    Given a temporary copy of ada/ from which one uncertainty form is removed
    When the command that the gate uses for the coverage test runs on the copy
    Then it exits with a code that is not 0 and its output names the removed function

  Scenario: The gate command passes on the full library
    Given the C header and ada/ in the repository
    When the command that the gate uses for the coverage test runs
    Then it exits 0
