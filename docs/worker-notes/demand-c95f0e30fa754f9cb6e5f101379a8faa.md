# Worker notes FFCODES-PYTHON-PYO3-PYRMFINITEFIELDSCODES-3

Plan: switch python/pyproject.toml to maturin (pyo3 module + ctypes layer), make the gate wheel step
build with the maturin CLI offline, replay the fixtures through the pyo3 module of the installed wheel,
move wheels.yml to maturin-action (owner pins), add a ctypes vs pyo3 overhead note to docs/python.md.
Why: work items 5 to 7 of the large task; the package already prefers `_native_pyo3` when present.
- gate wheel step rewritten for maturin (fails if maturin missing, no skip); replay test checks backend
- wheels.yml moved to maturin-action with owner pins; docs updated; full gate running
- 2026-12-07T22:24:56Z launcher: no commit for 60 s; 210 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-c95f0e30fa754f9cb6e5f101379a8faa.md, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:25:57Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-c95f0e30fa754f9cb6e5f101379a8faa.md, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:26:57Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-c95f0e30fa754f9cb6e5f101379a8faa.md, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:27:58Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-c95f0e30fa754f9cb6e5f101379a8faa.md, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:28:59Z launcher: no commit for 60 s; 453 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-c95f0e30fa754f9cb6e5f101379a8faa.md, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- gate failed on docs section list; overhead note now ### subsection; rerun gate
- 2026-12-07T22:30:59Z launcher: no commit for 60 s; 573 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-c95f0e30fa754f9cb6e5f101379a8faa.md, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:32:00Z launcher: no commit for 60 s; 633 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-c95f0e30fa754f9cb6e5f101379a8faa.md, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- 2026-12-07T22:33:00Z launcher: no commit for 60 s; 694 s elapsed. Files changed so far: .github/workflows/wheels.yml, docs/python.md, docs/worker-notes/demand-c95f0e30fa754f9cb6e5f101379a8faa.md, python/pyproject.toml, python/setup.py, python/tests/test_replay.py, tools/gate.sh.
- gate: ruff FBT003 in test_replay fixed. Wheel replay fails: installed _native_pyo3 lacks some public functions (dependency row -2 unfinished: ~46 of 58), so package falls back to ctypes, and the maturin wheel has no C library. Stopping (turn budget); PARTIAL.
