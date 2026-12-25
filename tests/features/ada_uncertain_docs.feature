Feature: The Ada user page shows the uncertainty forms
  docs/ada.md names each function with an uncertainty form and has two examples that run.

  Scenario: The page names each function
    Given the user page docs/ada.md
    When the test compares it with the functions that have an uncertainty form in ada/
    Then the page names each of them

  Scenario: The examples run
    Given the plain example and the uncertainty example in docs/ada.md
    When the test compiles and runs them against ada/
    Then the two programs exit 0 and print the results that the page shows

  Scenario: Generated pages are current
    Given the finished change
    When the documentation generators run again
    Then no generated file changes
