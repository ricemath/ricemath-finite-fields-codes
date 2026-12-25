// Combined size limit of the number theoretic transform: inputs that are each inside their own limit
// but together too long are rejected; inputs at exactly the limit succeed.
// Feature: tests/features/ffcodes_ntt_js_limits.feature (scenarios "combined size limit rejects", "combined size limit border").
// Usage: node ntt-limits.mjs <module.wasm>
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const { load, FiniteFieldsCodesError } = await import(pathToFileURL(join(here, "..", "js", "finite-fields-codes.js")).href);
const wasmPath = process.argv[2];
if (!wasmPath) throw new Error("usage: node ntt-limits.mjs <module.wasm>");
const { f64 } = await load(readFileSync(wasmPath));

const problems = [];
const P = 17; // p - 1 = 16: the transform length is at most 16
const ones = (n) => Array.from({ length: n }, () => 1);
/** Exact linear convolution of all-ones lists: the coefficient k is min(k, ...) counted by brute force. */
const brute = (a, b) => {
  const out = Array.from({ length: a.length + b.length - 1 }, () => 0);
  a.forEach((x, i) => b.forEach((y, j) => { out[i + j] = (out[i + j] + x * y) % P; }));
  return out;
};

// Border: 9 + 8 - 1 = 16 = the limit.
{
  const a = [1, 2, 3, 4, 5, 6, 7, 8, 9];
  const b = [1, 1, 1, 1, 1, 1, 1, 2];
  const got = f64.convolveMod(P, a, b);
  const want = brute(a, b);
  if (JSON.stringify([...got].slice(0, want.length)) !== JSON.stringify(want)) problems.push(`border: ${JSON.stringify(got)} != ${JSON.stringify(want)}`);
}
// Each list is inside the limit (at most 16) but together 9 + 9 - 1 = 17 is above it.
for (const [la, lb] of [[9, 9], [16, 2], [16, 16], [1, 17]]) {
  try {
    const got = f64.convolveMod(P, ones(la), ones(lb));
    problems.push(`rejects ${la}+${lb}: returned ${got.length} values instead of an error`);
  } catch (e) {
    if (!(e instanceof FiniteFieldsCodesError)) problems.push(`rejects ${la}+${lb}: wrong error ${e}`);
  }
}
// Single transform at the length limit works; one above it throws.
if (f64.ntt(P, 3, ones(16)).length !== 16) problems.push("ntt at length 16 failed");
try {
  f64.ntt(P, 3, ones(32));
  problems.push("ntt at length 32 returned instead of an error");
} catch (e) {
  if (!(e instanceof FiniteFieldsCodesError)) problems.push(`ntt length 32: wrong error ${e}`);
}

if (problems.length > 0) {
  console.error(`ntt combined-limits check failed:\n  ${problems.join("\n  ")}`);
  process.exit(1);
}
console.log("ntt combined-limits check: ok");
