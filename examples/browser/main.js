// In your project: import { createTwig, TwigError } from "twig-wasm";
import { createTwig, TwigError } from "../../packages/twig-wasm/src/index.js";

const out = document.getElementById("out");
const error = document.getElementById("error");
const form = document.getElementById("form");

// The loader is synchronous, so fetch the templates first and hand them over with addTemplates.
// (For many or dynamic templates see twig.renderAsync in the package README.)
const twig = await createTwig({ autoescape: "html" }); // autoescape stays ON: it is what makes innerHTML safe
const names = ["layout.twig", "entry.twig"];
const sources = await Promise.all(names.map((n) => fetch(`./templates/${n}`).then((r) => r.text())));
twig.addTemplates(Object.fromEntries(names.map((n, i) => [n, sources[i]])));

function render() {
  const data = Object.fromEntries(new FormData(form));
  try {
    // Every {{ }} output is HTML-escaped by Twig, so the result contains only the template's own markup
    // plus escaped text. Never pass user input through |raw or markup(), and never turn autoescape off.
    out.innerHTML = twig.render("entry.twig", data);
    error.textContent = "";
  } catch (e) {
    if (!(e instanceof TwigError)) throw e;
    error.textContent = `${e.kind} error in ${e.templateName ?? "template"} line ${e.line ?? "?"}: ${e.rawMessage}`; // textContent, not innerHTML
  }
}

form.addEventListener("input", render);
render();
