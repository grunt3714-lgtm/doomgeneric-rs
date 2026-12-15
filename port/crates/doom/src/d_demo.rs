//! Demo recording: `G_RecordDemo` / `G_BeginRecording` / `G_WriteDemoTiccmd`
//! / `G_CheckDemoStatus` / buffer growth (ref `g_game.c:1892-2300` — this
//! tree has no `d_demo.c`; all demo code lives in `g_game.c`).
//!
//! Contract:
//!
//! * `.lmp` layout: **13-byte header, all single bytes** — 9 scalars plus
//!   `MAXPLAYERS` (4) `playeringame` flags (g_game.c:2058-2098; the stub's
//!   old "16-byte" note miscounted — the playback reader in `game.rs`
//!   `g_do_play_demo` consumes exactly these 13): version (`DOOM_191_VERSION
//!   = 111` if `longtics`, else `G_VanillaVersionCode()` = 109 for v1.9),
//!   `gameskill`, `gameepisode`, `gamemap`, `deathmatch`, `respawnparm`,
//!   `fastparm`, `nomonsters`, `consoleplayer`, then `playeringame[0..4]`.
//!   Then per tic, **for every `playeringame[i]` in player order**:
//!   `forwardmove` s8, `sidemove` s8, `angleturn` (longtics: 2 bytes LE
//!   low-high; normal: 1 byte `angleturn >> 8`), `buttons` u8 — 4 bytes
//!   normal, 5 longtics. `consistancy`/`chatchar` are NOT recorded.
//!   Terminator `DEMOMARKER = 0x80`, file written in one shot at the end
//!   (`M_WriteFile(demoname, demobuffer, demo_p - demobuffer)`).
//! * `g_record_demo` — from `-record <name>`: `usergame = false`,
//!   `demoname = "<name>.lmp"`, buffer `Z_Malloc(0x20000)` or `-maxdemo` KiB,
//!   `demorecording = true`. No file is created yet. NOTE: `-maxdemo`
//!   (g_game.c:2030) is not parsed anywhere in the port (and the harness
//!   never passes it), so the default `0x20000` always applies here.
//! * `g_begin_recording` — called once from the game loop before the first
//!   tick: `longtics = M_CheckParm("-longtics")` semantics (the port's
//!   Engine has `longtics`), `lowres_turn = !longtics`, then write the
//!   13-byte header.
//! * `g_write_demo_ticcmd` — one entry per tic per playing player (the ref
//!   calls it from `G_Ticker` at g_game.c:918-919, only while
//!   `demorecording`) + the buffer policy (g_game.c:1985-2000): if
//!   `demo_p > demoend - 16`: with `vanilla_demo_limit` → end the demo
//!   (marker + file write + `demorecording = false`; the ref's
//!   `G_CheckDemoStatus` `I_Error`s here, so the orchestrator must notice
//!   `demorecording` flipping to false and exit); else double the buffer
//!   (`IncreaseDemoBuffer`, g_game.c:1926). The ref also checks the quit
//!   key (`key_demo_quit = 'q'`, m_controls.c:112) at the top
//!   (g_game.c:1960) and ends the recording — ported below. The write is a
//!   dry run: the ref rewinds `demo_p` and re-reads the bytes through
//!   `G_ReadDemoTiccmd` (g_game.c:2002) — **that readback is how `demo_p`
//!   advances** past the ticcmd (+4 normal, +5 longtics) and it round-trips
//!   `cmd` (non-longtics zeroes `angleturn`'s low byte, the lowres turn the
//!   rest of G_Ticker then sees). Skipped, the recorder stays at the header
//!   and the file comes out 14 B instead of header + 4×ntics + marker.
//!   Ported via the shared reader `Engine::g_read_demo_ticcmd`.
//! * `g_check_demo_status` — the RECORDING branch of `G_CheckDemoStatus`
//!   (g_game.c:2290-2297): append the marker, write the file, free, clear
//!   `demorecording`, then `I_Error("Demo %s recorded", demoname)` — the
//!   process exits. The port exposes this as a status so the headless runner
//!   can run its `finish()` (trace + `G` lines) before exiting. The
//!   `timingdemo` and `demoplayback` branches of the ref function are NOT
//!   here: the playback branch already lives in `game.rs`
//!   `Engine::g_check_demo_status` (and the timingdemo branch is the same
//!   method's `i_error`). In THIS tree the recording branch is reachable
//!   only from: the quit key and the buffer-full-with-vanilla-limit path in
//!   `G_WriteDemoTiccmd`, and the `I_AtExit` hook (d_main.c:1513 — the
//!   harness replaces it with `demo_finalize`). Player death / level exit do
//!   NOT end a recording here (this tree's `G_CheckDemoStatus` has no
//!   gamestate-driven call sites), so those return `Continue`.
//! * `demo_finalize` — take `(demoname, bytes-with-marker)` out of the
//!   engine for the runner's `finish()` path (normal frame-count completion;
//!   the harness writes the demo from `atexit` before the `E`/`G` lines).
//!   This path deliberately does NOT write the file — only
//!   `g_check_demo_status`'s mid-run end does (see the split note there).
//!
//! Engine fields already present (`port/crates/doom/src/engine.rs`):
//! `demorecording`, `demoname`, `defdemoname`, `demobuffer: Vec<u8>`,
//! `demo_p: usize`, `demoend: usize`, `demoplayback`, `netdemo`, `singledemo`,
//! `longtics`, `lowres_turn`, `vanilla_demo_limit`, `respawnparm`,
//! `nomonsters`, `gamekeydown: Vec<bool>` (indexed by key value, NUMKEYS=256,
//! so `key_demo_quit = 'q'` = index 113), `deathmatch: i32`.
//! Playback already exists (`game.rs` `g_do_play_demo`) — read it for the
//! buffer conventions; do not modify it.
//!
//! Source of truth: `ref/doomgeneric/doomgeneric/g_game.c:1892-2300`.

use crate::engine::Engine;
use crate::game::{TicCmd, MAXPLAYERS};

/// `DEMOMARKER` (g_game.c:1895).
pub const DEMOMARKER: u8 = 0x80;

/// Default demo buffer size (g_game.c:2020: `Z_Malloc(0x20000)`).
pub const DEMO_BUFFER_SIZE: usize = 0x20000;

/// `DOOM_191_VERSION` (doomdef.h:37): the version byte cph's v1.91
/// longtics recorder writes (g_game.c:2080). `game.rs`'s playback reader
/// compares against the same literal 111.
const DOOM_191_VERSION: u8 = 111;

/// `key_demo_quit` (m_controls.c:112: `int key_demo_quit = 'q'`). The port's
/// `gamekeydown` is indexed by key value exactly like the ref's
/// (NUMKEYS = 256, g_game.c:195), so the quit key is slot `b'q'`.
const KEY_DEMO_QUIT: usize = b'q' as usize;

/// The recording end sequence shared by every `G_CheckDemoStatus` call site
/// (g_game.c:2290-2297): append the `DEMOMARKER`, write the whole buffer up
/// to `demo_p` to `demoname` in one shot, and stop recording.
///
/// The ref then `I_Error("Demo %s recorded", demoname)`; the port returns
/// instead so the headless runner can run its `finish()` first. The caller
/// that needs the exit signal checks the returned `DemoStatus` (or, from
/// `g_write_demo_ticcmd`, observes `demorecording` flipped to false).
///
/// `Z_Free(demobuffer)` has no port equivalent — the `Vec` frees itself on
/// drop; the buffer is left in place (harmless: `demorecording` is false, so
/// nothing reads it again, and `demo_finalize` returns `None`).
fn end_recording(e: &mut Engine) {
    // *demo_p++ = DEMOMARKER. The ref's buffer policy guarantees >= 16 bytes
    // of headroom at every ticcmd boundary, and the quit-key path is a tic
    // boundary too, so the index is always in bounds; the resize is pure
    // paranoia against a mis-ordered caller.
    if e.demo_p >= e.demobuffer.len() {
        e.demobuffer.resize(e.demobuffer.len() + 1, 0);
    }
    e.demobuffer[e.demo_p] = DEMOMARKER;
    e.demo_p += 1;

    // M_WriteFile(demoname, demobuffer, demo_p - demobuffer): the process
    // cwd is the harness workdir (same convention as menu.rs's save files).
    // M_WriteFile I_Errors on failure; so does this.
    if let Err(err) = std::fs::write(&e.demoname, &e.demobuffer[..e.demo_p]) {
        e.i_error(&format!(
            "G_CheckDemoStatus: could not write demo file '{:?}': {err}",
            e.demoname
        ));
    }

    // Z_Free(demobuffer) — see the note above; demorecording = false.
    e.demorecording = false;
}

/// `IncreaseDemoBuffer` (g_game.c:1926): double the recording buffer
/// (`Z_Malloc` + `memcpy` + `Z_Free` — `Vec::resize` is the same copy-and-
/// grow). `demo_p` is an offset into the buffer, so it stays valid; only
/// `demoend` moves.
fn increase_demo_buffer(e: &mut Engine) {
    // current_length = demoend - demobuffer; the port's Vec starts at offset 0.
    let current_length = e.demoend;
    let new_length = current_length * 2;
    e.demobuffer.resize(new_length, 0);
    e.demoend = e.demobuffer.len();
}

/// `G_RecordDemo` (g_game.c:2010): arm the recorder. No file is created yet
/// — `G_BeginRecording` writes the header and `G_CheckDemoStatus` writes the
/// file at the end.
pub fn g_record_demo(e: &mut Engine, name: &str) {
    e.usergame = false;

    // demoname = M_snprintf("%s.lmp", name). The port's Engine.demoname is a
    // String; the playback path builds its name from defdemoname the same
    // plain-string way.
    e.demoname = format!("{name}.lmp");

    // maxsize = 0x20000, or atoi(myargv[i+1])*1024 from -maxdemo
    // (g_game.c:2030). The port never parses -maxdemo (nothing in engine.rs
    // or the headless runner reads it, and the harness never passes it), so
    // the default always applies here.
    let maxsize = DEMO_BUFFER_SIZE;

    // demobuffer = Z_Malloc(maxsize); demoend = demobuffer + maxsize. The
    // ref leaves demobuffer uninitialised; the port zeroes it (demo_p is
    // rewritten by g_begin_recording before any read anyway).
    e.demobuffer = vec![0; maxsize];
    e.demoend = e.demobuffer.len();

    // demo_p is (re)set by G_BeginRecording; zero it here so the state is
    // consistent from the moment recording is armed.
    e.demo_p = 0;

    e.demorecording = true;
}

/// `G_BeginRecording` (g_game.c:2058): latch the -longtics parm, rewind
/// `demo_p` to the buffer start, and write the 13-byte header (9 scalars +
/// `MAXPLAYERS` `playeringame` flags — g_game.c:2078-2097).
pub fn g_begin_recording(e: &mut Engine) {
    // longtics = M_CheckParm("-longtics") != 0; lowres_turn = !longtics.
    e.longtics = e.m_check_parm("-longtics") > 0;
    e.lowres_turn = !e.longtics;

    // demo_p = demobuffer.
    e.demo_p = 0;

    // The version byte: DOOM_191_VERSION for a longtics demo, else the
    // vanilla code for this build's gameversion (109 for v1.9).
    let version = if e.longtics {
        DOOM_191_VERSION
    } else {
        e.g_vanilla_version_code() as u8
    };

    let put = |e: &mut Engine, b: u8| {
        e.demobuffer[e.demo_p] = b;
        e.demo_p += 1;
    };
    put(e, version);
    put(e, e.gameskill as u8);
    put(e, e.gameepisode as u8);
    put(e, e.gamemap as u8);
    // deathmatch: the port's Engine field is i32 (set from the demo header
    // by playback, or by the -warp/new-game path). Single-player harness
    // runs never pass -deathmatch, so this is 0 in practice; the cast
    // mirrors the ref's byte truncation.
    put(e, e.deathmatch as u8);
    put(e, e.respawnparm as u8);
    put(e, e.fastparm as u8);
    put(e, e.nomonsters as u8);
    put(e, e.consoleplayer as u8);
    for i in 0..MAXPLAYERS {
        put(e, e.playeringame[i] as u8);
    }
}

/// `G_WriteDemoTiccmd` (g_game.c:1956): append one ticcmd for one playing
/// player, apply the buffer policy, then read the bytes back through
/// `G_ReadDemoTiccmd` (g_game.c:2002) — the readback advances `demo_p` and
/// round-trips `cmd` (`&mut` for that reason). Called from `G_Ticker` only
/// while `demorecording` (g_game.c:918-919).
pub fn g_write_demo_ticcmd(e: &mut Engine, cmd: &mut TicCmd) {
    // g_game.c:1960 — press q to end demo recording. The ref's
    // G_CheckDemoStatus I_Errors here, so the ticcmd below is never written;
    // the port ends the recording inline (marker + file + flag) and returns,
    // leaving the orchestrator to notice demorecording == false and exit.
    if e.demorecording && e.gamekeydown[KEY_DEMO_QUIT] {
        end_recording(e);
        return;
    }

    // demo_start = demo_p; the four/five cmd bytes go out, then demo_p is
    // rewound (g_game.c:1963-1983). The buffer policy below guarantees >= 16
    // bytes of headroom at every entry, so the 5-byte longtics write can
    // never overrun.
    let demo_start = e.demo_p;

    // *demo_p++ = cmd->forwardmove (byte truncation of the i8 — as-is).
    e.demobuffer[e.demo_p] = cmd.forwardmove as u8;
    e.demo_p += 1;

    // *demo_p++ = cmd->sidemove.
    e.demobuffer[e.demo_p] = cmd.sidemove as u8;
    e.demo_p += 1;

    // If this is a longtics demo, record in higher resolution: low byte
    // first, then high (g_game.c:1970-1974). The masks mirror the C's
    // `& 0xff`; the plain `>> 8` truncation matches the C's byte assignment.
    if e.longtics {
        e.demobuffer[e.demo_p] = (cmd.angleturn & 0xff) as u8;
        e.demo_p += 1;
        e.demobuffer[e.demo_p] = ((cmd.angleturn >> 8) & 0xff) as u8;
        e.demo_p += 1;
    } else {
        // Low res: only the high byte of the 16-bit angle is stored.
        e.demobuffer[e.demo_p] = (cmd.angleturn >> 8) as u8;
        e.demo_p += 1;
    }

    // *demo_p++ = cmd->buttons.
    e.demobuffer[e.demo_p] = cmd.buttons;
    e.demo_p += 1;

    // reset demo pointer back (g_game.c:1983) — the write below is a
    // dry run; the buffer policy decides whether it stays.
    e.demo_p = demo_start;

    // Buffer policy (g_game.c:1985-2000).
    if e.demo_p > e.demoend - 16 {
        if e.vanilla_demo_limit {
            // No more space: G_CheckDemoStatus ends the recording at
            // demo_start — the ticcmd just written is DISCARDED by the
            // rewind above, exactly as in the ref (which then I_Errors).
            end_recording(e);
            return;
        } else {
            // Vanilla demo limit disabled: unlimited demo lengths.
            increase_demo_buffer(e);
        }
    }

    // g_game.c:2002 — G_ReadDemoTiccmd (cmd), "make SURE it is exactly the
    // same". The readback is not optional symmetry: the rewind above put
    // demo_p back at demo_start, so this is how demo_p advances past the
    // bytes just written, and it round-trips cmd — non-longtics zeroes
    // angleturn's low byte (lowres turn), which the rest of G_Ticker then
    // sees. The ref calls the same function over the same buffer, so the
    // port calls the shared reader (game.rs g_read_demo_ticcmd).
    //
    // The reader's DEMOMARKER branch (g_game.c:1900) is unreachable here:
    // demo_p points at the forwardmove byte just written, and no key
    // produces -128; were it ever reached, the ref ends the recording at
    // that spot and the shared reader's marker branch does the same via
    // g_check_demo_status.
    e.g_read_demo_ticcmd(cmd);
}

/// Outcome of one `G_CheckDemoStatus` call (g_game.c:2248).
#[derive(Debug, PartialEq, Eq)]
pub enum DemoStatus {
    /// Recording continues.
    Continue,
    /// The demo ended mid-run: the ref `I_Error`s here; the runner must
    /// finalize the demo and exit after writing its trace.
    Ended,
}

/// `G_CheckDemoStatus` (g_game.c:2248) — recording branch only; the
/// playback branch already exists in `game.rs`
/// (`Engine::g_check_demo_status`), and the timingdemo branch is that
/// method's `i_error`.
///
/// End conditions for a recording in THIS tree (the complete call-site list
/// of `G_CheckDemoStatus`): the quit key and the buffer-full-with-vanilla-
/// demo-limit paths inside `G_WriteDemoTiccmd` (both handled there — they
/// end the recording inline and flip `demorecording` to false, after which
/// this function returns `Continue`), and the `I_AtExit` hook (d_main.c:
/// 1513), which the harness replaces with [`demo_finalize`]. Player death /
/// level exit do NOT reach `G_CheckDemoStatus` in this tree, so they never
/// end a recording; the orchestrator should still call this after gamestate
/// changes — it is a no-op (`Continue`) unless still recording.
pub fn g_check_demo_status(e: &mut Engine) -> DemoStatus {
    if !e.demorecording {
        // Not recording (nothing to do; the playback branch lives in
        // game.rs and the timingdemo branch is its i_error).
        return DemoStatus::Continue;
    }

    // *demo_p++ = DEMOMARKER; M_WriteFile(demoname, demobuffer,
    // demo_p - demobuffer); Z_Free(demobuffer); demorecording = false.
    end_recording(e);

    // The ref then I_Error("Demo %s recorded", demoname) — the process
    // exits. The port returns Ended so the runner's finish() (trace + G
    // lines) runs first; the orchestrator exits on this.
    DemoStatus::Ended
}

/// Take `(demoname, file bytes including the 0x80 marker)` out of the engine
/// for the runner's `finish()` path. Returns `None` when not recording.
///
/// FILE-WRITE SPLIT: this path deliberately does NOT write the file — the
/// orchestrator's main.rs writes the returned bytes itself, before the
/// `E`/`G` trace lines (the C harness writes the demo from its atexit hook,
/// d_main.c:1513, which runs before the trace is flushed). Only
/// [`g_check_demo_status`]'s mid-run end writes the file, because there the
/// ref's `I_Error` kills the process before any atexit-style cleanup could.
pub fn demo_finalize(e: &mut Engine) -> Option<(String, Vec<u8>)> {
    if !e.demorecording {
        return None;
    }

    // A copy of demobuffer[..demo_p] with the marker appended — the buffer
    // itself is left untouched (the ref only reads it here; the harness's
    // atexit-equivalent serialises the copy).
    let mut bytes = e.demobuffer[..e.demo_p].to_vec();
    bytes.push(DEMOMARKER);

    e.demorecording = false;

    Some((e.demoname.clone(), bytes))
}