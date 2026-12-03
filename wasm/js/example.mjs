// Example of docs/wasm.md. Usage: node example.mjs <path to the .wasm file>
import { readFile } from "node:fs/promises";
import { FiniteFieldsCodesError, load } from "./finite-fields-codes.js";

const { f64 } = await load(await readFile(process.argv[2]));
const show = (label, value) =>
  console.log(`${label}: ${JSON.stringify(value, (_, v) => (typeof v === "bigint" ? `${v}n` : v))}`);

show("isPrime(97)", f64.isPrime(97));
show("sphereVolume(2, 7, 3)", f64.sphereVolume(2, 7, 3));
show("singletonBound(2, 7, 3)", f64.singletonBound(2, 7, 3));
show("hammingEncode(3, 11)", f64.hammingEncode(3, 11));
show("hammingDecode(3, 0x55)", f64.hammingDecode(3, 0x55));
show("bchDecode(4, 19, 2, 0x1234)", f64.bchDecode(4, 19, 2, 0x1234));

try {
  f64.sphereVolume(1, 7, 3);
  console.log("no error");
} catch (e) {
  if (!(e instanceof FiniteFieldsCodesError)) throw e;
  console.log(`error: status=${e.status} code=${e.code} input=${e.input} reason=${e.reason}`);
}
