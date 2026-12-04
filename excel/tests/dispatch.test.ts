import assert from "node:assert/strict";
import { mkdir, mkdtemp, readFile, readdir, writeFile } from "node:fs/promises";
import { spawnSync } from "node:child_process";
import { resolve } from "node:path";
import { test } from "node:test";
import { FiniteFieldsCodesError, load, STATUS } from "../../wasm/js/finite-fields-codes.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import { is_prime, degree, add, sub } from "../src/functions.ts";

await test("engine before setEngine throws", (): void => {
  assert.throws((): unknown => engine(), /engine/i);
});
const path = process.env.RICEMATH_FINITE_FIELDS_CODES_WASM;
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

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const prerequisiteHelpers = gate.slice(gate.indexOf("fail()"), gate.indexOf("# Prerequisites"));
const lintStart = gate.indexOf(
  'step "Excel: eslint (typescript-eslint strict) and prettier --check"',
);
const lintExceptions = gate.slice(
  lintStart,
  gate.indexOf('if [ ! -d "$JS_TOOLS/node_modules/typescript-eslint"', lintStart),
);

async function excelSnapshot(): Promise<string[]> {
  const files = await readdir("excel", { recursive: true, withFileTypes: true });
  return Promise.all(
    files
      .filter((file): boolean => file.isFile())
      .map(async (file): Promise<string> => readFile(resolve(file.parentPath, file.name), "utf8")),
  );
}

await test("gate requires missing tools and leaves Excel files unchanged", async (): Promise<void> => {
  const before = await excelSnapshot();
  for (const tool of ["tsc", "eslint"]) {
    const result = spawnSync(
      "/bin/bash",
      [
        "-c",
        `set -eu
${prerequisiteHelpers}
PATH=/missing-excel-test-tools
require_tool ${tool}
`,
      ],
      {
        encoding: "utf8",
        timeout: 5000,
      },
    );
    assert.equal(result.status, 1, result.stderr);
    assert.match(result.stderr, new RegExp(`required tool ${tool} is not installed`));
    assert.doesNotMatch(result.stdout, /SKIPPED|GATE GREEN/);
  }
  assert.deepEqual(await excelSnapshot(), before);
});

await test("gate rejects lint exceptions without a rule or reason with file and line", async (): Promise<void> => {
  const parent = resolve("target/excel");
  await mkdir(parent, { recursive: true });
  const cwd = await mkdtemp(`${parent}/gate-test-`);
  await mkdir(`${cwd}/excel/src`, { recursive: true });
  const directive = ["// eslint", "disable-next-line"].join("-");
  for (const suffix of ["", " no-alert", " -- reason", " no-alert -- "]) {
    await writeFile(`${cwd}/excel/src/invalid.ts`, `${directive}${suffix}\n`);
    const result = spawnSync(
      "/bin/bash",
      [
        "-c",
        `set -eu
step() { :; }
${lintExceptions}`,
      ],
      {
        cwd,
        env: { ...process.env, RICEMATH_JS_TOOLS: "/missing-excel-test-tools" },
        encoding: "utf8",
        timeout: 5000,
      },
    );
    assert.notEqual(result.status, 0);
    assert.match(result.stderr, /excel\/src\/invalid.ts:1:/);
  }
});

await test("gate rejects a missing wasm target even with an old module", async (): Promise<void> => {
  const parent = resolve("target/excel");
  await mkdir(parent, { recursive: true });
  const cwd = await mkdtemp(`${parent}/missing-target-`);
  await mkdir(`${cwd}/target/wasm`, { recursive: true });
  await writeFile(`${cwd}/target/wasm/finite_fields_codes.wasm`, "");
  const script = `set -eu
${prerequisiteHelpers}
rustup() { printf '%s\\n' thumbv7em-none-eabihf x86_64-pc-windows-gnu; }
node() { echo "unexpected Node execution" >&2; return 1; }
require_target wasm32-unknown-unknown
node
`;
  const result = spawnSync("/bin/bash", ["-c", script], {
    cwd,
    env: { ...process.env, RICEMATH_JS_TOOLS: "/missing-excel-test-tools" },
    encoding: "utf8",
    timeout: 5000,
  });
  assert.equal(result.status, 1, result.stderr);
  assert.match(result.stderr, /required Rust target wasm32-unknown-unknown is not installed/);
  assert.doesNotMatch(
    `${result.stdout}${result.stderr}`,
    /SKIPPED|GATE GREEN|unexpected Node execution/,
  );
});
