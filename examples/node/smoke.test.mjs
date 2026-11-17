import test from "node:test";
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { makeServer } from "./server.mjs";

test("basic.mjs prints escaped output and positioned errors", () => {
  const out = execFileSync(process.execPath, ["basic.mjs"], { cwd: import.meta.dirname, encoding: "utf8" });
  assert.match(out, /<h1>Hello &lt;Ada&gt;<\/h1>/);
  assert.match(out, /&lt;i&gt;x&lt;\/i&gt; \| <b>ok<\/b> \| <i>x<\/i>/);
  assert.match(out, /syntax error in broken\.twig line 3/);
  assert.match(out, /runtime error in undefined\.twig line 2/);
  assert.match(out, /loader error/);
});

test("server escapes the query parameter", async () => {
  const server = (await makeServer()).listen(0, "127.0.0.1");
  await new Promise((r) => server.once("listening", r));
  try {
    const base = `http://127.0.0.1:${server.address().port}`;
    const body = await (await fetch(`${base}/?name=${encodeURIComponent("<script>x</script>")}`)).text();
    assert.match(body, /Hello &lt;script&gt;x&lt;\/script&gt;/);
    assert.ok(!body.includes("<script>"));
    assert.equal((await fetch(`${base}/other`)).status, 404);
  } finally {
    server.close();
  }
});
