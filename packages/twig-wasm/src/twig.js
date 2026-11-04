import { toTwigError, TwigError } from "./error.js";
import { Markup } from "./markup.js";

/** A template compiled by the engine (`twig.load(name)`). */
export class Template {
  #twig;
  constructor(twig, name, blocks) {
    this.#twig = twig;
    this.name = name;
    this.blocks = blocks;
  }

  render(context) {
    return this.#twig.render(this.name, context);
  }

  renderBlock(block, context) {
    return this.#twig.renderBlock(this.name, block, context);
  }

  hasBlock(block) {
    return this.#twig.hasBlock(this.name, block);
  }

  blockNames() {
    return [...this.blocks];
  }
}

/** One engine instance: its own filters, functions, tests, globals, templates and cache. */
export class Twig {
  #engine;
  #loader;
  #added = new Set();

  constructor(engine, loader) {
    this.#engine = engine;
    this.#loader = loader;
  }

  #call(fn) {
    try {
      return fn(this.#engine);
    } catch (e) {
      throw toTwigError(e);
    }
  }

  render(name, context = {}) {
    return this.#call((e) => e.render(name, context));
  }

  renderBlock(name, block, context = {}) {
    return this.#call((e) => e.renderBlock(name, block, context));
  }

  hasBlock(name, block) {
    return this.#call((e) => e.hasBlock(name, block));
  }

  /** Compiles a template now, so syntax and loader errors surface here. */
  load(name) {
    const blocks = this.#call((e) => e.blockNames(name));
    return new Template(this, name, blocks);
  }

  addFilter(name, fn, options = {}) {
    this.#call((e) => e.addFilter(name, fn, options));
    return this;
  }

  addFunction(name, fn, options = {}) {
    this.#call((e) => e.addFunction(name, fn, options));
    return this;
  }

  addTest(name, fn, options = {}) {
    this.#call((e) => e.addTest(name, fn, options));
    return this;
  }

  addTemplates(templates) {
    this.#call((e) => e.addTemplates(templates));
    for (const name of Object.keys(templates)) this.#added.add(name);
    return this;
  }

  addGlobal(name, value) {
    this.#call((e) => e.addGlobal(name, value));
    return this;
  }

  setLoader(loader) {
    this.#loader = loader;
    this.#call((e) => e.setLoader(loader));
    return this;
  }

  setTimezone(name) {
    this.#call((e) => e.setTimezone(name));
    return this;
  }

  clearCache() {
    this.#call((e) => e.clearCache());
    return this;
  }

  /** The template names `name` references literally (`extends`, `include`, `embed`, `import`, ...). */
  staticDependencies(name) {
    return this.#call((e) => e.staticDependencies(name));
  }

  /**
   * Renders with an asynchronous source: prefetches the static dependencies with
   * `fetchSource(name)`, then renders and retries whenever a (dynamic) include misses, adding each
   * fetched source. `fetchSource` returns the source or `null`/`undefined` when it does not exist.
   * The render restarts after each fetch, so callbacks may run more than once.
   */
  async renderAsync(name, context, fetchSource, { maxFetches = 100 } = {}) {
    let fetched = 0;
    const known = (n) => this.#added.has(n) || this.#loaderHas(n);
    const fetchInto = async (n) => {
      if (fetched >= maxFetches) {
        throw new TwigError({
          kind: "loader",
          message: `renderAsync fetched ${maxFetches} templates without finishing; raise maxFetches if this is intended.`,
          missingTemplate: n,
        });
      }
      const source = await fetchSource(n);
      if (source === null || source === undefined) return false;
      fetched += 1;
      this.addTemplates({ [n]: String(source) });
      return true;
    };
    const missing = new Set();
    const prefetch = async (n) => {
      let deps;
      try {
        deps = this.staticDependencies(n);
      } catch (e) {
        if (e instanceof TwigError && e.kind === "loader") return;
        throw e;
      }
      for (const dep of deps) {
        if (known(dep) || missing.has(dep)) continue;
        if (await fetchInto(dep)) await prefetch(dep);
        else missing.add(dep);
      }
    };
    if (!known(name)) {
      if (!(await fetchInto(name))) return this.render(name, context);
    }
    await prefetch(name);
    for (;;) {
      try {
        return this.render(name, context);
      } catch (e) {
        if (!(e instanceof TwigError) || e.kind !== "loader" || !e.missingTemplate) throw e;
        if (missing.has(e.missingTemplate) && !this.#added.has(e.missingTemplate)) throw e;
        if (!(await fetchInto(e.missingTemplate))) {
          missing.add(e.missingTemplate);
          throw e;
        }
        await prefetch(e.missingTemplate);
      }
    }
  }

  #loaderHas(name) {
    try {
      const out = this.#loader?.getSource?.(name);
      return out !== null && out !== undefined;
    } catch {
      return false;
    }
  }
}

export { Markup };
