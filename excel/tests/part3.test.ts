//! Part 3 wrapper parity, input validation, and Excel result layouts.
import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/finite-fields-codes.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

await test("Given part 3, when exports are inspected, then all 26 functions exist", (): void => {
  for (const name of "extended_hamming_decode is_irreducible order_of_x is_primitive first_irreducible first_primitive count_irreducible count_primitive rm_dimension rm_generator rm_encode rm_decode rm1_decode_ml rm1_decode_soft rs_generator rs_encode rs_syndromes rs_decode rs_decode_erasures squarefree_factorization distinct_degree_factorization equal_degree_factorization factor weight_distribution krawtchouk macwilliams".split(
    " ",
  )) {
    assert.ok(name in functions, `missing ${name}`);
  }
});
const wasm = process.env.RICEMATH_FINITE_FIELDS_CODES_WASM;
assert.ok(wasm);
const module = await load(await readFile(wasm));
setEngine(module);
const bindings = functions as Record<string, (...args: never[]) => unknown>;
const capacity = [Array<number>(65).fill(0)];
const cases: [string, unknown[], unknown[]][] = [
  ["extended_hamming_decode", [3, 0], [6, "18446744073709551615"]],
  ["is_irreducible", [2, [[1, 1, 1]]], [2, [[1], [0], [1]]]],
  ["order_of_x", [2, [[1, 1, 1]]], [3, [[1, 1]]]],
  ["is_primitive", [2, [[1, 1, 1]]], [2, [[1, 0, 1]]]],
  ["first_irreducible", [2, 2], [3, 1]],
  ["first_primitive", [2, 3], [3, 1]],
  ["count_irreducible", [2, 3], [2, 64]],
  ["count_primitive", [2, 3], [3, 2]],
  ["rm_dimension", [1, 3], [6, 6]],
  ["rm_generator", [1, 3], [6, 6]],
  ["rm_encode", [1, 3, 2], [6, 6, "18446744073709551615"]],
  ["rm_decode", [1, 3, 0], [6, 6, "18446744073709551615"]],
  ["rm1_decode_ml", [3, 1], [6, "18446744073709551615"]],
  [
    "rm1_decode_soft",
    [1, [[-1, 1]]],
    [
      2,
      [
        [2147483647, -2147483648],
        [1, -1],
      ],
    ],
  ],
  ["rs_generator", [7, 6, 2, 3], [5, 4, 2, 2]],
  ["rs_encode", [7, 6, 2, 3, [[1, 2]]], [5, 4, 2, 2, [[0], [1]]]],
  ["rs_syndromes", [7, 6, 2, 3, [[0, 0, 0, 0, 0, 0]]], [5, 4, 2, 2, [[1, 2, 3, 4]]]],
  ["rs_decode", [7, 6, 2, 3, [[1, 0, 0, 0, 0, 0]]], [5, 4, 2, 2, [[0, 0, 0, 0]]]],
  [
    "rs_decode_erasures",
    [7, 6, 2, 3, [[1, 0, 0, 0, 0, 0]], [[0]]],
    [5, 4, 2, 2, [[0, 0, 0, 0]], []],
  ],
  ["squarefree_factorization", [2, [[1, 0, 1]]], [3, [[1]]]],
  ["distinct_degree_factorization", [2, [[0, 1, 1]]], [3, [[1]]]],
  ["equal_degree_factorization", [2, [[0, 1, 1]], 1], [3, [[2, 0, 1]], 1]],
  ["factor", [2, [[1, 0, 1]]], [3, [[2, 0, 1]]]],
  ["weight_distribution", [2, 2, 1, [[1, 1]]], [3, 2, 1, [[1], [2]]]],
  ["krawtchouk", [2, 4, 2, 1], [2, 64, 31, 64]],
  ["macwilliams", [2, 2, 1, [[1, 0, 1]]], [2, 64, 0, [[1, ...Array<number>(64).fill(0)]]]],
];
const buffered = /^(first_|rs_|.*factor|rm_generator|weight_distribution|macwilliams)/;
function scalar(value: bigint): number | string {
  return value >= -9007199254740991n && value <= 9007199254740991n ? Number(value) : String(value);
}
function sheet(value: unknown): unknown {
  if (typeof value === "bigint") return scalar(value);
  if (Array.isArray(value)) return value.map((v: unknown): unknown[] => [sheet(v)]);
  if (value && typeof value === "object") {
    return [
      Object.values(value).map((v: unknown): unknown =>
        Array.isArray(v) ? JSON.stringify(v) : sheet(v),
      ),
    ];
  }
  return value;
}
for (const [name, ...inputs] of cases) {
  await test(`Given two valid inputs, when ${name} runs, then it equals f64 exactly`, (): void => {
    const fn = bindings[name];
    assert.ok(fn, `missing ${name}`);
    for (const input of inputs) {
      const args = input.map((v): unknown =>
        Array.isArray(v) ? v.flat() : typeof v === "string" ? BigInt(v) : v,
      );
      if (name === "equal_degree_factorization") [args[1], args[2]] = [args[2], args[1]];
      const expected = module.f64.call(name, args);
      const result = fn(...([...input, ...(buffered.test(name) ? [capacity] : [])] as never[]));
      const normalized =
        Array.isArray(expected) && expected.some((v: unknown): boolean => typeof v === "object")
          ? expected.map((v: unknown): unknown => (sheet(v) as unknown[][])[0])
          : sheet(expected);
      assert.deepEqual(result, normalized);
    }
  });
}
await test("Given invalid input per module, when part 3 runs, then Excel errors result", (): void => {
  for (const name of [
    "extended_hamming_decode",
    "is_irreducible",
    "rm_dimension",
    "rs_generator",
    "rs_decode",
    "squarefree_factorization",
    "factor",
    "krawtchouk",
  ]) {
    const fn = bindings[name];
    assert.ok(fn);
    assert.throws(() => fn(...([-1] as never[])), /#NUM!/);
  }
});
