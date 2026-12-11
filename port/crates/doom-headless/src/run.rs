//! `doom-headless run CASE OUT WORKDIR`: the runner of ref/HARNESS.md.
//!
//! Starts the engine the way doomgeneric does (`doom -iwad <iwad> <args>`,
//! cwd = WORKDIR), runs frame 0 (`doomgeneric_Create`, which is
//! `D_DoomMain` including its one `doomgeneric_Tick`) and then one
//! `doomgeneric_Tick` per frame on the virtual clock, and writes the trace:
//! T (window titles), V (frame hashes), A (sound and music calls), S (game
//! state), E (end) and G (the files of WORKDIR).
//!
//! The current increment is start-up and the title screen (the attract
//! loop); gameplay, menus and saves come later, so the code keeps the
//! structure of the C harness (keys, actions, record) where it is cheap.
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::process::ExitCode;

use doomrs::display::Video;
use doomrs::game::Game;
use doomrs::mainloop::{Hooks, MainLoop};
use doomrs::wad::Wad;
use doomrs::world::{GameMode, ThinkerKind, NUMAMMO, NUMCARDS, NUMPOWERS, NUMWEAPONS};

use crate::{Tokens, atoi, die, fnv_bytes, read_lines, strtoll};

const SCREENW: usize = 320;
const SCREENH: usize = 200;

/// One `key FRAME down|up CODE` line of the case.
#[derive(Clone)]
struct KeyEvent {
    frame: i64,
    pressed: bool,
    key: u8,
}

/// One `save`/`load`/`exitlevel` line of the case.
enum Action {
    Save { frame: i64, slot: i32, desc: Vec<u8> },
    Load { frame: i64, slot: i32 },
    ExitLevel { frame: i64 },
}

/// A parsed case file.
struct Case {
    iwad: Vec<u8>,
    args: Vec<Vec<u8>>,
    frames: i64,
    keys: Vec<KeyEvent>,
    actions: Vec<Action>,
}

/// The rest of a case line after the keyword: what C's `strtok(NULL, "")`
/// returns (the line with its trailing newline, leading spaces skipped).
fn rest_of_line(t: &mut Tokens<'_>) -> Option<Vec<u8>> {
    while t.pos < t.line.len() && t.line[t.pos] == b' ' {
        t.pos += 1;
    }
    if t.pos >= t.line.len() {
        return None;
    }
    Some(t.line[t.pos..].to_vec())
}

fn parse_case(path: &str) -> Case {
    let mut c = Case {
        iwad: Vec::new(),
        args: Vec::new(),
        frames: 0,
        keys: Vec::new(),
        actions: Vec::new(),
    };
    for line in read_lines(path) {
        let mut t = Tokens { line: &line, pos: 0 };
        let Some(tok) = t.next() else { continue };
        if tok.first() == Some(&b'#') || tok == b"mode" {
            continue;
        }
        if tok == b"iwad" {
            let Some(name) = t.next() else {
                die("iwad needs a name");
            };
            c.iwad = iwad_bytes(name);
        } else if tok == b"arg" {
            let Some(a) = rest_of_line(&mut t) else {
                die("arg needs a value");
            };
            c.args.push(a);
        } else if tok == b"frames" {
            let Some(n) = t.next() else {
                die("frames needs a number");
            };
            c.frames = strtoll(n) as i64;
        } else if tok == b"key" {
            let Some(fr) = t.next() else { die("bad key line") };
            let Some(dir) = t.next() else { die("bad key line") };
            let Some(code) = t.next() else { die("bad key line") };
            let frame = strtoll(fr) as i64;
            if let Some(last) = c.keys.last() {
                if frame < last.frame {
                    die("key lines must be in frame order");
                }
            }
            c.keys.push(KeyEvent {
                frame,
                pressed: dir == b"down",
                key: strtoll(code) as u8,
            });
        } else if tok == b"save" || tok == b"load" || tok == b"exitlevel" {
            let Some(fr) = t.next() else { die("action needs a frame") };
            let frame = strtoll(fr) as i64;
            if tok == b"exitlevel" {
                c.actions.push(Action::ExitLevel { frame });
            } else {
                let Some(slot) = t.next() else { die("save/load needs a slot") };
                let slot = atoi(slot);
                if !(0..=5).contains(&slot) {
                    die("slot must be 0..5");
                }
                if tok == b"save" {
                    let desc = rest_of_line(&mut t).unwrap_or_default();
                    // M_StringCopy into desc[SAVESTRINGSIZE+1].
                    let mut desc = desc;
                    desc.truncate(63);
                    c.actions.push(Action::Save { frame, slot, desc });
                } else {
                    c.actions.push(Action::Load { frame, slot });
                }
            }
        } else {
            die("unknown case line");
        }
    }
    if c.iwad.is_empty() {
        die("case has no iwad line");
    }
    c
}

/// The runner: the trace file, the frame counter and the key schedule.
struct Runner {
    out: BufWriter<File>,
    /// The harness frame (`frame` of harness.c).
    frame: i64,
    /// `draw_index`: DG_DrawFrame calls within this frame.
    draw_index: u32,
    keys: Vec<KeyEvent>,
    keypos: usize,
}

impl Runner {
    /// Hashes one presented frame the way `DG_DrawFrame` does: the
    /// 320x200 palette indices scaled x2 to 640x400 pixels of
    /// `0x00RRGGBB`, each hashed as 4 little-endian bytes.
    fn draw_frame(&mut self, screen: &[u8], pal: &[[u8; 3]; 256]) {
        let mut h = crate::FNV_OFFSET;
        let put = |h: &mut u64, pix: u32| {
            let b = pix.to_le_bytes();
            for &x in &b {
                *h ^= u64::from(x);
                *h = h.wrapping_mul(crate::FNV_PRIME);
            }
        };
        for y in 0..SCREENH {
            // cmap_to_fb writes each pixel fb_scaling times per row, and
            // the row is drawn fb_scaling times: a 2x2 block of them.
            for _ in 0..2 {
                for x in 0..SCREENW {
                    let c = pal[screen[y * SCREENW + x] as usize];
                    let pix = (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]);
                    put(&mut h, pix);
                    put(&mut h, pix);
                }
            }
        }
        let _ = writeln!(self.out, "V {} {} {:016x}", self.frame, self.draw_index, h);
        self.draw_index += 1;
    }

    /// Writes the sound and music device lines collected so far.
    fn flush_sound(&mut self, g: &mut Game) {
        let lines: Vec<String> = std::mem::take(&mut g.world.snd.out);
        for l in &lines {
            let (word, rest) = match l.split_once(' ') {
                Some((w, r)) => (w, r),
                None => (l.as_str(), ""),
            };
            let mapped = match word {
                "S" => format!("A {} {}", self.frame, rest),
                "M" => {
                    let (kw, arg) = match rest.split_once(' ') {
                        Some((k, a)) => (k, a),
                        None => (rest, ""),
                    };
                    let kw = match kw {
                        "volume" => "mvol",
                        "register" => "mreg",
                        "play" => "mplay",
                        "stop" => "mstop",
                        "pause" => "mpause",
                        "resume" => "mresume",
                        "unregister" => "munreg",
                        other => other,
                    };
                    if arg.is_empty() {
                        format!("A {} {kw}", self.frame)
                    } else {
                        format!("A {} {kw} {}", self.frame, arg)
                    }
                }
                other => format!("A {} {other} {rest}", self.frame),
            };
            let _ = writeln!(self.out, "{mapped}");
        }
    }
}

impl Hooks for Runner {
    fn get_key(&mut self) -> Option<(bool, u8)> {
        // DG_GetKey: the next key event whose frame is due, in file order,
        // one per call.
        if self.keypos < self.keys.len() && self.keys[self.keypos].frame <= self.frame {
            let k = &self.keys[self.keypos];
            self.keypos += 1;
            return Some((k.pressed, k.key));
        }
        None
    }

    fn after_ticker(&mut self, g: &mut Game, _ml: &MainLoop) {
        self.flush_sound(g);
    }

    fn before_display(&mut self, g: &mut Game) {
        self.flush_sound(g);
    }

    fn frame(&mut self, _framecount: i32, screen: &[u8], pal: &[[u8; 3]; 256]) {
        self.draw_frame(screen, pal);
    }
}

/// FNV-1a over one 32-bit value as 4 little-endian bytes (`fnv_i32`).
fn fnv_i32(mut h: u64, v: i32) -> u64 {
    let b = (v as u32).to_le_bytes();
    for &x in &b {
        h ^= u64::from(x);
        h = h.wrapping_mul(crate::FNV_PRIME);
    }
    h
}

/// The `S` line's hash of the game state (HARNESS.md's field list).
fn state_hash(g: &Game, ml: &MainLoop) -> u64 {
    let w = &g.world;
    let mut h = crate::FNV_OFFSET;
    h = fnv_i32(h, w.gametic);
    h = fnv_i32(h, w.leveltime);
    h = fnv_i32(h, ml.gamestate);
    h = fnv_i32(h, w.gameaction);
    h = fnv_i32(h, w.gameskill);
    h = fnv_i32(h, w.gameepisode);
    h = fnv_i32(h, w.gamemap);
    h = fnv_i32(h, i32::from(ml.paused));
    h = fnv_i32(h, i32::from(ml.menu.active));
    h = fnv_i32(h, i32::from(w.automapactive));
    h = fnv_i32(h, w.rnd.prndindex);
    h = fnv_i32(h, w.rnd.rndindex);

    let p = &w.players[w.consoleplayer];
    h = fnv_i32(h, p.playerstate);
    h = fnv_i32(h, p.viewz);
    h = fnv_i32(h, p.viewheight);
    h = fnv_i32(h, p.deltaviewheight);
    h = fnv_i32(h, p.bob);
    h = fnv_i32(h, p.health);
    h = fnv_i32(h, p.armorpoints);
    h = fnv_i32(h, p.armortype);
    for i in 0..NUMPOWERS {
        h = fnv_i32(h, p.powers[i]);
    }
    for i in 0..NUMCARDS {
        h = fnv_i32(h, p.cards[i]);
    }
    h = fnv_i32(h, p.backpack);
    h = fnv_i32(h, p.readyweapon);
    h = fnv_i32(h, p.pendingweapon);
    for i in 0..NUMWEAPONS {
        h = fnv_i32(h, p.weaponowned[i]);
    }
    for i in 0..NUMAMMO {
        h = fnv_i32(h, p.ammo[i]);
        h = fnv_i32(h, p.maxammo[i]);
    }
    h = fnv_i32(h, p.cheats);
    h = fnv_i32(h, p.refire);
    h = fnv_i32(h, p.killcount);
    h = fnv_i32(h, p.itemcount);
    h = fnv_i32(h, p.secretcount);
    h = fnv_i32(h, p.damagecount);
    h = fnv_i32(h, p.bonuscount);
    h = fnv_i32(h, p.extralight);
    h = fnv_i32(h, p.fixedcolormap);

    // Every P_MobjThinker of the thinker list, in list order. The Vec is
    // the list: insertion order, minus the thinkers unlinked or freed.
    for t in &w.thinkers {
        if t.removed || t.freed {
            continue;
        }
        if let ThinkerKind::Mobj(m) = &t.kind {
            h = fnv_i32(h, m.type_);
            h = fnv_i32(h, m.x);
            h = fnv_i32(h, m.y);
            h = fnv_i32(h, m.z);
            h = fnv_i32(h, m.angle as i32);
            h = fnv_i32(h, m.momx);
            h = fnv_i32(h, m.momy);
            h = fnv_i32(h, m.momz);
            h = fnv_i32(h, m.health);
            h = fnv_i32(h, m.tics);
            h = fnv_i32(h, m.state);
            h = fnv_i32(h, m.flags);
            h = fnv_i32(h, m.movedir);
            h = fnv_i32(h, m.movecount);
            h = fnv_i32(h, m.reactiontime);
            h = fnv_i32(h, m.threshold);
        }
    }

    for s in &w.level.sectors {
        h = fnv_i32(h, s.floorheight);
        h = fnv_i32(h, s.ceilingheight);
        h = fnv_i32(h, i32::from(s.lightlevel));
        h = fnv_i32(h, i32::from(s.special));
        h = fnv_i32(h, i32::from(s.floorpic));
        h = fnv_i32(h, i32::from(s.ceilingpic));
    }
    h
}

/// `gamedescription` of d_main.c: the window title (no dehacked strings,
/// so `GetGameName` returns its argument unchanged).
fn game_title(w: &Wad, gamemode: GameMode) -> String {
    let is_freedoom = w.check_num_for_name(b"FREEDOOM") >= 0;
    let is_freedm = w.check_num_for_name(b"FREEDM") >= 0;
    let name: &str = if gamemode != GameMode::Commercial {
        if is_freedoom {
            "Freedoom: Phase 1"
        } else {
            match gamemode {
                GameMode::Retail => "The Ultimate DOOM",
                GameMode::Registered => "DOOM Registered",
                _ => "DOOM Shareware",
            }
        }
    } else if is_freedoom {
        if is_freedm {
            "FreeDM"
        } else {
            "Freedoom: Phase 2"
        }
    } else {
        "Unknown"
    };
    name.to_string()
}

/// `list_files` of the harness: every regular file under `dir`, sorted
/// bytewise by path, with its size and hash.
fn list_files(out: &mut BufWriter<File>, dir: &Path, rel: &str) {
    let mut path = dir.to_path_buf();
    if !rel.is_empty() {
        path.push(rel);
    }
    let entries = match std::fs::read_dir(&path) {
        Ok(e) => e,
        Err(_) => return,
    };
    let mut names: Vec<String> = entries
        .flatten()
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .filter(|n| n != "." && n != "..")
        .collect();
    names.sort_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    for name in names {
        let sub = if rel.is_empty() {
            name.clone()
        } else {
            format!("{rel}/{name}")
        };
        let full = dir.join(&sub);
        let Ok(st) = std::fs::metadata(&full) else { continue };
        if st.is_dir() {
            list_files(out, dir, &sub);
        } else if st.is_file() {
            let Ok(data) = std::fs::read(&full) else { continue };
            let _ = writeln!(out, "G {} {} {:016x}", sub, st.len(), fnv_bytes(&data));
        }
    }
}

/// `doom-headless run CASE OUT WORKDIR`.
pub fn run_mode(case_path: &str, out_path: &str, workdir: &str) -> ExitCode {
    let c = parse_case(case_path);

    let out = match File::create(out_path) {
        Ok(f) => BufWriter::new(f),
        Err(_) => die("cannot write"),
    };

    // chdir to the (empty) work directory, as the harness does.
    let workdir = match std::fs::canonicalize(workdir) {
        Ok(d) => d,
        Err(_) => die("bad workdir"),
    };
    if std::env::set_current_dir(&workdir).is_err() {
        die("bad workdir");
    }

    let mut runner = Runner {
        out,
        frame: 0,
        draw_index: 0,
        keys: c.keys.clone(),
        keypos: 0,
    };

    // The engine: W_AddFile, then D_DoomMain up to D_StartTitle.
    let mut wad = Wad::new();
    match wad.add_file(&c.iwad) {
        Ok(true) => {}
        _ => die("cannot load"),
    }
    wad.generate_hash_table();

    let iwad_bytes = c.iwad.clone();
    let mut argv: Vec<Vec<u8>> = vec![b"doom".to_vec(), b"-iwad".to_vec(), iwad_bytes.clone()];
    argv.extend(c.args.iter().cloned());

    let mut g = match Game::boot(wad, &iwad_bytes, &argv) {
        Ok(g) => g,
        Err(e) => die(&format!("cannot start: {}", e.0)),
    };
    // The virtual clock starts at 1 (I_GetTime treats 0 as "not started").
    g.world.snd.vclock = 1;

    let mut ml = MainLoop::new();
    match Video::new(&mut g) {
        Ok(v) => ml.video = Some(Box::new(v)),
        Err(e) => die(&format!("cannot start: {}", e.0)),
    }

    // D_DoomMain's tail: G_InitNew or D_StartTitle, then D_DoomLoop,
    // which sets the window title and runs the first doomgeneric_Tick.
    let started = if g.opts.autostart {
        let (skill, episode, map) = (g.opts.startskill, g.opts.startepisode, g.opts.startmap);
        ml.init_new(&mut g, skill, episode, map)
    } else {
        ml.start_title(&mut g);
        Ok(())
    };
    if let Err(e) = started {
        die(&format!("cannot start: {}", e.0));
    }

    // The device lines D_DoomMain already queued (S_Init's music volume)
    // come before the window title D_DoomLoop sets.
    runner.flush_sound(&mut g);

    // I_SetWindowTitle(gamedescription), from D_DoomLoop.
    let title = game_title(&g.wad, g.world.gamemode);
    let _ = writeln!(runner.out, "T {} {}", runner.frame, title);

    if let Err(e) = ml.start(&mut g, &mut runner) {
        runner.flush_sound(&mut g);
        let _ = writeln!(runner.out, "E {}", runner.frame);
        list_files(&mut runner.out, &workdir, "");
        let _ = runner.out.flush();
        die(&format!("cannot start: {}", e.0));
    }
    runner.flush_sound(&mut g);
    let h = state_hash(&g, &ml);
    let _ = writeln!(runner.out, "S {} {:016x}", runner.frame, h);

    for frame in 1..=c.frames {
        runner.frame = frame;
        runner.draw_index = 0;
        run_actions(&mut runner, &mut g, &mut ml, &c.actions);
        if let Err(e) = ml.tick(&mut g, &mut runner) {
            runner.flush_sound(&mut g);
            let _ = writeln!(runner.out, "E {}", runner.frame);
            list_files(&mut runner.out, &workdir, "");
            let _ = runner.out.flush();
            die(&format!("engine error: {}", e.0));
        }
        runner.flush_sound(&mut g);
        let h = state_hash(&g, &ml);
        let _ = writeln!(runner.out, "S {} {:016x}", runner.frame, h);
        // I_Quit / I_Error end the run where it stands.
        if g.world.quit || g.world.unimplemented.is_some() {
            break;
        }
    }

    // finish(): a recorded demo would be written here (-record comes with
    // the save increment); then the E line and the files of WORKDIR.
    let _ = writeln!(runner.out, "E {}", runner.frame);
    list_files(&mut runner.out, &workdir, "");
    let _ = runner.out.flush();
    ExitCode::SUCCESS
}

/// The `save`/`load`/`exitlevel` actions due at the start of this frame.
fn run_actions(runner: &mut Runner, g: &mut Game, ml: &mut MainLoop, actions: &[Action]) {
    for a in actions {
        let frame = match a {
            Action::Save { frame, .. } | Action::Load { frame, .. } | Action::ExitLevel { frame } => *frame,
        };
        if frame != runner.frame {
            continue;
        }
        match a {
            Action::ExitLevel { .. } => {
                if ml.gamestate == 0 {
                    // GS_LEVEL: G_ExitLevel.
                    g.world.exit_level();
                }
            }
            // G_SaveGame / G_LoadGame come with the save increment.
            a => {
                let slot = match a {
                    Action::Save { slot, desc, .. } => {
                        eprintln!("doom-headless: save action {:?} (slot {slot}) is not implemented yet", desc);
                        *slot
                    }
                    Action::Load { slot, .. } => *slot,
                    _ => 0,
                };
                eprintln!("doom-headless: save/load action (slot {slot}) is not implemented yet");
            }
        }
    }
}

/// The harness's `iwad_path`: `$DOOM_IWAD_DIR` (default /opt/freedoom)
/// joined with the name, as bytes.
fn iwad_bytes(name: &[u8]) -> Vec<u8> {
    if name.contains(&b'/') || name == b".." || name == b"." {
        die("bad iwad name");
    }
    let dir = std::env::var("DOOM_IWAD_DIR").unwrap_or_default();
    let dir = if dir.is_empty() { "/opt/freedoom".to_string() } else { dir };
    let mut p = dir.into_bytes();
    p.push(b'/');
    p.extend_from_slice(name);
    p
}