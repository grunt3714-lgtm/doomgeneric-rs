#!/usr/bin/env python3
"""Writes random test cases for one category, from a seed.

    python3 scripts/swarm/gen.py CATEGORY [COUNT]

Seed: $SWARM_SEED (default 1). Output directory: $SWARM_OUT (default ./cases).
Each case is a text file in the format of ref/HARNESS.md. The same seed
always gives the same cases.

Categories:
  wad      lump lookups in a Freedoom IWAD
  math     fixed-point, trig tables, random numbers, angles
  title    start the game and watch the title screen, no input
  menu     title screen plus random menu keys (never Enter or 'y')
  demo     start the game and watch the attract loop (demos), no input
  play     warp to a random map and play with random keys and cheats
  save     play, saving and loading games, sometimes recording a demo
           (never with -fast, see gen_save)
  finale   warp to a last map, leave it, and go through intermission/finale
"""

import os
import random
import struct
import sys

IWADS = ["freedoom1.wad", "freedoom2.wad"]
IWAD_DIR = os.environ.get("DOOM_IWAD_DIR") or "/opt/freedoom"

KEY_RIGHT, KEY_LEFT, KEY_UP, KEY_DOWN = 0xAE, 0xAC, 0xAD, 0xAF
KEY_STRAFE_L, KEY_STRAFE_R, KEY_USE, KEY_FIRE = 0xA0, 0xA1, 0xA2, 0xA3
KEY_ESCAPE, KEY_ENTER, KEY_TAB, KEY_BACKSPACE = 27, 13, 9, 0x7F
KEY_RSHIFT, KEY_RALT, KEY_PAUSE = 0x80 + 0x36, 0x80 + 0x38, 0xFF
F = {n: 0x80 + c for n, c in
     [(1, 0x3B), (2, 0x3C), (3, 0x3D), (4, 0x3E), (5, 0x3F), (6, 0x40),
      (7, 0x41), (8, 0x42), (9, 0x43), (10, 0x44), (11, 0x57), (12, 0x58)]}

DEFAULT_COUNT = {"wad": 20, "math": 20, "title": 12, "menu": 16, "demo": 8,
                 "play": 16, "save": 10, "finale": 8}


def lump_names(iwad):
    path = os.path.join(IWAD_DIR, iwad)
    with open(path, "rb") as f:
        head = f.read(12)
        _, n, off = struct.unpack("<4sii", head)
        f.seek(off)
        d = f.read(16 * n)
    names = []
    for i in range(n):
        raw = d[16 * i + 8:16 * i + 16].split(b"\0")[0]
        names.append(raw.decode("latin-1"))
    return names


class Keys:
    """Key events in frame order, as `key FRAME down|up CODE` lines."""

    def __init__(self):
        self.ev = []

    def tap(self, frame, code, hold=1):
        self.ev.append((frame, 0, code))
        self.ev.append((frame + hold, 1, code))

    def type_text(self, frame, text):
        for ch in text:
            self.tap(frame, ord(ch), 1)
            frame += 2
        return frame

    def lines(self):
        out = []
        for frame, up, code in sorted(self.ev, key=lambda e: e[0]):
            out.append("key %d %s 0x%02x" % (frame, "up" if up else "down", code))
        return out


def gen_wad(r):
    iwad = r.choice(IWADS)
    names = lump_names(iwad)
    lines = ["mode wad", "iwad " + iwad]
    for _ in range(r.randint(20, 60)):
        k = r.random()
        if k < 0.6:
            lines.append("lump " + r.choice(names))
        elif k < 0.7:
            # Lookups are case-insensitive and stop at 8 characters.
            n = r.choice(names)
            lines.append("lump " + "".join(c.lower() if r.random() < 0.5 else c for c in n))
        elif k < 0.8:
            lines.append("lump " + "".join(r.choice("ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789_")
                                           for _ in range(r.randint(1, 8))))
        else:
            lines.append("index %d" % r.randint(-3, len(names) + 3))
    return lines


def gen_math(r):
    I32 = (-(2 ** 31) + 1, 2 ** 31 - 1)

    def fixed():
        k = r.random()
        if k < 0.3:
            return r.randint(-0x10000 * 64, 0x10000 * 64)
        if k < 0.4:
            return r.choice([0, 1, -1, 0x10000, -0x10000, 0x7FFFFFFF, -0x7FFFFFFF])
        return r.randint(*I32)

    lines = ["mode math"]
    for _ in range(r.randint(100, 300)):
        op = r.choice(["FixedMul", "FixedDiv", "finesine", "finetangent", "tantoangle",
                       "SlopeDiv", "PointToAngle2", "AproxDistance", "M_Random", "P_Random"])
        if op in ("FixedMul", "FixedDiv", "AproxDistance"):
            lines.append("%s %d %d" % (op, fixed(), fixed()))
        elif op == "finesine":
            lines.append("finesine %d" % r.randint(0, 10239))
        elif op == "finetangent":
            lines.append("finetangent %d" % r.randint(0, 4095))
        elif op == "tantoangle":
            lines.append("tantoangle %d" % r.randint(0, 2048))
        elif op == "SlopeDiv":
            lines.append("SlopeDiv %d %d" % (r.randint(0, 2 ** 32 - 1), r.randint(0, 2 ** 32 - 1)))
        elif op == "PointToAngle2":
            lines.append("PointToAngle2 %d %d %d %d" % tuple(r.randint(-0x7FFF0000, 0x7FFF0000)
                                                            for _ in range(4)))
        else:
            lines.append("%s %d" % (op, r.randint(1, 300)))
    return lines


def header(iwad, frames, args=()):
    lines = ["mode run", "iwad " + iwad]
    for a in args:
        lines.append("arg " + str(a))
    lines.append("frames %d" % frames)
    return lines


def gen_title(r):
    return header(r.choice(IWADS), r.randint(1, 320))


MENU_KEYS = [KEY_ESCAPE, KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_BACKSPACE,
             F[1], F[2], F[3], F[4], F[5], F[6], F[8], F[9], F[10], F[11],
             ord("-"), ord("="), ord("n")]


def gen_menu(r):
    frames = r.randint(60, 320)
    k = Keys()
    f = r.randint(1, 20)
    while f < frames - 2:
        k.tap(f, r.choice(MENU_KEYS), r.randint(1, 3))
        f += r.randint(2, 12)
    return header(r.choice(IWADS), frames) + k.lines()


def gen_demo(r):
    return header(r.choice(IWADS), r.randint(400, 2500))


def warp_args(r, iwad):
    if iwad == "freedoom1.wad":
        return ["-warp", str(r.randint(1, 4)), str(r.randint(1, 9))]
    return ["-warp", str(r.randint(1, 32))]


MOVE_KEYS = [KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT, KEY_STRAFE_L, KEY_STRAFE_R,
             ord(","), ord(".")]
CHEATS = ["iddqd", "idkfa", "idfa", "idclip", "idspispopd", "idbeholdv", "idbeholds",
          "idbeholdi", "idbeholdr", "idbeholda", "idbeholdl", "idchoppers", "iddt",
          "idmypos", "idmus12", "idclev12", "idclev21"]


def random_play(r, k, start, end, menus=True):
    f = start
    while f < end - 2:
        x = r.random()
        if x < 0.45:
            k.tap(f, r.choice(MOVE_KEYS), r.randint(1, 40))
        elif x < 0.60:
            k.tap(f, KEY_FIRE, r.randint(1, 30))
        elif x < 0.68:
            k.tap(f, KEY_USE, r.randint(1, 4))
        elif x < 0.74:
            k.tap(f, r.choice([KEY_RSHIFT, KEY_RALT]), r.randint(5, 60))
        elif x < 0.80:
            k.tap(f, ord(str(r.randint(1, 7))), 2)
        elif x < 0.85:
            k.tap(f, KEY_TAB, 2)
            for _ in range(r.randint(0, 4)):
                f += 3
                k.tap(f, r.choice([ord("+"), ord("-"), ord("f"), ord("m"), ord("c"),
                                   ord("0"), KEY_LEFT, KEY_RIGHT]), r.randint(1, 8))
        elif x < 0.89:
            f = k.type_text(f, r.choice(CHEATS))
        elif x < 0.91:
            k.tap(f, KEY_PAUSE, 1)
            f += r.randint(5, 30)
            k.tap(f, KEY_PAUSE, 1)
        elif x < 0.95 and menus:
            k.tap(f, r.choice([KEY_ESCAPE, F[4], F[5], F[8], F[11], ord("-"), ord("=")]), 2)
            for _ in range(r.randint(0, 3)):
                f += 3
                k.tap(f, r.choice([KEY_UP, KEY_DOWN, KEY_LEFT, KEY_RIGHT]), 2)
            f += 3
            k.tap(f, KEY_ESCAPE, 2)
        f += r.randint(1, 15)


def play_args(r, iwad, fast=True):
    args = warp_args(r, iwad) + ["-skill", str(r.randint(1, 5))]
    flags = ("-fast", "-respawn", "-nomonsters") if fast else ("-respawn", "-nomonsters")
    for flag in flags:
        if r.random() < 0.15:
            args.append(flag)
    return args


def gen_play(r):
    iwad = r.choice(IWADS)
    frames = r.randint(200, 1500)
    k = Keys()
    random_play(r, k, 2, frames)
    return header(iwad, frames, play_args(r, iwad)) + k.lines()


def gen_save(r):
    iwad = r.choice(IWADS)
    frames = r.randint(300, 1200)
    # Never -fast here: with -fast every G_InitNew (loading calls it) halves
    # the demons' state tics again, a vanilla bug doomgeneric keeps; after a
    # few loads they reach 0 tics and the game loops forever.
    args = play_args(r, iwad, fast=False)
    if r.random() < 0.4:
        args += ["-record", "rec%d" % r.randint(0, 9)]
    k = Keys()
    random_play(r, k, 2, frames, menus=False)
    acts = []
    slots = []
    f = r.randint(20, 120)
    while f < frames - 10:
        if slots and r.random() < 0.4:
            acts.append("load %d %d" % (f, r.choice(slots)))
        else:
            s = r.randint(0, 5)
            slots.append(s)
            acts.append("save %d %d SAVE%d" % (f, s, r.randint(0, 999)))
        f += r.randint(20, 200)
    return header(iwad, frames, args) + k.lines() + acts


def gen_finale(r):
    iwad = r.choice(IWADS)
    if iwad == "freedoom1.wad":
        args = ["-warp", str(r.randint(1, 4)), "8"]
    else:
        args = ["-warp", str(r.choice([6, 11, 20, 30, 15, 31]))]
    args += ["-skill", str(r.randint(1, 4))]
    frames = r.randint(600, 2500)
    k = Keys()
    f = r.randint(5, 60)
    acts = ["exitlevel %d" % f]
    f += r.randint(20, 120)
    while f < frames - 2:
        k.tap(f, r.choice([KEY_USE, KEY_FIRE, KEY_ENTER, ord(" ")]), r.randint(1, 3))
        f += r.randint(30, 200)
    return header(iwad, frames, args) + k.lines() + acts


GEN = {"wad": gen_wad, "math": gen_math, "title": gen_title, "menu": gen_menu,
       "demo": gen_demo, "play": gen_play, "save": gen_save, "finale": gen_finale}


def main():
    if len(sys.argv) not in (2, 3) or sys.argv[1] not in GEN:
        sys.exit("usage: gen.py {%s} [COUNT]" % "|".join(GEN))
    cat = sys.argv[1]
    count = DEFAULT_COUNT[cat]
    board = os.environ.get("SWARM_CASES_COUNT")
    if board and board.isdigit():
        count = int(board)                          # the board's case count
    elif (os.environ.get("SWARM_CASES") or "").isdigit():
        count = int(os.environ["SWARM_CASES"])
    if len(sys.argv) == 3:
        count = int(sys.argv[2])
    # A zero-count generator writes nothing and exits 0, so a differential
    # check would "pass" with no cases; fail loudly instead.
    if count < 1:
        sys.exit("gen.py: %s: case count is %d; a check needs at least one case" % (cat, count))
    seed = os.environ.get("SWARM_SEED", "1")
    out = os.environ.get("SWARM_OUT") or "cases"
    os.makedirs(out, exist_ok=True)
    for i in range(count):
        r = random.Random("%s/%s/%d" % (seed, cat, i))
        with open(os.path.join(out, "%s-%03d.case" % (cat, i)), "w") as f:
            f.write("\n".join(GEN[cat](r)) + "\n")


if __name__ == "__main__":
    main()
