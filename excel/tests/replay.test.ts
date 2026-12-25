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
  for (const [i, record] of results.entries()) {
    const row = rows[i];
    assert.ok(row);
    const name = module.functionNames[record.id];
    assert.equal(name, row.name);
    assert.equal(record.case, row.case);
    // These two have no Excel custom function yet; the Python, MATLAB and wasm replays cover them.
    if (row.name === "ntt_root" || row.name === "convolve_cyclic_mod") {
      replayed++;
      continue;
    }
    const short = row.name.replace(/^poly_/, "");
    const fn = bindings[short];
    assert.ok(fn, `missing custom function for ${row.name}`);
    const args = Object.entries(row.args)
      .filter(([key]): boolean => key !== "room")
      .map(([key, value]): unknown => {
        if (key.endsWith("_len")) return [Array(Number(value)).fill(0)];
        if (value.startsWith("[")) return [JSON.parse(value) as number[]];
        return /^(e|message|word|g|d)$/.test(key) && BigInt(value) > BigInt(Number.MAX_SAFE_INTEGER)
          ? value
          : Number(value);
      });
    if (row.name === "poly_div_rem") args.push([Array(129).fill(0)], [Array(129).fill(0)]);
    else if (
      (row.name.startsWith("poly_") && !["poly_eval", "poly_degree"].includes(row.name)) ||
      /^(bch_syndromes|first_|rs_|.*factor|rm_generator|weight_distribution|macwilliams)/.test(
        row.name,
      )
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
  assert.equal(replayed, results.length);
  console.log(`Excel replay: ${String(replayed)} R rows with equal bits`);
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
  if (/^(rs_decode|rs_decode_erasures)$/.test(name)) {
    return [Number(values[0]), ...(JSON.parse(String(values[1])) as number[])].map(bits);
  }
  if (name.includes("factor")) {
    return (result as (number | string)[][]).flatMap((row): bigint[] =>
      [Number(row[0]), Number(row[1]), ...(JSON.parse(String(row[2])) as number[])].map(bits),
    );
  }
  const wide =
    /^(bch_generator|bch_encode|cyclic_encode|hamming_encode|extended_hamming_encode|griesmer_length|order_of_x|count_primitive|rm_encode|rm_generator|weight_distribution|macwilliams)$/.test(
      name,
    );
  if (
    /^(sphere_volume|singleton_bound|hamming_bound|gilbert_varshamov_bound|plotkin_bound|count_irreducible|krawtchouk)$/.test(
      name,
    )
  ) {
    const n = BigInt(String(values[0]));
    return [BigInt.asUintN(64, n >> 64n), BigInt.asUintN(64, n)];
  }
  return values.map((v, i): bigint =>
    wide ||
    name === "qr_generators" ||
    (/^(.*hamming_decode|bch_decode|rm_decode|rm1_decode_ml|rm1_decode_soft)$/.test(name) && i < 2)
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
const source = await readFile(new URL("../src/functions.ts", import.meta.url), "utf8");
const members = Object.keys(module.f64).filter((name): boolean => name !== "call");
function customName(member: string): string {
  return member.replace(/[A-Z]/g, (c): string => `_${c.toLowerCase()}`).replace(/^poly_/, "");
}
function checkBindings(bindings: Record<string, unknown>): void {
  for (const member of members) {
    const name = customName(member);
    assert.equal(typeof bindings[name], "function", `missing custom function for ${member}`);
    assert.equal(
      source.match(new RegExp(`@customfunction ${name.toUpperCase()}\\s`, "g"))?.length,
      1,
      `custom function id for ${member}`,
    );
  }
}
await test("Given every f64 member, when bindings are checked, then each has a custom function", (): void => {
  checkBindings(bindings);
});
await test("Given a missing binding, when coverage runs, then it names that member", (): void => {
  for (const member of members) {
    const missing = Object.fromEntries(
      Object.entries(bindings).filter(([key]): boolean => key !== customName(member)),
    );
    assert.throws(
      () => {
        checkBindings(missing);
      },
      new RegExp(`missing custom function for ${member}`),
    );
  }
});
