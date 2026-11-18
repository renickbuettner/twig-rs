#!/usr/bin/env python3
"""Runs the twig-wasm benchmark in Ladybird (headless, via ladybird-driver / WebDriver). Runs inside the container.

Usage: run.py timing <secs>  |  run.py mem <size> <iters>
Prints exactly one JSON line on stdout (diagnostics go to stderr). The repo is read from $REPO (default /repo).
"""
import http.client, json, os, socket, subprocess, sys, tempfile, threading, time
from pathlib import Path

REPO = Path(os.environ.get("REPO", "/repo"))
DRIVER = os.environ.get("LADYBIRD_DRIVER", "/ladybird/Build/release/bin/ladybird-driver")
ORIGIN = "https://bench.example"
MIME = {".js": "text/javascript", ".mjs": "text/javascript", ".wasm": "application/wasm", ".json": "application/json",
        ".html": "text/html", ".twig": "text/plain"}

PAGE = """<!doctype html><meta charset="utf-8"><title>twig bench</title>
<script type="module">
import { createTwig } from "/packages/twig-wasm/src/index.js";
import { runCore } from "/bench/wasm-runtimes/core.js";
import { runMemory } from "/bench/wasm-runtimes/mem-core.js";
window.__result = null;
const load = async () => (await fetch("/bundle.json")).json();
const finish = (p) => p.then((r) => { window.__result = { ok: r }; }, (e) => { window.__result = { err: String(e && e.stack || e) }; });
window.runMem = (size, iters) => finish(load().then(({ templates, data }) => runMemory({
  createTwig, templates, data, size, iters,
  probe: () => ({ js_heap_mb: performance.memory ? performance.memory.usedJSHeapSize / 1048576 : null }),
})));
window.run = (secs) => finish(load().then(({ templates, data }) => runCore({ createTwig, templates, data, secs })));
window.ready = true;
</script>"""


def log(*a):
    print(*a, file=sys.stderr, flush=True)


def proc_mem(skip):
    rss = pss = n = 0
    for d in os.listdir("/proc"):
        if not d.isdigit() or int(d) in skip:
            continue
        try:
            t = Path(f"/proc/{d}/smaps_rollup").read_text()
        except OSError:
            continue
        r = p = None
        for line in t.splitlines():
            if line.startswith("Rss:"):
                r = int(line.split()[1])
            elif line.startswith("Pss:"):
                p = int(line.split()[1])
        if r is not None:
            rss += r; pss += p or 0; n += 1
    return {"rss_mb": rss / 1024, "pss_mb": pss / 1024, "processes": n}


def build_resource_map(tmp):
    files = {"/index.html": (None, "text/html")}
    def add(base, rel_root):
        for p in sorted(base.rglob("*")):
            if p.is_file():
                files["/" + p.relative_to(REPO).as_posix()] = (p, MIME.get(p.suffix, "application/octet-stream"))
    add(REPO / "packages/twig-wasm/src", REPO)
    add(REPO / "packages/twig-wasm/dist/default", REPO)
    for p in sorted((REPO / "bench/wasm-runtimes").glob("*.js")):
        files["/" + p.relative_to(REPO).as_posix()] = (p, "text/javascript")
    tpl_root = REPO / "examples/complex-layout/templates"
    templates = {p.relative_to(tpl_root).as_posix(): p.read_text("utf-8") for p in sorted(tpl_root.rglob("*.twig"))}
    data = {s: json.loads((REPO / f"examples/complex-layout/data/{s}.json").read_text("utf-8")) for s in ("small", "medium", "large")}
    (tmp / "index.html").write_text(PAGE, "utf-8")
    (tmp / "bundle.json").write_text(json.dumps({"templates": templates, "data": data}), "utf-8")
    subs = [{"url": f"{ORIGIN}/index.html", "file": str(tmp / "index.html"), "content_type": "text/html"},
            {"url": f"{ORIGIN}/bundle.json", "file": str(tmp / "bundle.json"), "content_type": "application/json"}]
    for url, (p, ct) in files.items():
        if p is not None:
            subs.append({"url": ORIGIN + url, "file": str(p), "content_type": ct})
    (tmp / "resources.json").write_text(json.dumps({"substitutions": subs}), "utf-8")
    return tmp / "resources.json"


class Driver:
    def __init__(self, port):
        self.port = port

    def req(self, method, path, body=None, timeout=900):
        c = http.client.HTTPConnection("127.0.0.1", self.port, timeout=timeout)
        try:
            c.request(method, path, body=json.dumps(body) if body is not None else None,
                      headers={"Content-Type": "application/json"})
            r = c.getresponse()
            payload = json.loads(r.read())
            if r.status != 200:
                raise RuntimeError(f"{method} {path}: {r.status}: {payload}")
            return payload["value"]
        finally:
            c.close()


def main():
    mode = sys.argv[1] if len(sys.argv) > 1 else "timing"
    secs = float(sys.argv[2]) if mode == "timing" and len(sys.argv) > 2 else 3
    size = sys.argv[2] if mode == "mem" and len(sys.argv) > 2 else "medium"
    iters = int(sys.argv[3]) if mode == "mem" and len(sys.argv) > 3 else 200
    with socket.socket() as s:
        s.bind(("127.0.0.1", 0))
        port = s.getsockname()[1]
    me = {os.getpid(), 1}
    with tempfile.TemporaryDirectory(prefix="lb-bench-") as t:
        tmp = Path(t)
        rmap = build_resource_map(tmp)
        # --no-sandbox style flags are not needed: the browser helpers run unsandboxed on Linux.
        extra = os.environ.get("LADYBIRD_DRIVER_ARGS", "").split()
        xdg = tmp / "xdg"; xdg.mkdir(mode=0o700)  # the driver fails with EACCES creating its default /tmp/runtime_<uid>
        env = {**os.environ, "XDG_RUNTIME_DIR": str(xdg)}
        proc = subprocess.Popen([DRIVER, "--headless", "--listen-address", "127.0.0.1", "--port", str(port),
                                 "--resource-map", str(rmap), *extra],
                                env=env, stdout=open(tmp / "driver.log", "w"), stderr=subprocess.STDOUT)
        d = Driver(port)
        sess = None
        try:
            deadline = time.monotonic() + 60
            while True:
                if proc.poll() is not None:
                    raise RuntimeError("driver exited: " + (tmp / "driver.log").read_text()[-800:])
                try:
                    socket.create_connection(("127.0.0.1", port), timeout=0.2).close(); break
                except OSError:
                    if time.monotonic() > deadline:
                        raise RuntimeError("driver did not start")
                    time.sleep(0.05)
            created = d.req("POST", "/session", {"capabilities": {"alwaysMatch": {"ladybird:headless": True}}})
            sess = created["sessionId"]
            ep = f"/session/{sess}"
            bv = (created.get("capabilities") or {}).get("browserVersion") or "unknown"
            version = f"{os.environ.get('LADYBIRD_TAG', 'unknown')} (browserVersion {bv})"
            d.req("POST", ep + "/timeouts", {"pageLoad": 60000, "script": 900000})
            d.req("POST", ep + "/url", {"url": ORIGIN + "/index.html"})
            end = time.monotonic() + 60
            while not d.req("POST", ep + "/execute/sync", {"script": "return window.ready === true;", "args": []}):
                if time.monotonic() > end:
                    raise RuntimeError("page never became ready (module script failed?)")
                time.sleep(0.2)
            out = {"runtime": "ladybird", "version": version, "engine": "LibJS"}
            if mode == "mem":
                time.sleep(1.5)
                base = proc_mem(me); peak = [base]; stop = threading.Event()
                def sampler():
                    while not stop.wait(0.1):
                        m = proc_mem(me)
                        if m["rss_mb"] > peak[0]["rss_mb"]:
                            peak[0] = m
                th = threading.Thread(target=sampler, daemon=True); th.start()
                d.req("POST", ep + "/execute/sync", {"script": "window.runMem(arguments[0], arguments[1]); return true;", "args": [size, iters]})
            else:
                d.req("POST", ep + "/execute/sync", {"script": "window.run(arguments[0]); return true;", "args": [secs]})
            while True:
                r = d.req("POST", ep + "/execute/sync", {"script": "return window.__result ? JSON.stringify(window.__result) : null;", "args": []})
                if r:
                    r = json.loads(r); break
                time.sleep(0.5)
            if "err" in r:
                raise RuntimeError("page error: " + r["err"])
            if mode == "mem":
                stop.set(); th.join(); time.sleep(0.5)
                out.update(size=size, **r["ok"], baseline=base, peak=peak[0], end=proc_mem(me))
            else:
                out.update(r["ok"])
            print(json.dumps(out))
        except Exception as e:
            log("driver log tail:", (tmp / "driver.log").read_text()[-1500:] if (tmp / "driver.log").exists() else "")
            print(json.dumps({"runtime": "ladybird", "engine": "LibJS", "error": str(e)[:600]}))
            sys.exit(1)
        finally:
            try:
                if sess:
                    d.req("DELETE", f"/session/{sess}", timeout=30)
            except Exception:
                pass
            proc.terminate()
            try:
                proc.wait(10)
            except subprocess.TimeoutExpired:
                proc.kill()


if __name__ == "__main__":
    main()
