# node

Plain Node ESM (>= 20) with `twig-wasm`, no build step, no dependencies. The scripts import the
package from this repository (`../../packages/twig-wasm/src/index.js`); in your own project
install the package and write `import { createTwig } from "twig-wasm"`. The wasm build must exist
(`cd packages/twig-wasm && npm run build`).

Shows:

| Topic | Where |
| --- | --- |
| templates from a directory via synchronous `loader.getSource`, guarded against `..` path traversal | `engine.mjs` |
| `addTemplates`, `render`, autoescape and `markup()` | `basic.mjs` |
| `TwigError` with `kind`, `templateName`, `line` | `basic.mjs` |
| tiny `node:http` server that creates the instance once | `server.mjs` |

## Run

```sh
cd examples/node
node basic.mjs
node server.mjs 8081        # then: curl 'http://127.0.0.1:8081/?name=<b>Ada</b>'
npm test                    # smoke tests (node:test)
```

```mermaid
flowchart LR
    eng["engine.mjs: createEngine"] --> basic["basic.mjs"]
    eng --> server["server.mjs"]
    tpl["templates/"] --> eng
```

Expected output of `node basic.mjs` (after the rendered page and `Hi inline!`):

```
&lt;i&gt;x&lt;/i&gt; | <b>ok</b> | <i>x</i>
syntax error in broken.twig line 3: Unknown "fortune" tag.
runtime error in undefined.twig line 2: Variable "missing" does not exist.
loader error in ? line ?: Template "nope.twig" is not defined.
```

## Files

| File | Role |
| --- | --- |
| `engine.mjs` | the loader and `createEngine()` shared by the scripts |
| `basic.mjs`, `server.mjs`, `smoke.test.mjs`, `templates/` | scripts, test, templates |

## Notes

| Note | Detail |
| --- | --- |
| async sources | `getSource` is synchronous; for a database or fetch use `twig.renderAsync` ([package README](../../packages/twig-wasm/README.md)) |
| instance | create once and reuse; `render` is synchronous and cheap |
| server errors | answers 500 without template details; log the `TwigError` instead |
