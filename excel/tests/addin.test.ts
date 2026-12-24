import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { cpSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from "node:fs";
import path from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
const root = fileURLToPath(new URL("../../", import.meta.url));
function sandbox(): string {
  mkdirSync(path.join(root, "target"), { recursive: true });
  const dir = mkdtempSync(path.join(root, "target/addin-test-"));
  cpSync(path.join(root, "excel"), path.join(dir, "excel"), { recursive: true });
  return dir;
}
function run(dir: string, ...args: string[]): ReturnType<typeof spawnSync> {
  return spawnSync(process.execPath, ["excel/tools/addin.mjs", ...args], {
    cwd: dir,
    encoding: "utf8",
    timeout: 10000,
  });
}
function edit(dir: string, file: string, from: string, to: string): void {
  const name = path.join(dir, "excel", file);
  writeFileSync(name, readFileSync(name, "utf8").replace(from, to));
}
// Given current JSDoc, when checked, then metadata contains all 49 functions.
await test("metadata is current and complete", (): void => {
  const result = run(root, "functions-json", "--check");
  assert.equal(result.status, 0, String(result.stderr));
  const text = readFileSync(path.join(root, "excel/generated/functions.json"), "utf8");
  assert.equal((text.match(/"id":/g) ?? []).length, 49);
  assert.match(text, /"name": "e",[\s\S]*?"type": "number",\s*"dimensionality": "matrix"/);
  assert.match(text, /"name": "sxx",[\s\S]*?"type": "number",\s*"dimensionality": "scalar"/);
});
// Given changed or incomplete documentation, when checked, then diagnostics identify the function.
await test("metadata drift and missing descriptions identify PRINCIPAL_2D", (): void => {
  for (const [from, to] of [
    ["Variance in L^2; finite and nonnegative.", "Changed parameter."],
    ["@param sxx Variance in L^2; finite and nonnegative.", "@param sxx"],
    ["Return the covariance eigenvalues and major-axis angle.", ""],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    const dir = sandbox();
    edit(dir, "src/functions.ts", from, to);
    const result = run(dir, "functions-json", "--check");
    assert.notEqual(result.status, 0);
    assert.match(String(result.stderr), /PRINCIPAL_2D/);
  }
});
// Given valid or damaged manifests, when checked, then only the valid resources are accepted.
await test("manifest validates namespace, resources, version and XML", (): void => {
  assert.equal(run(root, "check-manifest").status, 0);
  for (const [from, to] of [
    ['DefaultValue="CONJUNCTION"', 'DefaultValue="WRONG"'],
    ["functions.html", "missing.html"],
    ['id="Functions.Page"', 'id="Missing.Page"'],
    ["0.1.2.0", "0.2.0.0"],
    ["</ProviderName>", "</Wrong>"],
    ["ricemath</ProviderName>", "rice]]>math</ProviderName>"],
    ["ProviderName", "1ProviderName"],
    ['<bt:Url id="Functions.Script"', '<bt:Url id="Functions.Page"'],
  ]) {
    assert.ok(from !== undefined && to !== undefined);
    const dir = sandbox();
    edit(dir, "manifest.xml", from, to);
    assert.notEqual(run(dir, "check-manifest").status, 0);
  }
});
// Given generated metadata, when the registration map is inspected, then the id sets are equal.
await test("registration map covers precisely the metadata", (): void => {
  const json = readFileSync(path.join(root, "excel/generated/functions.json"), "utf8");
  const source = readFileSync(path.join(root, "excel/src/register.ts"), "utf8");
  const ids = [...json.matchAll(/"id": "([A-Z_0-9]+)"/g)].map((m) => m[1]).sort();
  const registered = [...source.matchAll(/^  ([A-Z_0-9]+): (?:uncertain_)?functions\./gm)]
    .map((m) => m[1])
    .sort();
  assert.deepEqual(registered, ids);
});
// Given build inputs, when built, then sources, imports and resources retain their layout.
await test("build writes the runtime layout and rejects missing resources", (): void => {
  const dir = sandbox();
  cpSync(path.join(root, "wasm/js"), path.join(dir, "wasm/js"), { recursive: true });
  const wasm = process.env.RICEMATH_CONJUNCTION_WASM;
  if (wasm) {
    mkdirSync(path.join(dir, "target/wasm"), { recursive: true });
    cpSync(wasm, path.join(dir, "target/wasm/ricemath_conjunction_wasm.wasm"));
  }
  const result = run(dir, "build", "dist");
  assert.equal(result.status, 0, String(result.stderr));
  for (const file of [
    "excel/src/register.js",
    "excel/src/functions.js",
    "excel/src/engine.js",
    "wasm/js/conjunction.js",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    assert.ok(readFileSync(path.join(dir, "dist", file)).length);
  }
  const builtWasm = path.join(dir, "dist/excel/src/ricemath_conjunction_wasm.wasm");
  if (wasm) assert.deepEqual(readFileSync(builtWasm), readFileSync(wasm));
  else assert.match(String(result.stdout), /SKIPPED: wasm module is not built/);
  edit(dir, "manifest.xml", "functions.html", "absent.html");
  assert.notEqual(run(dir, "build", "broken").status, 0);
});
// Given Office and wasm, when ready, then all ids and native Excel errors are registered.
await test(
  "Office readiness loads wasm and installs associations and errors",
  { skip: !process.env.RICEMATH_CONJUNCTION_WASM },
  (): void => {
    const result = spawnSync(
      process.execPath,
      [
        "--experimental-strip-types",
        "--input-type=module",
        "-e",
        `
    import assert from 'node:assert/strict';
    import { readFile } from 'node:fs/promises';
    const ids = new Map(); let ready;
    globalThis.Office = { onReady: fn => { ready = fn(); } };
    globalThis.CustomFunctions = { associate: (id, fn) => ids.set(id, fn),
      Error: class extends Error { constructor(code, message) { super(code + ': ' + message); } }, ErrorCode: { invalidNumber: 'NUM', notAvailable: 'NA', invalidValue: 'VALUE' } };
    globalThis.fetch = async () => new Response(await readFile(process.env.RICEMATH_CONJUNCTION_WASM));
    await import('./excel/src/register.ts'); await ready;
    assert.equal(ids.size, 49);
    assert.throws(() => ids.get('PRINCIPAL_2D')(-1, 0, 1), /NUM:.*sxx/);
    assert.deepEqual(ids.get('PRINCIPAL_2D')(2, 0, 1), [[2, 1, 0]]);
  `,
      ],
      { cwd: root, encoding: "utf8", timeout: 10000 },
    );
    assert.equal(result.status, 0, result.stderr);
  },
);
