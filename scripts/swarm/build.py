#!/usr/bin/env python3
"""Builds (or finds) the two programs the checks compare.

    python3 scripts/swarm/build.py ref       prints the path of doomref
    python3 scripts/swarm/build.py port      prints the path of doom-headless
    python3 scripts/swarm/build.py ref-hash  prints the hash of the reference sources

The container image has doomref prebuilt in /opt/doomref, stamped with the
hash of the sources it was built from. It is used only if that hash equals
the hash of ref/ in this tree; otherwise doomref is built from ref/ here.
"""

import hashlib
import os
import subprocess
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
PREBUILT = "/opt/doomref"


def _writable(d):
    try:
        os.makedirs(d, exist_ok=True)
        probe = os.path.join(d, ".probe-%d" % os.getpid())
        open(probe, "w").close()
        os.remove(probe)
        return True
    except OSError:
        return False


def scratch_root():
    for d in (os.environ.get("TMPDIR"), "/tmp", os.path.join(ROOT, ".swarm-tmp")):
        if d and _writable(d):
            return d
    sys.exit("no writable scratch directory")


def ref_files():
    out = []
    src = os.path.join(ROOT, "ref", "doomgeneric", "doomgeneric")
    for n in sorted(os.listdir(src)):
        if n.endswith((".c", ".h")):
            out.append(os.path.join(src, n))
    h = os.path.join(ROOT, "ref", "harness")
    for n in ("harness.c", "wrap_p_saveg.c", "wrap_z_zone.c", "Makefile", os.path.join("stub", "SDL_mixer.h")):
        out.append(os.path.join(h, n))
    return out


def ref_hash():
    h = hashlib.sha256()
    for p in ref_files():
        h.update(os.path.relpath(p, ROOT).encode() + b"\0")
        with open(p, "rb") as f:
            h.update(f.read())
        h.update(b"\0")
    return h.hexdigest()


def reference():
    want = ref_hash()
    stamp = os.path.join(PREBUILT, "SOURCE_SHA256")
    if os.path.exists(stamp) and open(stamp).read().strip() == want:
        return os.path.join(PREBUILT, "doomref")
    out = os.path.join(scratch_root(), "doomref-" + want[:16])
    binary = os.path.join(out, "doomref")
    if not os.path.exists(binary):
        subprocess.check_call(["make", "-s", "-j%d" % (os.cpu_count() or 2), "OUT=" + out],
                              cwd=os.path.join(ROOT, "ref", "harness"),
                              stdout=sys.stderr)
    return binary


def port():
    env = dict(os.environ)
    scratch = scratch_root()
    home = env.get("CARGO_HOME")
    if not home or not _writable(home):
        env["CARGO_HOME"] = os.path.join(scratch, "cargo-home")
    target = os.path.join(ROOT, "port", "target")
    if not _writable(target):
        target = os.path.join(scratch, "port-target")
    env["CARGO_TARGET_DIR"] = target
    subprocess.check_call(["cargo", "build", "--release", "--offline", "--locked", "--quiet",
                           "-p", "doom-headless"],
                          cwd=os.path.join(ROOT, "port"), env=env, stdout=sys.stderr)
    return os.path.join(target, "release", "doom-headless")


if __name__ == "__main__":
    what = sys.argv[1] if len(sys.argv) == 2 else ""
    if what == "ref":
        print(reference())
    elif what == "port":
        print(port())
    elif what == "ref-hash":
        print(ref_hash())
    else:
        sys.exit("usage: build.py ref|port|ref-hash")
