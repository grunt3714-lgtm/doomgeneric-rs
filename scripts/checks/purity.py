#!/usr/bin/env python3
"""Port rules (TAP). Top-level required check.

The port (port/, the engine and the headless runner) must be safe Rust with
no C: every crate forbids unsafe code, nothing outside the workspace is a
dependency, there are no build scripts, no extern blocks and no linking
attributes, it builds offline, and its own tests pass. The playable app
(app/) is not part of port/ and is not held to these rules.
"""

import json
import os
import re
import subprocess
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
PORT = os.path.join(ROOT, "port")
sys.path.insert(0, os.path.join(ROOT, "scripts", "swarm"))
import build  # noqa: E402

results = []


def test(name, ok, why=""):
    results.append((ok, name, why))


def cargo_env():
    env = dict(os.environ)
    scratch = build.scratch_root()
    home = env.get("CARGO_HOME")
    if not home or not build._writable(home):
        env["CARGO_HOME"] = os.path.join(scratch, "cargo-home")
    target = os.path.join(PORT, "target")
    if not build._writable(target):
        target = os.path.join(scratch, "port-target")
    env["CARGO_TARGET_DIR"] = target
    return env


def strip_comments(src):
    src = re.sub(r"/\*.*?\*/", " ", src, flags=re.S)
    src = re.sub(r"//[^\n]*", " ", src)
    src = re.sub(r'"(\\.|[^"\\])*"', '""', src)
    return src


def main():
    env = cargo_env()
    r = subprocess.run(["cargo", "metadata", "--offline", "--locked", "--format-version", "1"],
                       cwd=PORT, env=env, capture_output=True, text=True)
    test("cargo metadata reads the workspace offline", r.returncode == 0, r.stderr.strip()[-200:])
    meta = json.loads(r.stdout) if r.returncode == 0 else {"packages": [], "workspace_members": []}
    members = set(meta["workspace_members"])

    outside = [p["name"] for p in meta["packages"] if p["id"] not in members]
    test("no dependencies outside the workspace", not outside, " ".join(outside))

    roots, scripts, links = [], [], []
    for p in meta["packages"]:
        if p["id"] not in members:
            continue
        if p.get("links"):
            links.append(p["name"])
        for t in p["targets"]:
            if "custom-build" in t["kind"]:
                scripts.append(p["name"])
            else:
                roots.append(t["src_path"])
    test("no build scripts", not scripts, " ".join(scripts))
    test("no `links` keys", not links, " ".join(links))

    missing = []
    for path in roots:
        src = strip_comments(open(path, encoding="utf-8").read())
        if not re.search(r"#!\s*\[\s*forbid\s*\(\s*unsafe_code\s*\)\s*\]", src):
            missing.append(os.path.relpath(path, ROOT))
    test("every crate root has #![forbid(unsafe_code)]", not missing and bool(roots), " ".join(missing))

    bad = []
    for dirpath, dirs, files in os.walk(PORT):
        dirs[:] = [d for d in dirs if d != "target" and not d.startswith(".")]
        for f in files:
            if not f.endswith(".rs"):
                continue
            path = os.path.join(dirpath, f)
            src = strip_comments(open(path, encoding="utf-8").read())
            for pat in (r"\bunsafe\b", r"\bextern\s*\"", r"\bextern\s*\{", r"#\s*\[\s*link\b",
                        r"\bno_mangle\b", r"\bglobal_asm!", r"\basm!", r"\bexport_name\b",
                        r"\blink_section\b", r"\bffi\b"):
                if re.search(pat, src):
                    bad.append("%s:%s" % (os.path.relpath(path, ROOT), pat))
    test("no unsafe, extern, link, asm or ffi in port sources", not bad, " ".join(bad[:5]))

    r = subprocess.run(["cargo", "build", "--release", "--offline", "--locked", "--workspace"],
                       cwd=PORT, env=env, capture_output=True, text=True)
    test("the port builds (release, offline)", r.returncode == 0, r.stderr.strip()[-300:])
    r = subprocess.run(["cargo", "test", "--release", "--offline", "--locked", "--workspace", "-q"],
                       cwd=PORT, env=env, capture_output=True, text=True)
    test("the port's own tests pass", r.returncode == 0, (r.stdout + r.stderr).strip()[-300:])

    print("1..%d" % len(results))
    for i, (ok, name, why) in enumerate(results, 1):
        line = "%s %d - %s" % ("ok" if ok else "not ok", i, name)
        if not ok and why:
            line += " # " + why.replace("\n", " ")
        print(line)


if __name__ == "__main__":
    main()
