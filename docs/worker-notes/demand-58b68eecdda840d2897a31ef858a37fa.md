I will inspect the plan, retained factor regressions, and implementation to identify the reported failure.
I will preserve exact fixture outputs and change product code only where the mathematical contract needs correction.
I will run focused factor tests, fixture integrity checks, and the configured gate before handing off.
The reported tuples are coverage totals, not polynomial outputs; retained tests replace exact totals with minimum coverage. I will document that validation contract in the product spec/API and verify exact replay without altering the mathematics or fixtures.
Focused factor tests passed (10 tests, 0.22 s). Updated src/factor.rs module contract and spec/factor.yaml to distinguish exact oracle equality from minimum fixture coverage; no algorithm change is justified by the supplied failures. Full gate is running.
Factor, replay-guard, and documentation-example suites all passed (32 tests total). The gate passed fixture integrity, specs, formatting, Rust lint, C lint, and script lint; workspace tests are in progress. No polynomial input or ULP error is present in the supplied count-assertion failures.
