# Scenarios proved by tools/check_xll_uncertain_coverage.py and tools/gen_xll_examples.py (run in tools/gate.sh; this project has no pytest-bdd).
Feature: Every uncertainty function has an Excel _U form
  Scenario: Real header and real excel-xll
    Given the C header and excel-xll/
    When the coverage check runs
    Then it passes

  Scenario: One form removed in a temporary copy
    Given a temporary copy of excel-xll/ with one _U form removed
    When the coverage check runs on it
    Then it fails and names the function

  Scenario: Bad exemption reason
    Given an exemption with an empty reason or "not written yet"
    When the check runs
    Then it fails

  Scenario: Generated examples
    Given docs/pages/excel-xll-examples.md
    When the generator runs with --check
    Then the file equals the generator output
