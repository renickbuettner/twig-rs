# react-app

A minimal Vite + React page using [`twig-react`](../../packages/twig-react).

| Shows | Detail |
| --- | --- |
| `TwigProvider` | templates registered once |
| `TwigTemplate` | fed by a form |
| live error reporting | editable template, `onError` |
| loading `fallback` | the default build instantiates the wasm module asynchronously |

| Setup | Detail |
| --- | --- |
| dependencies | the two local packages (`file:` links), `react`, `react-dom`, `vite`; JSX via Vite's built-in esbuild, no React plugin |
| `vite.config.js` | dedupes React (the local packages carry their own dev copy); excludes `twig-wasm` from pre-bundling so the `.wasm` file is emitted as an asset |

## Run

The wasm build must exist first (`cd packages/twig-wasm && npm run build`).

```sh
cd examples/react-app
npm install
npm run dev          # http://localhost:5173
npm run build        # CI command: production build into dist/ (emits the .wasm asset)
npm run preview      # serve the production build
```

| Step | Expected |
| --- | --- |
| open the page | heading `Hello <Ada>` (shown literally, it is escaped) and `3 items: a, b, <Ada>` |
| replace the template box with the three lines `a`, `b`, `{% oops %}` | a red line `syntax error, line 3: Unknown "oops" tag.`; the output is replaced by the error fallback |
| fix the template | the output returns |
