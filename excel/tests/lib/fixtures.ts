import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
export function numbers(bits: string): number[] {
  if (!bits.trim() || bits === "-") return [];
  return bits.split(" ").map((hex): number => {
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, BigInt(`0x${hex}`));
    return view.getFloat64(0);
  });
}
export function results(): string[][] {
  const file = process.env.RICEMATH_CONJUNCTION_RESULTS;
  assert.ok(file, "RICEMATH_CONJUNCTION_RESULTS must name native fixture results");
  const rows = readFileSync(file, "utf8")
    .split("\n")
    .map((line) => line.split("\t"));
  return rows.filter(([tag, precision]) => tag === "R" && precision === "f64");
}
export function fixtures(): Map<string, { name: string; args: number[] }> {
  const cases = new Map<string, { name: string; args: number[] }>();
  const stems = "values ellipsoid encounter_rtn pc_dilution pc_shape quantile rtn monte_carlo";
  for (const stem of stems.split(" ")) {
    const folder = stem === "values" ? "fixtures" : "data";
    const text = readFileSync(
      new URL(`../../../tests/${folder}/${stem}.tsv`, import.meta.url),
      "utf8",
    );
    text.split("\n").forEach((line, index): void => {
      if (!line || line.startsWith("#") || line.startsWith("function\t")) return;
      const [name = "", variant = "", input = "", ...cells] = line.split("\t");
      const inputs = stem === "ellipsoid" ? [variant, input, ...cells] : [input];
      inputs.forEach((cell, i): void => {
        const args = (cell.split("|")[0] ?? "")
          .split(/\s+/)
          .map((v) => Number(v.replace(/^(-?)inf$/, "$1Infinity")));
        cases.set(
          `${stem}.tsv:${String(index + 1)}:${stem === "ellipsoid" ? String(i) : variant}`,
          { name, args },
        );
      });
    });
  }
  return cases;
}
