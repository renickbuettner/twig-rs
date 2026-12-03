import { createContext, createElement, useContext, useEffect, useMemo, useReducer, useRef } from "react";
import { start } from "./create.js";

const TwigContext = createContext(null);
export { TwigContext };

const NONE = { twig: null, error: null, promise: null };

/** Creates one instance per component lifetime (options changes after the first render are ignored). */
function useCreated(options) {
  const ref = useRef(null);
  const [, rerender] = useReducer((n) => n + 1, 0);
  if (options && !ref.current) ref.current = start(options); // lazy ref init: runs once
  const state = ref.current ?? NONE;
  useEffect(() => {
    if (!state.promise) return undefined;
    let live = true;
    state.promise
      .then((twig) => { state.twig = twig; }, (error) => { state.error = error; })
      .then(() => {
        state.promise = null;
        if (live) rerender();
      });
    return () => { live = false; };
  }, [state]);
  return { twig: state.twig, error: state.error, loading: !state.twig && !state.error };
}

/**
 * `useTwig()` returns the instance of the nearest `TwigProvider`.
 * `useTwig(options)` creates its own (`create`, `templates`, `loader` and any twig-wasm option).
 * Result: `{ twig, error, loading }`. A sync `create` (twig-wasm/sync) is ready on the first render.
 */
export function useTwig(options) {
  const shared = useContext(TwigContext);
  const own = useCreated(shared && !options ? null : (options ?? {}));
  return shared && !options ? shared : own;
}

/** Shares one instance with every `<TwigTemplate>` and `useTwig()` below it. */
export function TwigProvider({ instance, children, ...options }) {
  const own = useCreated(instance ? null : options);
  const twig = instance ?? own.twig;
  const error = instance ? null : own.error;
  const value = useMemo(() => ({ twig, error, loading: !twig && !error }), [twig, error]);
  return createElement(TwigContext.Provider, { value }, children);
}
