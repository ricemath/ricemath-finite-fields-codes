// README test: runs the first "Example (Node)" block of wasm/js/README.md on the built package and
// compares its output with the expected output in its comments; checks the section order and the links.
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
  "# @ricemath/finite-fields-codes",
  "## Install",
  "## Example (Node)",
  "## Example (browser)",
  "## Functions",
  "## Errors",
  "## Numbers and accuracy",
  "## Documentation",
  "## Licence",
];

/** Headings of the text outside code blocks. */
function headings(text) {
  const out = [];
  let fence = false;
  for (const line of text.split("\n")) {
    if (line.startsWith("```")) fence = !fence;
    else if (!fence && line.startsWith("#")) out.push(line);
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
      if (!url.startsWith("https://")) bad.push(`line ${i + 1} has a link that does not start with https://: ${url}`);
    }
  });
  return bad;
}

/** The first js block under "## Example (Node)". */
function nodeExample(text) {
  const after = text.split("\n## Example (Node)\n")[1];
  assert.ok(after, "README has no Example (Node) section");
  const m = /```js\n([\s\S]*?)```/.exec(after);
  assert.ok(m, "no js block in Example (Node)");
  return m[1];
}

/** Expected output: the comment lines after the "// Expected output:" line. */
function expectedOutput(code) {
  const lines = code.split("\n");
  const at = lines.findIndex((l) => l.trim() === "// Expected output:");
  assert.ok(at >= 0, "the example has no '// Expected output:' comment");
  return lines
    .slice(at + 1)
    .filter((l) => l.startsWith("// "))
    .map((l) => l.slice(3))
    .join("\n");
}

function ensureWasm() {
  const dest = join(jsDir, "finite-fields-codes.wasm");
  if (existsSync(dest)) return;
  const built = join(root, "target", "wasm", "finite_fields_codes.wasm");
  if (existsSync(built)) copyFileSync(built, dest);
  else execFileSync("bash", [join(wasmDir, "build-npm.sh"), "--offline"], { cwd: root, stdio: "inherit" });
}

test("the first Node example runs on the built package and prints its expected output", { timeout: 60_000 }, () => {
  ensureWasm();
  const code = nodeExample(readFileSync(README, "utf8"));
  const entry = pathToFileURL(join(jsDir, "finite-fields-codes.js")).href;
  const patched = code.replace('"@ricemath/finite-fields-codes"', JSON.stringify(entry));
  assert.notEqual(patched, code, "the example imports @ricemath/finite-fields-codes");
  const tmp = mkdtempSync(join(tmpdir(), "ffcodes-readme-"));
  try {
    const file = join(tmp, "example.mjs");
    writeFileSync(file, patched);
    const actual = execFileSync("node", [file], { encoding: "utf8" }).trimEnd();
    assert.equal(actual, expectedOutput(code));
  } finally {
    rmSync(tmp, { recursive: true, force: true });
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
