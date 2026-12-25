// Replay of the fixture rows under Node: every `R` line of the native example goes through the module
// and must give the same status, the same result bits (NaN by bits) and the same detail field.
// Usage: node replay.mjs <module.wasm> <fixture_results.tsv>
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const { load } = await import(pathToFileURL(join(here, "..", "js", "finite-fields-codes.js")).href);
const [wasmPath, tsvPath] = process.argv.slice(2);
if (!wasmPath || !tsvPath) throw new Error("usage: node replay.mjs <module.wasm> <fixture_results.tsv>");

const bytes = readFileSync(wasmPath);
const imports = WebAssembly.Module.imports(new WebAssembly.Module(bytes));
if (imports.length !== 0) {
  console.error(`wasm replay: the module has imports: ${JSON.stringify(imports)}`);
  process.exit(1);
}
const m = await load(bytes);
const x = m.exports;
const P = "rm_finitefieldscodes_wasm_";
const text = (ptr, len) => {
  const b = new Uint8Array(x.memory.buffer);
  let end = ptr;
  while (end < ptr + len && b[end] !== 0) end += 1;
  return new TextDecoder().decode(b.subarray(ptr, end));
};

/** Call a function number with argument slots given as BigInt bit patterns. */
function call(number, bits) {
  const ptr = x[`${P}args`](bits.length);
  let view = new DataView(x.memory.buffer);
  bits.forEach((b, i) => view.setBigUint64(ptr + 8 * i, b, true));
  const status = x[`${P}call`](number);
  view = new DataView(x.memory.buffer);
  const out = [];
  if (status === 0) {
    const rp = x[`${P}result_ptr`]();
    for (let i = 0; i < x[`${P}result_len`](); i += 1) out.push(view.getBigUint64(rp + 8 * i, true));
  }
  const field = status === 0 ? "" : text(x[`${P}error_ptr`]() + 48, 32);
  return { status, out, field };
}

const hexList = (s) => (s === "-" ? [] : s.split(",").map((h) => BigInt(`0x${h}`)));
const showList = (l) => l.map((b) => b.toString(16).padStart(16, "0")).join(",") || "-";

const lines = readFileSync(tsvPath, "utf8").split("\n").filter((l) => l !== "");
const end = lines.pop() ?? "";
const seen = new Set();
const problems = [];
let rows = 0;
for (const line of lines) {
  const [type, fn, kase, args, results, status, field] = line.split("\t");
  if (type !== "R" || field === undefined) {
    problems.push(`bad line ${JSON.stringify(line)}`);
    continue;
  }
  rows += 1;
  seen.add(Number(fn));
  const got = call(Number(fn), hexList(args));
  const want = hexList(results);
  const same =
    got.status === Number(status) &&
    got.out.length === want.length &&
    got.out.every((b, i) => b === want[i]) &&
    (got.field || "-") === field;
  if (!same) {
    problems.push(
      `function ${fn} [${kase}]: want ${status} ${results} ${field}, got ${got.status} ${showList(got.out)} ${got.field || "-"}`,
    );
  }
}
if (end !== `END ${rows}`) problems.push(`row count ${rows} differs from "${end}"`);
<<<<<<< HEAD
// Numbers from 60 are the rs_gf2m functions: their rows are another file, replayed by rs_gf2m.mjs.
for (let i = 0; i < Math.min(m.functionNames.length, 60); i += 1) {
  if (!seen.has(i)) problems.push(`function number ${i} (${m.functionNames[i]}) has no line`);
=======
// The gf2m_* functions have no row in the reference data (it is read-only here); the Excel tests
// (excel/tests/gf2m.test.ts) run them against the same module.
const noReferenceRows = (name) => name.startsWith("gf2m_");
for (let i = 0; i < m.functionNames.length; i += 1) {
  if (!seen.has(i) && !noReferenceRows(m.functionNames[i])) problems.push(`function number ${i} (${m.functionNames[i]}) has no line`);
>>>>>>> 6944e0cfbf3f55d526c280a274bbadd7fc2bc1b9
}

// Three named members against the numbered call.
const f = (n) => BigInt.asUintN(64, new BigUint64Array(new Float64Array([n]).buffer)[0]);
const f64 = (b) => new Float64Array(new BigUint64Array([b]).buffer)[0];
const prime = call(0, [f(97)]);
if (m.f64.isPrime(97) !== (f64(prime.out[0]) === 1)) problems.push("member isPrime differs from call 0");
const sum = call(14, [5, 3, 1, 0, 1, 1, 1].map(f));
if (JSON.stringify(m.f64.polyAdd(5, [1, 0, 1], [1, 1])) !== JSON.stringify(sum.out.map(f64))) {
  problems.push("member polyAdd differs from call 14");
}
const gen = call(26, [4, 19, 2].map(f));
if (m.f64.bchGenerator(4, 19, 2) !== gen.out[0]) problems.push("member bchGenerator differs from call 26");

if (problems.length > 0) {
  console.error(`wasm replay: ${problems.length} differences`);
  for (const p of problems.slice(0, 20)) console.error(p);
  process.exit(1);
}
console.log(`wasm replay: ${rows} fixture rows with equal bits`);
