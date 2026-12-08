# Worker notes: demand-b0303ea1d6bb400ea0a773bb62af3f56

- Goal: rename the Python package prefix pyrm -> pyrmath everywhere (folder, pyproject, pyo3 module, env vars, docs), add gate step `Python: package name prefix is pyrmath`.
- Head ab9f0f17 has ~90 matching lines; the prior review says tools/gate.sh now exits 1 (error in a Python check about `_native_pyo3`).
- Plan: git mv the folders (one git mv per path), then edit file contents with the Edit tool (no perl -pi / sed -i, per the owner's no-prompt rule), then run tools/gate.sh.
