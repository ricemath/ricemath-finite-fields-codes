# Language coverage

Each language folder of this library offers the same functions as the C header. A language
may lack a function for a technical reason. When it does, the reason is in the table below.
A function that is only not written yet is in `tools/language_gaps/LANGUAGE.txt` and not in this table.
A check in the gate reads the header and each language folder, and fails for a function that
has neither a row here nor a line in that list.

| language | function | reason |
| --- | --- | --- |
| go | gf2m_add | the name is Gf2m.Add |
| go | gf2m_fill_tables | the name is Gf2m.FillTables |
| go | gf2m_inv | the name is Gf2m.Inv |
| go | gf2m_mul | the name is Gf2m.Mul |
| go | gf2m_mul_tables | the name is Gf2m.MulTables |
| go | gf2m_pow | the name is Gf2m.Pow |
| go | poly_add | the name is Add |
| go | poly_degree | the name is Degree |
| go | poly_derivative | the name is Derivative |
| go | poly_div_rem | the name is DivRem |
| go | poly_eval | the name is Eval |
| go | poly_gcd | the name is Gcd |
| go | poly_monic | the name is Monic |
| go | poly_pow_mod | the name is PowMod |
| go | poly_rem | the name is Rem |
| go | poly_scale | the name is Scale |
| go | poly_sub | the name is Sub |
| excel-xll | version | the result is a static C text pointer; the add-in registers only numeric and array cells, and the build version is not a cell value |

Change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does
not have the file, `git rm` it), then run the same command. Never join both sides: this brings
back lines of finished functions.
