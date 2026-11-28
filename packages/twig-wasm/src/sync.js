// `createTwigSync({ wasmBytes })`: instantiation without `await` (workers, bundlers that inline wasm).
import * as glue from "../dist/default/twig_wasm.js";
import { makeFactories } from "./factory.js";

export { TwigError } from "./error.js";
export { Markup, markup } from "./markup.js";

const { createTwigSync } = makeFactories(glue, new URL("../dist/default/twig_wasm_bg.wasm", import.meta.url), { usesTzdata: true });

export { createTwigSync };
