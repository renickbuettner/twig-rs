# node

Plain Node ESM (>= 20) with `twig-wasm`, no build step, no dependencies. The scripts import the
package from this repository (`../../packages/twig-wasm/src/index.js`); in your own project
install the package and write `import { createTwig } from "twig-wasm"`. The wasm build must exist
(`cd packages/twig-wasm && npm run build`).

Shows: templates from a directory through the synchronous `loader.getSource` (with a guard against
`..` path traversal), `addTemplates`, `render`, autoescape and `markup()`, `TwigError` with
`kind`, `templateName` and `line`, and a tiny `node:http` server that creates the instance once.

## Run

```sh
cd examples/node
node basic.mjs
node server.mjs 8081        # then: curl 'http://127.0.0.1:8081/?name=<b>Ada</b>'
npm test                    # smoke tests (node:test)
```

Expected output of `node basic.mjs` (after the rendered page and `Hi inline!`):

```
&lt;i&gt;x&lt;/i&gt; | <b>ok</b> | <i>x</i>
syntax error in broken.twig line 3: Unknown "fortune" tag.
runtime error in undefined.twig line 2: Variable "missing" does not exist.
loader error in ? line ?: Template "nope.twig" is not defined.
```

## Files

* `engine.mjs`: the loader and `createEngine()` shared by the scripts.
* `basic.mjs`, `server.mjs`, `smoke.test.mjs`, `templates/`.

## Notes

* `getSource` is synchronous. For async sources (database, fetch) use `twig.renderAsync`, see
  the package README.
* Create the instance once and reuse it; `render` is synchronous and cheap.
* The server answers 500 without template details; log the `TwigError` instead.
