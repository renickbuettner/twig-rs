import { useMemo, useState } from "react";
import { TwigTemplate } from "twig-react";

const INITIAL = `{% extends "layout.twig" %}
{% block title %}Hello {{ name }}{% endblock %}
{% block body %}<p>{{ items|length }} items: {{ items|join(", ") }}</p>{% endblock %}`;

export function App() {
  const [name, setName] = useState("<Ada>");
  const [source, setSource] = useState(INITIAL);
  const [error, setError] = useState(null);
  const data = useMemo(() => ({ name, items: ["a", "b", name] }), [name]); // stable reference

  return (
    <main>
      <label>Name <input value={name} onChange={(e) => setName(e.target.value)} /></label>
      <p><label>Template<br /><textarea rows={5} cols={70} value={source} onChange={(e) => { setSource(e.target.value); setError(null); }} /></label></p>
      {error && <p role="alert" style={{ color: "#b00" }}>{error.kind} error, line {error.line}: {error.rawMessage}</p>}
      <TwigTemplate
        id="out"
        template="demo.twig"
        source={source}
        data={data}
        fallback={<p>loading wasm...</p>}
        onError={setError}
        errorFallback={<p>(template has an error)</p>}
      />
    </main>
  );
}
