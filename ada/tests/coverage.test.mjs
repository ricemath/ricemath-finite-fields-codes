// Coverage of the Ada folder: each function of the C header is a subprogram
// in ada/src, or the Ada page names it under "Not in this language".
import assert from 'node:assert/strict';
import { readFileSync, readdirSync } from 'node:fs';
import { test } from 'node:test';

const root = new URL('../../', import.meta.url);
const header = readFileSync(new URL('capi/include/ricemath_finitefieldscodes.h', root), 'utf8');
const page = readFileSync(new URL('docs/ada.md', root), 'utf8');
const srcDir = new URL('ada/src/', root);

// The C names without the prefix.
export function headerNames(text) {
  return [...text.matchAll(/\brm_finitefieldscodes_(\w+)\(/g)].map((m) => m[1]);
}

// The lower-case names of all subprograms declared in the given Ada sources.
export function adaNames(files) {
  const names = new Set();
  for (const text of files) {
    for (const m of text.matchAll(/^\s*(?:procedure|function)\s+(\w+)/gim)) {
      names.add(m[1].toLowerCase());
    }
  }
  return names;
}

// The names after "Not in this language:" on the page, lower case.
export function omitted(text) {
  const out = new Set();
  for (const m of text.matchAll(/^Not in this language:\s*(.+)$/gm)) {
    for (const x of m[1].replace(/`/g, '').split(/[,;]/)) out.add(x.trim().toLowerCase());
  }
  return out;
}

// The C names that Ada neither declares nor names on its page.
export function uncovered(names, ada, skipped) {
  return names.filter((n) => !ada.has(n) && !skipped.has(n));
}

const files = readdirSync(srcDir).filter((f) => f.endsWith('.ads')).map((f) => readFileSync(new URL(f, srcDir), 'utf8'));
const NEW = [
  'convolve_cyclic_mod', 'extended_hamming_decode', 'extended_hamming_encode',
  'first_irreducible', 'first_primitive', 'gilbert_varshamov_bound',
  'griesmer_length', 'hamming_bound', 'hamming_syndrome', 'plotkin_bound',
  'singleton_bound', 'sphere_volume',
];

test('each new function is declared in ada/src and not on the omitted list', () => {
  const ada = adaNames(files);
  const skipped = omitted(page);
  for (const n of NEW) {
    assert.ok(ada.has(n), `ada/src has no subprogram ${n}`);
    assert.ok(!skipped.has(n), `${n} is on the "Not in this language" list`);
  }
});

// The families of functions that this folder covers: bounds, Hamming codes,
// first polynomials and the number-theoretic transform. The Ada page names
// the other functions of the header (fields of 2^m elements, ...) separately.
const FAMILY = /^(ntt|intt|convolve_|first_|hamming_|extended_hamming_|sphere_volume|griesmer_length|.*_bound$)/;

test('every function of a covered family is in Ada or named on the Ada page', () => {
  const names = headerNames(header).filter((n) => FAMILY.test(n));
  assert.ok(names.length >= NEW.length, 'the family filter finds the new names');
  assert.deepEqual(uncovered(names, adaNames(files), omitted(page)), []);
});

test('a copy of Ada without one function fails and names it', () => {
  const without = files.map((t) => t.replace(/^\s*function Griesmer_Length\b/gim, '   function Other_Name'));
  const names = headerNames(header).filter((n) => FAMILY.test(n));
  const missing = uncovered(names, adaNames(without), omitted(page));
  assert.deepEqual(missing, ['griesmer_length']);
});
