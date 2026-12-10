/** A value that crosses into a template. See the README for the marshalling rules. */
export type TwigValue = unknown;
export type Context = Record<string, TwigValue> | Map<string | number, TwigValue>;

/** What a template can load from: `getSource` is synchronous. */
export interface Loader {
  /** The source of `name`, or `null`/`undefined` when it does not exist. */
  getSource(name: string): string | null | undefined;
  /** Optional cheaper existence check (defaults to `getSource(name) != null`). */
  exists?(name: string): boolean;
  /** Whether a cached template remains current (called with seconds since the Unix epoch). */
  isFresh?(name: string, loadedAt: number): boolean;
}

export interface Limits {
  /** Maximum nesting of expressions and tags in the parser (default 128). */
  maxNesting?: number | null;
  /** Maximum statements, loop iterations and calls per render (default 50 000 000). */
  maxSteps?: number | null;
  /** Maximum `matches` backtracking steps (default 1 000 000; `null` is unlimited). */
  maxRegexBacktracks?: number | null;
  /** Maximum bytes a render may produce (default 64 MiB). */
  maxOutputBytes?: number | null;
  /** Maximum elements of `range()` / `a..b` (default 1 000 000). */
  maxRange?: number | null;
  /** Maximum nesting of arrays built by a template (default 128). */
  maxValueDepth?: number | null;
}

export interface TwigOptions {
  /** Synchronous template source. Templates added with `addTemplates` win over it. */
  loader?: Loader;
  /** Throw on undefined variables (default `false`). */
  strictVariables?: boolean;
  /** `false`, a strategy (`"html"`, `"js"`, ...), `"name"` (by file extension) or a function of the template name. Default `"html"`. */
  autoescape?: false | "name" | string | ((templateName: string) => string | false | null | undefined);
  /** Variables available in every template. */
  globals?: Record<string, TwigValue>;
  /** The charset of the escaper (default `"UTF-8"`). */
  charset?: string;
  /** Registers `dump()`. */
  debug?: boolean;
  /** `"UTC"` (default), an IANA zone, or `"local"` for the runtime's zone. */
  timezone?: string;
  /** Replaces `Date.now()` for `now` / `date()`: milliseconds or a `Date`. */
  now?: () => number | Date;
  /** Replaces `Math.random()` for `random()` / `shuffle`: a number in `[0, 1)`. */
  random?: () => number;
  /** Called with each deprecation notice (compile-time notices once per template). */
  onDeprecation?: (message: string) => void;
  /** Maximum approximate compiled-template cache budget in bytes (default unlimited). */
  templateCacheBytes?: number | null;
  /** Re-parse cached templates when the loader reports a change. */
  autoReload?: boolean;
  /** Resolve `./x` and `../x` against the requesting template. */
  relativeTemplateNames?: boolean;
  limits?: Limits;
  /**
   * Timezone data (the default build does not bundle IANA): `true` loads `twig-wasm/tzdata.bin`, or pass the
   * bytes or `(zoneName) => Uint8Array | null`. Installed once per wasm instance; ignored by `full` and `minimal`.
   */
  tzdata?: boolean | BufferSource | ((zoneName: string) => Uint8Array | null);
  /** Instantiation overrides: a compiled module, bytes, or a URL of the `.wasm` file. */
  wasmModule?: WebAssembly.Module;
  wasmBytes?: BufferSource;
  wasmUrl?: string | URL;
}

/** A named parameter of a callable; strings are optional parameters without a default. */
export type ParamSpec = string | { name: string; default?: TwigValue; required?: boolean };

export interface CallableOptions {
  /** Declared parameters after the filter/test input. Missing optional ones arrive as `undefined`. */
  params?: ParamSpec[];
  /** Collect extra positional arguments (implied when `params` is absent). */
  variadic?: boolean;
  /** Pass the template context as the first argument. */
  needsContext?: boolean;
  /** Escaping strategies the result is safe for, e.g. `["html"]`. */
  isSafe?: string[];
  /** Strategies whose safety the filter preserves. */
  preservesSafety?: string[];
  /** Escape the input with this strategy before calling. */
  preEscape?: string;
}

export type TwigErrorKind = "syntax" | "runtime" | "loader" | "security" | "unsupported" | "api" | "internal";

export class TwigError extends Error {
  readonly name: "TwigError";
  readonly kind: TwigErrorKind;
  /** The message without template name and position. */
  readonly rawMessage: string;
  readonly templateName?: string;
  readonly line?: number;
  readonly column?: number;
  /** For `kind === "loader"`: the template that was not found. */
  readonly missingTemplate?: string;
  /** The exception a callback threw, when that caused this error. */
  readonly cause?: unknown;
  constructor(info: { kind: TwigErrorKind; message: string; rawMessage?: string; templateName?: string; line?: number; column?: number; missingTemplate?: string; cause?: unknown });
}

/** Content that is already safe for the listed strategies (`["all"]` by default). */
export class Markup {
  constructor(content: string, strategies?: string[]);
  readonly strategies: string[];
  toString(): string;
}
export function markup(html: string, strategies?: string[]): Markup;

export class Template {
  readonly name: string;
  render(context?: Context): string;
  renderBlock(block: string, context?: Context): string;
  hasBlock(block: string): boolean;
  blockNames(): string[];
}

export class Twig {
  render(name: string, context?: Context): string;
  renderBlock(name: string, block: string, context?: Context): string;
  hasBlock(name: string, block: string): boolean;
  /** Compiles `name` now, so syntax and loader errors surface here. */
  load(name: string): Template;
  addFilter(name: string, fn: (...args: any[]) => TwigValue, options?: CallableOptions): this;
  addFunction(name: string, fn: (...args: any[]) => TwigValue, options?: CallableOptions): this;
  addTest(name: string, fn: (...args: any[]) => TwigValue, options?: CallableOptions): this;
  addTemplates(templates: Record<string, string>): this;
  addGlobal(name: string, value: TwigValue): this;
  setLoader(loader: Loader | null): this;
  setTimezone(zone: string): this;
  clearCache(): this;
  /** The template names `name` references literally. */
  staticDependencies(name: string): string[];
  /** Renders with an async source: fetches static dependencies first, retries on dynamic include misses. */
  renderAsync(
    name: string,
    context: Context | undefined,
    fetchSource: (name: string) => Promise<string | null | undefined> | string | null | undefined,
    options?: { maxFetches?: number },
  ): Promise<string>;
}

export function createTwig(options?: TwigOptions): Promise<Twig>;
export function createTwigSync(options: TwigOptions & ({ wasmBytes: BufferSource } | { wasmModule: WebAssembly.Module })): Twig;
