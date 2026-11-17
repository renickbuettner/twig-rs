// Creating the twig-wasm instance: synchronously (a sync `create`) or asynchronously (the default).

const isThenable = (v) => v != null && typeof v.then === "function";

/** Default factory: the async default build of twig-wasm (loaded lazily, so sync users never import it). */
export const defaultCreate = (options) => import("twig-wasm").then((m) => m.createTwig(options));

function withTemplates(twig, templates) {
  if (templates) twig.addTemplates(templates);
  return twig;
}

/**
 * Starts creating an instance. Returns `{ twig, promise, error }`: `twig` is set when `create`
 * returned synchronously, `promise` when it returned a promise, `error` when it threw.
 */
export function start({ create = defaultCreate, templates, ...twigOptions }) {
  try {
    const made = create(twigOptions);
    if (isThenable(made)) return { twig: null, error: null, promise: made.then((t) => withTemplates(t, templates)) };
    return { twig: withTemplates(made, templates), error: null, promise: null };
  } catch (error) {
    return { twig: null, error, promise: null };
  }
}

const registered = new WeakMap();

/** Registers an inline `source` for `name` once per distinct text (addTemplates also invalidates the cache). */
export function ensureSource(twig, name, source) {
  if (source == null) return;
  let names = registered.get(twig);
  if (!names) registered.set(twig, (names = new Map()));
  if (names.get(name) === source) return;
  twig.addTemplates({ [name]: source });
  names.set(name, source);
}
