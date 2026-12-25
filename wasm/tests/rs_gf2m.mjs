// Replay of tests/data/rs_gf2m.tsv through the module (the rows are read in place), plus invalid inputs.
// Every result is an exact integer list: the tolerance is zero, as in the Rust test.
// Usage: node rs_gf2m.mjs <module.wasm>
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const { load, FiniteFieldsCodesError, STATUS } = await import(pathToFileURL(join(here, "..", "js", "finite-fields-codes.js")).href);
const wasmPath = process.argv[2];
if (!wasmPath) throw new Error("usage: node rs_gf2m.mjs <module.wasm>");
const f = (await load(readFileSync(wasmPath))).f64;

const problems = [];
const list = (s) => (s === "-" ? [] : s.split(",").map(Number));
const same = (a, b) => JSON.stringify(a) === JSON.stringify(b);
const note = (line, what) => problems.push(`${what}: ${line.slice(0, 80)}`);
const counts = {};
const rows = readFileSync(join(here, "..", "..", "tests", "data", "rs_gf2m.tsv"), "utf8").split("\n");
for (const line of rows) {
  if (line === "" || line.startsWith("#")) continue;
  const [kind, m, poly, firstRoot, n, k, a, b, out] = line.split("\t");
  if (kind === "kind") continue;
  counts[kind] = (counts[kind] ?? 0) + 1;
  const [M, P, R, N, K] = [m, poly, firstRoot, n, k].map(Number);
  try {
    if (kind === "mul") {
      if (f.gf2mMul(M, P, Number(a), Number(b)) !== Number(out)) note(line, "mul");
      if (f.gf2mAdd(M, P, Number(a), Number(b)) !== (Number(a) ^ Number(b))) note(line, "add");
    } else if (kind === "inv") {
      if (f.gf2mInv(M, P, Number(a)) !== Number(out)) note(line, "inv");
    } else if (kind === "pow") {
      if (f.gf2mPow(M, P, Number(a), BigInt(b)) !== Number(out)) note(line, "pow");
    } else if (kind === "gen") {
      if (!same(f.rs2mGenerator(M, P, N - K, R), list(out))) note(line, "gen");
    } else if (kind === "enc") {
      const want = list(out);
      if (!same(f.rs2mEncode(M, P, N, K, R, list(a)), want)) note(line, "enc");
      if (M === 8 && !same(f.rs2mEncodeBytes(M, P, N, K, R, list(a)), want)) note(line, "enc bytes");
    } else if (kind === "syn") {
      const want = list(out);
      if (!same(f.rs2mSyndromes(M, P, N, K, R, list(a)), want)) note(line, "syn");
      if (M === 8 && !same(f.rs2mSyndromesBytes(M, P, N, K, R, list(a)), want)) note(line, "syn bytes");
    } else if (kind === "dec") {
      // a: received word, b: erasure positions or "-", out: decoded word or "-" when decoding fails.
      const got = f.rs2mDecode(M, P, N, K, R, list(a), list(b));
      if (!same(got.codeword, list(out))) note(line, "dec");
    }
  } catch (e) {
    if (kind === "dec" && out === "-" && e instanceof FiniteFieldsCodesError && e.status === STATUS.DECODING_FAILURE) continue;
    note(line, `unexpected ${e}`);
  }
}
