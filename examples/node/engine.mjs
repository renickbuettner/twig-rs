// Shared setup: a Twig instance that loads templates from ./templates.
// In your own project the import is: import { createTwig } from "twig-wasm";
import { createTwig } from "../../packages/twig-wasm/src/index.js";
import { readFileSync } from "node:fs";
import { resolve, sep } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(fileURLToPath(new URL("./templates", import.meta.url)));

export const loader = {
  // Must be synchronous: include/extends names can be computed while rendering.
  getSource(name) {
    const file = resolve(root, name);
    if (!file.startsWith(root + sep)) return null; // never read outside the template directory
    try {
      return readFileSync(file, "utf8");
    } catch {
      return null; // not found: Twig reports a loader TwigError with `missingTemplate`
    }
  },
};

export function createEngine() {
  return createTwig({ loader, strictVariables: true, autoescape: "html" });
}
