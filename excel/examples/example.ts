//! Excel formulas evaluated through the same wrappers as the add-in.
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/finite-fields-codes.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

const path = process.argv[2];
if (!path) throw new Error("usage: node excel/examples/example.ts <module.wasm>");
setEngine(await load(await readFile(path)));

function display(value: unknown): string {
  if (typeof value === "number") return String(Number(value.toPrecision(12)));
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  if (Array.isArray(value)) return value.map((v: unknown): string => display(v)).join("; ");
  return String(value);
}
function row(formula: string, evaluate: () => unknown): void {
  try {
    console.log(`${formula} | ${display(evaluate())}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}
console.log("Formula | Cell value (12 significant digits)");
row("=FFCODES.IS_PRIME(97)", (): boolean => functions.is_prime(97));
row("=FFCODES.SPHERE_VOLUME(2,7,3)", (): number | string => functions.sphere_volume(2, 7, 3));
row("=FFCODES.MUL(5,{1;2},{3;4},{0;0;0})", (): number[][] =>
  functions.mul(5, [[1], [2]], [[3], [4]], [[0], [0], [0]]),
);
row("=FFCODES.HAMMING_ENCODE(3,11)", (): number | string => functions.hamming_encode(3, 11));
row("=FFCODES.RM_DIMENSION(1,3)", (): number => functions.rm_dimension(1, 3));
row("=FFCODES.SPHERE_VOLUME(1,7,3)", (): number | string => functions.sphere_volume(1, 7, 3));
row("=FFCODES.ADD(5,{1;2},{3;4},{0})", (): number[][] =>
  functions.add(5, [[1], [2]], [[3], [4]], [[0]]),
);
