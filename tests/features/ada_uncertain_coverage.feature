Feature: The Ada coverage check lists the functions that have no uncertainty form
  The check reads the C header and the package specifications of ada/ and
  returns the sorted names that have no uncertainty form in ada/.

  Scenario: The check lists each function with an uncertainty form one time
    Given a small sample C header with a _u form, a _propagate form and an _f32 form of one of them
    When the coverage check reads it
    Then it returns each base function one time and does not count the _f32 form separately

  Scenario: A removed form is reported by name
    Given a temporary copy of ada/ from which one uncertainty form is removed
    When the coverage check runs on the copy
    Then its result contains the name of that function
