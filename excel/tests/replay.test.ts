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
const bindings = functions as unknown as Record<
  string,
  (...args: unknown[]) => number | number[][]
>;
const member = (name: string): string =>
  name.replace(/_([a-z0-9])/g, (_, c: string) => c.toUpperCase());
function argumentsFor(name: string, flat: number[]): unknown[] {
  const fields: Record<string, string[]> = {
    s: ["r", "v"],
    c: ["xx", "xy", "xz", "yy", "yz", "zz"],
    e: ["xm", "zm", "sxx", "sxz", "szz"],
  };
  const layout =
    name.startsWith("pc_") || name === "mahalanobis_2d"
      ? ["e"]
      : name.startsWith("ellipsoid_")
        ? ["v", "v", "v"]
        : name.startsWith("cov_")
          ? ["s", "c"]
          : name.startsWith("encounter_plane")
            ? ["s", "s", "c", "c"]
            : [
                  "closest_approach",
                  "encounter_frame",
                  "relative_state_rtn",
                  "miss_vector_rtn",
                ].includes(name)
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
      assert.deepStrictEqual(
        typeof value === "number" ? [value] : value.flat(),
        numbers(output),
        key,
      );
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
