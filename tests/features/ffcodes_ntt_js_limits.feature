Feature: Limits of the number theoretic transform in JavaScript
  Checked by wasm/tests/ntt-precision.mjs and wasm/tests/ntt-limits.mjs, which tools/gate.sh runs.

  Scenario: integers above 2^53
    Given an integer above 2^53 as input
    When the JavaScript transform runs
    Then an error is raised and the value is never changed silently

  Scenario: integer at the 2^53 border
    Given an integer of exactly 2^53
    When the JavaScript transform runs
    Then it is rejected as out of range and later valid calls stay correct

  Scenario: combined size limit rejects
    Given inputs that are each inside their own limit but together above the combined size limit
    When the transform runs
    Then it is rejected with an error

  Scenario: combined size limit border
    Given inputs at exactly the combined size limit
    When the transform runs
    Then it succeeds
