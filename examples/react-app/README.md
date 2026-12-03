# react-app

A minimal Vite + React page using [`twig-react`](../../packages/twig-react): one `TwigProvider`
(templates registered once), a `TwigTemplate` fed by a form, an editable template with live error
reporting through `onError`, and a loading `fallback` (the default build instantiates the wasm module asynchronously).

Dependencies are the two local packages (`file:` links), `react`, `react-dom` and `vite` (JSX is
handled by Vite's built-in esbuild, no React plugin). `vite.config.js` dedupes React (the local
packages carry their own dev copy) and excludes `twig-wasm` from pre-bundling so the `.wasm` file is emitted as an asset.

## Run

The wasm build must exist first (`cd packages/twig-wasm && npm run build`).

```sh
cd examples/react-app
npm install
npm run dev          # http://localhost:5173
npm run build        # CI command: production build into dist/ (emits the .wasm asset)
npm run preview      # serve the production build
```

Expected: a heading `Hello <Ada>` (the name is shown literally, it is escaped) and `3 items: a, b, <Ada>`.
Replace the template box content with the three lines `a`, `b`, `{% oops %}`: a red line shows
`syntax error, line 3: Unknown "oops" tag.` and the output is replaced by the error fallback; fixing the template restores the output.
