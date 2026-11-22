#!/usr/bin/env python3
"""Aggregate raw per-run JSON files (<variant>.<cache>.<scenario>.<size>.json) into results JSON.

Usage: aggregate.py RAWDIR OUT.json   -- schema documented in docs/benchmarks.md
"""
import datetime
import glob
import json
import os
import platform
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(HERE)
EX = os.path.join(ROOT, "examples", "complex-layout")


def sh(cmd, cwd=None):
    try:
        return subprocess.run(cmd, shell=True, capture_output=True, text=True, cwd=cwd).stdout.strip()
    except Exception:
        return ""


def cpu_model():
    for line in open("/proc/cpuinfo"):
        if line.startswith("model name"):
            return line.split(":", 1)[1].strip()
    return platform.processor()


def read(path):
    try:
        return open(path).read().strip()
    except OSError:
        return None


def environment():
    info = sh(
        f"cd {ROOT} && podman run --rm -v \"$({HERE}/twig-dir.sh):/twig:ro,z\" docker.io/library/php:8.5-cli "
        "php -r 'echo PHP_VERSION, \"|\", phpversion(\"Zend OPcache\"), \"|\", PHP_OS, \"|\", ini_get(\"precision\");'"
    )
    pv = (info.split("|") + ["", "", "", ""])[:4]
    twig_ver = sh(
        f"cd {ROOT} && podman run --rm -v \"$({HERE}/twig-dir.sh):/twig:ro,z\" "
        f"-v {ROOT}/tools/php-oracle/vendor-autoload.php:/twig/vendor-autoload.php:ro,z "
        "docker.io/library/php:8.5-cli php -r 'require \"/twig/vendor-autoload.php\"; echo Twig\\Environment::VERSION;'"
    )
    twig_dir = sh(f"{HERE}/twig-dir.sh")
    mem_kb = int(re.search(r"MemTotal:\s+(\d+)", open("/proc/meminfo").read()).group(1))
    return {
        "cpu_model": cpu_model(),
        "logical_cpus": os.cpu_count(),
        "memory_mib": mem_kb // 1024,
        "kernel": platform.release(),
        "cpu_governor": read("/sys/devices/system/cpu/cpu0/cpufreq/scaling_governor"),
        "podman": sh("podman --version"),
        "php_image": "docker.io/library/php:8.5-cli",
        "php_image_id": sh("podman image inspect docker.io/library/php:8.5-cli --format '{{.Id}}'"),
        "php_version": pv[0],
        "opcache_version": pv[1],
        "php_precision_ini": pv[3],
        "twig_version": twig_ver,
        "twig_commit": sh(f"git -C {twig_dir} rev-parse HEAD"),
        "rustc": sh("rustc --version"),
        "cargo": sh("cargo --version"),
        "rust_profile": "release (opt-level=3, lto=thin, codegen-units=1)",
        "twig_rs_commit": sh(f"git -C {ROOT} rev-parse HEAD"),
        "twig_rs_dirty": bool(sh(f"git -C {ROOT} status --porcelain crates examples bench")),
        "harness": "built-in (hyperfine not used)",
    }


def main():
    raw, out = sys.argv[1], sys.argv[2]
    results = []
    for p in sorted(glob.glob(os.path.join(raw, "*.json"))):
        variant, cache, scenario, size, _ = os.path.basename(p).split(".")
        r = json.load(open(p))
        runtime = "php" if variant.startswith("php") else "rust"
        results.append({
            "runtime": runtime,
            "variant": "rust-release" if runtime == "rust" else variant,
            "twig_cache": cache,
            "scenario": scenario,
            "size": size,
            "n": r["n"],
            "min_ns": r["min_ns"],
            "median_ns": r["median_ns"],
            "p95_ns": r["p95_ns"],
            "mean_ns": r["mean_ns"],
            "output_bytes": r["output_bytes"],
            "throughput_mib_s": round(r["output_bytes"] / (r["median_ns"] / 1e9) / 1048576, 2),
            "samples_ns": r["samples_ns"],
        })
    idx = {(r["variant"], r["twig_cache"], r["scenario"], r["size"]): r for r in results}
    speed = []
    for r in results:
        if r["runtime"] != "php":
            continue
        rs = idx.get(("rust-release", "none", r["scenario"], r["size"]))
        if rs:
            speed.append({
                "scenario": r["scenario"], "size": r["size"], "php_variant": r["variant"],
                "twig_cache": r["twig_cache"], "php_median_ns": r["median_ns"], "rust_median_ns": rs["median_ns"],
                "speedup_median": round(r["median_ns"] / rs["median_ns"], 2),
                "speedup_min": round(r["min_ns"] / rs["min_ns"], 2),
            })
    data = {}
    for size in sorted({r["size"] for r in results}):
        f = os.path.join(EX, "data", size + ".json")
        d = json.load(open(f))
        data[size] = {"articles": len(d["articles"]), "input_bytes": os.path.getsize(f),
                      "output_bytes": next(r["output_bytes"] for r in results if r["size"] == size)}
    doc = {
        "schema_version": 1,
        "generated_at": datetime.datetime.now(datetime.timezone.utc).strftime("%Y-%m-%dT%H:%M:%SZ"),
        "environment": environment(),
        "data": data,
        "results": results,
        "speedups": speed,
    }
    os.makedirs(os.path.dirname(os.path.abspath(out)), exist_ok=True)
    with open(out, "w") as f:
        json.dump(doc, f, indent=1)
        f.write("\n")


if __name__ == "__main__":
    main()
