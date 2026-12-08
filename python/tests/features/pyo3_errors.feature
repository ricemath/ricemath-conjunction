Feature: pyo3 module errors
  The PyO3 module pyrmathconjunction._native_pyo3 raises the same exception classes as the ctypes layer.
  The scenarios are proved by the tests of the same name in python/tests/test_pyo3_errors.py
  (this project runs plain pytest; there is no pytest-bdd).

  Scenario: pyo3 package builds outside the root workspace
    Given the head
    When cargo build --manifest-path python/pyo3/Cargo.toml runs
    Then it exits 0 and the root workspace build does not include python/pyo3

  Scenario: pyo3 exception classes match the ctypes error classes
    Given the built module pyrmathconjunction._native_pyo3
    When its exception classes are compared with python/pyrmathconjunction/_errors.py
    Then each class has the same name, base classes, fields and status number

  Scenario: each status maps to the same error class
    Given each C status that the ctypes layer maps to an error class
    When the pyo3 module raises the matching Rust error
    Then the raised exception is an instance of the same-named class with the same status number and message

  Scenario: root Cargo.toml changes only the workspace exclude
    Given the root Cargo.toml
    When it is inspected
    Then its workspace excludes python/pyo3 and names pyo3 nowhere else
