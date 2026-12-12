#!/usr/bin/env python3
"""Runs the C reference or the Rust port on every case and writes traces.

    python3 scripts/swarm/run.py ref|port FILTER

Cases: every *.case file in $SWARM_CASES (default ./cases).
Output: $SWARM_OUT/<case name>.out, the case file's whole name with .out appended
(default ./out-ref or ./out-port); 001.case gives 001.case.out.

FILTER picks which trace lines are compared (ref/HARNESS.md):
  all    every line
  state  S (game state), E and G lines
  sound  A (sound and music) lines
  video  V (frames) and T (window title) lines
wad and math cases always keep every line.

If the port says a mode is not implemented (exit code 3), its output for
that case is the single line "unimplemented", which never matches.
"""

import os
import shutil
import subprocess
import sys
import tempfile

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import build  # noqa: E402

CASE_TIMEOUT_S = 600

KEEP = {"all": None, "state": ("S", "E", "G"), "sound": ("A",), "video": ("V", "T")}


def mode_of(case_path):
    with open(case_path) as f:
        for line in f:
            p = line.split()
            if p and p[0] == "mode":
                return p[1]
    return "run"


def run_one(binary, case_path, out_path, keep, scratch):
    mode = mode_of(case_path)
    raw = os.path.join(scratch, "trace")
    work = os.path.join(scratch, "work")
    if os.path.exists(work):
        shutil.rmtree(work)
    os.makedirs(work)
    if os.path.exists(raw):
        os.remove(raw)
    cmd = [binary, mode, case_path, raw] + ([work] if mode == "run" else [])
    with open(os.devnull, "w") as null:
        try:
            rc = subprocess.call(cmd, stdout=null, stderr=null, timeout=CASE_TIMEOUT_S)
        except subprocess.TimeoutExpired:
            rc = None
    if rc is None:
        lines = ["timed out after %d s" % CASE_TIMEOUT_S]
    elif rc == 3:
        lines = ["unimplemented"]
    elif not os.path.exists(raw):
        lines = ["no trace (exit code %d)" % rc]
    else:
        with open(raw, encoding="latin-1") as f:
            lines = f.read().splitlines()
        if keep is not None and mode == "run":
            lines = [l for l in lines if l.split(" ", 1)[0] in keep]
    with open(out_path, "w", encoding="latin-1") as f:
        f.write("\n".join(lines) + "\n")
    return rc


def main():
    if len(sys.argv) != 3 or sys.argv[1] not in ("ref", "port") or sys.argv[2] not in KEEP:
        sys.exit("usage: run.py ref|port all|state|sound|video")
    side, filt = sys.argv[1], sys.argv[2]
    cases = os.environ.get("SWARM_CASES") or "cases"
    if not os.path.isdir(cases):
        sys.exit("run.py: $SWARM_CASES is not a directory: %s" % cases)
    cases = os.path.abspath(cases)
    out = os.path.abspath(os.environ.get("SWARM_OUT") or ("out-" + side))
    os.makedirs(out, exist_ok=True)
    binary = build.reference() if side == "ref" else build.port()
    scratch = tempfile.mkdtemp(prefix="doomrun-", dir=build.scratch_root())
    hung = []
    broken = []
    ran = 0
    try:
        for name in sorted(os.listdir(cases)):
            if not name.endswith(".case"):
                continue
            ran += 1
            rc = run_one(binary, os.path.join(cases, name),
                         os.path.join(out, name + ".out"), KEEP[filt], scratch)
            if rc is None:
                hung.append(name)
            elif rc == 3 and side == "ref":
                broken.append(name)
    finally:
        shutil.rmtree(scratch, ignore_errors=True)
    if ran == 0:
        sys.exit("run.py: no *.case files in %s; run the generator first" % cases)
    # Every case must leave an output file behind, on both sides; a case with
    # no output would otherwise pass silently and surface only as a missing
    # trace in the verifier. Fail loudly and name the cases.
    missing = [name for name in sorted(os.listdir(cases))
               if name.endswith(".case")
               and not os.path.exists(os.path.join(out, name + ".out"))]
    if missing:
        sys.exit("run.py: no %s output for %s in %s" % (side, " ".join(missing), out))
    # The reference never hangs on generated cases; if it does, that is a
    # fault of the generator (the project's), not of the PR: fail loudly.
    if side == "ref" and hung:
        sys.exit("run.py: the C reference timed out on " + " ".join(hung))
    # The reference implements every mode, so exit code 3 from it means the
    # binary is wrong; both sides printing "unimplemented" would match
    # vacuously, so fail loudly instead of passing.
    if broken:
        sys.exit("run.py: the C reference reported unimplemented on " + " ".join(broken))


if __name__ == "__main__":
    main()
