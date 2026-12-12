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
import run as swarm_run  # noqa: E402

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


def guard_test():
    """The run.py guard: a case left without an output file fails the run."""
    tmp = tempfile.mkdtemp(prefix="regress-guard-", dir=build.scratch_root())
    try:
        cases = os.path.join(tmp, "cases")
        os.makedirs(cases)
        for name in ("case-000.case", "case-001.case"):
            with open(os.path.join(cases, name), "w") as f:
                f.write("")
        saved = (dict(os.environ), list(sys.argv), swarm_run.run_one, build.port)
        os.environ["SWARM_CASES"] = cases
        os.environ["SWARM_OUT"] = os.path.join(tmp, "out")
        sys.argv = ["run.py", "port", "all"]
        build.port = lambda: "dummy-binary"
        try:
            def skipper(binary, case_path, out_path, keep, scratch):
                if os.path.basename(case_path) == "case-001.case":
                    return 0
                with open(out_path, "w") as f:
                    f.write("trace\n")
                return 0

            def writer(binary, case_path, out_path, keep, scratch):
                with open(out_path, "w") as f:
                    f.write("trace\n")
                return 0

            swarm_run.run_one = skipper
            try:
                swarm_run.main()
                return "the guard did not fire on the missing output"
            except SystemExit as e:
                msg = str(e.code if e.code is not None else "")
                if "no port output" not in msg or "case-001.case" not in msg:
                    return "unexpected exit: %s" % msg
            swarm_run.run_one = writer
            try:
                swarm_run.main()
            except SystemExit as e:
                return "the guard fired with every output present: %s" % (e.code,)
            return None
        finally:
            env, argv, run_one, port = saved
            os.environ.clear()
            os.environ.update(env)
            sys.argv[:] = argv
            swarm_run.run_one = run_one
            build.port = port
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def finale_naming_test():
    """The diff-finale fault class: the generator names each case
    finale-NNN.case and the reference side writes exactly one
    <case>.case.out per case, holding a real trace."""
    tmp = tempfile.mkdtemp(prefix="regress-finale-", dir=build.scratch_root())
    try:
        cases = os.path.join(tmp, "cases")
        env = dict(os.environ, SWARM_SEED="finale-naming", SWARM_OUT=cases)
        subprocess.check_call([sys.executable, os.path.join(SWARM, "gen.py"), "finale", "2"], env=env)
        names = sorted(os.listdir(cases))
        want = ["finale-000.case", "finale-001.case"]
        if names != want:
            return "the generator named the cases %s, expected %s" % (" ".join(names), " ".join(want))
        env["SWARM_CASES"] = cases
        env["SWARM_OUT"] = os.path.join(tmp, "out")
        try:
            subprocess.check_call([sys.executable, os.path.join(SWARM, "run.py"), "ref", "all"],
                                  env=env, stdout=sys.stderr)
        except subprocess.CalledProcessError as e:
            return "the reference side failed on the generated cases: %s" % e
        for name in want:
            path = os.path.join(tmp, "out", name + ".out")
            if not os.path.exists(path):
                return "the reference wrote no %s.out" % name
            if os.path.getsize(path) == 0:
                return "the reference left %s.out empty" % name
        return None
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


def main():
    claimed = supported()
    unknown = sorted(claimed - {l[0] for l in LABELS})
    print("1..%d" % (len(LABELS) + 3))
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
    n += 1
    err = guard_test()
    if err is None:
        print("ok %d - run.py fails when a case has no output file" % n)
    else:
        print("not ok %d - run.py fails when a case has no output file # %s" % (n, err))
    n += 1
    err = finale_naming_test()
    if err is None:
        print("ok %d - finale cases are named finale-NNN.case and the reference writes <case>.case.out" % n)
    else:
        print("not ok %d - finale cases are named finale-NNN.case and the reference writes <case>.case.out # %s" % (n, err))


if __name__ == "__main__":
    main()
