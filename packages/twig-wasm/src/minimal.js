// The `minimal` build: no timezone database and no legacy charset tables (see docs/wasm-size.md).
import * as glue from "../dist/minimal/twig_wasm.js";
import { makeFactories } from "./factory.js";

export { TwigError } from "./error.js";
export { Markup, markup } from "./markup.js";
export { Template, Twig } from "./twig.js";

const wasmUrl = new URL("../dist/minimal/twig_wasm_bg.wasm", import.meta.url);
const { createTwig, createTwigSync } = makeFactories(glue, wasmUrl);

export { createTwig, createTwigSync };
