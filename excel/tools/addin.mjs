// Dependency-free metadata and sideload build tools.
import {
  readFileSync as read,
  writeFileSync as write,
  readdirSync,
  mkdirSync,
  copyFileSync,
  existsSync,
} from "node:fs";
import { resolve, dirname, relative } from "node:path";
import { fileURLToPath } from "node:url";
import { spawnSync } from "node:child_process";
const root = fileURLToPath(new URL("../../", import.meta.url));
const text = (path) => read(resolve(root, path), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const artifacts = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/generated/functions.json",
];
function shape(type) {
  const matrix = type === "Range" || type.endsWith("[][]");
  const base = type === "Range" ? "number" : type.replace(/\[\]/g, "");
  return {
    type: /^(number|boolean|string)$/.test(base) ? base : "any",
    dimensionality: matrix ? "matrix" : "scalar",
  };
}
function metadata() {
  const functions = [];
  for (const file of readdirSync(resolve(root, "excel/src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = text(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*(?:export\s+)?function\s+(\w+)\s*\(([\s\S]*?)\)\s*:\s*([^\{]+)\{/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const tags = [...doc.matchAll(/@(\w+)\s*([^@]*)/g)];
      const id = tags.find((t) => t[1] === "customfunction")?.[2].trim();
      if (!id) continue;
      const description = doc.split("@")[0].trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = match[3]
        .split(",")
        .map((p) => p.trim())
        .filter(Boolean)
        .map((p) => {
          const [name, type] = p.split(":").map((v) => v.trim());
          const description = tags
            .find((t) => t[1] === "param" && t[2].trim().split(/\s/)[0] === name)?.[2]
            .trim()
            .slice(name.length)
            .trim();
          if (!description) fail(`${id}: missing @param text for ${name}`);
          return { name, description, ...shape(type) };
        });
      if (!/^[A-Z][A-Z_0-9]*$/.test(id) || functions.some((f) => f.id === id))
        fail(`${id}: invalid or duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4].trim()) });
    }
  }
  return { functions };
}
function functionsJson(check) {
  const data = metadata();
  const expected = JSON.stringify(data, null, 2) + "\n";
  const path = "excel/generated/functions.json";
  if (!check) {
    mkdirSync(resolve(root, "excel/generated"), { recursive: true });
    write(resolve(root, path), expected);
    return;
  }
  const actual = text(path).split("\n");
  const lines = expected.split("\n");
  const line = lines.findIndex((v, i) => v !== actual[i]);
  if (line !== -1 || actual.length !== lines.length) {
    const index = line === -1 ? lines.length : line;
    const prefix = lines.slice(0, index + 1).join("\n");
    const id = [...prefix.matchAll(/"id": "([^"]+)"/g)].at(-1)?.[1] ?? "metadata";
    fail(`${id}: functions.json differs at line ${index + 1}`);
  }
}
// Validate the XML subset used by this manifest; reject declarations and unknown syntax.
function xml(source) {
  const stack = [];
  let roots = 0;
  const clean = source.replace(/<\?xml\s[^?]*\?>/, "").replace(/<!--([\s\S]*?)-->/g, (_, body) => {
    if (body.includes("--") || body.endsWith("-")) fail("malformed XML comment");
    return "";
  });
  if (/&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(clean))
    fail("malformed XML entity");
  const tokens = clean.match(/<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== clean) fail("malformed XML syntax");
  for (const token of tokens) {
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)/.test(token)
      )
        fail("malformed XML text");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+\s*=\s*"[^"<>]*")*)\s*(\/?)>$/.exec(token);
    if (!tag) fail("malformed XML tag");
    const attrs = [...tag[3].matchAll(/([\w:.-]+)\s*=/g)].map((a) => a[1]);
    if (new Set(attrs).size !== attrs.length) fail("duplicate XML attribute");
    if (tag[1]) {
      if (tag[3].trim() || tag[4] || stack.pop() !== tag[2]) fail("mismatched XML tag");
    } else {
      if (!stack.length) roots++;
      if (!tag[4]) stack.push(tag[2]);
    }
  }
  if (stack.length || roots !== 1 || clean.endsWith("<")) fail("malformed XML document");
}
function checkManifest() {
  const source = text("excel/manifest.xml");
  xml(source);
  if (!/<Id>[\da-fA-F]{8}-(?:[\da-fA-F]{4}-){3}[\da-fA-F]{12}<\/Id>/.test(source))
    fail("manifest Id must be a GUID");
  if (
    !/<Namespace\s+resid="Namespace"\s*\/>/.test(source) ||
    !/<bt:String id="Namespace" DefaultValue="FFCODES"\s*\/>/.test(source)
  )
    fail("manifest namespace must be FFCODES");
  if (!source.includes(`<Version>${JSON.parse(text("excel/package.json")).version}.0</Version>`))
    fail("manifest Version does not match package.json");
  for (const match of source.matchAll(
    /(?:<bt:Url\b[^>]*|<SourceLocation\s+)DefaultValue="([^"]+)"/g,
  )) {
    const url = new URL(match[1]);
    if (
      url.origin !== "https://localhost:3000" ||
      !artifacts.includes(url.pathname.slice(1)) ||
      url.search ||
      url.hash
    )
      fail(`manifest resource missing from build: ${url}`);
    const path = url.pathname.endsWith("register.js")
      ? "excel/src/register.ts"
      : url.pathname.slice(1);
    if (!existsSync(resolve(root, path))) fail(`manifest file missing: ${path}`);
  }
  for (const match of source.matchAll(/resid="([^"]+)"/g)) {
    if (!source.includes(`id="${match[1]}"`)) fail(`manifest resource not defined: ${match[1]}`);
  }
}
function build(out) {
  checkManifest();
  functionsJson(true);
  const dest = resolve(out);
  const compiled = spawnSync(
    "tsc",
    ["-p", resolve(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  if (compiled.error || compiled.status !== 0) fail("tsc build failed");
  for (const path of [
    "wasm/js/finite-fields-codes.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    const to = resolve(dest, path);
    mkdirSync(dirname(to), { recursive: true });
    copyFileSync(resolve(root, path), to);
  }
  const wasm = resolve(root, "target/wasm/finite_fields_codes.wasm");
  if (existsSync(wasm)) copyFileSync(wasm, resolve(dest, "excel/src/finite_fields_codes.wasm"));
  else console.log("SKIPPED: finite_fields_codes.wasm has not been built");
  console.log(`Built add-in at ${relative(root, dest)}`);
}
try {
  const [command, arg, ...extra] = process.argv.slice(2);
  if (extra.length) fail("unexpected arguments");
  if (command === "functions-json" && (arg === undefined || arg === "--check"))
    functionsJson(arg === "--check");
  else if (command === "check-manifest" && arg === undefined) checkManifest();
  else if (command === "build" && arg) build(arg);
  else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
