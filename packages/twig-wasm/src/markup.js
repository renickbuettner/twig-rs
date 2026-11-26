/** A string that is already safe for the listed escaping strategies (Twig's `Markup`). */
export class Markup {
  /**
   * @param {string} content
   * @param {string[]} [strategies] `["all"]` (the default) is safe everywhere.
   */
  constructor(content, strategies = ["all"]) {
    this.__twigMarkup = String(content);
    this.strategies = strategies;
  }

  toString() {
    return this.__twigMarkup;
  }
}

/** Marks `html` as safe: it is output without escaping. */
export function markup(html, strategies) {
  return new Markup(html, strategies);
}
