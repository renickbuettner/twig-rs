# twig-react

React bindings for [`twig-wasm`](https://www.npmjs.com/package/twig-wasm): a `<TwigTemplate>` component and a `useTwig` hook.
ESM, no build step, no runtime dependencies; `react` and `twig-wasm` are peer dependencies.

```mermaid
flowchart LR
    prov["TwigProvider"] --> inst["twig-wasm instance"]
    tt["TwigTemplate"] --> inst
    inst --> html["HTML string"]
    html --> dom["dangerouslySetInnerHTML"]
```

```jsx
import { TwigProvider, TwigTemplate } from "twig-react";

<TwigProvider templates={{ "card.twig": "<h2>{{ title }}</h2>" }}>
  <TwigTemplate template="card.twig" data={{ title: "Hello <b>" }} fallback={<p>loading</p>}
                onError={(e) => console.error(e.line, e.message)} className="card" />
</TwigProvider>
```

| Export | Props / result |
| --- | --- |
| `TwigProvider` | `templates`, `loader`, any `twig-wasm` option, `create`, or `instance` to reuse one. Creates the wasm instance once and shares it; option changes after the first render are ignored |
| `TwigTemplate` | `template` (name), `source` (inline source registered under that name), `data`, `as` (wrapper element, default `div`), `fallback` (while loading), `onError`, `errorFallback`; other props go to the wrapper |
| `useTwig()` | `{ twig, error, loading }` of the provider |
| `useTwig(options)` | creates a private instance |

* Without a provider, `TwigTemplate` takes `loader`/`templates`/`create`/`options` and makes its own instance.
* Rendering is memoised on `template`, `source` and `data`: pass a stable `data` reference (or memoise it).

## Async and sync builds

| Build | Instance from | Behaviour |
| --- | --- | --- |
| async (default) | `createTwig` | first render shows `fallback`, then re-renders |
| sync | your `create` using `createTwigSync` | synchronous, also on the server with `renderToString` |

Sync build:

```js
import { createTwigSync } from "twig-wasm/sync";
const create = (options) => createTwigSync({ wasmBytes, ...options }); // bytes read by fs or imported as an asset
<TwigProvider create={create}>...</TwigProvider>
```

## Errors

| Case | Behaviour |
| --- | --- |
| `onError` set | called in an effect (a `TwigError` has `line`); the component shows `errorFallback` |
| no `onError` | thrown during render, so an error boundary handles it |

## Why `dangerouslySetInnerHTML` is safe here

The rendered string is inserted as HTML. Twig's autoescape (on by default) escapes every `{{ }}`
output, so user data cannot add markup. Keep it that way:

| Do not | Why |
| --- | --- |
| set `autoescape: false` when data comes from users | disables escaping |
| use `\|raw` or `markup()` on user input | marks it safe |
| load templates you do not trust | templates are code |

## Develop

```sh
cd packages/twig-react
npm install          # react, react-dom (dev) and the local twig-wasm
npm test             # node:test + react-dom/server (needs the twig-wasm build in ../twig-wasm/dist)
```
