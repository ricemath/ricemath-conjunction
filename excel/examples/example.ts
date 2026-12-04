import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/conjunction.js";
import { call, setEngine } from "../src/engine.ts";
import {
  apsis_gap,
  encounter_duration,
  normal_interval,
  normal_quantile,
  principal_2d,
} from "../src/functions.ts";

const wasm = process.argv[2];
if (!wasm) throw new Error("usage: example.ts <ricemath_conjunction_wasm.wasm>");
const module = await load(readFileSync(wasm));
setEngine(module);

function cell(formula: string, evaluate: () => number | number[][]): void {
  try {
    const value = evaluate();
    const format = (x: number): string => x.toPrecision(12);
    const text =
      typeof value === "number"
        ? format(value)
        : value.map((row: number[]): string => row.map(format).join(", ")).join("; ");
    console.log(`${formula} | ${text}`);
  } catch (error: unknown) {
    if (!(error instanceof Error)) throw error;
    console.log(`${formula} | ${error.message}`);
  }
}

console.log("Formula | Value (12 significant digits) or error with hover message");
cell("=CONJUNCTION.PRINCIPAL_2D(4,0,1)", (): number[][] => principal_2d(4, 0, 1));
cell("=CONJUNCTION.NORMAL_INTERVAL(-1,1)", (): number => normal_interval(-1, 1));
cell("=CONJUNCTION.NORMAL_QUANTILE(0.975)", (): number => normal_quantile(0.975));
cell("=CONJUNCTION.APSIS_GAP(10,0.1,15,0.1)", (): number => apsis_gap(10, 0.1, 15, 0.1));
cell("=CONJUNCTION.ENCOUNTER_DURATION(3,2,5)", (): number => encounter_duration(3, 2, 5));
cell("=CONJUNCTION.PRINCIPAL_2D(-1,0,1)", (): number[][] => principal_2d(-1, 0, 1));
// Exercise a wrapper dispatch failure through the same Excel error mapping.
cell("Wrapper dispatch failure (unknown function)", (): number[][] =>
  call((): number[][] => [module.f64.call("unknown", [])]),
);
