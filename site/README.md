# Documentation site

The GitHub Pages site, rendered by twig-rs itself:

```sh
cargo xtask site                 # -> site/dist/
python3 -m http.server -d site/dist 8000
```

| Path | What |
| --- | --- |
| `templates/layouts/base.twig` | page shell: head, theme bootstrap, header, footer |
| `templates/partials/` | header, footer, `ui.twig` (code block, example, section head), `icons.twig` |
| `templates/pages/*.twig` | one file per page, written to `dist/<name>.html` |
| `examples/<tag>/main.twig` | the example shown for a tag, plus any templates it extends or includes |
| `assets/` | `site.css` (design tokens, light and dark), `site.js` (theme, menu, TOC), favicon |

- Every example is **rendered at build time**: the output next to the code is real, and an
  example that stops rendering fails the build (and the `pages` workflow).
  `examples/<tag>/policy.txt` renders under a strict sandbox (used by `sandbox`); the policy's
  refusal is shown as the output.
- Links are relative, so the site works under `https://<user>.github.io/twig-rs/`.
- Layout spacing and type sizes use the `--space-*` and `--step-*` scales in `site.css`; small
  component details (chip padding, icon sizes) use fixed values.
- Accessibility: skip link, landmarks, `aria-current`, keyboard-scrollable code regions,
  WCAG 2.2 AA contrast in both themes (checked with axe), `prefers-reduced-motion`,
  `forced-colors`. JavaScript only enhances; every page works without it.
- Translations are not built yet: strings live in the templates and asset paths assume flat
  output. One way: render each locale into `dist/<locale>/` with a message catalogue per locale.

Deployment: `.github/workflows/pages.yml` (Settings → Pages → Source: GitHub Actions).
