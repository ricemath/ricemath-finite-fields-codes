# Worker notes FFCODES-PYTHON-PYO3-PYRMFINITEFIELDSCODES-3

Plan: switch python/pyproject.toml to maturin (pyo3 module + ctypes layer), make the gate wheel step
build with the maturin CLI offline, replay the fixtures through the pyo3 module of the installed wheel,
move wheels.yml to maturin-action (owner pins), add a ctypes vs pyo3 overhead note to docs/python.md.
Why: work items 5 to 7 of the large task; the package already prefers `_native_pyo3` when present.
- gate wheel step rewritten for maturin (fails if maturin missing, no skip); replay test checks backend
- wheels.yml moved to maturin-action with owner pins; docs updated; full gate running
