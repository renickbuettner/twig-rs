/** Finding and instantiating the `.wasm` file in Node, Bun, Deno and browsers. */

export const isNode = () =>
  typeof process !== "undefined" && !!process.versions?.node && typeof window === "undefined";

/** Reads a file URL with `fs` (hidden from bundlers: browsers never take this path). */
export async function readFileUrl(url) {
  const fsSpecifier = "node:fs/promises";
  const urlSpecifier = "node:url";
  const { readFile } = await import(/* @vite-ignore */ /* webpackIgnore: true */ fsSpecifier);
  const { fileURLToPath } = await import(/* @vite-ignore */ /* webpackIgnore: true */ urlSpecifier);
  return readFile(fileURLToPath(url));
}

const initialised = new WeakSet();

/**
 * Instantiates `glue` once. Order of precedence: `wasmModule`, `wasmBytes`, `wasmUrl`, then the
 * artifact next to this package (`fs` in Node, `fetch(import.meta.url)` elsewhere).
 */
export async function ensureInstance(glue, defaultUrl, { wasmModule, wasmBytes, wasmUrl } = {}) {
  if (initialised.has(glue)) return;
  if (wasmModule) {
    await glue.default({ module_or_path: wasmModule });
  } else if (wasmBytes) {
    await glue.default({ module_or_path: wasmBytes });
  } else if (wasmUrl) {
    const url = new URL(wasmUrl, typeof location !== "undefined" ? location.href : undefined);
    await glue.default({ module_or_path: url.protocol === "file:" && isNode() ? await readFileUrl(url) : url });
  } else if (isNode() && defaultUrl.protocol === "file:") {
    await glue.default({ module_or_path: await readFileUrl(defaultUrl) });
  } else {
    await glue.default({ module_or_path: defaultUrl });
  }
  initialised.add(glue);
}

/** Synchronous instantiation from bytes or a compiled module (no network, no `await`). */
export function ensureInstanceSync(glue, { wasmModule, wasmBytes }) {
  if (initialised.has(glue)) return;
  const source = wasmModule ?? wasmBytes;
  if (!source) throw new TypeError("createTwigSync needs `wasmBytes` or `wasmModule`");
  glue.initSync({ module: source });
  initialised.add(glue);
}
