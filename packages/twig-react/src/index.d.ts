import type { ComponentPropsWithoutRef, ElementType, ReactNode } from "react";
import type { Context, Loader, Twig, TwigOptions } from "twig-wasm";

/** Creates the instance. Return it directly (twig-wasm/sync) or as a promise (default build). */
export type CreateTwig = (options: TwigOptions) => Twig | Promise<Twig>;

/** Everything `useTwig(options)` and `<TwigProvider>` accept. */
export interface UseTwigOptions extends TwigOptions {
  /** Defaults to `createTwig` of `twig-wasm` (async). Pass a function using `createTwigSync` for sync rendering. */
  create?: CreateTwig;
  /** Registered with `addTemplates` right after creation. */
  templates?: Record<string, string>;
  loader?: Loader;
}

export interface UseTwigResult {
  /** `null` while loading or after a setup error. */
  twig: Twig | null;
  error: unknown;
  loading: boolean;
}

/** The nearest provider's instance, or (with options) a private instance created once. */
export function useTwig(options?: UseTwigOptions): UseTwigResult;

export interface TwigProviderProps extends UseTwigOptions {
  /** Use an existing instance instead of creating one. */
  instance?: Twig;
  children?: ReactNode;
}
export function TwigProvider(props: TwigProviderProps): ReactNode;

export type TwigTemplateProps<E extends ElementType = "div"> = {
  /** Template name to render. */
  template: string;
  /** Inline source registered under `template` (replaces any loaded template of that name). */
  source?: string;
  data?: Context;
  /** Wrapper element, default `"div"`. */
  as?: E;
  /** Shown while the wasm module loads. */
  fallback?: ReactNode;
  /** Called with a `TwigError` (or setup error). Without it the error is thrown for an error boundary. */
  onError?: (error: unknown) => void;
  /** Shown when `onError` is set and rendering failed. */
  errorFallback?: ReactNode | ((error: unknown) => ReactNode);
  /** Private-instance options, used only when no `<TwigProvider>` is above. */
  loader?: Loader;
  templates?: Record<string, string>;
  create?: CreateTwig;
  options?: TwigOptions;
} & Omit<ComponentPropsWithoutRef<E>, "children" | "dangerouslySetInnerHTML">;

export function TwigTemplate<E extends ElementType = "div">(props: TwigTemplateProps<E>): ReactNode;
