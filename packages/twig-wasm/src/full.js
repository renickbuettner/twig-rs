// The `full` build: the IANA tz database and the legacy charset tables compiled in (see docs/wasm-size.md).
import * as glue from "../dist/full/twig_wasm.js";
import { makeFactories } from "./factory.js";

export { TwigError } from "./error.js";
export { Markup, markup } from "./markup.js";
export { Template, Twig } from "./twig.js";

const wasmUrl = new URL("../dist/full/twig_wasm_bg.wasm", import.meta.url);
const { createTwig, createTwigSync } = makeFactories(glue, wasmUrl);

export { createTwig, createTwigSync };
