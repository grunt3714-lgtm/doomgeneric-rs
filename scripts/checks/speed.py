#!/usr/bin/env python3
"""Speed: the port must not be slower than the C reference (TAP).

Prints TAP: test 1 "traces match on the speed workload", test 2
"port_time_ratio <= 1.0", with the measured numbers as # diagnostics.
R = median port time / median reference time over 5 interleaved rounds of
a fixed workload (demo playback and gameplay cases from seed "speed"),
both built with release optimisation, on the same machine, one at a time.
If the port's traces differ from the reference on the workload (or it is
not implemented), both tests fail: speed only counts for a port that matches.
"""

import json
import os
import shutil
import statistics
import subprocess
import sys
import tempfile
import time

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = os.path.dirname(os.path.dirname(HERE))
SWARM = os.path.join(ROOT, "scripts", "swarm")
sys.path.insert(0, SWARM)
import build  # noqa: E402
import run  # noqa: E402

ROUNDS = 5
WORKLOAD = [("demo", 2), ("play", 2)]


def main():
    ref, port = build.reference(), build.port()
    tmp = tempfile.mkdtemp(prefix="speed-", dir=build.scratch_root())
    try:
        cases = os.path.join(tmp, "cases")
        for cat, n in WORKLOAD:
            env = dict(os.environ, SWARM_SEED="speed", SWARM_OUT=cases)
            subprocess.check_call([sys.executable, os.path.join(SWARM, "gen.py"), cat, str(n)], env=env)
        names = sorted(f for f in os.listdir(cases) if f.endswith(".case"))

        def run_all(binary, out):
            os.makedirs(out, exist_ok=True)
            scratch = os.path.join(tmp, "scratch")
            os.makedirs(scratch, exist_ok=True)
            t = time.perf_counter()
            for n in names:
                run.run_one(binary, os.path.join(cases, n), os.path.join(out, n + ".out"), None, scratch)
            return time.perf_counter() - t

        rt, pt = [], []
        match = True
        for i in range(ROUNDS):
            rt.append(run_all(ref, os.path.join(tmp, "ref")))
            pt.append(run_all(port, os.path.join(tmp, "port")))
            if i == 0:
                for n in names:
                    a = open(os.path.join(tmp, "ref", n + ".out"), "rb").read()
                    b = open(os.path.join(tmp, "port", n + ".out"), "rb").read()
                    if a != b:
                        match = False
                if not match:
                    break
        r, p = statistics.median(rt), statistics.median(pt)
        ratio = round(p / r, 4) if match and r > 0 else 1000.0
        print("1..2")
        print("# " + json.dumps({"port_time_ratio": ratio, "ref_s": round(r, 3), "port_s": round(p, 3),
                                 "traces_match": match}))
        print("%s 1 - traces match on the speed workload" % ("ok" if match else "not ok"))
        print("%s 2 - port_time_ratio <= 1.0" % ("ok" if match and ratio <= 1.0 else "not ok"))
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
