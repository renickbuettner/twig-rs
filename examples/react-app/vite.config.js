import { defineConfig } from "vite";

// No React plugin needed: Vite's built-in esbuild transforms JSX.
export default defineConfig({
  esbuild: { jsx: "automatic" },
  // The local file: packages bring their own react copy; use exactly one.
  resolve: { dedupe: ["react", "react-dom"] },
  // Let Vite see the `new URL("...wasm", import.meta.url)` inside twig-wasm and emit it as an asset.
  optimizeDeps: { exclude: ["twig-wasm"] },
});
