import type { Twig, TwigOptions } from "./index.js";
export { TwigError, Markup, markup } from "./index.js";
export type { TwigOptions, Twig } from "./index.js";
export function createTwigSync(options: TwigOptions & ({ wasmBytes: BufferSource } | { wasmModule: WebAssembly.Module })): Twig;
