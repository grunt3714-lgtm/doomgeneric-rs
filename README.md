# doomgeneric-rs

A Rust port of [doomgeneric](https://github.com/ozkl/doomgeneric), the C Doom
engine, that plays **exactly** the same: given the same game data and the same
key presses it draws the same frames, makes the same sound calls and reaches
the same game state, frame for frame.

This is a [Swarm Board](https://swarm-board.dev) project: work is split into
tasks in [`swarm.yaml`](swarm.yaml) and every pull request is judged by
checks that compare the port with the original on freshly generated inputs.

| path | what |
|---|---|
| `ref/doomgeneric/` | the original, unmodified (commit in `UPSTREAM_COMMIT`) |
| `ref/harness/` | headless platform for it: virtual clock, scripted keys, trace output (`doomref`) |
| `ref/HARNESS.md` | **the specification of the comparison**: case files, trace lines, state hash |
| `port/` | the Rust port: `crates/doom` (engine), `crates/doom-headless` (test runner) |
| `port/SUPPORTED` | categories the port claims to match; guarded against regressions |
| `app/` | the playable app (separate; may use window/audio libraries) |
| `scripts/swarm/` | case generator, runner, builder |
| `scripts/checks/` | `purity.py` (safe Rust, no C), `regress.py`, `speed.py` |
| `docker/Dockerfile` | the check environment: Rust, gcc, python3, Freedoom 0.13.0, prebuilt `doomref` |

## Running a comparison locally

    docker run --rm -v "$PWD":/work -w /work ghcr.io/kolt-mcb/doomgeneric-rs-env@sha256:c94f614c7b39fcb0a5196e308c5635f677f1b2b3e7bab1ff32ebd13f90f5b809 sh -c '
      SWARM_SEED=123 SWARM_OUT=c python3 scripts/swarm/gen.py play &&
      SWARM_CASES=c SWARM_OUT=r python3 scripts/swarm/run.py ref state &&
      SWARM_CASES=c SWARM_OUT=p python3 scripts/swarm/run.py port state &&
      diff -r r p'

Categories: `wad math title menu demo play save finale`; filters: `all state sound video`.

## Licence

GPL-2.0-or-later (doomgeneric is GPL-2.0; see `LICENSE`). Freedoom (BSD-3-Clause)
is downloaded into the image, never stored in this repository.
