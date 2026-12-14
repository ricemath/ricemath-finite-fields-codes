//! Documentation output, source, and function coverage without Excel.
import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
const root = new URL("../../", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";
function block(document: string, language: string): string {
  const section = document.split(marker)[1];
  assert.ok(section, "missing example marker");
  const content = section.split(`\`\`\`${language}\n`)[1];
  assert.ok(content, `missing ${language} block`);
  const end = content.indexOf("\n```");
  assert.ok(end >= 0, `unclosed ${language} block`);
  return content.slice(0, end) + "\n";
}
function equalLines(actual: string, expected: string): void {
  const lines = actual.split("\n");
  const wanted = expected.split("\n");
  for (let i = 0; i < Math.max(lines.length, wanted.length); i++) {
    assert.equal(lines[i], wanted[i], `example output line ${String(i + 1)}`);
  }
}
await test("Given the document, when the example runs, then output and source match", (): void => {
  const document = readFileSync(new URL("docs/excel.md", root), "utf8");
  const wasm = process.env.RICEMATH_FINITE_FIELDS_CODES_WASM;
  assert.ok(wasm, "RICEMATH_FINITE_FIELDS_CODES_WASM must name the module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", new URL("excel/examples/example.ts", root).pathname, wasm],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  equalLines(result.stdout, block(document, "text"));
  assert.equal(
    block(document, "ts"),
    readFileSync(new URL("excel/examples/example.ts", root), "utf8"),
  );
});
await test("Given one changed output line, when compared, then the failure names the line", (): void => {
  const document = readFileSync(new URL("docs/excel.md", root), "utf8");
  const expected = block(document, "text");
  const line = expected.split("\n")[1];
  assert.ok(line);
  const at = document.indexOf(marker);
  const changed = document.slice(0, at) + document.slice(at).replace(line, `${line} changed`);
  assert.throws((): void => {
    equalLines(expected, block(changed, "text"));
  }, /example output line 2/);
  assert.throws((): void => {
    equalLines(expected + "extra\n", expected);
  }, /example output line/);
});
await test("Given the document, when read, then sections and every function id exist", (): void => {
  const document = readFileSync(new URL("docs/excel.md", root), "utf8");
  for (const title of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ]) {
    assert.ok(document.includes(`## ${title}\n`), `missing section ${title}`);
  }
  for (const title of ["How it works", "Build and sideload", "Lint and tests", "Example program"]) {
    assert.ok(document.includes(`### ${title}\n`), `missing technical section ${title}`);
  }
  assert.match(document, /owner steps/i);
  assert.doesNotMatch(document, /TODO/);
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as {
    functions: { id: string }[];
  };
  for (const { id } of metadata.functions) {
    assert.ok(document.includes(`\`=FFCODES.${id}(`), `missing function ${id}`);
    assert.ok(document.includes(`\`=FFCODES.${id}\``), `missing index row ${id}`);
  }
});
await test("Given each formula example on the page, when replayed, then the cell value matches", (): void => {
  const document = readFileSync(new URL("docs/excel.md", root), "utf8");
  const wasm = process.env.RICEMATH_FINITE_FIELDS_CODES_WASM;
  assert.ok(wasm, "RICEMATH_FINITE_FIELDS_CODES_WASM must name the module");
  const shown = document
    .split("\n")
    .filter((line: string): boolean => line.startsWith("=FFCODES.") && line.includes(" | "));
  assert.ok(shown.length >= 60, "the page must show an example for each function");
  const formulas = shown.map((line: string): string => line.slice(0, line.indexOf(" | ")));
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", new URL("excel/examples/formulas.ts", root).pathname, wasm],
    { encoding: "utf8", timeout: 20000, input: formulas.join("\n") + "\n" },
  );
  assert.ifError(result.error);
  assert.equal(result.status, 0, result.stderr);
  equalLines(result.stdout, shown.join("\n") + "\n");
  const seen = new Set(formulas.map((f: string): string => f.slice(0, f.indexOf("("))));
  const metadata = JSON.parse(
    readFileSync(new URL("excel/generated/functions.json", root), "utf8"),
  ) as { functions: { id: string }[] };
  for (const { id } of metadata.functions) {
    assert.ok(seen.has(`=FFCODES.${id}`), `no example for ${id}`);
  }
});
