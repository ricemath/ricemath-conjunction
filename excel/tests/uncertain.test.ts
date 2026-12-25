import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/conjunction.js";
import type { Encounter } from "../../wasm/js/conjunction.js";
import { setEngine } from "../src/engine.ts";
import * as plain from "../src/functions.ts";
import * as uncertain from "../src/uncertain_functions.ts";

const wasm = process.env.RICEMATH_CONJUNCTION_WASM;
assert.ok(wasm, "RICEMATH_CONJUNCTION_WASM must name the wasm module");
setEngine(await load(await readFile(wasm)));
const table = await readFile(
  new URL("../../tests/data/uncertain_reference.tsv", import.meta.url),
  "utf8",
);
type Fn = (...args: unknown[]) => unknown[][];
const functions = uncertain as unknown as Record<string, Fn>;
const OUTPUT: Record<string, number> = { pc: 0, k: 1, lo: 0, hi: 1 };

/** The shape of the inputs: 5 means one encounter range, 1 means one number. */
function shape(count: number, name: string): number[] {
  if (
    name.startsWith("principal_2d") ||
    name.startsWith("normal_") ||
    name.startsWith("apsis_") ||
    name.startsWith("encounter_duration")
  )
    return Array<number>(count).fill(1);
  return [5, ...Array<number>(count - 5).fill(1)];
}
function split(numbers: number[], sizes: number[]): unknown[] {
  let at = 0;
  return sizes.map((n) => {
    const part = numbers.slice(at, at + n);
    at += n;
    return n === 1 ? part[0] : [part];
  });
}
const close = (a: unknown, b: number): boolean =>
  typeof a === "number" && Math.abs(a - b) <= 1e-9 * Math.abs(b);

// Given the reference table, when the _U functions run, then value and std_dev agree with it.
await test("_U functions agree with tests/data/uncertain_reference.tsv", (): void => {
  let checked = 0;
  for (const line of table.split("\n")) {
    if (!line || line.startsWith("#")) continue;
    const [name = "", variant = "", v = "", s = "", , sd = "", value = ""] = line.split("\t");
    if (!name.endsWith("_u") || !variant.startsWith("independent")) continue;
    const values = v.split(" ").map(Number);
    const devs = s.split(" ").map(Number);
    const sizes = shape(values.length, name);
    const rows = functions[name]?.(...split(values, sizes), ...split(devs, sizes));
    assert.ok(rows, name);
    const row = rows[OUTPUT[variant.split("/")[1] ?? ""] ?? 0];
    assert.ok(row, `${name} ${variant}`);
    assert.ok(close(row[0], Number(value)), `${name} ${variant} value ${String(row[0])}`);
    assert.ok(close(row[1], Number(sd)), `${name} ${variant} std_dev ${String(row[1])}`);
    checked++;
  }
  assert.ok(checked >= 18, `checked ${String(checked)} rows`);
});

const e: Encounter = { xm: 3, zm: 4, sxx: 4, sxz: 0.25, szz: 2 };
const exact = { xm: 0, zm: 0, sxx: 0, sxz: 0, szz: 0 };
// Given the plain function, when the _U form runs, then the value has the plain bits.
await test("_U value equals the plain value and exact inputs give std_dev 0", (): void => {
  const rows = uncertain.pc_small_radius_u(e, 0.1, exact, 0);
  assert.ok(Object.is(rows[0]?.[0], plain.pc_small_radius(e, 0.1)));
  assert.deepEqual(rows[0]?.slice(1), [0, ""]);
  const blank = uncertain.pc_small_radius_u(e, 0.1, [[""]] as never, "" as never);
  assert.deepEqual(blank, rows);
  const principal = uncertain.principal_2d_u(4, 0.25, 2, 0, 0, 0);
  assert.equal(principal.length, 3);
  assert.deepEqual(
    principal.map((r) => r[0]),
    plain.principal_2d(4, 0.25, 2)[0],
  );
});

// Given a bad std_dev, when called, then the error names std_dev.
await test("a negative or NaN std_dev is refused and named", (): void => {
  assert.throws(() => uncertain.normal_quantile_u(0.5, -1), /std_dev/);
  assert.throws(() => uncertain.normal_quantile_u(0.5, Number.NaN), /std_dev/);
  assert.throws(() => uncertain.normal_quantile_u(0.5, Number.POSITIVE_INFINITY), /std_dev/);
});

// Given a nominal value near its limit, when called, then the note holds near_limit and a result.
await test("near the limit the full result comes with a near_limit note", (): void => {
  const rows = uncertain.normal_quantile_u(0.01, 0.009);
  assert.match(String(rows[0]?.[2]), /^near_limit: input p/);
  assert.equal(typeof rows[0]?.[0], "number");
  assert.throws(() => uncertain.normal_quantile_u(1.5, 0), /#NUM!/);
});

// Given tests/data/uncertain_geometry.tsv, when the geometry _U functions run, then value and std_dev agree with it.
const geometry = await readFile(
  new URL("../../tests/data/uncertain_geometry.tsv", import.meta.url),
  "utf8",
);
type Rec = Record<string, unknown>;
const KEYS = ["xx", "xy", "xz", "yy", "yz", "zz"];
const state = (n: number[], at: number): Rec => ({
  r: n.slice(at, at + 3),
  v: n.slice(at + 3, at + 6),
});
const cov = (n: number[], at: number): Rec =>
  Object.fromEntries(KEYS.map((k, i) => [k, n[at + i]]));
const layouts: Record<string, (n: number[]) => unknown[]> = {
  closest_approach: (n) => [state(n, 0), state(n, 6)],
  encounter_frame: (n) => [state(n, 0), state(n, 6)],
  rtn_frame: (n) => [state(n, 0)],
  cov_rtn_to_inertial: (n) => [state(n, 0), cov(n, 6)],
  cov_inertial_to_rtn: (n) => [state(n, 0), cov(n, 6)],
  encounter_plane: (n) => [state(n, 0), state(n, 6), cov(n, 12), cov(n, 18)],
  encounter_plane_rtn: (n) => [state(n, 0), state(n, 6), cov(n, 12), cov(n, 18)],
  relative_state_rtn: (n) => [state(n, 0), state(n, 6)],
  miss_vector_rtn: (n) => [state(n, 0), state(n, 6)],
  mahalanobis_2d: (n) => [
    Object.fromEntries(["xm", "zm", "sxx", "sxz", "szz"].map((k, i) => [k, n[i]])),
  ],
  ellipsoid_entry_exit: (n) => [n.slice(0, 3), n.slice(3, 6), n.slice(6, 9)],
  ellipsoid_duration: (n) => [n.slice(0, 3), n.slice(3, 6), n.slice(6, 9)],
};
await test("geometry _U functions agree with tests/data/uncertain_geometry.tsv", (): void => {
  let seen = 0;
  for (const line of geometry.split("\n")) {
    const c = line.split("\t");
    if (line.startsWith("#") || c.length < 8 || c[1] !== "0") continue;
    const name = c[0] ?? "";
    const num = (t: string | undefined): number[] => (t ?? "").trim().split(/\s+/).map(Number);
    const v = num(c[2]);
    const make = layouts[name];
    assert.ok(make, name);
    const rows = functions[`${name}_u`]?.(...make(v), ...make(num(c[3])));
    const value = num(c[4]);
    const sd = num(c[7]);
    assert.equal(rows?.length, value.length, name);
    const top = Math.max(...value.map(Math.abs));
    const topSd = Math.max(...sd.map(Math.abs));
    value.forEach((want, i) => {
      const row = rows?.[i] as number[];
      assert.ok(
        Math.abs((row[0] ?? NaN) - want) <= 1e-9 * top + 1e-300,
        `${name} value ${String(i)}`,
      );
      assert.ok(Math.abs((row[1] ?? NaN) - (sd[i] ?? 0)) <= 1e-6 * topSd + 1e-300, `${name} sd`);
    });
    seen += 1;
  }
  assert.equal(seen, 12);
});
// Given an invalid input, when a geometry _U function runs, then the caller gets an error.
await test("geometry _U functions reject a negative std_dev", (): void => {
  const s = { r: [7000, 0, 0], v: [0, 7.5, 0] };
  const bad = { r: [0, 0, 0], v: [0, 0, -1] };
  assert.throws(() => functions["rtn_frame_u"]?.(s, bad), /std_dev/);
});
