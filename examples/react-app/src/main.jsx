import { createRoot } from "react-dom/client";
import { TwigProvider } from "twig-react";
import { App } from "./App.jsx";

// One wasm instance for the whole app; templates are registered once.
const templates = {
  "layout.twig": "<h2>{% block title %}{% endblock %}</h2>{% block body %}{% endblock %}",
};

createRoot(document.getElementById("root")).render(
  <TwigProvider templates={templates}>
    <App />
  </TwigProvider>,
);
