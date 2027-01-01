# Language coverage

Each language folder of this library offers the same functions as the C header. A language
may lack a function for a technical reason. When it does, the reason is in the table below.
A function that is only not written yet is in `tools/language_gaps/LANGUAGE.txt` and not in this table.
A check in the gate reads the header and each language folder, and fails for a function that
has neither a row here nor a line in that list.

| language | function | reason |
| --- | --- | --- |
| ada | gf2m_add | the name is Rs_Gf2m.Add |
| ada | gf2m_fill_tables | the name is Rs_Gf2m.Fill_Tables |
| ada | gf2m_inv | the name is Rs_Gf2m.Inv |
| ada | gf2m_mul | the name is Rs_Gf2m.Mul |
| ada | gf2m_mul_tables | the name is Rs_Gf2m.Mul_Tables |
| ada | gf2m_pow | the name is Rs_Gf2m.Pow |
| ada | poly_add | the name is Poly.Add |
| ada | poly_degree | the name is Poly.Degree |
| ada | poly_derivative | the name is Poly.Derivative |
| ada | poly_div_rem | the name is Poly.Div_Rem |
| ada | poly_eval | the name is Poly.Eval |
| ada | poly_gcd | the name is Poly.Gcd |
| ada | poly_monic | the name is Poly.Monic |
| ada | poly_mul | the name is Poly.Mul |
| ada | poly_mul_mod | the name is Poly.Mul_Mod |
| ada | poly_pow_mod | the name is Poly.Pow_Mod |
| ada | poly_rem | the name is Poly.Remainder |
| ada | poly_scale | the name is Poly.Scale |
| ada | poly_sub | the name is Poly.Sub |
| ada | rs2m_decode | the name is Rs_Gf2m.Decode |
| ada | rs2m_decode_bytes | the name is Rs_Gf2m.Decode_Bytes |
| ada | rs2m_encode | the name is Rs_Gf2m.Encode |
| ada | rs2m_encode_bytes | the name is Rs_Gf2m.Encode_Bytes |
| ada | rs2m_generator | the name is Rs_Gf2m.Generator |
| ada | rs2m_syndromes | the name is Rs_Gf2m.Syndromes |
| ada | rs2m_syndromes_bytes | the name is Rs_Gf2m.Syndromes_Bytes |
| excel-xll | version | the result is a static C text pointer; the add-in registers only numeric and array cells, and the build version is not a cell value |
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
| perl | poly_add | the name is Math::RiceMath::FiniteFieldsCodes::Poly::add |
| perl | poly_degree | the name is Math::RiceMath::FiniteFieldsCodes::Poly::degree |
| perl | poly_derivative | the name is Math::RiceMath::FiniteFieldsCodes::Poly::derivative |
| perl | poly_div_rem | the name is Math::RiceMath::FiniteFieldsCodes::Poly::div_rem |
| perl | poly_eval | the name is Math::RiceMath::FiniteFieldsCodes::Poly::eval |
| perl | poly_gcd | the name is Math::RiceMath::FiniteFieldsCodes::Poly::gcd |
| perl | poly_monic | the name is Math::RiceMath::FiniteFieldsCodes::Poly::monic |
| perl | poly_mul | the name is Math::RiceMath::FiniteFieldsCodes::Poly::mul |
| perl | poly_mul_mod | the name is Math::RiceMath::FiniteFieldsCodes::Poly::mul_mod |
| perl | poly_pow_mod | the name is Math::RiceMath::FiniteFieldsCodes::Poly::pow_mod |
| perl | poly_rem | the name is Math::RiceMath::FiniteFieldsCodes::Poly::rem |
| perl | poly_scale | the name is Math::RiceMath::FiniteFieldsCodes::Poly::scale |
| perl | poly_sub | the name is Math::RiceMath::FiniteFieldsCodes::Poly::sub |

Change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does
not have the file, `git rm` it), then run the same command. Never join both sides: this brings
back lines of finished functions.
