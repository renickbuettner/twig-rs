import { ensureInstance, ensureInstanceSync } from "./load.js";
import { Markup } from "./markup.js";
import { toTwigError } from "./error.js";
import { Twig } from "./twig.js";

const WRAPPER_OPTIONS = ["wasmModule", "wasmBytes", "wasmUrl"];

function engineOptions(options) {
  const out = { ...options };
  for (const k of WRAPPER_OPTIONS) delete out[k];
  return out;
}

function build(glue, options) {
  glue.registerMarkup((content, strategies) => new Markup(content, strategies));
  try {
    return new Twig(new glue.Engine(engineOptions(options)), options.loader);
  } catch (e) {
    throw toTwigError(e);
  }
}

/** Builds `createTwig` / `createTwigSync` for one wasm-bindgen glue module and artifact URL. */
export function makeFactories(glue, defaultUrl) {
  return {
    async createTwig(options = {}) {
      await ensureInstance(glue, defaultUrl, options);
      return build(glue, options);
    },
    createTwigSync(options = {}) {
      ensureInstanceSync(glue, options);
      return build(glue, options);
    },
  };
}
