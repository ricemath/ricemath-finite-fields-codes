// Precision check of the number theoretic transform in JavaScript: an integer above 2^53 is never
// changed silently. It is handled exactly or the call throws FiniteFieldsCodesError.
// Feature: tests/features/ffcodes_ntt_js_limits.feature (scenarios "integers above 2^53", "integer at the 2^53 border").
// Usage: node ntt-precision.mjs <module.wasm>
import { readFileSync } from "node:fs";
import { dirname, join } from "node:path";
import { fileURLToPath, pathToFileURL } from "node:url";

const here = dirname(fileURLToPath(import.meta.url));
const { load, FiniteFieldsCodesError } = await import(pathToFileURL(join(here, "..", "js", "finite-fields-codes.js")).href);
const wasmPath = process.argv[2];
if (!wasmPath) throw new Error("usage: node ntt-precision.mjs <module.wasm>");
const { f64 } = await load(readFileSync(wasmPath));

const problems = [];
const B53 = 2n ** 53n;
const P = 17;
const ROOT = 4; // primitive 4th root of unity mod 17
const good = [1, 2, 3, 4];
const expected = f64.ntt(P, ROOT, good);

/** The call must throw the module error; any returned value is a silent change. */
const mustReject = (label, run) => {
  try {
    const got = run();
    problems.push(`${label}: returned ${JSON.stringify(got, (_, v) => (typeof v === "bigint" ? `${v}n` : v))} instead of an error`);
  } catch (e) {
    if (!(e instanceof FiniteFieldsCodesError)) problems.push(`${label}: wrong error type: ${e}`);
  }
};

// Above 2^53: Number and BigInt inputs, as a data value, as the root and as the modulus.
const above = [B53 + 1n, B53 + 2n, 2n ** 64n + 1n, 2n ** 60n];
for (const big of above) {
  const as = [big, Number(big)];
  for (const v of as) {
    const tag = `${typeof v} ${big}`;
    mustReject(`ntt data ${tag}`, () => f64.ntt(P, ROOT, [1, 2, 3, v]));
    mustReject(`intt data ${tag}`, () => f64.intt(P, ROOT, [1, 2, 3, v]));
    mustReject(`ntt root ${tag}`, () => f64.ntt(P, v, good));
    mustReject(`ntt modulus ${tag}`, () => f64.ntt(v, ROOT, good));
    mustReject(`convolveMod data ${tag}`, () => f64.convolveMod(P, [1, v], [1, 1]));
  }
}

// Exactly 2^53: not in any field of the module (every value is below a 32-bit modulus), so it is rejected.
for (const v of [B53, Number(B53)]) mustReject(`ntt data 2^53 (${typeof v})`, () => f64.ntt(P, ROOT, [1, 2, 3, v]));
// The border does not disturb a valid call afterwards, and the transform stays exact.
const again = f64.ntt(P, ROOT, good);
if (JSON.stringify(again) !== JSON.stringify(expected)) problems.push("a valid call changed after a rejected call");
const back = f64.intt(P, ROOT, again);
if (JSON.stringify(back) !== JSON.stringify(good)) problems.push(`intt(ntt(x)) is ${JSON.stringify(back)}, expected ${JSON.stringify(good)}`);
// Largest exact value: 2^32 - 5 is the prime 4294967291; a value 2^53 - 1 is still rejected, never reduced.
mustReject("ntt data 2^53-1", () => f64.ntt(P, ROOT, [1, 2, 3, Number(B53 - 1n)]));

if (problems.length > 0) {
  console.error(`ntt precision check failed:\n  ${problems.join("\n  ")}`);
  process.exit(1);
}
console.log("ntt precision check: ok");
