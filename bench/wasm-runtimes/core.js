// Runtime-agnostic benchmark core (ESM): runs unchanged in Node, Bun and browsers.
// runCore({ createTwig, templates, data: {small, medium, large}, hash }) -> result object.
// Timing uses batches (mean over K renders per batch) so coarse browser timers (0.1-1 ms) do not matter.
const median = (xs) => [...xs].sort((a, b) => a - b)[xs.length >> 1];
// cyrb53 over UTF-16 code units: the same digest in every runtime (crypto.subtle needs a secure context).
export function digest(str) {
  let h1 = 0xdeadbeef, h2 = 0x41c6ce57;
  for (let i = 0; i < str.length; i++) {
    const ch = str.charCodeAt(i);
    h1 = Math.imul(h1 ^ ch, 2654435761);
    h2 = Math.imul(h2 ^ ch, 1597334677);
  }
  h1 = Math.imul(h1 ^ (h1 >>> 16), 2246822507) ^ Math.imul(h2 ^ (h2 >>> 13), 3266489909);
  h2 = Math.imul(h2 ^ (h2 >>> 16), 2246822507) ^ Math.imul(h1 ^ (h1 >>> 13), 3266489909);
  return (4294967296 * (2097151 & h2) + (h1 >>> 0)).toString(16);
}
const ENTRY = "pages/articles.twig";
const BATCH = { small: 40, medium: 8, large: 2 };

export async function runCore({ createTwig, templates, data, secs = 3 }) {
  const out = { sizes: {} };
  const t0 = performance.now();
  let twig = await createTwig({});
  out.init_ms = performance.now() - t0; // wasm fetch (if any) + compile + instantiate + engine setup
  twig.addTemplates(templates);
  for (const size of ["small", "medium", "large"]) {
    const ctx = data[size];
    const k = BATCH[size];
    const first = twig.render(ENTRY, ctx);
    for (let i = 0; i < k * 2; i++) twig.render(ENTRY, ctx); // warm-up
    const batches = [];
    const end = performance.now() + secs * 1000;
    while (performance.now() < end || batches.length < 5) {
      const s = performance.now();
      for (let i = 0; i < k; i++) twig.render(ENTRY, ctx);
      batches.push((performance.now() - s) / k);
    }
    // cold: fresh engine instance (templates re-parsed), wasm module already compiled.
    const cold = [];
    for (let i = 0; i < 7; i++) {
      const s = performance.now();
      const t = await createTwig({});
      t.addTemplates(templates);
      t.render(ENTRY, ctx);
      cold.push(performance.now() - s);
    }
    out.sizes[size] = {
      warm_median_ms: median(batches),
      warm_min_ms: Math.min(...batches),
      warm_batches: batches.length,
      cold_median_ms: median(cold),
      output_bytes: first.length,
      output_digest: digest(first),
    };
  }
  return out;
}
