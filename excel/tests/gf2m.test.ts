import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-fields-codes.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const wasm = process.env.RICEMATH_FINITE_FIELDS_CODES_WASM;
assert.ok(wasm, "RICEMATH_FINITE_FIELDS_CODES_WASM must be set");
setEngine(await load(await readFile(wasm)));
const reference = await readFile(new URL("../../tests/data/rs_gf2m.tsv", import.meta.url), "utf8");

await test("Given the rows of rs_gf2m.tsv, when GF2M_MUL, GF2M_POW and GF2M_INV run, then the symbols are equal", (): void => {
  let count = 0;
  for (const line of reference.split("\n")) {
    const c = line.split("\t");
    const [kind, m, poly, , , , a, b, out] = c;
    if (!["mul", "pow", "inv"].includes(kind ?? "")) continue;
    const [mm, pp, aa] = [Number(m), Number(poly), Number(a)];
    const got =
      kind === "mul"
        ? functions.gf2m_mul(mm, pp, aa, Number(b))
        : kind === "pow"
          ? functions.gf2m_pow(mm, pp, aa, b ?? "")
          : functions.gf2m_inv(mm, pp, aa);
    assert.equal(String(got), out, line);
    count++;
  }
  assert.ok(count > 200);
});

await test("Given GF(16), when the tables are filled, then the table product equals the direct product", (): void => {
  const tables = functions.gf2m_fill_tables(4, 19);
  assert.equal(tables.length, 16);
  const exp = tables.map((row): number[] => [row[0] ?? 0]);
  const log = tables.map((row): number[] => [row[1] ?? 0]);
  assert.equal(functions.gf2m_mul_tables(4, 19, exp, log, 7, 9), functions.gf2m_mul(4, 19, 7, 9));
  assert.equal(functions.gf2m_add(4, 19, 7, 9), 14);
});

await test("Given an invalid input, when a GF2M function runs, then it throws an Excel error", (): void => {
  assert.throws(() => functions.gf2m_inv(4, 19, 0), /^Error: #(NUM|VALUE)!/);
  assert.throws(() => functions.gf2m_mul(4, 20, 1, 1), /#(NUM|VALUE)!/);
  assert.throws(() => functions.gf2m_fill_tables(1, 3), /#(NUM|VALUE)!/);
});
