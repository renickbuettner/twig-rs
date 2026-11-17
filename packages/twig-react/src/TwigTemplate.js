import { createElement, useEffect, useMemo } from "react";
import { ensureSource } from "./create.js";
import { useTwig } from "./useTwig.js";

/**
 * Renders a Twig template into a wrapper element.
 *
 * Safety: the HTML is set with `dangerouslySetInnerHTML`. That is safe as long as Twig's autoescape
 * is on (the default), because every `{{ value }}` is escaped and the output holds only the template's
 * own markup plus escaped text. Do not disable autoescape for data you do not control, and do not
 * pass user input through `|raw` or `markup()`. Templates themselves must come from a trusted source.
 *
 * Errors: with `onError` the component calls it (in an effect) and shows `errorFallback`; without
 * `onError` the error is thrown during render so a React error boundary can catch it.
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
  const own = loader || templates || create || options ? { loader, templates, create, ...options } : undefined;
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
