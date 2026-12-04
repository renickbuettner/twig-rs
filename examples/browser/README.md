# browser

A no-build static page: `index.html` plus one ES module (`main.js`) that loads `twig-wasm` from a
relative path, fetches two templates and renders them with the values of a form on every keystroke.
In your own project import `from "twig-wasm"` and let a bundler (Vite, webpack) or an import map resolve it.

```mermaid
flowchart LR
    form["form input"] --> main["main.js"]
    fetch["fetch templates"] --> add["addTemplates"]
    add --> main
    main --> render["twig.render"]
    render --> dom["innerHTML"]
```

## Run

The wasm build must exist (`cd packages/twig-wasm && npm run build`), then:

```sh
cd examples/browser
node serve.mjs            # prints http://127.0.0.1:8082/examples/browser/index.html
```

| Check | Expected |
| --- | --- |
| open the URL | a card whose header shows the literal text `Ada <script>alert(1)</script>` (no alert, no script element) and the comment `I <3 templates & wasm` |
| edit the inputs | the card updates |
| error | shown in the red line above the card |
| smoke check without a browser | `curl -s http://127.0.0.1:8082/examples/browser/templates/entry.twig` |

## How templates are fetched

| Set | Use |
| --- | --- |
| small, known | `main.js` fetches the sources first, then `twig.addTemplates({...})` (the loader is synchronous) |
| large or dynamic | `twig.renderAsync(name, ctx, fetchSource)`: fetches static `extends`/`include` dependencies itself |

## Safe output

`createTwig({ autoescape: "html" })` (the default) escapes every `{{ }}` value, so assigning the
result to `innerHTML` creates only the template's own markup plus escaped text.

| Rule | Why |
| --- | --- |
| never `\|raw` or `markup()` on user input | marks it safe |
| never disable autoescape for data you did not write | disables escaping |
| error messages go through `textContent` | no markup from error text |
| serve with a Content-Security-Policy | defence in depth |
