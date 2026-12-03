// node basic.mjs : loader from a directory, addTemplates, autoescape, TwigError with line numbers.
import { TwigError, markup } from "../../packages/twig-wasm/src/index.js"; // "twig-wasm" in your project
import { createEngine } from "./engine.mjs";

const twig = await createEngine();

// 1. Templates from the loader (templates/page.twig extends templates/base.twig).
const user = { name: "<Ada>", tags: ["math", "code"] };
console.log(twig.render("page.twig", { user, bio: "Likes <b>engines</b> & looms" }));

// 2. Templates registered from code win over the loader. Useful for tests or inline snippets.
twig.addTemplates({ "inline.twig": "Hi {{ who }}!" });
console.log(twig.render("inline.twig", { who: "inline" }));

// 3. Autoescape: values are escaped, markup() opts a value out. Never wrap user input in markup().
twig.addTemplates({ "esc.twig": "{{ plain }} | {{ trusted }} | {{ plain|raw }}" });
console.log(twig.render("esc.twig", { plain: "<i>x</i>", trusted: markup("<b>ok</b>") }));

// 4. Errors are TwigError with kind, templateName, line and column.
twig.addTemplates({
  "broken.twig": "line 1\nline 2\n{% fortune %}\n",
  "undefined.twig": "ok\n{{ missing.value }}\n",
});
for (const name of ["broken.twig", "undefined.twig", "nope.twig"]) {
  try {
    twig.render(name, {});
  } catch (e) {
    if (!(e instanceof TwigError)) throw e;
    console.log(`${e.kind} error in ${e.templateName ?? "?"} line ${e.line ?? "?"}: ${e.rawMessage}`);
  }
}
