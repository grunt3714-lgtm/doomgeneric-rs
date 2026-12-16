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
  pwad     -file PWAD loading: a synthesised PWAD, a missing file, a non-WAD
           file and multiple files (task 2075)
  timedemo -playdemo / -timedemo of a named IWAD demo, with and without
           -nodraw (task 2075)
  flags    -turbo, -testcontrols and -devparm (F1 screenshot) (task 2075)
  compat   -gameversion, -pack and -episode selection (task 2075)
  misc     -nosound/-nosfx/-nomusic, -longtics with -record, and a -config
           file that changes defaults (task 2142)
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
                 "play": 16, "save": 10, "finale": 8, "pwad": 8, "timedemo": 8,
                 "flags": 10, "compat": 8, "misc": 10}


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
    k = r.random()
    if k < 0.15:
        # -statdump STATS. StatDump is compiled out of the reference build
        # (ORIGCODE undefined in ref/harness/Makefile, statdump.c), so the
        # flag registers a no-op callback and no file is ever written; the
        # case pins that the port writes none either - a STATS file would
        # show up in the G lines. Measured: ref and port traces identical.
        args = play_args(r, iwad, fast=False) + ["-statdump", "STATS"]
        frames = r.randint(300, 800)
        kk = Keys()
        random_play(r, kk, 2, frames, menus=False)
        return header(iwad, frames, args) + kk.lines()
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


def cases_dir():
    # The same directory main() writes the cases to, as an absolute path so a
    # case can reference a file (e.g. a synthesised PWAD) that lives beside it;
    # the engine runs with its cwd in a per-case scratch dir, so relative paths
    # would not resolve.
    return os.path.abspath(os.environ.get("SWARM_OUT") or "cases")


def aux_dir():
    # Files a case refers to live in a subdirectory: the board treats every
    # plain file of the cases directory as a case and expects a trace for it.
    d = os.path.join(cases_dir(), "aux")
    os.makedirs(d, exist_ok=True)
    return d


def write_pwad(name, data=b"swarm board pwad test data\n"):
    # A minimal valid WAD2: header, one directory entry, one dummy lump. The
    # bytes are fixed, so the same seed always yields the same file; the lump
    # name collides with nothing in the IWADs, so loading it changes no state.
    path = os.path.join(aux_dir(), name)
    lump = b"SWRMTEST"
    data_off = 12 + 16
    hdr = b"PWAD" + struct.pack("<ii", 1, data_off)
    dirent = lump + struct.pack("<ii", len(data), data_off)
    with open(path, "wb") as f:
        f.write(hdr + dirent + data)
    return path


def gen_pwad(r):
    iwad = r.choice(IWADS)
    k = r.random()
    if k < 0.5:
        args = ["-file", write_pwad("pwad0.wad")]
    elif k < 0.7:
        # An unopenable file: doomgeneric prints "couldn't open" to stdout and
        # silently continues, so the run is identical to no -file at all.
        args = ["-file", "/nonexistent/swarm-missing-%d.wad" % r.randint(0, 99999)]
    elif k < 0.85:
        # A file that is not a WAD: also silently skipped by the reference.
        bad = os.path.join(aux_dir(), "badpwad.bin")
        with open(bad, "wb") as f:
            f.write(b"this is not a wad file\n")
        args = ["-file", bad]
    else:
        # Two files after one -file: the parser takes them until the next '-'.
        args = ["-file", write_pwad("pwad0.wad"), write_pwad("pwad1.wad", b"second swarm pwad\n")]
    args += warp_args(r, iwad)
    frames = r.randint(200, 600)
    kk = Keys()
    f = 2
    while f < frames - 2:
        kk.tap(f, r.choice(MOVE_KEYS), r.randint(1, 30))
        f += r.randint(5, 40)
    return header(iwad, frames, args) + kk.lines()


DEMO_NAMES = ["demo1", "demo2", "demo3", "demo4"]


def gen_timedemo(r):
    iwad = r.choice(IWADS)
    demo = r.choice(DEMO_NAMES)
    k = r.random()
    if k < 0.4:
        args = ["-timedemo", demo]
    elif k < 0.7:
        args = ["-playdemo", demo]
    else:
        # -nodraw is only read inside G_TimeDemo, so it only takes effect with
        # -timedemo: the reference then emits no video lines at all.
        args = ["-timedemo", demo, "-nodraw"]
    return header(iwad, r.randint(800, 1400), args)


def gen_flags(r):
    iwad = r.choice(IWADS)
    k = r.random()
    if k < 0.4:
        # -turbo scales forwardmove/sidemove (clamped to 10..400, default 200).
        args = ["-turbo", str(r.choice([5, 50, 100, 200, 400, 999]))] + warp_args(r, iwad)
        frames = r.randint(200, 500)
        kk = Keys()
        kk.tap(2, KEY_UP, r.randint(50, 150))
        kk.tap(3, KEY_STRAFE_R, r.randint(50, 150))
        kk.tap(r.randint(20, 60), KEY_RIGHT, r.randint(10, 40))
        return header(iwad, frames, args) + kk.lines()
    if k < 0.7:
        # -testcontrols autostarts on E1M1 and disables the function keys.
        args = ["-testcontrols"]
        frames = r.randint(150, 400)
        kk = Keys()
        kk.tap(5, KEY_UP, 30)
        kk.tap(20, F[4], 2)
        return header(iwad, frames, args) + kk.lines()
    # -devparm makes F1 (key_menu_help) take a screenshot: a DOOMnn.pcx file
    # appears in the work dir. Kept on the title screen so the captured frame
    # is one the port already renders identically (the 3D renderer is not).
    args = ["-devparm"]
    frames = r.randint(60, 200)
    kk = Keys()
    kk.tap(r.randint(5, max(6, frames - 5)), F[1], 2)
    return header(iwad, frames, args) + kk.lines()


GAMEVERSIONS = ["ultimate", "chex", "final", "final2", "hacx"]


def gen_compat(r):
    k = r.random()
    if k < 0.5:
        iwad = r.choice(IWADS)
        args = ["-gameversion", r.choice(GAMEVERSIONS)]
    elif k < 0.65:
        # -pack only applies to a Doom II family IWAD.
        iwad = "freedoom2.wad"
        args = ["-pack", r.choice(["doom2", "tnt", "plutonia"])]
    elif k < 0.8:
        # -episode autostarts a new game on that episode.
        iwad = r.choice(IWADS)
        args = ["-episode", str(r.randint(1, 4))]
    else:
        # -spechit overrides the magic address used to emulate spechit
        # overruns (p_map.c SpechitOverrun; default 0x01C09C98). An overrun
        # needs a line special that hits 9+ things, which no shipped map
        # reaches in these cases, so the case proves the flag parses and
        # changes nothing else: a port that crashes on it, or lets it alter
        # state or the written files, diverges here.
        iwad = r.choice(IWADS)
        args = warp_args(r, iwad) + ["-spechit", str(r.randint(1 << 24, 9 << 24))]
        frames = r.randint(100, 300)
        kk = Keys()
        random_play(r, kk, 2, frames, menus=False)
        return header(iwad, frames, args) + kk.lines()
    return header(iwad, r.randint(100, 300), args)


def gen_misc(r):
    iwad = r.choice(IWADS)
    k = r.random()
    if k < 0.3:
        # Sound switches: -nosound disables everything, -nosfx / -nomusic one
        # half. The A (sound and music) lines show which calls remain.
        args = r.choice([["-nosound"], ["-nosfx"], ["-nomusic"], ["-nosfx", "-nomusic"]])
        if r.random() < 0.5:
            args += warp_args(r, iwad) + ["-skill", str(r.randint(1, 4))]
            frames = r.randint(200, 600)
            kk = Keys()
            random_play(r, kk, 2, frames, menus=False)
            return header(iwad, frames, args) + kk.lines()
        return header(iwad, r.randint(150, 500), args)
    if k < 0.55:
        # -maxdemo N sets the demo buffer to N KiB; the recorder stops (the
        # game exits with "Demo ... recorded") when fewer than 16 bytes are
        # left, and the q key ends a recording by hand.
        args = warp_args(r, iwad) + ["-skill", str(r.randint(1, 4)),
                                     "-record", "rec%d" % r.randint(0, 9)]
        if r.random() < 0.7:
            args += ["-maxdemo", str(r.randint(1, 3))]
        frames = r.randint(300, 1200)
        kk = Keys()
        random_play(r, kk, 2, frames, menus=False)
        if r.random() < 0.4:
            kk.tap(r.randint(60, frames - 20), ord("q"), 2)
        return header(iwad, frames, args) + kk.lines()
    if k < 0.75:
        # -longtics records demos with 16-bit turn values; the .lmp bytes are
        # compared as in the save category.
        args = warp_args(r, iwad) + ["-skill", str(r.randint(1, 4)),
                                     "-record", "rec%d" % r.randint(0, 9), "-longtics"]
        frames = r.randint(200, 700)
        kk = Keys()
        random_play(r, kk, 2, frames, menus=False)
        return header(iwad, frames, args) + kk.lines()
    if k < 0.88:
        # -extraconfig loads a second config collection whose variables are
        # all SDL frontend settings (m_config.c extra_defaults_list:
        # graphical_startup, fullscreen, aspect_ratio_correct, ...), inert in
        # the headless reference build. Measured: the state-filtered trace is
        # byte-identical with and without the flag, so the case pins that the
        # port shows the same no-effect (a port that applied it would diverge).
        path = os.path.join(aux_dir(), "extra.cfg")
        with open(path, "w") as f:
            f.write("fullscreen %d\naspect_ratio_correct %d\n"
                    % (r.randint(0, 1), r.randint(0, 1)))
        args = ["-extraconfig", path] + warp_args(r, iwad)
        frames = r.randint(100, 300)
        kk = Keys()
        random_play(r, kk, 2, frames, menus=False)
        return header(iwad, frames, args) + kk.lines()
    # -config replaces the default config file: screen size, gamma and sound
    # volumes show in the first frames and in the menu.
    path = os.path.join(aux_dir(), "misc.cfg")
    with open(path, "w") as f:
        f.write("screenblocks %d\nusegamma %d\nsfx_volume %d\nmusic_volume %d\n"
                "show_messages %d\ndetaillevel %d\n"
                % (r.randint(3, 11), r.randint(0, 4), r.randint(0, 15),
                   r.randint(0, 15), r.randint(0, 1), r.randint(0, 1)))
    args = ["-config", path] + warp_args(r, iwad)
    frames = r.randint(100, 300)
    kk = Keys()
    kk.tap(r.randint(5, 40), KEY_ESCAPE, 2)
    return header(iwad, frames, args) + kk.lines()


GEN = {"wad": gen_wad, "math": gen_math, "title": gen_title, "menu": gen_menu,
       "demo": gen_demo, "play": gen_play, "save": gen_save, "finale": gen_finale,
       "pwad": gen_pwad, "timedemo": gen_timedemo, "flags": gen_flags,
       "compat": gen_compat, "misc": gen_misc}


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
