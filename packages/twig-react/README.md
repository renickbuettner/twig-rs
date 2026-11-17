# twig-react

React bindings for [`twig-wasm`](../twig-wasm): a `<TwigTemplate>` component and a `useTwig` hook.
ESM, no build step, no runtime dependencies; `react` and `twig-wasm` are peer dependencies.

```jsx
import { TwigProvider, TwigTemplate } from "twig-react";

<TwigProvider templates={{ "card.twig": "<h2>{{ title }}</h2>" }}>
  <TwigTemplate template="card.twig" data={{ title: "Hello <b>" }} fallback={<p>loading</p>}
                onError={(e) => console.error(e.line, e.message)} className="card" />
</TwigProvider>
```

* `TwigProvider` (props: `templates`, `loader`, any `twig-wasm` option, `create`, or `instance` to reuse
  one) creates the wasm instance once and shares it. Option changes after the first render are ignored.
* `TwigTemplate`: `template` (name), `source` (inline source registered under that name), `data`,
  `as` (wrapper element, default `div`), `fallback` (while loading), `onError`, `errorFallback`; other
  props go to the wrapper. Without a provider, pass `loader`/`templates`/`create`/`options` and it makes its own instance.
  Pass a stable `data` reference (or memoise it): rendering is memoised on `template`, `source` and `data`.
* `useTwig()` returns `{ twig, error, loading }` of the provider; `useTwig(options)` creates a private instance.

## Async and sync builds

By default the instance is created with `createTwig` from `twig-wasm` (async: the first render shows
`fallback`, then the component re-renders). For synchronous rendering, also on the server with
`renderToString`, pass a `create` that uses the sync build:

```js
import { createTwigSync } from "twig-wasm/sync";
const create = (options) => createTwigSync({ wasmBytes, ...options }); // bytes read by fs or imported as an asset
<TwigProvider create={create}>...</TwigProvider>
```

## Errors

A `TwigError` (syntax, runtime, loader; has `line`) is reported through `onError` (called in an effect;
the component then shows `errorFallback`). Without `onError` it is thrown during render so an
error boundary handles it.

## Why `dangerouslySetInnerHTML` is safe here

The rendered string is inserted as HTML. Twig's autoescape (on by default) escapes every `{{ }}`
output, so user data cannot add markup. Keep it that way: do not set `autoescape: false` when data
comes from users, do not use `|raw` or `markup()` on user input, and only load templates you trust
(templates are code).

## Develop

```sh
cd packages/twig-react
npm install          # react, react-dom (dev) and the local twig-wasm
npm test             # node:test + react-dom/server (needs the twig-wasm build in ../twig-wasm/dist)
```
