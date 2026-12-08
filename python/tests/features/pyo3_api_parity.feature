Feature: pyo3 module functions
  The PyO3 module pyrmathconjunction._native_pyo3 has every public function of the ctypes layer.
  The scenarios are proved by the tests of the same name in python/tests/test_pyo3_api_parity.py
  (this project runs plain pytest; there is no pytest-bdd).

  Scenario: every public name has the same signature
    Given the ctypes layer and the pyo3 module
    When their public names are compared
    Then each name exists in both with the same parameter names, kinds and defaults

  Scenario: same input raises the same error class
    Given an input that makes a ctypes function raise
    When the same input goes to the pyo3 function of the same name
    Then the same error class is raised

  Scenario: f64 and f32 forms exist in both
    Given a function with f64 and f32 forms in the ctypes package
    When the pyo3 module is inspected
    Then both forms exist under the same names

  Scenario: buffer inputs are accepted and checked
    Given a slice input passed as a bytes-like or array.array object
    When a pyo3 function reads it
    Then it accepts the buffer and rejects a buffer of the wrong item type with the same error class as the ctypes layer

  Scenario: no unsafe and no numpy crate
    Given the python/pyo3 source
    When it is searched
    Then it has no unsafe block and Cargo.toml has no numpy dependency

  Scenario: stubs match the pyo3 module
    Given the .pyi stubs
    When the stub parity check runs against the pyo3 module
    Then no name or signature differs
