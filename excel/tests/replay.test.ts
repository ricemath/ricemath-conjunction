import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { load } from "../../wasm/js/conjunction.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { fixtures, numbers, results } from "./lib/fixtures.ts";
const rows = results();
const wasm = process.env.RICEMATH_CONJUNCTION_WASM;
assert.ok(wasm, "RICEMATH_CONJUNCTION_WASM must name the wasm module");
const module = await load(readFileSync(wasm));
setEngine(module);
type Bound = (...args: unknown[]) => number | number[][];
const bindings = functions as unknown as Record<string, Bound>;
const member = (name: string): string =>
  name.replace(/_([a-z0-9])/g, (_, c: string) => c.toUpperCase());
function argumentsFor(name: string, flat: number[]): unknown[] {
  const fields: Record<string, string[]> = {
    s: ["r", "v"],
    c: ["xx", "xy", "xz", "yy", "yz", "zz"],
    e: ["xm", "zm", "sxx", "sxz", "szz"],
  };
  if (name === "pc_monte_carlo") {
    // Given the flat fixture list: state (6), covariance (36), r, alpha, then the draws.
    const [state, covariance, tail] = [flat.slice(0, 6), flat.slice(6, 42), flat.slice(42)];
    const [r = 0, alpha = 0, ...draws] = tail;
    const matrix = (v: number[], width: number): number[][] =>
      Array.from({ length: Math.ceil(v.length / width) }, (_, i) =>
        v.slice(i * width, i * width + width),
      );
    return [
      { r: state.slice(0, 3), v: state.slice(3, 6) },
      matrix(covariance, 6),
      r,
      alpha,
      matrix(draws, 6),
    ];
  }
  if (name === "mahalanobis_3d_tail") return [flat[0]];
  const layout =
    name === "mahalanobis_3d"
      ? ["v", "v", "c", "c"]
      : name === "mahalanobis_3d_combined"
        ? ["v", "c"]
        : name.startsWith("pc_") || name === "mahalanobis_2d"
          ? ["e"]
          : name.startsWith("ellipsoid_")
            ? ["v", "v", "v"]
            : name.startsWith("cov_")
              ? ["s", "c"]
              : name.startsWith("encounter_plane")
                ? ["s", "s", "c", "c"]
                : ["closest_approach", "encounter_frame"].includes(name) || name.endsWith("_rtn")
                  ? ["s", "s"]
                  : name === "rtn_frame"
                    ? ["s"]
                    : [];
  const take = (n: number): number[] => flat.splice(0, n);
  const args = layout.map((kind): unknown =>
    kind === "v"
      ? take(3)
      : Object.fromEntries(
          (fields[kind] ?? []).map((key) => [key, kind === "s" ? take(3) : take(1)[0]]),
        ),
  );
  return [...args, ...flat];
}
// Given a wrapper member, when coverage is checked, then its custom function must exist by name.
await test("every f64 member has one custom function", (): void => {
  for (const key of Object.keys(module.f64).filter((key) => key !== "call")) {
    const name = module.functionNames.find((name) => member(name) === key);
    assert.ok(name && bindings[name], `missing custom function for ${key}`);
  }
  assert.equal(Object.keys(bindings).length, module.functionNames.length);
});
// Given native results, when every bound R line is replayed, then bits or mapped Excel errors match.
await test("every f64 fixture result retains native bits or mapped error", (): void => {
  const cases = fixtures();
  const seen = new Set<string>();
  let replayed = 0;
  let unbound = 0;
  for (const row of rows) {
    const [, , id = "", key = "", input = "", output = "", status = "", field = ""] = row;
    assert.equal(row.length, 8);
    const fixture = cases.get(key);
    assert.ok(fixture, key);
    assert.equal(module.functionNames[Number(id)], fixture.name, key);
    const args = numbers(input);
    assert.deepStrictEqual(args, fixture.args, key);
    assert.ok(!seen.has(key), `duplicate ${key}`);
    seen.add(key);
    const bound = bindings[fixture.name];
    if (!bound) {
      unbound++;
      continue;
    }
    const invoke = (): number | number[][] => bound(...argumentsFor(fixture.name, [...args]));
    if (Number(status) === 0) {
      const value = invoke();
      const actual = typeof value === "number" ? [value] : value.flat();
      assert.deepStrictEqual(actual, numbers(output), key);
    } else {
      const code = [1, 2].includes(Number(status) % 256) ? "#NUM!" : "#VALUE!";
      assert.throws(
        invoke,
        (error: unknown): boolean =>
          error instanceof Error &&
          error.message.startsWith(code) &&
          (field === "-" || error.message.includes(`${field}:`)),
        key,
      );
    }
    replayed++;
  }
  assert.equal(seen.size, cases.size, "every fixture case has a native R line");
  assert.ok(replayed > 0);
  console.log(`Excel replay: ${String(replayed)} f64 R lines; ${String(unbound)} unbound`);
});
// Given an absent-value field, when decoded, then no hexadecimal conversion is attempted.
await test("none fields never parse as hexadecimal", (): void => {
  assert.deepStrictEqual(numbers("-"), []);
  assert.deepStrictEqual(numbers(""), []);
});
