import { fileURLToPath } from "node:url";
import { dirname, join } from "node:path";
import { readdirSync, readFileSync, existsSync } from "node:fs";
import { createTwig } from "../src/index.js";

export const here = dirname(fileURLToPath(import.meta.url));
export const repoRoot = join(here, "..", "..", "..");

/** A fresh engine with the given templates (and options). */
export async function twigWith(templates = {}, options = {}) {
  const twig = await createTwig(options);
  twig.addTemplates(templates);
  return twig;
}

/** Renders `source` as the template `t`. */
export async function renderOne(source, context = {}, options = {}) {
  const twig = await twigWith({ t: source }, options);
  return twig.render("t", context);
}

/** All `*.twig` files below `dir` as `{ "relative/name.twig": source }`. */
export function readTemplates(dir) {
  const out = {};
  const walk = (d) => {
    for (const entry of readdirSync(d, { withFileTypes: true }).sort((a, b) => (a.name < b.name ? -1 : 1))) {
      const p = join(d, entry.name);
      if (entry.isDirectory()) walk(p);
      else if (entry.name.endsWith(".twig")) out[p.slice(dir.length + 1).split("\\").join("/")] = readFileSync(p, "utf8");
    }
  };
  walk(dir);
  return out;
}

export const hasFixtures = existsSync(join(repoRoot, "vendor/twig/tests/Fixtures"));
