import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { FiniteFieldsCodesError, load, STATUS } from "../../wasm/js/finite-fields-codes.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { is_prime, degree, add, sub } from "../src/functions.ts";

await test("engine before setEngine throws", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env["RICEMATH_FINITE_FIELDS_CODES_WASM"];
assert.ok(path, "RICEMATH_FINITE_FIELDS_CODES_WASM must be set");
const module = await load(await readFile(path));
setEngine(module);

await test("four Excel functions equal f64 results, including zero and trailing zeros", (): void => {
  for (const n of [0, 1, 2, 7, 3215031751, 4294967295]) {
    assert.equal(is_prime(n), module.f64.isPrime(n));
  }
  for (const a of [[], [0], [1, 2, 0], [0, 0, 1]]) {
    const range = [a];
    const expected = module.f64.polyDegree(a);
    assert.deepEqual(degree(range), [[expected.degree, expected.found]]);
    const b = [1, 2];
    assert.deepEqual(
      add(7, range, [[1], [2]], [[0, 0, 0]]),
      module.f64.polyAdd(7, a, b).map((v: number): number[] => [v]),
    );
    assert.deepEqual(
      sub(7, range, [[1], [2]], [[0, 0, 0]]),
      module.f64.polySub(7, a, b).map((v: number): number[] => [v]),
    );
  }
});

await test("invalid integers name their input in NUM errors", (): void => {
  for (const n of [-1, 0.5, NaN, Infinity, 4294967296]) {
    assert.throws((): unknown => is_prime(n), /#NUM!.*n/);
  }
  assert.throws((): unknown => add(4, [[1]], [[1]], [[0, 0, 0]]), /#NUM!.*p/);
  assert.throws((): unknown => degree([[0.5]]), /#NUM!.*a/);
  assert.throws((): unknown => sub(7, [[7]], [[1]], [[0, 0, 0]]), /#NUM!.*a/);
  assert.throws((): unknown => add(7, [[1]], [[1]], [[-1]]), /#NUM!.*out/);
  assert.throws((): unknown => add(7, [[1]], [[1]], []), /#VALUE!.*out/);
});

await test("error kinds map through the error factory and other exceptions pass", (): void => {
  for (const status of [STATUS.INVALID_INPUT, STATUS.NO_VALUE, STATUS.OVERFLOW]) {
    const code = status === STATUS.OVERFLOW ? "#VALUE!" : "#NUM!";
    assert.throws(
      (): unknown =>
        call((): never => {
          throw new FiniteFieldsCodesError(status, "test", "n", "reason");
        }),
      new RegExp(`${code}.*n`),
    );
  }
  const original = new Error("original");
  assert.throws(
    (): unknown =>
      call((): never => {
        throw original;
      }),
    (error: unknown): boolean => error === original,
  );
  setErrorFactory((code: string, message: string): Error => new Error(`custom ${code} ${message}`));
  assert.throws((): unknown => is_prime(-1), /custom #NUM!.*n/);
});
