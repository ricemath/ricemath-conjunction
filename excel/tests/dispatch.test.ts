import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { ConjunctionError, load, STATUS } from "../../wasm/js/conjunction.js";
import type { Encounter } from "../../wasm/js/conjunction.js";
import { call, engine, setEngine, setErrorFactory } from "../src/engine.ts";
import type { ExcelErrorCode } from "../src/engine.ts";
import {
  principal_2d,
  mahalanobis_2d,
  pc_small_radius,
  pc_max_small_radius,
} from "../src/functions.ts";

// Given no engine, when accessed, then initialization is required.
await test("engine requires setEngine", (): void => {
  assert.throws((): void => {
    engine();
  }, /engine.*not.*set/i);
});

const wasm = process.env.RICEMATH_CONJUNCTION_WASM;
assert.ok(wasm, "RICEMATH_CONJUNCTION_WASM must name the wasm module");
const module = await load(await readFile(wasm));
setEngine(module);
const e: Encounter = { xm: 3, zm: 4, sxx: 4, sxz: 0.25, szz: 2 };

// Given the wasm engine, when dispatched, then every result retains the wrapper bits.
await test("four functions match f64 results bit for bit", (): void => {
  for (const covariance of [
    [4, 0.25, 2],
    [0, 0, 0],
    [1, 0, 2],
  ]) {
    const [sxx = 0, sxy = 0, syy = 0] = covariance;
    const p = module.f64.principal2d(sxx, sxy, syy);
    assert.deepStrictEqual(principal_2d(sxx, sxy, syy), [[p.var_major, p.var_minor, p.angle]]);
  }
  for (const encounter of [e, { ...e, xm: -3 }, { ...e, xm: 0, zm: 0 }]) {
    assert.ok(Object.is(mahalanobis_2d(encounter), module.f64.mahalanobis2d(encounter)));
    assert.ok(Object.is(pc_small_radius(encounter, 0.1), module.f64.pcSmallRadius(encounter, 0.1)));
  }
  const maximum = module.f64.pcMaxSmallRadius(e, 0.1);
  assert.deepStrictEqual(pc_max_small_radius(e, 0.1), [[maximum.pc, maximum.k]]);
});

// Given invalid input or absent values, when called, then Excel receives a numeric error.
await test("invalid input and no value map to NUM with details", (): void => {
  assert.throws((): void => {
    principal_2d(-1, 0, 1);
  }, /#NUM!.*sxx/);
  assert.throws((): void => {
    pc_small_radius(e, 0);
  }, /#NUM!.*r/);
  assert.throws((): void => {
    pc_max_small_radius({ ...e, xm: 0, zm: 0 }, 1);
  }, /#NUM!.*zero miss/);
});

// Given other failures, when called, then wrapper errors map and unrelated errors pass through.
await test("error factory maps wrapper kinds and preserves other exceptions", (): void => {
  const factory = (code: ExcelErrorCode, message: string): Error =>
    new Error(`custom ${code}: ${message}`);
  setErrorFactory(factory);
  for (const status of [STATUS.NO_CONVERGENCE, STATUS.BAD_CALL, STATUS.PANIC]) {
    assert.throws((): void => {
      call((): never => {
        throw new ConjunctionError(status, "failure", "e", "reason");
      });
    }, /custom #VALUE!.*e.*reason/);
  }
  const failure = new Error("unrelated");
  assert.throws(
    (): void => {
      call((): never => {
        throw failure;
      });
    },
    (error: unknown): boolean => error === failure,
  );
  assert.throws((): void => {
    pc_small_radius(e, -1);
  }, /custom #NUM!.*r/);
});

const gate = await readFile(new URL("../../tools/gate.sh", import.meta.url), "utf8");
const excelSteps = gate.slice(gate.indexOf('step "Excel: functions.json matches the JSDoc"'));

// Given a missing required Excel tool, when Excel gate steps run, then the gate fails and package files stay unchanged.
await test("Excel gate fails when a required tool is missing without changing package files", async (): Promise<void> => {
  const files = [
    "package.json",
    "tsconfig.json",
    "eslint.config.mjs",
    "src/engine.ts",
    "src/functions.ts",
    "tests/dispatch.test.ts",
  ];
  const contents = (): Promise<Buffer[]> =>
    Promise.all(
      files.map((file: string): Promise<Buffer> =>
        readFile(new URL(`../${file}`, import.meta.url)),
      ),
    );
  const before = await contents();
  const result = spawnSync(
    "bash",
    [
      "-c",
      `set -euo pipefail
J=""
step() { :; }
node() { :; }
tsc() { :; }
fail() { printf 'gate: ERROR: %s\\n' "$*" >&2; exit 1; }
require_tool() { fail "required tool $1 is not installed"; }
JS_TOOLS="\${RICEMATH_JS_TOOLS:-\$HOME/.local/share/ricemath-js-tools}"
${excelSteps}`,
    ],
    { encoding: "utf8" },
  );
  assert.equal(result.status, 1, result.stdout + result.stderr);
  assert.match(result.stderr, /gate: ERROR: required tool eslint is not installed/);
  assert.doesNotMatch(
    result.stdout + result.stderr,
    /SKIPPED: (?:tsc|eslint|prettier|node) is not installed|GATE GREEN/,
  );
  assert.deepStrictEqual(await contents(), before);
});

// Given a malformed lint exception, when the gate scanner runs, then it reports file and line.
await test("Excel gate rejects lint exceptions without a rule or reason", (): void => {
  const scanner = excelSteps
    .split("\n")
    .find((line: string): boolean => line.startsWith("perl -ne "));
  assert.ok(scanner);
  const script = scanner.slice("perl -ne '".length, scanner.lastIndexOf("'"));
  const marker = "// eslint-" + "disable-next-line";
  for (const comment of [
    marker,
    `${marker} some-rule`,
    `${marker} -- reason`,
    `${marker} some-rule -- `,
  ]) {
    const result = spawnSync("perl", ["-ne", script, "-"], {
      input: `${comment}\n`,
      encoding: "utf8",
    });
    assert.equal(result.status, 1);
    assert.match(result.stdout, /-:1: invalid eslint exception/);
  }
  const valid = spawnSync("perl", ["-ne", script, "-"], {
    input: `${marker} some-rule -- justification\n`,
    encoding: "utf8",
  });
  assert.equal(valid.status, 0, valid.stdout + valid.stderr);
});
