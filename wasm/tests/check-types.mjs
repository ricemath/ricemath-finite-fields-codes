// Check of the names of finite-fields-codes.d.ts against the module and the wrapper.
// Usage: node check-types.mjs <module.wasm>
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const js = join(here, "..", "js");
const wasmPath = process.argv[2];
if (!wasmPath) throw new Error("usage: node check-types.mjs <module.wasm>");

const problems = [];
const source = readFileSync(join(js, "finite-fields-codes.js"), "utf8");
const decl = readFileSync(join(js, "finite-fields-codes.d.ts"), "utf8");
const sorted = (l) => [...new Set(l)].sort();
const diff = (what, a, b) => {
  for (const n of a) if (!b.includes(n)) problems.push(`${what}: ${n}`);
};

// Value exports: the names written in the source, the names of the imported module, the declarations.
if (/^export\s*\{/m.test(source) || /^export\s+default/m.test(source)) {
  problems.push("the source uses `export {` or `export default`");
}
const written = sorted([...source.matchAll(/^export\s+(?:async\s+)?(?:const|let|var|function|class)\s+(\w+)/gm)].map((r) => r[1]));
const entry = await import(pathToFileURL(join(js, "finite-fields-codes.js")).href);
const actual = sorted(Object.keys(entry));
const declared = sorted(
  [...decl.matchAll(/^export\s+(?:declare\s+)?(?:const|let|var|function|class)\s+(\w+)/gm)].map((r) => r[1]),
);
diff("exported but not written in the source", actual, written);
diff("written in the source but not exported", written, actual);
diff("exported but not declared in the .d.ts", actual, declared);
diff("declared in the .d.ts but not exported", declared, actual);

// The members of `Functions` against the members of `f64`.
const body = /export interface Functions \{([\s\S]*?)^\}/m.exec(decl)?.[1] ?? "";
const members = sorted([...body.matchAll(/^  (?:readonly\s+)?(\w+)\s*[(:]/gm)].map((r) => r[1]));
const m = await entry.load(readFileSync(wasmPath));
const keys = sorted(Object.keys(m.f64));
if (members.length === 0) problems.push("no member found in `Functions`");
diff("in f64 but not in `Functions`", keys, members);
diff("in `Functions` but not in f64", members, keys);

// The package is public (published to npm by .github/workflows/npm.yml), ships the .wasm file and has
// no dependency.
const pkg = JSON.parse(readFileSync(join(js, "package.json"), "utf8"));
if (pkg.private !== undefined) problems.push("package.json has a private key");
if (!Array.isArray(pkg.files) || !pkg.files.includes("finite-fields-codes.wasm")) {
  problems.push("package.json files does not list finite-fields-codes.wasm");
}
for (const k of ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"]) {
  if (pkg[k] !== undefined && Object.keys(pkg[k]).length > 0) problems.push(`package.json has ${k}`);
}

if (problems.length > 0) {
  console.error(`types check: ${problems.length} problems`);
  for (const p of problems.slice(0, 20)) console.error(p);
  process.exit(1);
}
console.log(`types check: ${actual.length} value exports and ${keys.length} members agree`);
