// Checks the script of `obfuscate_script` (ObfuscateMode::Script) in real browsers.
// Usage: node bench/wasm-runtimes/obfuscate.mjs [chromium|firefox|webkit|ladybird|all] [pages-dir]
// Without pages-dir the pages are written by `cargo run -p twig-rs --example obfuscate_pages`.
// Chromium, Firefox and WebKit come from the Playwright cache or $BROWSER_<NAME> and get the pages
// through page.route (no HTTP server). Ladybird has no Playwright driver: its WebDriver server is
// started from the podman image $LADYBIRD_IMAGE (default localhost/twig-bench-ladybird:latest), or
// $LADYBIRD_WEBDRIVER names a running one; it reads the pages from a server on 127.0.0.1.
// Prints one line per browser and exits 1 when a check failed.
import { readFileSync, readdirSync, existsSync, mkdtempSync } from "node:fs";
import { join, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { homedir, tmpdir } from "node:os";
import { spawn, spawnSync } from "node:child_process";
import { createServer } from "node:http";
import { chromium, firefox, webkit } from "playwright-core";

const root = join(dirname(fileURLToPath(import.meta.url)), "../..");
const want = process.argv[2] ?? "all";
let pages = process.argv[3];
if (!pages) {
  pages = mkdtempSync(join(tmpdir(), "twig-obfuscate-"));
  const built = spawnSync("cargo", ["run", "-q", "-p", "twig-rs", "--example", "obfuscate_pages", "--", pages], { cwd: root, stdio: ["ignore", "ignore", "inherit"] });
  if (built.status !== 0) { console.error("could not write the test pages"); process.exit(2); }
}
const NONCE = readFileSync(join(pages, "nonce.txt"), "utf8");
const SCRIPT = /<script[^>]*>([\s\S]*)<\/script>/.exec(readFileSync(join(pages, "script.html"), "utf8"))[1];
const ORIGIN = "http://obfuscate.test";

// The same answers for page.route and for the HTTP server.
function respond(pathname) {
  const html = (file, csp) => ({ status: 200, headers: { "content-type": "text/html; charset=utf-8", ...(csp ? { "content-security-policy": csp } : {}) }, body: readFileSync(join(pages, file)) });
  switch (pathname) {
    case "/early.html": case "/late.html": case "/strict.html": case "/malformed.html": return html(pathname.slice(1));
    case "/nonce-ok.html": return html("nonce.html", `script-src 'nonce-${NONCE}'`);
    case "/nonce-bad.html": return html("nonce.html", "script-src 'nonce-bm90LXRoZS1ub25jZQ=='");
    default: return { status: 404, headers: { "content-type": "text/plain" }, body: "not found" };
  }
}

// Runs in the page: what became of every anchor.
const PROBE = `return (function(){var out=[];document.querySelectorAll('a[id]').forEach(function(a){out.push({id:a.id,href:a.getAttribute('href'),text:a.textContent,expectHref:a.getAttribute('data-expect-href'),expectText:a.getAttribute('data-expect-text'),none:a.hasAttribute('data-expect-none'),any:a.hasAttribute('data-expect-any')});});return {anchors:out,errors:window.__errors||null,state:window.__state||null,ready:document.readyState};})()`;
const INJECT = `var s=document.createElement('script');s.textContent=arguments[0];document.head.appendChild(s);return document.readyState;`;

// Anchors that are not what their data-expect-* attribute says.
function wrong(probe, pick = () => true) {
  const bad = [];
  for (const a of probe.anchors.filter(pick)) {
    if (a.any) continue;
    if (a.none) { if (a.href !== null) bad.push(`${a.id}: href ${JSON.stringify(a.href)}, expected none`); continue; }
    if (a.href !== a.expectHref) bad.push(`${a.id}: href ${JSON.stringify(a.href)}, expected ${JSON.stringify(a.expectHref)}`);
    if (a.expectText !== null && a.text !== a.expectText) bad.push(`${a.id}: text ${JSON.stringify(a.text)}, expected ${JSON.stringify(a.expectText)}`);
  }
  return bad;
}
const hostile = (a) => a.none || a.id.startsWith("tampered-");

// `driver`: open(path) loads a page and waits for its load event, probe() and inject(code) run in
// it, errors() returns and clears what the browser itself reported (null when it cannot say).
async function checks(driver) {
  const result = {};
  const browserErrors = [];
  const note = async (page, probe) => {
    for (const e of probe.errors ?? []) browserErrors.push(`${page}: ${e}`);
    for (const e of (await driver.errors()) ?? []) browserErrors.push(`${page}: ${e}`);
  };

  await driver.open("/early.html");
  const early = await driver.probe();
  await note("early", early);
  if (early.anchors.length === 0) throw new Error("early.html has no anchors");
  const restored = wrong(early, (a) => !hostile(a));
  result.restore = restored.length ? { fail: restored } : { ok: true };

  await driver.open("/strict.html");
  const strict = await driver.probe();
  await note("strict", strict);
  const schemes = [...wrong(early, hostile), ...wrong(strict).map((m) => `strict ${m}`)];
  result.schemes = schemes.length ? { fail: schemes } : { ok: true };

  await driver.open("/late.html");
  const before = await driver.probe();
  const untouched = before.anchors.filter((a) => a.href !== null).map((a) => `late ${a.id}: has href before the script ran`);
  const readyAtInject = await driver.inject(SCRIPT);
  const late = await driver.probe();
  await note("late", late);
  const ready = [...untouched, ...wrong(late).map((m) => `late ${m}`)];
  if (early.state !== "loading") ready.push(`early: head script saw readyState ${early.state}, expected loading`);
  if (readyAtInject === "loading") ready.push("late: document was still loading when the script was injected");
  result.readyState = ready.length ? { fail: ready } : { ok: true };

  await driver.open("/nonce-ok.html");
  const nonceOk = await driver.probe();
  await note("nonce-ok", nonceOk);
  await driver.open("/nonce-bad.html");
  const nonceBad = await driver.probe();
  await driver.errors(); // the refusal is reported as an error; that one is wanted
  const nonce = wrong(nonceOk).map((m) => `matching nonce ${m}`);
  const ran = nonceBad.anchors.filter((a) => a.href !== null).map((a) => a.id);
  if (ran.length && driver.cspOptional) result.nonce = nonce.length ? { fail: nonce } : { skip: "this browser does not enforce the script-src nonce policy; the script runs with the matching nonce" };
  else {
    if (ran.length) nonce.push(`wrong nonce: script ran anyway (${ran.join(", ")})`);
    result.nonce = nonce.length ? { fail: nonce } : { ok: true };
  }

  result.errors = browserErrors.length ? { fail: browserErrors } : { ok: true };

  // Payloads the extension never emits. One of them must not keep the others from being restored.
  await driver.open("/malformed.html");
  const malformed = await driver.probe();
  const thrown = [...(malformed.errors ?? []), ...((await driver.errors()) ?? [])];
  const isolation = wrong(malformed);
  for (const e of thrown) isolation.push(`error: ${e}`);
  result.malformed = isolation.length ? { fail: isolation } : { ok: true };
  result.malformedSeen = Object.fromEntries(malformed.anchors.filter((a) => a.any).map((a) => [a.id, a.href]));
  return result;
}

const cache = process.env.PLAYWRIGHT_BROWSERS_PATH ?? join(homedir(), ".cache/ms-playwright");
const newest = (prefix, rel) => {
  const dirs = existsSync(cache) ? readdirSync(cache).filter((d) => d.startsWith(prefix)).sort((a, b) => parseInt(b.split("-").pop()) - parseInt(a.split("-").pop())) : [];
  for (const d of dirs) { const p = join(cache, d, rel); if (existsSync(p)) return p; }
};
const playwright = {
  chromium: { type: chromium, path: process.env.BROWSER_CHROMIUM ?? newest("chromium-", "chrome-linux64/chrome") },
  firefox: { type: firefox, path: process.env.BROWSER_FIREFOX ?? newest("firefox-", "firefox/firefox") },
  webkit: { type: webkit, path: process.env.BROWSER_WEBKIT ?? newest("webkit-", "pw_run.sh") },
};

async function runPlaywright(name) {
  const t = playwright[name];
  if (!t.path) return { skipped: "browser executable not found" };
  const env = { ...process.env, MOZ_DISABLE_CONTENT_SANDBOX: "1", MOZ_DISABLE_GMP_SANDBOX: "1", MOZ_DISABLE_RDD_SANDBOX: "1", MOZ_DISABLE_SOCKET_PROCESS_SANDBOX: "1" };
  const browser = await t.type.launch({ executablePath: t.path, headless: true, env, args: name === "chromium" ? ["--no-sandbox"] : [] });
  try {
    const page = await (await browser.newContext()).newPage();
    await page.route(`${ORIGIN}/**`, (route) => {
      const r = respond(new URL(route.request().url()).pathname);
      return route.fulfill({ status: r.status, headers: r.headers, body: r.body });
    });
    let seen = [];
    page.on("pageerror", (e) => seen.push(`pageerror ${e.message}`));
    page.on("console", (m) => { if (m.type() === "error") seen.push(`console ${m.text()}`); });
    const driver = {
      open: (path) => page.goto(`${ORIGIN}${path}`, { waitUntil: "load" }),
      probe: () => page.evaluate(`(function(){${PROBE}})()`),
      inject: (code) => page.evaluate(`(function(){${INJECT}}).apply(null, [${JSON.stringify(code)}])`),
      errors: async () => { const e = seen; seen = []; return e; },
    };
    return { version: browser.version(), ...(await checks(driver)) };
  } finally {
    await browser.close();
  }
}

const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

async function runLadybird() {
  const server = createServer((req, res) => {
    const r = respond(new URL(req.url, "http://127.0.0.1").pathname);
    res.writeHead(r.status, r.headers).end(r.body);
  });
  await new Promise((r) => server.listen(0, "127.0.0.1", r));
  const origin = `http://127.0.0.1:${server.address().port}`;
  let container = null;
  let base = process.env.LADYBIRD_WEBDRIVER;
  let tag = "";
  try {
    if (!base) {
      const image = process.env.LADYBIRD_IMAGE ?? "localhost/twig-bench-ladybird:latest";
      if (spawnSync("podman", ["image", "exists", image]).status !== 0) return { skipped: `podman image ${image} not found and LADYBIRD_WEBDRIVER not set` };
      const port = 4000 + (process.pid % 2000);
      container = `twig-obfuscate-ladybird-${process.pid}`;
      // Host network: the driver reaches the page server, and this process reaches the driver.
      spawn("podman", ["run", "--rm", "--network=host", "--name", container, image, "bash", "-c", `export XDG_RUNTIME_DIR=/tmp/run; mkdir -p "$XDG_RUNTIME_DIR"; exec "$LADYBIRD_DRIVER" --port ${port} --headless`], { stdio: "ignore" });
      tag = spawnSync("podman", ["run", "--rm", image, "printenv", "LADYBIRD_TAG"], { encoding: "utf8" }).stdout.trim();
      base = `http://127.0.0.1:${port}`;
    }
    const call = async (method, path, body) => {
      const res = await fetch(`${base}${path}`, { method, headers: { "content-type": "application/json" }, body: body === undefined ? undefined : JSON.stringify(body) });
      const json = await res.json();
      if (!res.ok) throw new Error(`WebDriver ${method} ${path}: ${JSON.stringify(json.value)}`);
      return json.value;
    };
    for (let i = 0; ; i++) {
      try { await call("GET", "/status"); break; } catch (e) { if (i > 100) throw new Error(`no WebDriver server at ${base}`); await sleep(200); }
    }
    const session = await call("POST", "/session", { capabilities: { alwaysMatch: {} } });
    const s = `/session/${session.sessionId}`;
    try {
      const exec = (script, args = []) => call("POST", `${s}/execute/sync`, { script, args });
      const driver = {
        cspOptional: true,
        open: (path) => call("POST", `${s}/url`, { url: `${origin}${path}` }),
        probe: () => exec(PROBE),
        inject: (code) => exec(INJECT, [code]),
        errors: async () => null, // WebDriver gives no console access; window.__errors is what there is
      };
      const caps = session.capabilities ?? {};
      return { version: tag ? `${tag} (browserVersion ${caps.browserVersion ?? "?"})` : `${caps.browserVersion ?? ""}`, ...(await checks(driver)) };
    } finally {
      await call("DELETE", s).catch(() => {});
    }
  } finally {
    if (container) spawnSync("podman", ["rm", "-f", container], { stdio: "ignore" });
    server.close();
  }
}

const all = ["chromium", "firefox", "webkit", "ladybird"];
const names = want === "all" ? all : [want];
const labels = { restore: "restore", schemes: "schemes", readyState: "readyState", nonce: "nonce", errors: "no errors", malformed: "malformed payloads" };
let failed = false;
for (const n of names) {
  let r;
  try { r = n === "ladybird" ? await runLadybird() : playwright[n] ? await runPlaywright(n) : { error: "unknown browser" }; } catch (e) { r = { error: String(e).split("\n").slice(0, 4).join(" | ") }; }
  if (r.error) { failed = true; console.log(`${n}: ERROR ${r.error}`); continue; }
  if (r.skipped) { if (want !== "all") failed = true; console.log(`${n}: SKIPPED ${r.skipped}`); continue; }
  const parts = [];
  const details = [];
  for (const [key, label] of Object.entries(labels)) {
    const c = r[key];
    if (c.ok) parts.push(`${label} ok`);
    else if (c.skip) { parts.push(`${label} SKIPPED`); details.push(`  ${label}: ${c.skip}`); }
    else { failed = true; parts.push(`${label} FAILED`); for (const m of c.fail) details.push(`  ${label}: ${m}`); }
  }
  console.log(`${n} ${r.version}: ${parts.join(", ")}`);
  for (const d of details) console.log(d);
  console.log(`  malformed payloads became: ${JSON.stringify(r.malformedSeen)}`);
}
process.exit(failed ? 1 : 0);
