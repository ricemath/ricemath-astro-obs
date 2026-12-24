Feature: Same-name calls with measured values are documented and verified offline
  The user pages show the plain call first. A later section shows the plain and the measured call
  side by side with the same name and argument order, and says that plain calls do not change.

  Scenario: Plain examples come first
    Given each applicable user page of Python and R
    When its examples and section order are checked
    Then the first example has no uncertainty words
    And a later section pairs the plain and the measured call and says plain calls do not change

  Scenario: Complete binding coverage
    Given the functions marked in scope and the language directories present
    When the binding acceptance tests run offline
    Then every applicable function has a Python wrapper, an R wrapper, a C propagate function and reference rows
    And the binding tests cover nominal bits, shared inputs, errors, corners and unavailable results

  Scenario: Generated pages meet repository standards
    Given the completed documentation and generator sources
    When tools/check_pages.py runs
    Then the page checks pass

  Scenario: Combined change guardrails
    Given the combined changes against the base
    When the scope and size checks run
    Then the files stay in the allowed paths and within 3000 added lines and 30 new files
    And no file of the Petri net changes

  Scenario: Offline gate passes
    Given the gate script
    When its last printed line is read from the script
    Then the line is exactly GATE GREEN and no test calls the gate
