import { test } from "node:test";
import assert from "node:assert/strict";
import { renderOne } from "./helpers.js";

// The wasm artifacts run `matches` on the compact in-house PCRE matcher, not on fancy-regex.

test("matches supports lookaround, backreferences, possessive and atomic groups", async () => {
  const r = (src) => renderOne(src);
  assert.equal(await r("{{ 'ab' matches '/a(?=b)/' ? 'y' : 'n' }}"), "y");
  assert.equal(await r("{{ 'abba' matches '/^(.)(.)\\\\2\\\\1$/' ? 'y' : 'n' }}"), "y");
  assert.equal(await r("{{ 'aaa' matches '/a++a/' ? 'y' : 'n' }}"), "n");
  assert.equal(await r("{{ 'héllo' matches '/^\\\\p{L}+$/u' ? 'y' : 'n' }}"), "y");
});

test("the compact matcher is the one linked into the wasm build (stricter than fancy-regex)", async () => {
  // fancy-regex accepts `a{2,1}` and variable-length lookbehind; PCRE, and the compact engine, do not.
  await assert.rejects(renderOne("{{ 'a' matches '/a{2,1}/' ? 'y' : 'n' }}"), /is not valid/);
  await assert.rejects(renderOne("{{ 'ab' matches '/(?<=a+)b/' ? 'y' : 'n' }}"), /lookbehind assertion is not fixed length/);
});

test("catastrophic patterns hit the backtrack limit instead of hanging", async () => {
  const subject = "a".repeat(40) + "X";
  await assert.rejects(
    renderOne("{{ s matches '/^(?:(a+)\\\\1?)+$/' ? 'y' : 'n' }}", { s: subject }),
    /Backtrack limit exhausted/,
  );
});

test("unsupported PCRE constructs are NotImplemented, never approximated", async () => {
  await assert.rejects(renderOne("{{ 'a' matches '/\\\\p{Greek}/u' ? 'y' : 'n' }}"), /not implemented|Greek/i);
});
