// Given C names with Ada package names, coverage rows identify real declarations.
import assert from 'node:assert/strict';
import { existsSync, readFileSync } from 'node:fs';
import { test } from 'node:test';

const root = new URL('../../', import.meta.url);
const read = (path) => readFileSync(new URL(path, root), 'utf8');
const aliases = {
  Poly: {
    poly_add: 'Add', poly_degree: 'Degree', poly_derivative: 'Derivative',
    poly_div_rem: 'Div_Rem', poly_eval: 'Eval', poly_gcd: 'Gcd',
    poly_monic: 'Monic', poly_mul: 'Mul', poly_mul_mod: 'Mul_Mod',
    poly_pow_mod: 'Pow_Mod', poly_rem: 'Remainder', poly_scale: 'Scale', poly_sub: 'Sub',
  },
  Rs_Gf2m: {
    gf2m_add: 'Add', gf2m_fill_tables: 'Fill_Tables', gf2m_inv: 'Inv',
    gf2m_mul: 'Mul', gf2m_mul_tables: 'Mul_Tables', gf2m_pow: 'Pow',
    rs2m_decode: 'Decode', rs2m_decode_bytes: 'Decode_Bytes',
    rs2m_encode: 'Encode', rs2m_encode_bytes: 'Encode_Bytes',
    rs2m_generator: 'Generator', rs2m_syndromes: 'Syndromes',
    rs2m_syndromes_bytes: 'Syndromes_Bytes',
  },
};

test('Given existing Ada equivalents, coverage names each declared subprogram', () => {
  const coverage = read('docs/language-coverage.md');
  for (const [pkg, names] of Object.entries(aliases)) {
    const spec = read(`ada/src/ricemath_finite_fields_codes-${pkg.toLowerCase()}.ads`);
    for (const [cName, adaName] of Object.entries(names)) {
      assert.match(spec, new RegExp(`\\b(?:procedure|function) ${adaName}\\b`));
      assert.ok(coverage.includes(`| ada | ${cName} | the name is ${pkg}.${adaName} |`), cName);
    }
  }
});

test('Given the completed Ada API, all 31 task names leave the gap list', () => {
  const remaining = existsSync(new URL('tools/language_gaps/ada.txt', root))
    ? read('tools/language_gaps/ada.txt') : '';
  for (const name of [...Object.values(aliases).flatMap(Object.keys),
    'count_irreducible', 'count_primitive', 'is_primitive', 'order_of_x', 'ntt_root']) {
    assert.ok(!remaining.split('\n').includes(name), name);
  }
});
