# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| Python 3 standard library | 3.14.4 | PSF-2.0 | documentation | routes O and S (`tools/oracle/formulas.py`, `tools/oracle/brute.py`): exact integers |
| sympy | 1.14.0 | BSD-3-Clause | documentation | route X values: `isprime`, `mod_inverse`, `n_order`, `primitive_root`, `factorint`, `galoistools.gf_*`, called by `tools/oracle/gen_fixtures.py` |
| Lidl, R. and Niederreiter, H., Finite Fields | as published | book (cite) | text | fields, irreducible and primitive polynomials; not read for the seed (`read: none`) |
| von zur Gathen, J. and Gerhard, J., Modern Computer Algebra | as published | book (cite) | text | polynomial arithmetic and factoring; not read for the seed (`read: none`) |
| MacWilliams, F. J. and Sloane, N. J. A., The Theory of Error-Correcting Codes | as published | book (cite) | text | the codes, weight distributions, bounds; not read for the seed (`read: none`) |
| Hamming (1950), Reed (1954), Reed and Solomon (1960), MacWilliams (1963), Forney (1965), Massey (1969), Rabin (1980), Cantor and Zassenhaus (1981) | as published | papers (cite) | text | the named codes and methods; not read for the seed (`read: none`) |
<!-- parts -->

Microsoft Excel C API reference (public documentation on Microsoft Learn): used for interoperability facts only (XLOPER12 type layout, xltype* and xlf*/xlc* constants, Excel12/Excel12v and xlAutoOpen/xlAutoClose/xlAutoFree12 signatures, calling convention). No documentation text, SDK header (xlcall.h) or sample code is copied; the Excel XLL SDK files are not used. Owner-approved 2026-12-04.

The Rust code is written new from the mathematical definitions. The method details (the search order of
`first_irreducible`, the splitmix64 trial polynomials of the equal-degree split, the canonical sort of
factor lists, the checks of the decoders) were written in the seed session and checked against the
routes of the generator.

sympy was called for values only. Its source was not read to write the Rust code or the oracle.

Do not read (owner rule, see `AGENTS.md`; owner decisions of item D8, 2026-10-19): FLINT, NTL, PARI/GP,
GMP, MPFR, Singular, Macaulay2, the GPL parts of Sage, Numerical Recipes (any edition, also its code) and
any other GPL or LGPL code. Their existence may be named; their text and code may not be read, copied or
run, and their output is not an oracle.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library,
or of Numerical Recipes, while writing this repository. No LGPL or GPL program made a fixture value.
Nothing was downloaded.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
