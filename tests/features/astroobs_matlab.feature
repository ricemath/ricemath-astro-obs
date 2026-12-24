Feature: MATLAB functions accept measured scalar structs
  Plain calls stay as they are. A scalar struct with the fields value and std_dev is accepted
  only after the numeric path meets a non-number. The C _propagate functions give the gradient,
  the note and the availability; the gateway builds the struct of value, std_dev and gradient.

  Scenario: Preserve plain MATLAB calls
    Given baseline numeric calls and invalid numeric inputs
    When every in-scope MATLAB function runs through the MEX gateway
    Then signatures, result types, bits and errors match the baseline

  Scenario: Match MATLAB uncertainty references
    Given tests/data/uncertain_reference.tsv and scalar measured structs mixed with plain arguments
    When the existing MATLAB names run
    Then nominal bits equal the plain results and std_dev and gradient match the reference

  Scenario: Reject invalid MATLAB inputs
    Given struct arrays, negative, infinite or NaN deviations and invalid nominal points
    When MATLAB evaluates each case
    Then errors identify the scalar-struct requirement, std_dev or the original core reason

  Scenario: Warn at MATLAB input limits
    Given a valid nominal input whose two-standard-deviation interval leaves its range
    When the MATLAB function runs
    Then it returns the full result and warns with the near_limit identifier

  Scenario: Preserve complete MATLAB corner gradients
    Given a seam within two standard deviations with step s at most 0.01 u
    When MATLAB evaluates the call
    Then it warns near_limit and returns a finite std_dev with the full gradient

  Scenario: Report MATLAB jumps
    Given a seam with s greater than 0.01 u
    When MATLAB evaluates the outputs
    Then std_dev and gradient are NaN with reasons in unavailable and the value stays normal

  Scenario: Explain MATLAB measured calls
    Given docs/matlab.md
    When its examples and repository page checks are evaluated
    Then plain usage comes first and the measured section follows with side-by-side calls

  Scenario: Verify all supported astroobs bindings
    Given the completed head
    When the reference tests for every present binding run offline
    Then each new test takes under one minute
