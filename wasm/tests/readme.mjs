// README test: runs each example block of wasm/js/README.md on the built package and
// compares its output with the text block after it; checks the function sections; checks the section order and the links.
// Usage: node --test wasm/tests/readme.mjs
import { test } from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const wasmDir = join(here, "..");
const jsDir = join(wasmDir, "js");
const root = join(wasmDir, "..");
const README = join(jsDir, "README.md");
const OLD_NAME = "ricemath-finite-fields-codes-rust";
const SECTIONS = [
  "# @ricemath/finite-fields-codes, for JavaScript and TypeScript",
  "## Install",
  "## Quick start",
  "## Functions",
  "## Errors",
  "## Number types",
  "## Accuracy",
  "## Release notes",
  "## Help",
  "## Technical notes",
];

/** Headings of the text outside code blocks. */
function headings(text) {
  const out = [];
  let fence = false;
  for (const line of text.split("\n")) {
    if (line.startsWith("```")) fence = !fence;
    else if (!fence && line.startsWith("#") && !line.startsWith("###")) out.push(line);
  }
  return out;
}

/** Messages for lines that name the old repository or hold a link that does not start with https://. */
function badLines(text) {
  const bad = [];
  text.split("\n").forEach((line, i) => {
    if (line.includes(OLD_NAME)) bad.push(`line ${i + 1} names ${OLD_NAME}: ${line}`);
    for (const m of line.matchAll(/\]\(([^)]*)\)|(\b[a-z]+:\/\/[^\s)>`]+)/g)) {
      const url = m[1] ?? m[2];
      if (!url.startsWith("https://") && !url.startsWith("#")) bad.push(`line ${i + 1} has a link that does not start with https://: ${url}`);
    }
  });
  return bad;
}

/** Every js block that a "Printed:" line and a text block follow: [code, expected output]. */
function exampleBlocks(text) {
  const out = [];
  const re = /```js\n((?:(?!```)[\s\S])*?)```\n\nPrinted:\n\n```text\n([\s\S]*?)```/g;
  for (const m of text.matchAll(re)) out.push([m[1], m[2].trimEnd()]);
  return out;
}

function ensureWasm() {
  const dest = join(jsDir, "finite-fields-codes.wasm");
  if (existsSync(dest)) return;
  const built = join(root, "target", "wasm", "finite_fields_codes.wasm");
  if (existsSync(built)) copyFileSync(built, dest);
  else execFileSync("bash", [join(wasmDir, "build-npm.sh"), "--offline"], { cwd: root, stdio: "inherit" });
}

test("every example block runs on the built package and prints the output that follows it", { timeout: 55_000 }, () => {
  ensureWasm();
  const blocks = exampleBlocks(readFileSync(README, "utf8"));
  assert.ok(blocks.length >= 56, "each function has an example, and the Quick start has two");
  const entry = pathToFileURL(join(jsDir, "finite-fields-codes.js")).href;
  const tmp = mkdtempSync(join(tmpdir(), "ffcodes-readme-"));
  try {
    blocks.forEach(([code, expected], i) => {
      const prog = code.includes("import ")
        ? code.replace('"@ricemath/finite-fields-codes"', JSON.stringify(entry))
        : `import { load } from ${JSON.stringify(entry)};\nconst m = await load();\n${code}`;
      const file = join(tmp, `example${i}.mjs`);
      writeFileSync(file, prog);
      const actual = execFileSync("node", [file], { encoding: "utf8" }).trimEnd();
      assert.equal(actual, expected, `example ${i + 1}:\n${code}`);
    });
  } finally {
    rmSync(tmp, { recursive: true, force: true });
  }
});

test("each function of the declarations has a section with the parts of the row", () => {
  const text = readFileSync(README, "utf8");
  const names = [...readFileSync(join(jsDir, "finite-fields-codes.d.ts"), "utf8").matchAll(/^  (\w+)\(/gm)].map((m) => m[1]).filter((n) => n !== "constructor");
  assert.ok(names.length >= 57);
  for (const name of names) {
    const at = text.indexOf(`\n### \`${name}\`\n`);
    assert.ok(at >= 0, `no section for ${name}`);
    const body = text.slice(at + 1).split(/\n### |\n## /)[0];
    for (const part of ["**In plain words:**", "**Call:**", "**Inputs:**", "**Result:**", "**Errors:**", "**Example:**", "**Method:**"]) {
      assert.ok(body.includes(part), `${name} has no ${part}`);
    }
  }
});

test("README sections are in the order of the row", () => {
  assert.deepEqual(headings(readFileSync(README, "utf8")), SECTIONS);
});

test("every README link starts with https:// and no line names the old repository", () => {
  assert.deepEqual(badLines(readFileSync(README, "utf8")), []);
});

test("a line that names the old repository fails and the message names the line", () => {
  const bad = badLines("ok\nsee https://example.com/" + OLD_NAME + "\n");
  assert.equal(bad.length, 1);
  assert.match(bad[0], /^line 2 /);
  assert.equal(badLines("[a](http://x.y)\n").length, 1);
});
