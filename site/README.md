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
| `templates/pages/*.twig` | one file per page, written to `dist/<name>.html` per language |
| `content/<code>.json` | all text of the site in one language |
| `examples/<tag>/main.twig` | the example shown for a tag, plus any templates it extends or includes |
| `extensions/<name>/main.twig` | the example shown for an optional extension on `extensions.html`; rendered with every optional extension registered (`register_extensions` in `crates/xtask/src/site/mod.rs`) |
| `usecases/<name>/main.twig` | the example shown for a use case on `usecases.html`; like the extension examples plus a `csv` escaping strategy, and the output keeps its whitespace (an empty `tidy` file tidies it like HTML) |
| `assets/` | `site.css` (design tokens, light and dark), `site.js` (theme, menus, TOC), favicon |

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
- Languages: one catalogue per language in `content/<code>.json` (`en`, `es`, `fr`, `ja`, `ru`,
  `zh`). The templates hold no text of their own; they read it from `t`. English is written to
  `dist/`, every other language to `dist/<code>/`. The build fails when a catalogue is not valid
  JSON, repeats a key, or does not hold exactly the keys of `en.json`, and when an internal link
  in the output names a file that does not exist.
- Catalogue values are plain text and stay auto-escaped. `{name}` marks a value the template
  fills in; text in backticks is shown as code.
- To add a language: copy `en.json`, translate the values, set `meta.name` (the language's own
  name) and `meta.tag` (BCP 47). The translations were written by a language model and checked
  by back-translation, not by native speakers.

Deployment: `.github/workflows/pages.yml` (Settings → Pages → Source: GitHub Actions).
