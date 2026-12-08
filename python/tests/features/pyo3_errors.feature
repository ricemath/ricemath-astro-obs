Feature: pyo3 module pyrmathastroobs._native_pyo3 and its exception classes
  The pyo3 package python/pyo3 builds outside the root workspace, and its exception
  classes and status mapping are the same as those of the ctypes layer.

  Scenario: pyo3 package builds outside the root workspace
    Given the pyo3 package manifest
    When the root workspace members are listed
    Then the pyo3 package is a cdylib with abi3-py311 that the root workspace does not build

  Scenario: root Cargo.toml changes only the workspace exclude
    Given the root Cargo.toml diff of the change that excludes python/pyo3
    When it is compared with the base
    Then the only change is the workspace exclude entry for python/pyo3

  Scenario: pyo3 module imports with its package name
    Given the built pyo3 module
    When pyrmathastroobs._native_pyo3 is imported
    Then the module name is pyrmathastroobs._native_pyo3

  Scenario: exception classes match the ctypes layer
    Given the built pyo3 module
    When each exception class is compared with python/pyrmathastroobs/_errors.py
    Then the name, base classes, fields and status number are equal

  Scenario: each status maps to the same exception class
    Given the built pyo3 module
    When the pyo3 module raises the Rust error of each C status
    Then the raised class is the class that the ctypes layer raises for that status

  Scenario: gate stays green with the pyo3 build step
    Given the gate script tools/gate.sh
    When its pyo3 step is read
    Then it builds python/pyo3 offline and locked and runs the error-parity tests
