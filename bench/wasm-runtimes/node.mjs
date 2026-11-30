// Node / Bun entry: `node bench/wasm-runtimes/node.mjs` or `bun bench/wasm-runtimes/node.mjs`.
import { readFileSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { createTwig } from "../../packages/twig-wasm/src/index.js";
import { readTemplates } from "../../packages/twig-wasm/test/helpers.js";
import { runCore } from "./core.js";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const ex = join(root, "examples/complex-layout");
const data = Object.fromEntries(["small", "medium", "large"].map((s) => [s, JSON.parse(readFileSync(join(ex, "data", `${s}.json`), "utf8"))]));
const secs = Number(process.argv[2] ?? 3);
const res = await runCore({
  createTwig, templates: readTemplates(join(ex, "templates")), data, secs,
});
const rt = typeof Bun !== "undefined" ? `bun ${Bun.version}` : `node ${process.versions.node}`;
console.log(JSON.stringify({ runtime: rt.split(" ")[0], version: rt.split(" ")[1], engine: typeof Bun !== "undefined" ? "JavaScriptCore" : "V8", ...res }));
