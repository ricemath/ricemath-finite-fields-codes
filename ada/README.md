# Ada finite fields and codes

Native Ada 2022 packages implement the exact integer API. Build with
`gprbuild -P ricemath_finite_fields_codes.gpr`; build output stays under
`target/ada`. The library has no runtime dependency beyond Ada.

The [Ada user page](../docs/ada.md) describes installation, inputs, error
records, examples and the rest of the API. All package names below are
children of `Ricemath_Finite_Fields_Codes`.

| C header name without its prefix | Ada name |
| --- | --- |
| `count_irreducible` | `Irreducible.Count_Irreducible` |
| `count_primitive` | `Irreducible.Count_Primitive` |
| `gf2m_add` | `Rs_Gf2m.Add` |
| `gf2m_fill_tables` | `Rs_Gf2m.Fill_Tables` |
| `gf2m_inv` | `Rs_Gf2m.Inv` |
| `gf2m_mul_tables` | `Rs_Gf2m.Mul_Tables` |
| `gf2m_mul` | `Rs_Gf2m.Mul` |
| `gf2m_pow` | `Rs_Gf2m.Pow` |
| `is_primitive` | `Irreducible.Is_Primitive` |
| `ntt_root` | `Ntt.Ntt_Root` |
| `order_of_x` | `Irreducible.Order_Of_X` |
| `poly_add` | `Poly.Add` |
| `poly_degree` | `Poly.Degree` |
| `poly_derivative` | `Poly.Derivative` |
| `poly_div_rem` | `Poly.Div_Rem` |
| `poly_eval` | `Poly.Eval` |
| `poly_gcd` | `Poly.Gcd` |
| `poly_monic` | `Poly.Monic` |
| `poly_mul_mod` | `Poly.Mul_Mod` |
| `poly_mul` | `Poly.Mul` |
| `poly_pow_mod` | `Poly.Pow_Mod` |
| `poly_rem` | `Poly.Remainder` |
| `poly_scale` | `Poly.Scale` |
| `poly_sub` | `Poly.Sub` |
| `rs2m_decode_bytes` | `Rs_Gf2m.Decode_Bytes` |
| `rs2m_decode` | `Rs_Gf2m.Decode` |
| `rs2m_encode_bytes` | `Rs_Gf2m.Encode_Bytes` |
| `rs2m_encode` | `Rs_Gf2m.Encode` |
| `rs2m_generator` | `Rs_Gf2m.Generator` |
| `rs2m_syndromes_bytes` | `Rs_Gf2m.Syndromes_Bytes` |
| `rs2m_syndromes` | `Rs_Gf2m.Syndromes` |

Polynomials store coefficients lowest degree first. A returned record has
`Value` and `Status`; buffer procedures return `Status` and write caller
outputs. Check `Status.Kind = Ok` before using a result. No float tolerance
is needed: every result is exact.

The replay tests live in `tests/src/`: `Poly_Bch_Tests` covers polynomial
operations, `Rs_Gf2m_Tests` covers field and Reed-Solomon operations,
`Irreducible_Tests` covers counts, orders and primitive predicates, and
`Ntt_Tests` covers transform roots. From the repository root, build
`ada/tests/ricemath_tests.gpr` and run `target/ada/tests_bin/test_runner`.
AUnit is a test-only dependency.
