Implement the packet's extension-field minimal polynomial and multiplicative order methods.
Read the repository plan and existing arithmetic before changing the allowed files.
Start with failing Rust tests, generate exact values with independent validation, then implement.
Run focused tests and the declared gate; keep the plan and shared seed files unchanged.
The focused test fails with missing min_poly/order methods; use a fixed Krylov matrix and prime-factor reduction.
Implemented the methods and independent generator; generation and focused property replay are running.
Sympy is absent in isolated Python, so the header records that it is unused; both routes use exact integers.
All replay values and properties agreed; corrected the asserted row totals and added generated short-buffer coverage and nontrivial subfield elements.
Added reducible-ring unit coverage and completed generator lint fixes; focused tests and the full gate are running.
Focused suite passes all 127 generated rows and route P properties in 0.3 seconds; corrected spec checker formatting and started the gate again.
Gate passed provenance checks, specification checks, rustdoc checks and all lints; full workspace compilation/tests are in progress.
All workspace tests and 79 documentation examples pass; the committed validation report matches. The gate is now checking no_std mode and final documentation/target builds.
Completed: tools/gate.sh ended GATE GREEN, including no_std host tests, warning-free docs and the microcontroller build. Both new methods, generated rows, replay/properties and spec are complete.
