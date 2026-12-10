import { createElement, useContext, useEffect, useMemo } from "react";
import { ensureSource } from "./create.js";
import { TwigContext, useTwig } from "./useTwig.js";

/**
 * Renders a Twig template into a wrapper element via `dangerouslySetInnerHTML`. Safe only with autoescape on
 * (the default): never pass user input through `|raw` or `markup()`, and render only trusted templates.
 * With `onError` the error is reported and `errorFallback` shown; without it, the error is thrown for an error boundary.
 */
export function TwigTemplate({
  template,
  source,
  data,
  as = "div",
  fallback = null,
  errorFallback = null,
  onError,
  // Used only when no <TwigProvider> is above: these create a private instance.
  loader,
  templates,
  create,
  options,
  ...elementProps
}) {
  const provider = useContext(TwigContext);
  const own = !provider && (loader || templates || create || options)
    ? { loader, templates, create, ...options }
    : undefined;
  const { twig, error: setupError } = useTwig(own);

  const result = useMemo(() => {
    if (!twig) return null;
    try {
      ensureSource(twig, template, source);
      return { html: twig.render(template, data) };
    } catch (error) {
      return { error };
    }
  }, [twig, template, source, data]);

  const error = setupError ?? result?.error ?? null;
  useEffect(() => {
    if (error && onError) onError(error);
  }, [error, onError]);

  if (error) {
    if (!onError) throw error;
    return typeof errorFallback === "function" ? errorFallback(error) : errorFallback;
  }
  if (!result) return fallback; // still loading the wasm module
  return createElement(as, { ...elementProps, dangerouslySetInnerHTML: { __html: result.html } });
}
