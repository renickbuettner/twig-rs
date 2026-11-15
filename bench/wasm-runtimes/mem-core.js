// Memory scenario (runtime-agnostic ESM): one size per fresh process/page so peaks are not mixed.
// runMemory({ createTwig, templates, data, size, iters, probe }) -> { stages: [{stage, ...probe()}], output_bytes }
const ENTRY = "pages/articles.twig";
export async function runMemory({ createTwig, templates, data, size, iters = 200, probe }) {
  const stages = [];
  const mark = (stage) => stages.push({ stage, ...probe() });
  mark("start");
  const twig = await createTwig({});
  mark("init"); // wasm compiled + instantiated
  twig.addTemplates(templates);
  mark("templates");
  const ctx = data[size];
  const first = twig.render(ENTRY, ctx);
  mark("first-render");
  for (let i = 0; i < iters; i++) twig.render(ENTRY, ctx);
  mark("after-iters");
  return { stages, output_bytes: first.length, iters };
}
