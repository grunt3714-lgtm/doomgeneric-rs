#!/usr/bin/env python3
"""Regression guard (TAP). Top-level required check.

For each category in LABELS: if port/SUPPORTED lists it, run a fixed set of
cases (seed "regress") through the C reference and the port and require
identical traces; otherwise report the test as skipped. A category that
passed once can never be dropped again: the board fails a PR that skips a
test that passed before.
"""

import filecmp
import os
import shutil
import subprocess
import sys
import tempfile

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SWARM = os.path.join(ROOT, "scripts", "swarm")
sys.path.insert(0, SWARM)
import build  # noqa: E402

# label: (generator category, trace filter, number of cases)
LABELS = [
    ("wad", "wad", "all", 4),
    ("math", "math", "all", 4),
    ("title", "title", "all", 4),
    ("menu", "menu", "all", 4),
    ("demo-state", "demo", "state", 2),
    ("demo-sound", "demo", "sound", 2),
    ("demo-video", "demo", "video", 2),
    ("play-state", "play", "state", 3),
    ("play-sound", "play", "sound", 3),
    ("play-video", "play", "video", 3),
    ("save", "save", "all", 3),
    ("finale", "finale", "all", 2),
]


def supported():
    path = os.path.join(ROOT, "port", "SUPPORTED")
    out = set()
    if os.path.exists(path):
        for line in open(path):
            line = line.split("#", 1)[0].strip()
            if line:
                out.add(line)
    return out


def main():
    claimed = supported()
    unknown = sorted(claimed - {l[0] for l in LABELS})
    print("1..%d" % (len(LABELS) + 1))
    n = 1
    if unknown:
        print("not ok 1 - port/SUPPORTED names only known categories # unknown: %s" % " ".join(unknown))
    else:
        print("ok 1 - port/SUPPORTED names only known categories")
    tmp = tempfile.mkdtemp(prefix="regress-", dir=build.scratch_root())
    try:
        for label, cat, filt, count in LABELS:
            n += 1
            name = "regress/" + label
            if label not in claimed:
                print("ok %d - %s # SKIP not claimed in port/SUPPORTED" % (n, name))
                continue
            d = os.path.join(tmp, label)
            env = dict(os.environ, SWARM_SEED="regress", SWARM_OUT=os.path.join(d, "cases"))
            subprocess.check_call([sys.executable, os.path.join(SWARM, "gen.py"), cat, str(count)], env=env)
            env["SWARM_CASES"] = os.path.join(d, "cases")
            ok = True
            try:
                for side in ("ref", "port"):
                    env["SWARM_OUT"] = os.path.join(d, side)
                    subprocess.check_call([sys.executable, os.path.join(SWARM, "run.py"), side, filt],
                                          env=env, stdout=sys.stderr)
            except subprocess.CalledProcessError:
                ok = False
            bad = []
            if ok:
                for f in sorted(os.listdir(os.path.join(d, "ref"))):
                    if not filecmp.cmp(os.path.join(d, "ref", f), os.path.join(d, "port", f), shallow=False):
                        bad.append(f)
            if ok and not bad:
                print("ok %d - %s" % (n, name))
            else:
                print("not ok %d - %s # %s" % (n, name, "differs: " + " ".join(bad) if ok else "run failed"))
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
