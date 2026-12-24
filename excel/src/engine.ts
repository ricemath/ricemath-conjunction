import { ConjunctionError, STATUS } from "../../wasm/js/conjunction.js";
import type { Module } from "../../wasm/js/conjunction.js";

export type ExcelErrorCode = "#NUM!" | "#N/A" | "#VALUE!";
type ErrorFactory = (code: ExcelErrorCode, message: string) => Error;
let current: Module | undefined;
let errorFactory: ErrorFactory = (code, message): Error => new Error(`${code}: ${message}`);

export function setEngine(value: Module): void {
  current = value;
}

export function engine(): Module {
  if (!current) throw new Error("Conjunction engine is not set");
  return current;
}

export function setErrorFactory(factory: ErrorFactory): void {
  errorFactory = factory;
}

/** An Excel error value or error object for one cell, made by the registered error factory. */
export function cellError(code: ExcelErrorCode, message: string): Error {
  return errorFactory(code, message);
}

export function call<T>(fn: () => T): T {
  try {
    return fn();
  } catch (error: unknown) {
    if (!(error instanceof ConjunctionError)) throw error;
    const kind = error.status % 256;
    const code = kind === STATUS.INVALID_INPUT || kind === STATUS.NO_VALUE ? "#NUM!" : "#VALUE!";
    throw errorFactory(code, `${error.input ? `${error.input}: ` : ""}${error.reason}`);
  }
}
