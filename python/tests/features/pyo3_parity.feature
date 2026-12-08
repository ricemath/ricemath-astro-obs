Feature: pyo3 module pyrmathastroobs._native_pyo3 has every public function of the ctypes layer
  The steps run as plain pytest in python/tests/test_bdd_pyo3_parity.py (this project has no
  pytest-bdd); each scenario is one test function of the same name.

  Scenario: every public name has the same signature
    Given the ctypes layer and the pyo3 module
    When their public names are compared
    Then each name exists in both with the same parameter names, order and defaults

  Scenario: every public function raises the same error classes
    Given each public function
    When it is called with input that makes a C status error
    Then both layers raise the same error class with equal fields

  Scenario: f64 and f32 forms exist for each function
    Given each function that has f64 and f32 forms in the ctypes package
    When the pyo3 module is inspected
    Then both forms exist and return the same type and value as the ctypes forms

  Scenario: slice inputs use the buffer protocol
    Given slice input as a bytes-like or array.array buffer, empty, or with the wrong item type
    When a pyo3 slice function is called
    Then it gives the same result or error class as the ctypes layer

  Scenario: no unsafe and no numpy crate
    Given python/pyo3/src and python/pyo3/Cargo.lock
    When they are searched for unsafe and for the numpy crate
    Then neither is found

  Scenario: package imports pyo3 when present, else ctypes
    Given a copy of the package with and without the pyo3 module
    When import pyrmathastroobs runs
    Then the public functions come from the pyo3 module when it is present, else from ctypes

  Scenario: stubs match the pyo3 module
    Given the .pyi stubs
    When they are compared with the public names of the pyo3 module
    Then each name and signature agree

  Scenario: gate stays green with the parity tests
    Given tools/gate.sh
    When its pyo3 step is read
    Then it runs the parity tests with a limit of 60 seconds
