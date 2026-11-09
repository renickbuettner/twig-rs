import { ensureInstance, ensureInstanceSync } from "./load.js";
import { Markup } from "./markup.js";
import { toTwigError } from "./error.js";
import { Twig } from "./twig.js";
import { resolveTzdata, resolveTzdataSync } from "./tzdata.js";

const WRAPPER_OPTIONS = ["wasmModule", "wasmBytes", "wasmUrl", "tzdata"];

function engineOptions(options) {
  const out = { ...options };
  for (const k of WRAPPER_OPTIONS) delete out[k];
  return out;
}

function build(glue, options, tzdata) {
  glue.registerMarkup((content, strategies) => new Markup(content, strategies));
  try {
    return new Twig(new glue.Engine({ ...engineOptions(options), tzdata }), options.loader);
  } catch (e) {
    throw toTwigError(e);
  }
}

/**
 * Builds `createTwig` / `createTwigSync` for one wasm-bindgen glue module and artifact URL.
 * `usesTzdata` is true for the artifact that expects host-supplied timezone data (the default
 * build); it loads the shipped pack on demand when `tzdata: true` or a non-UTC `timezone` is given.
 */
export function makeFactories(glue, defaultUrl, { usesTzdata = false } = {}) {
  return {
    async createTwig(options = {}) {
      await ensureInstance(glue, defaultUrl, options);
      const wanted = options.tzdata ?? (usesTzdata && options.timezone && !/^(utc|z)$/i.test(options.timezone) ? true : undefined);
      return build(glue, options, usesTzdata ? await resolveTzdata(wanted) : undefined);
    },
    createTwigSync(options = {}) {
      ensureInstanceSync(glue, options);
      return build(glue, options, usesTzdata ? resolveTzdataSync(options.tzdata) : undefined);
    },
  };
}
