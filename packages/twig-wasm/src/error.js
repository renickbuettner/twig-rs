/** Errors raised by the engine, with the position Twig reports. */
export class TwigError extends Error {
  /**
   * @param {{ kind: string, message: string, rawMessage?: string, templateName?: string,
   *           line?: number, column?: number, missingTemplate?: string, cause?: unknown }} info
   */
  constructor(info) {
    super(info.message, info.cause === undefined ? undefined : { cause: info.cause });
    this.name = "TwigError";
    /** "syntax" | "runtime" | "loader" | "security" | "unsupported" | "api" | "internal" */
    this.kind = info.kind;
    this.rawMessage = info.rawMessage ?? info.message;
    this.templateName = info.templateName ?? undefined;
    this.line = info.line ?? undefined;
    this.column = info.column ?? undefined;
    /** For `kind === "loader"`: the template that could not be found. */
    this.missingTemplate = info.missingTemplate ?? undefined;
  }
}

/** Turns whatever the wasm side threw into a `TwigError` (or leaves foreign exceptions alone). */
export function toTwigError(e) {
  if (e instanceof TwigError) return e;
  if (e && typeof e === "object" && e.twigError === true) return new TwigError(e);
  if (typeof WebAssembly !== "undefined" && e instanceof WebAssembly.RuntimeError) {
    return new TwigError({
      kind: "internal",
      message:
        `The twig-wasm instance trapped (${e.message}). It must not be used any more: create a new one with createTwig().`,
      cause: e,
    });
  }
  return e;
}
