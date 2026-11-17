# browser

A no-build static page: `index.html` + one ES module (`main.js`) that loads `twig-wasm` from a
relative path, fetches two templates, and renders them with the values of a form into the page on
every keystroke. In your own project import from the package name (`import { createTwig } from "twig-wasm"`)
and let your bundler (Vite, webpack) or an import map resolve it.

## Run

The wasm build must exist (`cd packages/twig-wasm && npm run build`), then:

```sh
cd examples/browser
node serve.mjs            # prints http://127.0.0.1:8082/examples/browser/index.html
```

Open the URL. Expected: a card whose header shows the literal text `Ada <script>alert(1)</script>`
(no alert, no script element) and the comment `I <3 templates & wasm`; editing the inputs updates
the card. Errors are shown in the red line above the card. A smoke check without a browser:
`curl -s http://127.0.0.1:8082/examples/browser/templates/entry.twig`.

## How templates are fetched

The loader is synchronous, so `main.js` fetches the template sources first and registers them with
`twig.addTemplates({...})`. For large or dynamic template sets use `twig.renderAsync(name, ctx, fetchSource)`
(it fetches the static `extends`/`include` dependencies itself).

## Safe output

`createTwig({ autoescape: "html" })` (the default) escapes every `{{ }}` value, so assigning the
result to `innerHTML` only creates the template's own markup plus escaped text. Keep it that way:
never use `|raw` or `markup()` on user input and never disable autoescape for data you did not write.
Error messages go through `textContent`. Serve the page with a Content-Security-Policy as defence in depth.
