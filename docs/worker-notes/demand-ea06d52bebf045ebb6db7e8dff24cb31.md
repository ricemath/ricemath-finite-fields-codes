I will inspect the gate and its runner setup within the authorized checkout.
I will pin missing prerequisites and add checks that detect setup omissions.
I will keep library files and fixture values unchanged.
I will run focused checks and the declared gate, then report their results.
The setup misses maturin, venv support and the separate pyo3 dependency fetch; Perl::Tidy and npm pins need checks.
New tests failed on the original setup, then all 60 passed after the pins and missing setup steps were added; shell and Node syntax checks passed.
The full gate is running. Exact Ubuntu 24.04 apt package pins need source metadata unavailable in this offline checkout.
