# Scenarios proved by perl/t/30-uncertain.t (this project runs Perl tests under prove, not pytest-bdd).
Feature: Perl functions accept measured inputs
  Scenario: Plain Perl compatibility
    Given numeric inputs and the previous Perl API
    When every in-scope function runs
    Then plain signatures, errors and return types remain unchanged

  Scenario: Perl reference results
    Given tests/data/uncertain_reference.tsv and mixed numbers and measured records
    When each in-scope Perl function runs under its existing name
    Then value, std_dev and gradient agree with the reference and nominal bits match the plain call

  Scenario: Perl input errors
    Given a RiceMath Uncertain object or a bad std_dev or nominal value
    When Perl evaluates the call
    Then the error explains correlation loss, names std_dev or keeps the core reason

  Scenario: Perl limit warnings
    Given a valid input whose two-deviation interval crosses a range boundary
    When Perl evaluates the call
    Then it returns the full result and carp emits near_limit naming that input

  Scenario: Perl corner results
    Given an interval that crosses a seam
    When Perl evaluates the call
    Then the whole gradient is returned

  Scenario: Perl jump handling
    Given an output with a runtime step greater than 0.01 u
    When Perl evaluates the call
    Then that output is undef with its reason in unavailable and the other outputs stay normal

  Scenario: Perl integration gate
    Given the updated Perl page and head
    When documentation checks and tools/gate.sh run
    Then the gate exits 0 with GATE GREEN as its last line
