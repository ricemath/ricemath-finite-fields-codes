import { FiniteFieldsCodesError, STATUS } from "../../wasm/js/finite-fields-codes.js";
import type { Module } from "../../wasm/js/finite-fields-codes.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Module | undefined;
let errorFactory: ErrorFactory = (code: ExcelErrorCode, message: string): Error =>
  new Error(`${code} ${message}`);

export function setEngine(value: Module): void {
  current = value;
}
export function engine(): Module {
  if (!current) throw new Error("Excel engine has not been set");
  return current;
}
export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}
export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof FiniteFieldsCodesError)) throw error;
    const kind = error.status & 255;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input}: ${error.reason || error.code}`);
  }
}
export function integer(value: number, name: string): number {
  if (!Number.isInteger(value) || value < 0 || value > 4294967295) {
    throw new FiniteFieldsCodesError(STATUS.INVALID_INPUT, "invalid_input", name, "expected u32");
  }
  return value;
}
export function range(value: number[][], name: string): number[] {
  return value.flat().map((v: number): number => integer(v, name));
}
export function column(values: readonly number[], out: number[][]): number[][] {
  if (range(out, "out").length < values.length) {
    throw new FiniteFieldsCodesError(
      STATUS.BUFFER_TOO_SMALL,
      "buffer_too_small",
      "out",
      "needs room for the trimmed result",
    );
  }
  return values.map((value: number): number[] => [value]);
}
