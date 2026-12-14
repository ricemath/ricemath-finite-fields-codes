//! Evaluate Excel formulas, one per line on standard input, through the add-in wrappers.
import { readFileSync } from "node:fs";
import { readFile } from "node:fs/promises";
import { load } from "../../wasm/js/finite-fields-codes.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";

type Arg = number | string | number[][];
type Wrapper = (...args: Arg[]) => unknown;

const path = process.argv[2];
if (!path) throw new Error("usage: node excel/examples/formulas.ts <module.wasm> < formulas");
setEngine(await load(await readFile(path)));
const table = functions as unknown as Record<string, Wrapper>;

function display(value: unknown): string {
  if (typeof value === "number") return String(Number(value.toPrecision(12)));
  if (typeof value === "boolean") return value ? "TRUE" : "FALSE";
  if (Array.isArray(value)) return value.map((v: unknown): string => display(v)).join("; ");
  return String(value);
}
function splitTop(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let start = 0;
  for (let i = 0; i < text.length; i++) {
    const c = text.charAt(i);
    if (c === "{") depth++;
    else if (c === "}") depth--;
    else if (c === "," && depth === 0) {
      parts.push(text.slice(start, i));
      start = i + 1;
    }
  }
  parts.push(text.slice(start));
  return parts.map((p: string): string => p.trim());
}
function cell(token: string): number | string {
  if (token.startsWith('"')) return token.slice(1, -1);
  return Number(token);
}
function argument(token: string): Arg {
  if (!token.startsWith("{")) return cell(token);
  const rows = token.slice(1, -1).split(";");
  return rows.map((row: string): number[] =>
    row.split(",").map((t: string): number => Number(t.trim())),
  );
}
function evaluate(formula: string): string {
  const m = /^=FFCODES\.([A-Z0-9_]+)\((.*)\)$/.exec(formula);
  if (!m?.[1] || m[2] === undefined) return "bad formula";
  const wrapper = table[m[1].toLowerCase()];
  if (!wrapper) return "unknown function";
  try {
    return display(wrapper(...splitTop(m[2]).map((t: string): Arg => argument(t))));
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    return error.message;
  }
}
const input = readFileSync(0, "utf8");
for (const line of input.split("\n")) {
  if (line.startsWith("=FFCODES.")) console.log(`${line} | ${evaluate(line)}`);
}
