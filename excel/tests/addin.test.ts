//! Add-in metadata, manifest validation, and registration coverage without Excel.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test } from "node:test";
const root = new URL("../../", import.meta.url);
function sandbox(): string {
  const dir = mkdtempSync(join(tmpdir(), "ffcodes-addin-"));
  cpSync(new URL("excel/", root), join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, [join(dir, "excel/tools/addin.mjs"), ...args], {
    cwd: dir,
    encoding: "utf8",
  });
}
function change(dir: string, path: string, before: string, after: string): void {
  const file = join(dir, "excel", path);
  const old = readFileSync(file, "utf8");
  assert.ok(old.includes(before));
  writeFileSync(file, old.replace(before, after));
}
await test("Given metadata, when checked, then all 57 ids match registration", (): void => {
  assert.equal(run(new URL(root).pathname, "functions-json", "--check").status, 0);
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  const source = readFileSync(new URL("excel/src/register.ts", root), "utf8");
  const ids = [...source.matchAll(/^  ([A-Z][A-Z_0-9]*): functions\./gm)].map((m) => m[1]);
  assert.equal(metadata.functions.length, 57);
  assert.deepEqual(ids.sort(), metadata.functions.map((f) => f.id).sort());
});
await test("Given changed param text, when checked, then drift names the function", (): void => {
  const dir = sandbox();
  change(dir, "src/functions.ts", "@param n Integer,", "@param n Changed integer,");
  const result = run(dir, "functions-json", "--check");
  assert.notEqual(result.status, 0);
  assert.match(String(result.stderr), /IS_PRIME.*line/);
});
await test("Given missing descriptions, when generated, then the function is named", (): void => {
  for (const [before, after] of [
    ["Test whether an unsigned integer is prime.", ""],
    ["@param n Integer, 0 through 4294967295; 0 and 1 are not primes.", "@param n"],
  ]) {
    const dir = sandbox();
    assert.ok(before !== undefined && after !== undefined);
    change(dir, "src/functions.ts", before, after);
    const result = run(dir, "functions-json");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /IS_PRIME/);
  }
});
await test("Given a manifest, when checked, then invalid resources and XML fail", (): void => {
  const dir = sandbox();
  assert.equal(run(dir, "check-manifest").status, 0);
  for (const [before, after] of [
    ["FFCODES", "WRONG"],
    ["https://localhost:3000/", "http://localhost:3000/"],
    ["functions.json", "missing.json"],
    ["</OfficeApp>", "</Broken>"],
    ["0.1.0.0", "0.2.0.0"],
    ['DefaultValue="Finite Fields Codes"', 'DefaultValue="Finite &bogus; Codes"'],
    ['DefaultValue="Finite Fields Codes"', 'DefaultValue="Finite Fields Codes" broken="&"'],
    ["</OfficeApp>", "<!-- invalid -- comment --></OfficeApp>"],
  ]) {
    const copy = sandbox();
    assert.ok(before !== undefined && after !== undefined);
    change(copy, "manifest.xml", before, after);
    assert.notEqual(run(copy, "check-manifest").status, 0);
  }
});
await test("Given build inputs, when built, then the repository layout is preserved", (): void => {
  const out = mkdtempSync(join(tmpdir(), "ffcodes-dist-"));
  const result = run(new URL(root).pathname, "build", out);
  assert.equal(result.status, 0, String(result.stderr));
  for (const path of [
    "excel/src/functions.js",
    "excel/src/engine.js",
    "excel/src/register.js",
    "wasm/js/finite-fields-codes.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
    ...(process.env.RICEMATH_FINITE_FIELDS_CODES_WASM
      ? ["excel/src/finite_fields_codes.wasm"]
      : []),
  ]) {
    assert.ok(readFileSync(join(out, path)).length);
  }
});
