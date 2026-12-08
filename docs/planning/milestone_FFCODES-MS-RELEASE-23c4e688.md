# Milestone FFCODES-MS-RELEASE-23c4e688: Release: the next version

- FFCODES-MUTANTS-7-BCH-FIELD-SQFREE-FACTOR | Ffcodes tests: kill the 35 mutants that the tests do not catch in src/bch.rs, src/field.rs, src/sqfree.rs and src/factor.rs. | 64d0b1d1bdb67d18864486389865845215238314
- FFCODES-MUTANTS-8-POLY-HAMMING-REED-MULLER-EXT-RS-DECODE | Ffcodes tests: kill the 21 mutants that the tests do not catch in src/poly.rs, src/hamming.rs, src/reed_muller.rs, src/ext.rs, src/rs_decode.rs and src/bch_decode.rs. | 67bfb392774b682ef9c091d437bbeb945a0486b6
- FFCODES-PYTHON-PYO3-PYRMATHFINITEFIELDSCODES | Python pyrmathfinitefieldscodes by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - FFCODES-PYTHON-PYO3-PYRMATHFINITEFIELDSCODES-1 | pyo3 package python/pyo3 with the exception classes of the ctypes layer | 00f54af44da471578f1932b949970f31602964f3
    - FFCODES-PYTHON-WHEEL-PYRMATHFINITEFIELDSCODES | Python wheel pyrmathfinitefieldscodes: the Rust C library inside a platform wheel, import package pyrmathfinitefieldscodes, gate step, wheel workflow | 9648f1cceed5cc8fbfd16fadaed0657d59c531de
  - FFCODES-PYTHON-PYO3-PYRMATHFINITEFIELDSCODES-2 | pyo3 module: every public function of the ctypes package, with a signature parity test | 2e705be49c5f4288a053ff70a61b749c32519978
  - FFCODES-PYTHON-PYO3-PYRMATHFINITEFIELDSCODES-3 | pyo3 replay, maturin wheel switch, wheels workflow, gate wheel step and docs | 168f4d5d6dab91fda73b9ddcda7ea8bae0cd40e7
- FFCODES-SVERIF-4-RECHECK-1 | Ffcodes SVERIF recheck 1: check the open findings again after the fix rows, write the new grade and the next follow-ups | 43cd63c9a80a1a98d2f980be8b82fead0ceb45d1
  - FFCODES-SVERIF-FIX-1-BOUNDS-EVIDENCE | Replace conditional bounds checks with independent formula checks | 2c62b0e1b8f75adda1d09c1dcb60c3965482715d
  - FFCODES-SVERIF-FIX-2-COMPLETE-AUDIT | Complete independent oracle and binding evidence | afcb863c86271cc8ae78ff11aa68621be6ac44ef
