# Scenarios proved by matlab/tests/test_uncertain.m (this project runs MATLAB tests under Octave, not pytest-bdd).
Feature: MATLAB functions accept measured inputs
  Scenario: Plain MATLAB compatibility
    Given numeric inputs and the previous MATLAB API
    When every in-scope function runs through MEX
    Then plain signatures, errors, return types and result bits remain unchanged

  Scenario: MATLAB reference results
    Given tests/data/uncertain_reference.tsv and mixed numbers and measured scalar structs
    When each in-scope MATLAB function runs under its existing name
    Then value, std_dev and gradient agree with the reference and nominal bits match the plain result

  Scenario: MATLAB input errors
    Given a struct array, a bad std_dev, an invalid nominal value or a core failure
    When the MEX gateway evaluates the call
    Then it rejects the array, names std_dev or keeps the core reason

  Scenario: MATLAB limit warnings
    Given a valid input whose two-deviation interval crosses a range boundary
    When MATLAB evaluates the call
    Then it returns the full result and warns with ricemath:conjunction:near_limit naming the input

  Scenario: MATLAB corner results
    Given an interval that crosses a seam
    When MATLAB evaluates the call
    Then the whole gradient is returned

  Scenario: MATLAB jump handling
    Given an output with a runtime step greater than 0.01 u
    When MATLAB evaluates the call
    Then that output is NaN with its reason in unavailable and the other outputs stay normal

  Scenario: Binding and documentation coverage
    Given docs/uncertainty-scope.md and the present language directories
    When the binding and page checks run
    Then every in-scope function has reference coverage and the MATLAB page explains the undetectable double handle

  Scenario: Final conjunction gate
    Given the completed head
    When repository generators, tools/check_pages.py and tools/gate.sh run
    Then generated files are current and the gate exits 0 with GATE GREEN as its last line
