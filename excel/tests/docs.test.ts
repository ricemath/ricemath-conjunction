import assert from "node:assert/strict";
import { spawnSync } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const documentUrl = new URL("../../docs/excel.md", import.meta.url);
const marker = "<!-- expected output of excel/examples/example.ts -->";

function block(document: string, language: string): string {
  const afterMarker = document.split(marker);
  assert.equal(afterMarker.length, 2, "document needs exactly one example output marker");
  const match = afterMarker[1]?.match(new RegExp("```" + language + "\\n([\\s\\S]*?)```"));
  assert.ok(match, `missing ${language} block after example marker`);
  return match[1] ?? "";
}

function compareLines(actual: string, expected: string): void {
  const actualLines = actual.split("\n");
  const expectedLines = expected.split("\n");
  for (let i = 0; i < Math.max(actualLines.length, expectedLines.length); i++) {
    assert.equal(actualLines[i], expectedLines[i], `example output line ${String(i + 1)}`);
  }
}

// Given the built module, when the example runs, then its output equals the documented table.
await test("example output matches the document line by line", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const wasm = process.env.RICEMATH_CONJUNCTION_WASM;
  assert.ok(wasm, "RICEMATH_CONJUNCTION_WASM must name the wasm module");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { cwd: root, encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareLines(result.stdout, block(document, "text"));
});

// Given one changed output line, when compared, then the failure identifies that line.
await test("a changed output line reports its line number", (): void => {
  const output = block(readFileSync(documentUrl, "utf8"), "text");
  const lines = output.split("\n");
  lines[2] = `${lines[2] ?? ""} changed`;
  assert.throws((): void => {
    compareLines(output, lines.join("\n"));
  }, /example output line 3/);
});

// Given the example source, when read, then the document contains it without changes.
await test("documented TypeScript equals the example source", (): void => {
  const source = readFileSync(new URL("../examples/example.ts", import.meta.url), "utf8");
  assert.equal(block(readFileSync(documentUrl, "utf8"), "ts"), source);
});

// Given generated metadata, when the document is checked, then every id and required section exists.
await test("document covers every id, required sections and owner steps", (): void => {
  const document = readFileSync(documentUrl, "utf8");
  const metadata = readFileSync(new URL("../generated/functions.json", import.meta.url), "utf8");
  const ids = [...metadata.matchAll(/"id": "([A-Z_0-9]+)"/g)];
  assert.equal(ids.length, 31);
  for (const match of ids) {
    assert.ok(
      match[1] && document.includes(`CONJUNCTION.${match[1]}`),
      `missing ${match[1] ?? "id"}`,
    );
  }
  for (const title of ["Install", "Quick start", "Functions", "Errors", "Technical notes"]) {
    assert.ok(document.includes(`## ${title}\n`), `missing section ${title}`);
  }
  for (const title of ["How it works", "Build and sideload", "Lint and tests"]) {
    assert.ok(document.includes(`### ${title}\n`), `missing section ${title}`);
  }
  assert.match(document, /owner steps[\s\S]*not run by the gate/i);
  assert.ok(!document.includes("TO" + "DO"));
});
