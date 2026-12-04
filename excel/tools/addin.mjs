import { spawnSync } from "node:child_process";
import {
  copyFileSync,
  existsSync,
  mkdirSync,
  readFileSync,
  readdirSync,
  writeFileSync,
} from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = fileURLToPath(new URL("../../", import.meta.url));
const read = (file) => readFileSync(path.join(root, file), "utf8");
const fail = (message) => {
  throw new Error(message);
};
function metadata() {
  const functions = [];
  for (const file of readdirSync(path.join(root, "excel/src")).sort()) {
    if (!file.endsWith(".ts")) continue;
    const source = read(`excel/src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*(number(?:\[\]\[\])?)/g,
    )) {
      const [, doc, name, args, result] = match;
      const lines = doc.split("\n").map((s) => s.trim().replace(/^\*\s?/, ""));
      const id = lines.find((s) => s.startsWith("@customfunction "))?.split(/\s+/)[1];
      if (!id) continue;
      const description = lines
        .slice(
          0,
          lines.findIndex((s) => s.startsWith("@")),
        )
        .join(" ")
        .trim();
      if (!description) fail(`${id}: missing description`);
      const parameters = args
        .split(",")
        .filter(Boolean)
        .map((arg) => {
          const [param, type] = arg.trim().split(/:\s*/);
          const text = lines
            .find((s) => s.startsWith(`@param ${param} `))
            ?.slice(param.length + 8)
            .trim();
          if (!text) fail(`${id}: @param ${param} needs text`);
          if (!["number", "Encounter", "State", "Cov3", "Vec3"].includes(type))
            fail(`${id}: unknown type ${type}`);
          return {
            name: param,
            description: text,
            type: "number",
            dimensionality: type === "number" ? "scalar" : "matrix",
          };
        });
      functions.push({
        id,
        name: id,
        description,
        parameters,
        result: { type: "number", dimensionality: result === "number" ? "scalar" : "matrix" },
      });
    }
  }
  if (!functions.length || new Set(functions.map((f) => f.id)).size !== functions.length)
    fail("missing or duplicate function ids");
  return functions;
}
function functionsJson(check) {
  const functions = metadata();
  const text = JSON.stringify({ functions }, null, 2) + "\n";
  if (check) {
    const actual = read("excel/generated/functions.json").split("\n");
    let id = functions[0].id;
    for (const [i, line] of text.split("\n").entries()) {
      id = /"id": "([^"]+)"/.exec(line)?.[1] ?? id;
      if (line !== actual[i]) fail(`${id}: functions.json differs at line ${i + 1}`);
    }
    if (actual.length !== text.split("\n").length) fail(`${id}: functions.json has extra lines`);
  } else {
    mkdirSync(path.join(root, "excel/generated"), { recursive: true });
    writeFileSync(path.join(root, "excel/generated/functions.json"), text);
  }
}
// Accept the manifest's XML subset, rejecting unmatched tags, attributes and entities.
function xmlCheck(xml) {
  const stack = [];
  let roots = 0;
  const clean = xml.replace(/<!--[\s\S]*?-->/g, "").replace(/^<\?xml[^?]*\?>\s*/, "");
  for (const token of clean.match(/<[^>]*>|[^<]+/g) ?? []) {
    if (!token.startsWith("<")) {
      if ((!stack.length && token.trim()) || /&(?!amp;|lt;|gt;|quot;|apos;)/.test(token))
        fail("invalid XML text");
      continue;
    }
    const tag = /^<(\/?)([\w:.-]+)((?:\s+[\w:.-]+="[^"<>]*")*\s*)(\/?)>$/.exec(token);
    if (!tag) fail("invalid XML tag");
    const [, close, name, attrs, self] = tag;
    const names = [...attrs.matchAll(/([\w:.-]+)=/g)].map((m) => m[1]);
    if (new Set(names).size !== names.length || /&(?!amp;|lt;|gt;|quot;|apos;)/.test(attrs))
      fail("invalid XML attributes");
    if (close) {
      if (attrs.trim() || self || stack.pop() !== name) fail(`unmatched XML tag ${name}`);
    } else {
      if (!stack.length) roots++;
      if (!self) stack.push(name);
    }
  }
  if (stack.length || roots !== 1) fail("unclosed XML or multiple roots");
}
const assets = [
  "excel/src/functions.html",
  "excel/src/register.js",
  "excel/generated/functions.json",
];
function checkManifest() {
  const xml = read("excel/manifest.xml");
  xmlCheck(xml);
  if (!/<Id>[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}<\/Id>/i.test(xml))
    fail("manifest Id must be a GUID");
  if (!xml.includes(`<Version>${JSON.parse(read("excel/package.json")).version}.0</Version>`))
    fail("manifest Version differs from package.json");
  if (
    !/<Namespace resid="Functions.Namespace"\s*\/>/.test(xml) ||
    !/<bt:String id="Functions.Namespace" DefaultValue="CONJUNCTION"\s*\/>/.test(xml)
  )
    fail("manifest namespace must be CONJUNCTION");
  const urls = [
    ...xml.matchAll(/(?:DefaultValue|SourceLocation)="(https:[^"]+)"/g),
    ...xml.matchAll(/<SourceLocation[^>]*DefaultValue="(https:[^"]+)"/g),
  ];
  for (const [, url] of urls) {
    const parsed = new URL(url);
    const file = parsed.pathname.slice(1);
    if (parsed.origin !== "https://localhost:3000" || !assets.includes(file))
      fail(`manifest resource is not built: ${url}`);
    const source = file.endsWith("register.js") ? file.replace(/\.js$/, ".ts") : file;
    if (!existsSync(path.join(root, source))) fail(`missing manifest resource: ${source}`);
  }
  const ids = [...xml.matchAll(/id="([^"]+)"/g)].map((m) => m[1]);
  for (const [, id] of xml.matchAll(/resid="([^"]+)"/g))
    if (!ids.includes(id)) fail(`missing manifest resource id: ${id}`);
}
function build(out) {
  if (!out) fail("build needs an output directory");
  checkManifest();
  functionsJson(true);
  const dest = path.resolve(root, out);
  const compiled = spawnSync(
    "tsc",
    ["-p", path.join(root, "excel/tsconfig.json"), "--rootDir", root, "--outDir", dest],
    { stdio: "inherit" },
  );
  if (compiled.error) throw compiled.error;
  if (compiled.status !== 0) fail("tsc failed");
  for (const file of [
    "wasm/js/conjunction.js",
    "wasm/js/package.json",
    "excel/package.json",
    "excel/src/functions.html",
    "excel/generated/functions.json",
    "excel/manifest.xml",
  ]) {
    mkdirSync(path.dirname(path.join(dest, file)), { recursive: true });
    copyFileSync(path.join(root, file), path.join(dest, file));
  }
  const wasm = "target/wasm/ricemath_conjunction_wasm.wasm";
  if (existsSync(path.join(root, wasm)))
    copyFileSync(
      path.join(root, wasm),
      path.join(dest, "excel/src/ricemath_conjunction_wasm.wasm"),
    );
  else console.log("SKIPPED: wasm module is not built");
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json" && (!arg || arg === "--check")) functionsJson(arg === "--check");
  else if (command === "check-manifest" && !arg) checkManifest();
  else if (command === "build") build(arg);
  else fail("usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
