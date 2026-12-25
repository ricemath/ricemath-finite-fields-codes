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

// The module adds detail bits above the low byte (the C kind).
const kind_ = (e) => e.status & 0xff;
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
      if (M <= 8) {
        const t = f.gf2mFillTables(M, P);
        if (t.exp.length !== (1 << M) - 1 || t.log.length !== 1 << M) note(line, "table sizes");
        if (f.gf2mMulTables(M, P, Number(a), Number(b), t.exp, t.log) !== Number(out)) note(line, "mul tables");
      }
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
      // a: received word, b: erasure positions or "-", out: decoded word or FAIL.
      if (out === "FAIL") {
        // The call throws; the catch below accepts only a decoding failure.
        const got = f.rs2mDecode(M, P, N, K, R, list(a), list(b));
        note(line, `dec: failure expected, got ${got.codeword}`);
        continue;
      }
      const got = f.rs2mDecode(M, P, N, K, R, list(a), list(b));
      if (!same(got.codeword, list(out))) note(line, "dec");
      if (M === 8) {
        const bytes = f.rs2mDecodeBytes(M, P, N, K, R, list(a), list(b));
        if (bytes.errors !== got.errors || !same(bytes.codeword, got.codeword)) note(line, "dec bytes");
      }
    } else if (kind === "prim") {
      // The field is valid only when the polynomial is primitive: out is 1 or 0.
      let valid = true;
      try {
        f.gf2mInv(M, P, 1);
      } catch (e) {
        if (!(e instanceof FiniteFieldsCodesError && kind_(e) === STATUS.INVALID_INPUT)) throw e;
        valid = false;
      }
      if (valid !== (out === "1")) note(line, "prim");
    }
  } catch (e) {
    if (kind === "dec" && out === "FAIL" && e instanceof FiniteFieldsCodesError && kind_(e) === STATUS.DECODING_FAILURE) continue;
    note(line, `unexpected ${e}`);
  }
}

// Invalid input: each case must give the error kind, never a crash or a result.
const refuses = (what, status, run) => {
  try {
    run();
    problems.push(`${what}: no error`);
  } catch (e) {
    if (!(e instanceof FiniteFieldsCodesError) || kind_(e) !== status) problems.push(`${what}: wrong error ${e}`);
  }
};
refuses("not primitive polynomial", STATUS.INVALID_INPUT, () => f.gf2mMul(8, 0x11b, 2, 3));
refuses("symbol out of range", STATUS.INVALID_INPUT, () => f.gf2mMul(8, 285, 256, 1));
refuses("zero has no inverse", STATUS.NO_INVERSE, () => f.gf2mInv(8, 285, 0));
refuses("message too short", STATUS.INVALID_INPUT, () => f.rs2mEncode(8, 285, 255, 239, 0, [1, 2, 3]));
refuses("byte above 255", STATUS.BAD_CALL, () => f.rs2mEncodeBytes(8, 285, 15, 11, 0, new Array(11).fill(256)));
refuses("duplicate erasures", STATUS.INVALID_INPUT, () => f.rs2mDecode(4, 19, 15, 11, 0, new Array(15).fill(0), [1, 1]));
refuses("too many errors", STATUS.DECODING_FAILURE, () =>
  f.rs2mDecode(2, 7, 3, 1, 0, [0, 1, 0], [2]),
);

if (problems.length > 0) {
  console.error(`rs_gf2m replay: ${problems.length} problems`);
  for (const p of problems.slice(0, 20)) console.error(p);
  process.exit(1);
}
const total = Object.values(counts).reduce((x, y) => x + y, 0);
if (total < 1600) throw new Error(`only ${total} rows`);
console.log(`rs_gf2m replay: ${total} rows and 7 invalid inputs agree`);
