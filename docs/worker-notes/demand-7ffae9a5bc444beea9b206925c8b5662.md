Start: read AGENTS.md, compare ntt functions across src/capi/python/fortran/java, add missing.
Finding: C API lacks ntt_root and convolve_cyclic_mod; adding C exports then py/f90/java bindings + tests/docs/changelog.
py ctypes done; now pyo3 parity, tests run, then fortran, java, docs, changelog
python complete+tested (376 pass). next fortran
fortran written; running fpm test
