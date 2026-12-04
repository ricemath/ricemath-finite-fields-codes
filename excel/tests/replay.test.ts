import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-fields-codes.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixtures, records, bits } from "./lib/fixtures.ts";

const path = process.env.RICEMATH_FINITE_FIELDS_CODES_RESULTS;
assert.ok(path, "RICEMATH_FINITE_FIELDS_CODES_RESULTS must be set");
const wasm = process.env.RICEMATH_FINITE_FIELDS_CODES_WASM;
assert.ok(wasm, "RICEMATH_FINITE_FIELDS_CODES_WASM must be set");
const module = await load(await readFile(wasm));
setEngine(module);
const rows = await fixtures(module.functionNames);
const results = records(await readFile(path, "utf8"));
const bindings = functions as Record<string, (...args: never[]) => unknown>;

await test("Given fixtures, when bound functions run, then every R row has equal bits or Excel error", (): void => {
  assert.equal(results.length, rows.length);
  let replayed = 0;
  const unbound = new Map<string, number>();
  for (const [i, record] of results.entries()) {
    const row = rows[i];
    assert.ok(row);
    const name = module.functionNames[record.id];
    assert.equal(name, row.name);
    assert.equal(record.case, row.case);
    const short = row.name.replace(/^poly_/, "");
    const fn = bindings[short];
    if (!fn) {
      unbound.set(row.name, (unbound.get(row.name) ?? 0) + 1);
      continue;
    }
    const args = Object.entries(row.args).map(([key, value]): unknown => {
      if (key.endsWith("_len")) return [Array(Number(value)).fill(0)];
      if (value.startsWith("[")) return [JSON.parse(value) as number[]];
      return /^(e|message|word|g|d)$/.test(key) && BigInt(value) > BigInt(Number.MAX_SAFE_INTEGER)
        ? value
        : Number(value);
    });
    if (row.name === "poly_div_rem") args.push([Array(129).fill(0)], [Array(129).fill(0)]);
    else if (
      (row.name.startsWith("poly_") && !["poly_eval", "poly_degree"].includes(row.name)) ||
      row.name === "bch_syndromes"
    )
      args.push([Array(129).fill(0)]);
    const invoke = (): unknown => fn(...(args as never[]));
    if (record.status) {
      const code = [1, 4].includes(record.status & 255) ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean => error instanceof Error && error.message.startsWith(code),
        `${name}: ${row.case}`,
      );
    } else {
      assert.deepEqual(pack(row.name, invoke()), record.out, `${name}: ${row.case}`);
    }
    replayed++;
  }
  assert.equal(Object.keys(functions).length, 31, "all 27 new bindings must exist");
  console.log(
    `Excel replay: ${String(replayed)} bound rows with equal bits; ${String(results.length - replayed)} unbound`,
    Object.fromEntries(unbound),
  );
});

function pack(name: string, result: unknown): bigint[] {
  const values = (Array.isArray(result) ? result.flat() : [result]) as (
    number | boolean | string
  )[];
  if (name === "poly_div_rem") {
    const [q, r] = values.map((v): number[] => JSON.parse(String(v)) as number[]);
    assert.ok(q && r);
    return [q.length, ...q, ...r].map(bits);
  }
  const wide =
    /^(bch_generator|bch_encode|cyclic_encode|hamming_encode|extended_hamming_encode|griesmer_length)$/.test(
      name,
    );
  if (
    /^(sphere_volume|singleton_bound|hamming_bound|gilbert_varshamov_bound|plotkin_bound)$/.test(
      name,
    )
  ) {
    const n = BigInt(String(values[0]));
    return [n >> 64n, BigInt.asUintN(64, n)];
  }
  return values.map((v, i): bigint =>
    wide || name === "qr_generators" || (name.endsWith("decode") && i < 2)
      ? BigInt(String(v))
      : bits(Number(v)),
  );
}

await test("Given invalid integers or short capacities, when new bindings run, then Excel errors result", (): void => {
  for (const value of [-1, 0.5, NaN, Infinity, 2 ** 53, "18446744073709551616", "-1", "1.5"]) {
    assert.throws(() => functions.bch_encode(4, 19, 1, value), /#NUM!.*message/);
  }
  assert.throws(() => functions.mul(5, [[1]], [[1]], []), /#VALUE!/);
  assert.throws(() => functions.div_rem(5, [[1]], [[1]], [], []), /#VALUE!/);
  assert.throws(() => functions.bch_syndromes(4, 19, 1, 0, []), /#VALUE!/);
  assert.deepEqual(functions.mul(5, [[1], [2]], [[3, 4]], [[0, 0, 0]]), [[3], [0], [3]]);
});
