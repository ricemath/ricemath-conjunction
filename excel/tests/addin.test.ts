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
// Given current JSDoc, when checked, then metadata contains all 30 functions.
await test("metadata is current and complete", (): void => {
  const result = run(root, "functions-json", "--check");
  assert.equal(result.status, 0, String(result.stderr));
  const text = readFileSync(path.join(root, "excel/generated/functions.json"), "utf8");
  assert.equal((text.match(/"id":/g) ?? []).length, 30);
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
    ["0.1.0.0", "0.2.0.0"],
    ["</ProviderName>", "</Wrong>"],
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
  const registered = [...source.matchAll(/^  ([A-Z_0-9]+): functions\./gm)].map((m) => m[1]).sort();
  assert.deepEqual(registered, ids);
});
