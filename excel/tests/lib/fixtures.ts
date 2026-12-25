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
  const stems =
    "values ellipsoid encounter_rtn pc_dilution pc_shape quantile rtn monte_carlo distance3";
  for (const stem of stems.split(" ")) {
    const folder = stem === "values" ? "fixtures" : "data";
    const text = readFileSync(
      new URL(`../../../tests/${folder}/${stem}.tsv`, import.meta.url),
      "utf8",
    );
    text.split("\n").forEach((line, index): void => {
      if (!line || line.startsWith("#") || line.startsWith("function\t")) return;
      const [name = "", variant = "", input = "", ...cells] = line.split("\t");
      if (name.endsWith("_batch")) return; // no number in the module
      const cellRows = stem === "ellipsoid" || stem === "distance3";
      const inputs = cellRows ? [variant, input, ...cells] : [input];
      inputs.forEach((cell, i): void => {
        let args = (cell.split("|")[0] ?? "")
          .split(/\s+/)
          .map((v) => Number(v.replace(/^(-?)inf$/, "$1Infinity")));
        if (name === "mahalanobis_3d_combined") {
          // The fixture gives r1 r2 c1 c2; the combined form takes r2 - r1 and c1 + c2.
          const at = (k: number): number => args[k] ?? Number.NaN;
          args = [
            ...[0, 1, 2].map((k) => at(3 + k) - at(k)),
            ...[0, 1, 2, 3, 4, 5].map((k) => at(6 + k) + at(12 + k)),
          ];
        }
        cases.set(
          `${stem}.tsv:${String(index + 1)}:${cellRows ? String(i) : variant}`,
          { name, args },
        );
      });
    });
  }
  return cases;
}
