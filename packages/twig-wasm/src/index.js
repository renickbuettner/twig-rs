import * as glue from "../dist/default/twig_wasm.js";
import { makeFactories } from "./factory.js";

export { TwigError } from "./error.js";
export { Markup, markup } from "./markup.js";
export { Template, Twig } from "./twig.js";

const wasmUrl = new URL("../dist/default/twig_wasm_bg.wasm", import.meta.url);
const { createTwig, createTwigSync } = makeFactories(glue, wasmUrl);

export { createTwig, createTwigSync };
