//! The specials system (`p_spec.c`, `p_lights.c`, `p_switch.c`, `p_doors.c`,
//! `p_floor.c`, `p_ceilng.c`): sector/line specials and the thinkers they
//! spawn (lights; doors; plats; floors; ceilings).
//!
//! Door thinkers (`SPEC_DOOR`, `p_doors.rs`) cover C's whole door system:
//! `EV_DoDoor` (cross-line 2/3/4/16/75/76/86/90/105-110 and the use-line
//! switch cases), `EV_VerticalDoor` (the manual use cases 1/26/27/28/
//! 31-34/117/118), `EV_DoLockedDoor` (99/133-137), shoot 46, and the
//! sector specials 10/14 (`P_SpawnDoorCloseIn30`,
//! `P_SpawnDoorRaiseIn5Mins`). The ceiling moves through `T_MovePlane`
//! (`p_plats.rs`); not-yet-ported kinds print `SPEC_UNIMPL` instead of
//! diverging silently.
//!
//! Floor thinkers (`SPEC_FLOOR`, `p_floor.rs`) cover `EV_DoFloor` /
//! `T_MoveFloor` and the pure-floor cross cases 19/36/37/38/56/58/59/119/130
//! and shoot 24; `raiseToTexture` (cross 30/34/96) stays unimplemented
//! until the `textureheight[]` table is ported.
//!
//! Ceiling thinkers (`SPEC_CEILING`, `p_ceil.rs`) cover `EV_DoCeiling` /
//! `T_MoveCeiling` and the ceiling cross cases 6/25/40/44/72/73/74/77/141
//! and use cases 41/43/49; `EV_BuildStairs` (cross 5/8, use 127) stays
//! unimplemented.
//!
//! `P_SpawnSpecials` runs right after the thing loop in `P_SetupLevel`
//! (`p_setup.c:827-829`, after the ique reset): it walks every sector whose
//! `special` is nonzero, clears `sector->special`, and spawns the matching
//! thinker. Those thinkers then run every tic from `P_RunThinkers` (via the
//! port's `p_ticker`).
//!
//! Specials thinkers live in the same `thinkers` Vec as mobj thinkers, in
//! spawn order -- which matches the C `thinkercap` list walk (`P_RunThinkers`
//! walks `thinkercap.next`, oldest first). They carry `is_mobj == false`, so
//! the state hash never sees them directly; their hashed effect is through
//! `sector.lightlevel` / `sector.special` (and later floor/ceiling heights).

use crate::engine::Engine;
use crate::game::Thinker;
use crate::info;
use crate::p_ceil::{
    CRUSH_AND_RAISE, FAST_CRUSH_AND_RAISE, LOWER_AND_CRUSH, LOWER_TO_FLOOR, RAISE_TO_HIGHEST,
    SILENT_CRUSH_AND_RAISE,
};
use crate::p_map::ML_SECRET;
use crate::p_plats::{
    PLAT_BLAZE, PLAT_DWUS, PLAT_PERPETUAL, PLAT_RAISECHANGE, PLAT_RAISENEAREST,
};
use crate::p_setup::FRACUNIT;

/// Specials thinker kinds (`Thinker::spec`).
pub const SPEC_LIGHTFLASH: i32 = 1;
pub const SPEC_STROBE: i32 = 2;
pub const SPEC_GLOW: i32 = 3;
pub const SPEC_FIREFLICKER: i32 = 4;
/// Plat thinkers (task 1771, `p_plats.c`): the plat data lives in the
/// Thinker's `plat_*` fields; `t_plat_raise` is the think function.
pub const SPEC_PLAT: i32 = 5;
/// Door thinkers (task 1771, `p_doors.c`): the door data lives in the
/// Thinker's `door_*` fields; `t_vertical_door` is the think function.
pub const SPEC_DOOR: i32 = 6;

/// `vldoor_e` (p_spec.h): `door->type` values.
pub const VLD_NORMAL: i32 = 0;
pub const VLD_CLOSE30THENOPEN: i32 = 1;
pub const VLD_CLOSE: i32 = 2;
pub const VLD_OPEN: i32 = 3;
pub const VLD_RAISEIN5MINS: i32 = 4;
pub const VLD_BLAZE_RAISE: i32 = 5;
pub const VLD_BLAZE_OPEN: i32 = 6;
pub const VLD_BLAZE_CLOSE: i32 = 7;

/// Floor thinkers (task 1771, `p_floor.rs`): the floor data lives in the
/// Thinker's `floor_*` fields; `t_move_floor` is the think function.
pub const SPEC_FLOOR: i32 = 7;

/// Ceiling thinkers (`p_ceil.rs`, p_ceilng.c): the ceiling data lives in
/// the Thinker's `ceil_*` fields; `t_move_ceiling` is the think function.
pub const SPEC_CEILING: i32 = 8;

/// `floor_e` (p_spec.h): `floor->type` values.
pub const LOWER_FLOOR: i32 = 0;
pub const LOWER_FLOOR_TO_LOWEST: i32 = 1;
pub const TURBO_LOWER: i32 = 2;
pub const RAISE_FLOOR: i32 = 3;
pub const RAISE_FLOOR_TO_NEAREST: i32 = 4;
pub const RAISE_TO_TEXTURE: i32 = 5;
pub const LOWER_AND_CHANGE: i32 = 6;
pub const RAISE_FLOOR_24: i32 = 7;
pub const RAISE_FLOOR_24_AND_CHANGE: i32 = 8;
pub const RAISE_FLOOR_CRUSH: i32 = 9;
pub const RAISE_FLOOR_TURBO: i32 = 10;
pub const DONUT_RAISE: i32 = 11;
pub const RAISE_FLOOR_512: i32 = 12;

/// `p_spec.h:173-176`.
pub const GLOWSPEED: i32 = 8;
pub const STROBEBRIGHT: i32 = 5;
pub const FASTDARK: i32 = 15;
pub const SLOWDARK: i32 = 35;

/// `p_spec.c:136`: vanilla limit on scrolling-wall linedefs.
pub const MAXLINEANIMS: usize = 64;

/// `MAXBUTTONS` / `BUTTONTIME` (p_spec.h).
pub const MAXBUTTONS: usize = 16;
pub const BUTTONTIME: i32 = 35;
/// Sound-origin ids at or below this value mean "the soundorg pointer field
/// of `buttonlist[BUTTON_ORIGIN_BASE - id]`" (see `p_update_buttons`).
pub const BUTTON_ORIGIN_BASE: i32 = -100000;

/// `button_t` (p_spec.h): bwhere_e where is 0 top / 1 middle / 2 bottom.
#[derive(Clone, Copy, Default)]
pub struct Button {
    pub line: Option<usize>,
    pub where_: i32,
    pub btexture: [u8; 8],
    pub btimer: i32,
    pub soundorg: Option<usize>,
}

/// `alphSwitchList` (p_switch.c).
pub const ALPH_SWITCH_LIST: [(&str, &str, i32); 40] = [
    ("SW1BRCOM", "SW2BRCOM", 1), ("SW1BRN1", "SW2BRN1", 1), ("SW1BRN2", "SW2BRN2", 1),
    ("SW1BRNGN", "SW2BRNGN", 1), ("SW1BROWN", "SW2BROWN", 1), ("SW1COMM", "SW2COMM", 1),
    ("SW1COMP", "SW2COMP", 1), ("SW1DIRT", "SW2DIRT", 1), ("SW1EXIT", "SW2EXIT", 1),
    ("SW1GRAY", "SW2GRAY", 1), ("SW1GRAY1", "SW2GRAY1", 1), ("SW1METAL", "SW2METAL", 1),
    ("SW1PIPE", "SW2PIPE", 1), ("SW1SLAD", "SW2SLAD", 1), ("SW1STARG", "SW2STARG", 1),
    ("SW1STON1", "SW2STON1", 1), ("SW1STON2", "SW2STON2", 1), ("SW1STONE", "SW2STONE", 1),
    ("SW1STRTN", "SW2STRTN", 1),
    ("SW1BLUE", "SW2BLUE", 2), ("SW1CMT", "SW2CMT", 2), ("SW1GARG", "SW2GARG", 2),
    ("SW1GSTON", "SW2GSTON", 2), ("SW1HOT", "SW2HOT", 2), ("SW1LION", "SW2LION", 2),
    ("SW1SATYR", "SW2SATYR", 2), ("SW1SKIN", "SW2SKIN", 2), ("SW1VINE", "SW2VINE", 2),
    ("SW1WOOD", "SW2WOOD", 2),
    ("SW1PANEL", "SW2PANEL", 3), ("SW1ROCK", "SW2ROCK", 3), ("SW1MET2", "SW2MET2", 3),
    ("SW1WDMET", "SW2WDMET", 3), ("SW1BRIK", "SW2BRIK", 3), ("SW1MOD1", "SW2MOD1", 3),
    ("SW1ZIM", "SW2ZIM", 3), ("SW1STON6", "SW2STON6", 3), ("SW1TEK", "SW2TEK", 3),
    ("SW1MARB", "SW2MARB", 3), ("SW1SKULL", "SW2SKULL", 3),
];

impl Engine {
    /// `getNextSector` (`p_spec.c:250`): the sector on the other side of
    /// `line` from `sec`; `None` for one-sided lines.
    pub fn get_next_sector(&self, line: usize, sec: usize) -> Option<usize> {
        let lvl = self.level.as_ref().unwrap();
        let l = &lvl.lines[line];
        if l.flags & crate::p_map::ML_TWOSIDED == 0 {
            return None;
        }
        if l.frontsector == Some(sec) {
            l.backsector
        } else {
            l.frontsector
        }
    }

    /// `P_FindMinSurroundingLight` (`p_spec.c:464`): the lowest lightlevel
    /// among the sectors adjacent to `sec`, capped at `max`.
    pub fn p_find_min_surrounding_light(&self, sec: usize, max: i32) -> i32 {
        let lvl = self.level.as_ref().unwrap();
        let mut min = max;
        let linecount = lvl.sectors[sec].linecount as usize;
        for i in 0..linecount {
            let line = lvl.sectors[sec].lines[i];
            if let Some(check) = self.get_next_sector(line, sec) {
                let ll = lvl.sectors[check].lightlevel as i32;
                if ll < min {
                    min = ll;
                }
            }
        }
        min
    }

    /// `P_SpawnSpecials` (`p_spec.c:1374`): init special sectors, line
    /// effects, and the active specials lists. Runs from `load_level` right
    /// after the thing loop (`p_setup.c:829`), after the ique reset
    /// (`p_setup.c:827`).
    pub fn p_spawn_specials(&mut self) {
        // See if -TIMER was specified: `timelimit > 0 && deathmatch`. The
        // harness passes neither, so levelTimer stays false (and is not
        // state-hashed anyway).

        // Init special SECTORs.
        let numsectors = self.level.as_ref().unwrap().sectors.len();
        for i in 0..numsectors {
            let special = self.level.as_ref().unwrap().sectors[i].special;
            match special {
                1 => self.p_spawn_light_flash(i), // FLICKERING LIGHTS
                // STROBE FAST
                2 => self.p_spawn_strobe_flash(i, FASTDARK, 0),
                // STROBE SLOW
                3 => self.p_spawn_strobe_flash(i, SLOWDARK, 0),
                4 => {
                    // STROBE FAST/DEATH SLIME
                    self.p_spawn_strobe_flash(i, FASTDARK, 0);
                    self.level.as_mut().unwrap().sectors[i].special = 4;
                }
                8 => self.p_spawn_glowing_light(i), // GLOWING LIGHT
                9 => self.totalsecret += 1,         // SECRET SECTOR
                // DOOR CLOSE IN 30 SECONDS
                10 => self.p_spawn_door_close_in_30(i),
                // SYNC STROBE SLOW
                12 => self.p_spawn_strobe_flash(i, SLOWDARK, 1),
                // SYNC STROBE FAST
                13 => self.p_spawn_strobe_flash(i, FASTDARK, 1),
                // DOOR RAISE IN 5 MINUTES
                14 => self.p_spawn_door_raise_in_5_mins(i),
                17 => self.p_spawn_fire_flicker(i), // fireflicker
                _ => {}
            }
        }

        // Init line EFFECTs: special 48 = firstcol scroll+ (capped at
        // MAXLINEANIMS).
        self.numlinespecials = 0;
        self.linespeciallist.clear();
        let numlines = self.level.as_ref().unwrap().lines.len();
        for i in 0..numlines {
            let special = self.level.as_ref().unwrap().lines[i].special;
            if special == 48 {
                if self.linespeciallist.len() >= MAXLINEANIMS {
                    // I_Error("Too many scrolling wall linedefs! ...")
                    panic!("Too many scrolling wall linedefs!");
                }
                self.linespeciallist.push(i);
                self.numlinespecials += 1;
            }
        }

        // activeplats/activeceilings init in Engine::new; buttonlist init
        // lands with the remaining specials work.
    }

    /// `P_SpawnLightFlash` (`p_lights.c:117`): flickering lights (sector
    /// special 1). Clears `sector->special` first ("nothing special about it
    /// during gameplay").
    pub fn p_spawn_light_flash(&mut self, sector: usize) {
        // nothing special about it during gameplay
        self.level.as_mut().unwrap().sectors[sector].special = 0;
        let maxlight = self.level.as_ref().unwrap().sectors[sector].lightlevel as i32;
        let minlight = self.p_find_min_surrounding_light(sector, maxlight);
        let mut t = Thinker::default();
        t.is_mobj = false;
        t.spec = Some(SPEC_LIGHTFLASH);
        t.spec_sector = Some(sector);
        t.spec_maxlight = maxlight;
        t.spec_minlight = minlight;
        // maxtime = 64, mintime = 7; the spawn-time roll keeps prndindex in
        // lockstep with the reference.
        t.spec_count = (self.random.p_random() & 64) + 1;
        self.thinkers.push(t);
    }

    /// `T_LightFlash` (`p_lights.c:95`).
    fn t_light_flash(&mut self, i: u32) {
        let t = &mut self.thinkers[i as usize];
        let sector = t.spec_sector.unwrap();
        t.spec_count -= 1;
        if t.spec_count != 0 {
            return;
        }
        let ll = self.level.as_ref().unwrap().sectors[sector].lightlevel as i32;
        if ll == t.spec_maxlight {
            self.level.as_mut().unwrap().sectors[sector].lightlevel = t.spec_minlight as i16;
            // mintime = 7
            t.spec_count = (self.random.p_random() & 7) + 1;
        } else {
            self.level.as_mut().unwrap().sectors[sector].lightlevel = t.spec_maxlight as i16;
            // maxtime = 64
            t.spec_count = (self.random.p_random() & 64) + 1;
        }
    }

    /// `P_SpawnStrobeFlash` (`p_lights.c:174`).
    pub fn p_spawn_strobe_flash(&mut self, sector: usize, fastorslow: i32, insync: i32) {
        let maxlight = self.level.as_ref().unwrap().sectors[sector].lightlevel as i32;
        let mut minlight = self.p_find_min_surrounding_light(sector, maxlight);
        if minlight == maxlight {
            minlight = 0;
        }
        // nothing special about it during gameplay
        self.level.as_mut().unwrap().sectors[sector].special = 0;
        let mut t = Thinker::default();
        t.is_mobj = false;
        t.spec = Some(SPEC_STROBE);
        t.spec_sector = Some(sector);
        t.spec_darktime = fastorslow;
        t.spec_brighttime = STROBEBRIGHT;
        t.spec_maxlight = maxlight;
        t.spec_minlight = minlight;
        if insync == 0 {
            t.spec_count = (self.random.p_random() & 7) + 1;
        } else {
            t.spec_count = 1;
        }
        self.thinkers.push(t);
    }

    /// `T_StrobeFlash` (`p_lights.c:148`).
    fn t_strobe_flash(&mut self, i: u32) {
        let t = &mut self.thinkers[i as usize];
        let sector = t.spec_sector.unwrap();
        t.spec_count -= 1;
        if t.spec_count != 0 {
            return;
        }
        let ll = self.level.as_ref().unwrap().sectors[sector].lightlevel as i32;
        if ll == t.spec_minlight {
            self.level.as_mut().unwrap().sectors[sector].lightlevel = t.spec_maxlight as i16;
            t.spec_count = t.spec_brighttime;
        } else {
            self.level.as_mut().unwrap().sectors[sector].lightlevel = t.spec_minlight as i16;
            t.spec_count = t.spec_darktime;
        }
    }

    /// `P_SpawnGlowingLight` (`p_lights.c:333`): glowing lights (sector
    /// special 8).
    pub fn p_spawn_glowing_light(&mut self, sector: usize) {
        let maxlight = self.level.as_ref().unwrap().sectors[sector].lightlevel as i32;
        let minlight = self.p_find_min_surrounding_light(sector, maxlight);
        self.level.as_mut().unwrap().sectors[sector].special = 0;
        let mut t = Thinker::default();
        t.is_mobj = false;
        t.spec = Some(SPEC_GLOW);
        t.spec_sector = Some(sector);
        t.spec_minlight = minlight;
        t.spec_maxlight = maxlight;
        t.spec_direction = -1;
        self.thinkers.push(t);
    }

    /// `T_Glow` (`p_lights.c:305`).
    fn t_glow(&mut self, i: u32) {
        let t = &mut self.thinkers[i as usize];
        let sector = t.spec_sector.unwrap();
        match t.spec_direction {
            -1 => {
                // DOWN
                let ll = self.level.as_ref().unwrap().sectors[sector].lightlevel as i32;
                let ll2 = ll - GLOWSPEED;
                self.level.as_mut().unwrap().sectors[sector].lightlevel = ll2 as i16;
                if ll2 <= t.spec_minlight {
                    self.level.as_mut().unwrap().sectors[sector].lightlevel =
                        (ll2 + GLOWSPEED) as i16;
                    t.spec_direction = 1;
                }
            }
            1 => {
                // UP
                let ll = self.level.as_ref().unwrap().sectors[sector].lightlevel as i32;
                let ll2 = ll + GLOWSPEED;
                self.level.as_mut().unwrap().sectors[sector].lightlevel = ll2 as i16;
                if ll2 >= t.spec_maxlight {
                    self.level.as_mut().unwrap().sectors[sector].lightlevel =
                        (ll2 - GLOWSPEED) as i16;
                    t.spec_direction = -1;
                }
            }
            _ => {}
        }
    }

    /// `P_SpawnFireFlicker` (`p_lights.c:64`): firelight flicker (sector
    /// special 17).
    pub fn p_spawn_fire_flicker(&mut self, sector: usize) {
        // Note that we are resetting sector attributes.
        // Nothing special about it during gameplay.
        self.level.as_mut().unwrap().sectors[sector].special = 0;
        let maxlight = self.level.as_ref().unwrap().sectors[sector].lightlevel as i32;
        let minlight = self.p_find_min_surrounding_light(sector, maxlight) + 16;
        let mut t = Thinker::default();
        t.is_mobj = false;
        t.spec = Some(SPEC_FIREFLICKER);
        t.spec_sector = Some(sector);
        t.spec_maxlight = maxlight;
        t.spec_minlight = minlight;
        t.spec_count = 4;
        self.thinkers.push(t);
    }

    /// `T_FireFlicker` (`p_lights.c:42`).
    fn t_fire_flicker(&mut self, i: u32) {
        let t = &mut self.thinkers[i as usize];
        let sector = t.spec_sector.unwrap();
        t.spec_count -= 1;
        if t.spec_count != 0 {
            return;
        }
        let amount = (self.random.p_random() & 3) * 16;
        let ll = self.level.as_ref().unwrap().sectors[sector].lightlevel as i32;
        if ll - amount < t.spec_minlight {
            self.level.as_mut().unwrap().sectors[sector].lightlevel = t.spec_minlight as i16;
        } else {
            self.level.as_mut().unwrap().sectors[sector].lightlevel =
                (t.spec_maxlight - amount) as i16;
        }
        t.spec_count = 4;
    }

    /// Run one specials thinker's think function (dispatched from
    /// `p_ticker`, mirroring the C `thinker.function` call in
    /// `P_RunThinkers`).
    /// `P_UpdateSpecials`' "ANIMATE LINE SPECIALS" loop (p_spec.c:1124):
    /// special 48 scrolls the first column of its front side.
    pub fn p_update_line_specials(&mut self) {
        for k in 0..self.linespeciallist.len() {
            let li = self.linespeciallist[k];
            if let Some(lvl) = self.level.as_mut() {
                if lvl.lines[li].special == 48 {
                    let sn = lvl.lines[li].sidenum[0] as usize;
                    lvl.sides[sn].textureoffset =
                        lvl.sides[sn].textureoffset.wrapping_add(crate::p_setup::FRACUNIT);
                }
            }
        }
    }

    pub fn p_spec_thinker(&mut self, i: u32, kind: i32) {
        match kind {
            SPEC_LIGHTFLASH => self.t_light_flash(i),
            SPEC_STROBE => self.t_strobe_flash(i),
            SPEC_GLOW => self.t_glow(i),
            SPEC_FIREFLICKER => self.t_fire_flicker(i),
            SPEC_PLAT => self.t_plat_raise(i),
            SPEC_DOOR => self.t_vertical_door(i),
            SPEC_FLOOR => self.t_move_floor(i),
            SPEC_CEILING => self.t_move_ceiling(i),
            _ => {}
        }
    }
}

// ---------------------------------------------------------------------------
// Specials dispatch (task 1771): P_CrossSpecialLine / P_UseSpecialLine /
// P_ShootSpecialLine (p_spec.c / p_switch.c), the light line events
// (p_lights.c), P_ChangeSwitchTexture (p_switch.c), the floor finders
// (p_spec.c) and P_PlayerInSpecialSector (p_spec.c).
//
// The plat events are ported in full; the light events too. Door/floor/
// ceiling/stairs/teleport/donut events are NOT ported yet — their case
// numbers sit in the CROSS_UNIMPL / USE_UNIMPL tables below and print
// SPEC_UNIMPL to stderr (run.py nulls stderr; manual runs see it) so the
// demo harness shows exactly which events the 8 demo cases still need.
// Line specials C does not handle at all stay silent.
// ---------------------------------------------------------------------------

/// `MAX_ADJOINING_SECTORS` (p_spec.c): the overflow-emulation limit for
/// `P_FindNextHighestFloor`.
const MAX_ADJOINING_SECTORS: usize = 20;

/// Every use-line special C handles (p_switch.c:265-648) that the port has
/// not implemented yet. Printing these is instrumentation, not behavior.
const USE_UNIMPL: &[i32] = &[7, 9, 51, 127];

/// Every cross-line special C handles (p_spec.c:549-965) that the port has
/// not implemented yet.
const CROSS_UNIMPL: &[i32] = &[8, 30, 34, 57, 64, 79, 96, 100, 104, 121, 124];

impl Engine {
    /// Instrumented stub: C handles this special, the port does not yet.
    fn spec_unimpl(&self, kind: &str, special: i32, linenum: usize) {
        eprintln!(
            "SPEC_UNIMPL {} special={} line={} lt={}",
            kind, special, linenum, self.leveltime
        );
    }

    /// `P_CrossSpecialLine` (p_spec.c:493) — trigger lines.
    pub fn p_cross_special_line(&mut self, linenum: usize, side: i32, thing: u32) {
        let special = self.level.as_ref().unwrap().lines[linenum].special as i32;
        if std::env::var_os("DOOM1771_SPEC").is_some() {
            eprintln!(
                "SPEC_CROSS special={} line={} thing={} lt={}",
                special, linenum, thing, self.leveltime
            );
        }
        if self.thinkers[thing as usize].player.is_none() {
            // C: projectiles never trigger; monsters only a short list.
            let t = self.thinkers[thing as usize].type_;
            if t == info::MT_ROCKET as i32
                || t == info::MT_PLASMA as i32
                || t == info::MT_BFG as i32
                || t == info::MT_TROOPSHOT as i32
                || t == info::MT_HEADSHOT as i32
                || t == info::MT_BRUISERSHOT as i32
            {
                return;
            }
            if !matches!(special, 39 | 97 | 125 | 126 | 4 | 10 | 88) {
                return;
            }
        }
        match special {
            // ---- plats (p_plats.c) — ported in full ----
            10 => {
                self.ev_do_plat(linenum, PLAT_DWUS, 0);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            22 => {
                self.ev_do_plat(linenum, PLAT_RAISENEAREST, 0);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            53 => {
                self.ev_do_plat(linenum, PLAT_PERPETUAL, 0);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            54 => {
                self.ev_stop_plat(linenum);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            87 => {
                self.ev_do_plat(linenum, PLAT_PERPETUAL, 0);
            }
            88 => {
                self.ev_do_plat(linenum, PLAT_DWUS, 0);
            }
            89 => {
                self.ev_stop_plat(linenum);
            }
            95 => {
                self.ev_do_plat(linenum, PLAT_RAISENEAREST, 0);
            }
            120 => {
                self.ev_do_plat(linenum, PLAT_BLAZE, 0);
            }
            // ---- lights (p_lights.c) — ported ----
            12 => {
                self.ev_light_turn_on(linenum, 0);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            13 => {
                self.ev_light_turn_on(linenum, 255);
                self.level.as_mut().unwrap().lines[linenum].special =  0;
            }
            17 => {
                self.ev_start_light_strobing(linenum);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            35 => {
                self.ev_light_turn_on(linenum, 35);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            80 => {
                self.ev_light_turn_on(linenum, 0);
            }
            81 => {
                self.ev_light_turn_on(linenum, 255);
            }
            // ---- doors (p_doors.c) — ported (bodies p_spec.c:549-965) ----
            2 => {
                // Open Door
                self.ev_do_door(linenum, VLD_OPEN);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            3 => {
                // Close Door
                self.ev_do_door(linenum, VLD_CLOSE);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            4 => {
                // Raise Door
                self.ev_do_door(linenum, VLD_NORMAL);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            16 => {
                // Close Door 30
                self.ev_do_door(linenum, VLD_CLOSE30THENOPEN);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            75 => {
                // Close Door (retrigger)
                self.ev_do_door(linenum, VLD_CLOSE);
            }
            76 => {
                // Close Door 30 (retrigger)
                self.ev_do_door(linenum, VLD_CLOSE30THENOPEN);
            }
            86 => {
                // Open Door (retrigger)
                self.ev_do_door(linenum, VLD_OPEN);
            }
            90 => {
                // Raise Door (retrigger)
                self.ev_do_door(linenum, VLD_NORMAL);
            }
            105 => {
                // Blazing Door Raise (retrigger)
                self.ev_do_door(linenum, VLD_BLAZE_RAISE);
            }
            106 => {
                // Blazing Door Open (retrigger)
                self.ev_do_door(linenum, VLD_BLAZE_OPEN);
            }
            107 => {
                // Blazing Door Close (retrigger)
                self.ev_do_door(linenum, VLD_BLAZE_CLOSE);
            }
            108 => {
                // Blazing Door Raise
                self.ev_do_door(linenum, VLD_BLAZE_RAISE);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            109 => {
                // Blazing Door Open
                self.ev_do_door(linenum, VLD_BLAZE_OPEN);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            110 => {
                // Blazing Door Close
                self.ev_do_door(linenum, VLD_BLAZE_CLOSE);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            // ---- floors (p_floor.rs) — ported (bodies p_spec.c:596-792) ----
            19 => {
                // Lower Floor
                self.ev_do_floor(linenum, LOWER_FLOOR);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            36 => {
                // Lower Floor (TURBO)
                self.ev_do_floor(linenum, TURBO_LOWER);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            37 => {
                // LowerAndChange
                self.ev_do_floor(linenum, LOWER_AND_CHANGE);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            38 => {
                // Lower Floor To Lowest
                self.ev_do_floor(linenum, LOWER_FLOOR_TO_LOWEST);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            56 => {
                // Raise Floor Crush
                self.ev_do_floor(linenum, RAISE_FLOOR_CRUSH);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            58 => {
                // Raise Floor 24
                self.ev_do_floor(linenum, RAISE_FLOOR_24);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            59 => {
                // Raise Floor 24 And Change
                self.ev_do_floor(linenum, RAISE_FLOOR_24_AND_CHANGE);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            119 => {
                // Raise floor to nearest surr. floor
                self.ev_do_floor(linenum, RAISE_FLOOR_TO_NEAREST);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            130 => {
                // Raise Floor Turbo
                self.ev_do_floor(linenum, RAISE_FLOOR_TURBO);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            // ---- floors (p_floor.c) ----
            5 => {
                // Raise Floor (p_spec.c:571)
                self.ev_do_floor(linenum, RAISE_FLOOR);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            // ---- ceilings (p_ceil.rs) — ported (bodies p_spec.c:549-965) ----
            6 => {
                // Fast Ceiling Crush & Raise
                self.ev_do_ceiling(linenum, FAST_CRUSH_AND_RAISE);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            25 => {
                // Ceiling Crush and Raise
                self.ev_do_ceiling(linenum, CRUSH_AND_RAISE);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            40 => {
                // RaiseCeilingLowerFloor
                self.ev_do_ceiling(linenum, RAISE_TO_HIGHEST);
                self.ev_do_floor(linenum, LOWER_FLOOR_TO_LOWEST);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            44 => {
                // Ceiling Crush
                self.ev_do_ceiling(linenum, LOWER_AND_CRUSH);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            141 => {
                // Silent Ceiling Crush & Raise
                self.ev_do_ceiling(linenum, SILENT_CRUSH_AND_RAISE);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            72 => {
                // Ceiling Crush (retrigger)
                self.ev_do_ceiling(linenum, LOWER_AND_CRUSH);
            }
            73 => {
                // Ceiling Crush and Raise (retrigger)
                self.ev_do_ceiling(linenum, CRUSH_AND_RAISE);
            }
            74 => {
                // Ceiling Crush Stop (retrigger)
                self.ev_ceiling_crush_stop(linenum);
            }
            77 => {
                // Fast Ceiling Crush & Raise (retrigger)
                self.ev_do_ceiling(linenum, FAST_CRUSH_AND_RAISE);
            }
            // ---- teleports (p_telept.rs) — ported (bodies p_spec.c:664-950) ----
            39 => {
                // TELEPORT!
                self.ev_teleport(linenum, side, thing);
                self.level.as_mut().unwrap().lines[linenum].special = 0;
            }
            97 => {
                // TELEPORT (retrigger)
                self.ev_teleport(linenum, side, thing);
            }
            125 => {
                // TELEPORT, monsters only (C: no clear for players)
                if self.thinkers[thing as usize].player.is_none() {
                    self.ev_teleport(linenum, side, thing);
                    self.level.as_mut().unwrap().lines[linenum].special = 0;
                }
            }
            126 => {
                // TELEPORT (retrigger), monsters only
                if self.thinkers[thing as usize].player.is_none() {
                    self.ev_teleport(linenum, side, thing);
                }
            }
            128 => {
                // Raise floor to nearest surr. floor (retrigger)
                self.ev_do_floor(linenum, RAISE_FLOOR_TO_NEAREST);
            }
            129 => {
                // Raise Floor Turbo (retrigger)
                self.ev_do_floor(linenum, RAISE_FLOOR_TURBO);
            }
            // ---- more pure-floor cross cases (bodies p_spec.c:843-960) ----
            82 => {
                // Lower Floor To Lowest (retrigger)
                self.ev_do_floor(linenum, LOWER_FLOOR_TO_LOWEST);
            }
            83 => {
                // Lower Floor (retrigger)
                self.ev_do_floor(linenum, LOWER_FLOOR);
            }
            84 => {
                // LowerAndChange (retrigger)
                self.ev_do_floor(linenum, LOWER_AND_CHANGE);
            }
            91 => {
                // Raise Floor (retrigger)
                self.ev_do_floor(linenum, RAISE_FLOOR);
            }
            92 => {
                // Raise Floor 24 (retrigger)
                self.ev_do_floor(linenum, RAISE_FLOOR_24);
            }
            93 => {
                // Raise Floor 24 And Change (retrigger)
                self.ev_do_floor(linenum, RAISE_FLOOR_24_AND_CHANGE);
            }
            94 => {
                // Raise Floor Crush (retrigger)
                self.ev_do_floor(linenum, RAISE_FLOOR_CRUSH);
            }
            98 => {
                // Lower Floor (TURBO) (retrigger)
                self.ev_do_floor(linenum, TURBO_LOWER);
            }
            // ---- exit (g_game.c; the port's G_ExitLevel is still a stub) ----
            52 => {
                crate::stubs::g_exit_level();
            }
            // ---- C handles, the port has not yet ----
            s if CROSS_UNIMPL.contains(&s) => self.spec_unimpl("cross", special, linenum),
            _ => {}
        }
    }

    /// `P_UseSpecialLine` (p_switch.c:265) — use lines. Returns C's bool:
    /// false only from the side/monster gates; the main switch always
    /// reaches `return true`.
    pub fn p_use_special_line(&mut self, thing: u32, line: usize, side: i32) -> bool {
        let special = self.level.as_ref().unwrap().lines[line].special as i32;
        if std::env::var_os("DOOM1771_SPEC").is_some() {
            eprintln!(
                "SPEC_USE special={} line={} thing={} side={} lt={}",
                special, line, thing, side, self.leveltime
            );
        }
        if side != 0 && special != 124 {
            return false;
        }
        // C: the side-1 fall-through for special 124 is commented out, and
        // 124 has no main-switch case either — it reaches `return true`
        // doing nothing.
        if self.thinkers[thing as usize].player.is_none() {
            if self.level.as_ref().unwrap().lines[line].flags & ML_SECRET != 0 {
                return false;
            }
            if !matches!(special, 1 | 32 | 33 | 34) {
                return false;
            }
        }
        match special {
            // ---- plats — ported (bodies p_switch.c:353-612) ----
            11 => {
                self.p_change_switch_texture(line, false);
                crate::stubs::g_exit_level();
            }
            14 => {
                if self.ev_do_plat(line, PLAT_RAISECHANGE, 32) {
                    self.p_change_switch_texture(line, false);
                }
            }
            15 => {
                if self.ev_do_plat(line, PLAT_RAISECHANGE, 24) {
                    self.p_change_switch_texture(line, false);
                }
            }
            20 => {
                if self.ev_do_plat(line, PLAT_RAISENEAREST, 0) {
                    self.p_change_switch_texture(line, false);
                }
            }
            21 => {
                if self.ev_do_plat(line, PLAT_DWUS, 0) {
                    self.p_change_switch_texture(line, false);
                }
            }
            62 => {
                if self.ev_do_plat(line, PLAT_DWUS, 1) {
                    self.p_change_switch_texture(line, true);
                }
            }
            66 => {
                if self.ev_do_plat(line, PLAT_RAISECHANGE, 24) {
                    self.p_change_switch_texture(line, true);
                }
            }
            67 => {
                if self.ev_do_plat(line, PLAT_RAISECHANGE, 32) {
                    self.p_change_switch_texture(line, true);
                }
            }
            68 => {
                if self.ev_do_plat(line, PLAT_RAISENEAREST, 0) {
                    self.p_change_switch_texture(line, true);
                }
            }
            122 => {
                if self.ev_do_plat(line, PLAT_BLAZE, 0) {
                    self.p_change_switch_texture(line, false);
                }
            }
            123 => {
                if self.ev_do_plat(line, PLAT_BLAZE, 0) {
                    self.p_change_switch_texture(line, true);
                }
            }
            // ---- lights — ported (p_switch.c:636-646) ----
            138 => {
                self.ev_light_turn_on(line, 255);
                self.p_change_switch_texture(line, true);
            }
            139 => {
                self.ev_light_turn_on(line, 35);
                self.p_change_switch_texture(line, true);
            }
            // ---- doors (p_doors.c) — ported (bodies p_switch.c:318-634) ----
            // MANUALS: vertical door, no tag lookup.
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
                self.ev_vertical_door(line, thing);
            }
            29 => {
                // Raise Door
                if self.ev_do_door(line, VLD_NORMAL) {
                    self.p_change_switch_texture(line, false);
                }
            }
            42 => {
                // Close Door (button)
                if self.ev_do_door(line, VLD_CLOSE) {
                    self.p_change_switch_texture(line, true);
                }
            }
            50 => {
                // Close Door
                if self.ev_do_door(line, VLD_CLOSE) {
                    self.p_change_switch_texture(line, false);
                }
            }
            61 => {
                // Open Door (button)
                if self.ev_do_door(line, VLD_OPEN) {
                    self.p_change_switch_texture(line, true);
                }
            }
            63 => {
                // Raise Door (button)
                if self.ev_do_door(line, VLD_NORMAL) {
                    self.p_change_switch_texture(line, true);
                }
            }
            99 | 134 | 136 => {
                // BlzOpenDoor BLUE / RED / YELLOW (buttons)
                if self.ev_do_locked_door(line, VLD_BLAZE_OPEN, thing) {
                    self.p_change_switch_texture(line, true);
                }
            }
            103 => {
                // Open Door
                if self.ev_do_door(line, VLD_OPEN) {
                    self.p_change_switch_texture(line, false);
                }
            }
            111 => {
                // Blazing Door Raise
                if self.ev_do_door(line, VLD_BLAZE_RAISE) {
                    self.p_change_switch_texture(line, false);
                }
            }
            112 => {
                // Blazing Door Open
                if self.ev_do_door(line, VLD_BLAZE_OPEN) {
                    self.p_change_switch_texture(line, false);
                }
            }
            113 => {
                // Blazing Door Close
                if self.ev_do_door(line, VLD_BLAZE_CLOSE) {
                    self.p_change_switch_texture(line, false);
                }
            }
            114 => {
                // Blazing Door Raise (button)
                if self.ev_do_door(line, VLD_BLAZE_RAISE) {
                    self.p_change_switch_texture(line, true);
                }
            }
            115 => {
                // Blazing Door Open (button)
                if self.ev_do_door(line, VLD_BLAZE_OPEN) {
                    self.p_change_switch_texture(line, true);
                }
            }
            116 => {
                // Blazing Door Close (button)
                if self.ev_do_door(line, VLD_BLAZE_CLOSE) {
                    self.p_change_switch_texture(line, true);
                }
            }
            133 | 135 | 137 => {
                // BlzOpenDoor BLUE / RED / YELLOW (switches)
                if self.ev_do_locked_door(line, VLD_BLAZE_OPEN, thing) {
                    self.p_change_switch_texture(line, false);
                }
            }
            18 => {
                // Raise Floor to next highest floor
                if self.ev_do_floor(line, RAISE_FLOOR_TO_NEAREST) {
                    self.p_change_switch_texture(line, false);
                }
            }
            23 => {
                // Lower Floor to Lowest
                if self.ev_do_floor(line, LOWER_FLOOR_TO_LOWEST) {
                    self.p_change_switch_texture(line, false);
                }
            }
            45 => {
                // Lower Floor to Surrounding floor height
                if self.ev_do_floor(line, LOWER_FLOOR) {
                    self.p_change_switch_texture(line, true);
                }
            }
            55 => {
                // Raise Floor Crush
                if self.ev_do_floor(line, RAISE_FLOOR_CRUSH) {
                    self.p_change_switch_texture(line, false);
                }
            }
            60 => {
                // Lower Floor to Lowest (button)
                if self.ev_do_floor(line, LOWER_FLOOR_TO_LOWEST) {
                    self.p_change_switch_texture(line, true);
                }
            }
            64 => {
                // Raise Floor to ceiling
                if self.ev_do_floor(line, RAISE_FLOOR) {
                    self.p_change_switch_texture(line, true);
                }
            }
            65 => {
                // Raise Floor Crush (button)
                if self.ev_do_floor(line, RAISE_FLOOR_CRUSH) {
                    self.p_change_switch_texture(line, true);
                }
            }
            69 => {
                // Raise Floor to next highest floor (button)
                if self.ev_do_floor(line, RAISE_FLOOR_TO_NEAREST) {
                    self.p_change_switch_texture(line, true);
                }
            }
            70 => {
                // Turbo Lower Floor (button)
                if self.ev_do_floor(line, TURBO_LOWER) {
                    self.p_change_switch_texture(line, true);
                }
            }
            71 => {
                // Turbo Lower Floor
                if self.ev_do_floor(line, TURBO_LOWER) {
                    self.p_change_switch_texture(line, false);
                }
            }
            101 => {
                // Raise Floor
                if self.ev_do_floor(line, RAISE_FLOOR) {
                    self.p_change_switch_texture(line, false);
                }
            }
            102 => {
                // Lower Floor to Surrounding floor height
                if self.ev_do_floor(line, LOWER_FLOOR) {
                    self.p_change_switch_texture(line, false);
                }
            }
            131 => {
                // Raise Floor Turbo
                if self.ev_do_floor(line, RAISE_FLOOR_TURBO) {
                    self.p_change_switch_texture(line, false);
                }
            }
            132 => {
                // Raise Floor Turbo (button)
                if self.ev_do_floor(line, RAISE_FLOOR_TURBO) {
                    self.p_change_switch_texture(line, true);
                }
            }
            140 => {
                // Raise Floor 512
                if self.ev_do_floor(line, RAISE_FLOOR_512) {
                    self.p_change_switch_texture(line, false);
                }
            }
            // ---- ceilings (p_ceil.rs) — ported (bodies p_switch.c:401-518) ----
            41 => {
                // Lower Ceiling to Floor
                if self.ev_do_ceiling(line, LOWER_TO_FLOOR) {
                    self.p_change_switch_texture(line, false);
                }
            }
            49 => {
                // Ceiling Crush And Raise
                if self.ev_do_ceiling(line, CRUSH_AND_RAISE) {
                    self.p_change_switch_texture(line, false);
                }
            }
            43 => {
                // Lower Ceiling to Floor (button)
                if self.ev_do_ceiling(line, LOWER_TO_FLOOR) {
                    self.p_change_switch_texture(line, true);
                }
            }
            // ---- C handles, the port has not yet ----
            s if USE_UNIMPL.contains(&s) => self.spec_unimpl("use", special, line),
            _ => {}
        }
        true
    }

    /// `P_ShootSpecialLine` (p_spec.c:965) — bullet-activated lines.
    pub fn p_shoot_special_line(&mut self, thing: u32, line: usize) {
        let special = self.level.as_ref().unwrap().lines[line].special as i32;
        if std::env::var_os("DOOM1771_SPEC").is_some() {
            eprintln!(
                "SPEC_SHOOT special={} line={} thing={} lt={}",
                special, line, thing, self.leveltime
            );
        }
        if self.thinkers[thing as usize].player.is_none() && special != 46 {
            return;
        }
        match special {
            47 => {
                self.ev_do_plat(line, PLAT_RAISENEAREST, 0);
                self.p_change_switch_texture(line, false);
            }
            46 => {
                // OPEN DOOR
                self.ev_do_door(line, VLD_OPEN);
                self.p_change_switch_texture(line, true);
            }
            24 => {
                // RAISE FLOOR
                self.ev_do_floor(line, RAISE_FLOOR);
                self.p_change_switch_texture(line, false);
            }
            _ => {}
        }
    }

    /// `P_StartButton` (p_switch.c:143): start a button counting down till it
    /// turns off.
    fn p_start_button(&mut self, line: usize, where_: i32, texture: [u8; 8], time: i32) {
        // See if button is already pressed
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer != 0 && self.buttonlist[i].line == Some(line) {
                return;
            }
        }
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer == 0 {
                let front = self.level.as_ref().unwrap().lines[line].frontsector;
                self.buttonlist[i] = Button {
                    line: Some(line),
                    where_,
                    btexture: texture,
                    btimer: time,
                    soundorg: front,
                };
                return;
            }
        }
        crate::engine::i_error("P_StartButton: no button slots left!");
    }

    /// `P_ChangeSwitchTexture` (p_switch.c:194): flip the switch texture on
    /// the line's front side, play the switch sound and start the button.
    /// NB the C plays the sound at `buttonlist->soundorg`, i.e. slot 0's
    /// origin (NULL unless slot 0 is running), not at the line.
    pub fn p_change_switch_texture(&mut self, line: usize, use_again: bool) {
        if !use_again {
            self.level.as_mut().unwrap().lines[line].special = 0;
        }
        let side0 = self.level.as_ref().unwrap().lines[line].sidenum[0] as usize;
        let (tex_top, tex_mid, tex_bot) = {
            let sd = &self.level.as_ref().unwrap().sides[side0];
            (sd.toptexture, sd.midtexture, sd.bottomtexture)
        };
        let sound = if self.level.as_ref().unwrap().lines[line].special == 11 {
            crate::info::sfx_swtchx
        } else {
            crate::info::sfx_swtchn
        };
        // The switch list (P_InitSwitchList): name1/name2 pairs allowed by the
        // game mode, flattened as name1, name2, name1, name2, ...
        let episode = if self.gamemode == crate::stubs::MODE_REGISTERED
            || self.gamemode == crate::stubs::MODE_RETAIL
        {
            2
        } else if self.gamemode == crate::stubs::MODE_COMMERCIAL {
            3
        } else {
            1
        };
        let mut list: Vec<[u8; 8]> = Vec::new();
        for (n1, n2, ep) in ALPH_SWITCH_LIST.iter() {
            if *ep <= episode {
                for n in [n1, n2] {
                    let mut b = [0u8; 8];
                    b[..n.len()].copy_from_slice(n.as_bytes());
                    list.push(b);
                }
            }
        }
        for i in 0..list.len() {
            let org = match self.buttonlist[0].soundorg {
                Some(sec) => Self::sector_origin(sec),
                None => -1,
            };
            if list[i] == tex_top {
                self.s_start_sound(org, sound);
                self.level.as_mut().unwrap().sides[side0].toptexture = list[i ^ 1];
                if use_again {
                    self.p_start_button(line, 0, list[i], BUTTONTIME);
                }
                return;
            } else if list[i] == tex_mid {
                self.s_start_sound(org, sound);
                self.level.as_mut().unwrap().sides[side0].midtexture = list[i ^ 1];
                if use_again {
                    self.p_start_button(line, 1, list[i], BUTTONTIME);
                }
                return;
            } else if list[i] == tex_bot {
                self.s_start_sound(org, sound);
                self.level.as_mut().unwrap().sides[side0].bottomtexture = list[i ^ 1];
                if use_again {
                    self.p_start_button(line, 2, list[i], BUTTONTIME);
                }
                return;
            }
        }
    }

    /// The button half of `P_UpdateSpecials` (p_spec.c:1128): count the
    /// buttons down, restore the texture and play `sfx_swtchn`.
    /// NB the C passes `&buttonlist[i].soundorg` (the ADDRESS of the pointer
    /// field) as the sound origin, so `S_StartSound` reads `x`/`y` out of the
    /// bytes that follow: with `sizeof(button_t) == 32` and `soundorg` at
    /// offset 24, `x` is the next slot's `btimer` and `y` its padding (0).
    pub fn p_update_buttons(&mut self) {
        for i in 0..MAXBUTTONS {
            if self.buttonlist[i].btimer != 0 {
                self.buttonlist[i].btimer -= 1;
                if self.buttonlist[i].btimer == 0 {
                    let line = self.buttonlist[i].line.unwrap();
                    let side0 = self.level.as_ref().unwrap().lines[line].sidenum[0] as usize;
                    let tex = self.buttonlist[i].btexture;
                    {
                        let sd = &mut self.level.as_mut().unwrap().sides[side0];
                        match self.buttonlist[i].where_ {
                            0 => sd.toptexture = tex,
                            1 => sd.midtexture = tex,
                            _ => sd.bottomtexture = tex,
                        }
                    }
                    self.s_start_sound(BUTTON_ORIGIN_BASE - i as i32, crate::info::sfx_swtchn);
                    self.buttonlist[i] = Button::default();
                }
            }
        }
    }

    /// `EV_LightTurnOn` (p_lights.c:264) — set every sector with the line's
    /// tag to `bright`; `bright == 0` means "the highest light level found
    /// in the adjoining sectors" (C scans neighbours, not the sector itself).
    pub fn ev_light_turn_on(&mut self, line: usize, bright_in: i32) {
        let mut bright = bright_in;
        let tag = self.level.as_ref().unwrap().lines[line].tag;
        let numsectors = self.level.as_ref().unwrap().sectors.len();
        for i in 0..numsectors {
            if self.level.as_ref().unwrap().sectors[i].tag != tag {
                continue;
            }
            // bright = 0 means search for the highest surrounding light.
            if bright == 0 {
                let linecount = self.level.as_ref().unwrap().sectors[i].linecount as usize;
                for j in 0..linecount {
                    let templine = self.level.as_ref().unwrap().sectors[i].lines[j];
                    if let Some(temp) = self.get_next_sector(templine, i) {
                        let ll = self.level.as_ref().unwrap().sectors[temp].lightlevel as i32;
                        if ll > bright {
                            bright = ll;
                        }
                    }
                }
            }
            self.level.as_mut().unwrap().sectors[i].lightlevel = bright as i16;
        }
    }

    /// `EV_StartLightStrobing` (p_lights.c:208) — strobe every sector with
    /// the line's tag that has no thinker running yet.
    pub fn ev_start_light_strobing(&mut self, line: usize) {
        let mut secnum: i32 = -1;
        loop {
            secnum = self.p_find_sector_from_line_tag(line, secnum);
            if secnum < 0 {
                break;
            }
            let s = secnum as usize;
            if self.level.as_ref().unwrap().sectors[s].specialdata.is_some() {
                continue;
            }
            self.p_spawn_strobe_flash(s, SLOWDARK, 0);
        }
    }

    /// `P_FindSectorFromLineTag` (p_spec.c:444) — the first sector after
    /// `start` whose tag equals the line's tag; -1 when there is none. The
    /// C compares raw shorts, so tag 0 matches tag-0 sectors.
    pub fn p_find_sector_from_line_tag(&self, line: usize, start: i32) -> i32 {
        let lvl = self.level.as_ref().unwrap();
        let tag = lvl.lines[line].tag;
        let mut i = start + 1;
        while (i as usize) < lvl.sectors.len() {
            if lvl.sectors[i as usize].tag == tag {
                return i;
            }
            i += 1;
        }
        -1
    }

    /// `P_FindLowestFloorSurrounding` (p_spec.c:269).
    pub fn p_find_lowest_floor_surrounding(&self, sec: usize) -> i32 {
        let lvl = self.level.as_ref().unwrap();
        let mut floor = lvl.sectors[sec].floorheight;
        let linecount = lvl.sectors[sec].linecount as usize;
        for i in 0..linecount {
            let check = lvl.sectors[sec].lines[i];
            if let Some(other) = self.get_next_sector(check, sec) {
                let ofh = lvl.sectors[other].floorheight;
                if ofh < floor {
                    floor = ofh;
                }
            }
        }
        floor
    }

    /// `P_FindHighestFloorSurrounding` (p_spec.c:296): starts at
    /// `-500*FRACUNIT` like the C.
    pub fn p_find_highest_floor_surrounding(&self, sec: usize) -> i32 {
        let lvl = self.level.as_ref().unwrap();
        let mut floor = -500 * FRACUNIT;
        let linecount = lvl.sectors[sec].linecount as usize;
        for i in 0..linecount {
            let check = lvl.sectors[sec].lines[i];
            if let Some(other) = self.get_next_sector(check, sec) {
                let ofh = lvl.sectors[other].floorheight;
                if ofh > floor {
                    floor = ofh;
                }
            }
        }
        floor
    }

    /// `P_FindLowestCeilingSurrounding` (p_spec.c:392): starts at
    /// `INT_MAX` like the C (asymmetric with the floor finder, which starts
    /// at the sector's own height).
    pub fn p_find_lowest_ceiling_surrounding(&self, sec: usize) -> i32 {
        let lvl = self.level.as_ref().unwrap();
        let mut height = i32::MAX;
        let linecount = lvl.sectors[sec].linecount as usize;
        for i in 0..linecount {
            let check = lvl.sectors[sec].lines[i];
            if let Some(other) = self.get_next_sector(check, sec) {
                let ch = lvl.sectors[other].ceilingheight;
                if ch < height {
                    height = ch;
                }
            }
        }
        height
    }

    /// `P_FindHighestCeilingSurrounding` (p_spec.c:417): starts at 0 like
    /// the C.
    pub fn p_find_highest_ceiling_surrounding(&self, sec: usize) -> i32 {
        let lvl = self.level.as_ref().unwrap();
        let mut height = 0;
        let linecount = lvl.sectors[sec].linecount as usize;
        for i in 0..linecount {
            let check = lvl.sectors[sec].lines[i];
            if let Some(other) = self.get_next_sector(check, sec) {
                let ch = lvl.sectors[other].ceilingheight;
                if ch > height {
                    height = ch;
                }
            }
        }
        height
    }

    /// `P_FindNextHighestFloor` (p_spec.c:330), with the vanilla stack
    /// overflow emulation: with more than 20 adjoining sectors C overwrites
    /// its `height` local at slot 21 and I_Errors at 22.
    pub fn p_find_next_highest_floor(&self, sec: usize, curheight: i32) -> i32 {
        let lvl = self.level.as_ref().unwrap();
        let mut height = curheight;
        let mut heightlist = [0i32; MAX_ADJOINING_SECTORS + 2];
        let mut h = 0usize;
        let linecount = lvl.sectors[sec].linecount as usize;
        for i in 0..linecount {
            let check = lvl.sectors[sec].lines[i];
            let other = match self.get_next_sector(check, sec) {
                Some(o) => o,
                None => continue,
            };
            let ofh = lvl.sectors[other].floorheight;
            if ofh > height {
                if h == MAX_ADJOINING_SECTORS + 1 {
                    // Vanilla clobbers the stack `height` here; keeping the
                    // comparison stream identical matters for the emulated
                    // maps that could reach it.
                    height = ofh;
                } else if h == MAX_ADJOINING_SECTORS + 2 {
                    // C: I_Error — a game crash; unreachable in practice.
                    eprintln!("I_Error: Sector with more than 22 adjoining sectors");
                }
                if h < heightlist.len() {
                    heightlist[h] = ofh;
                    h += 1;
                }
            }
        }
        if h == 0 {
            return curheight;
        }
        let mut min = heightlist[0];
        for i in 1..h {
            if heightlist[i] < min {
                min = heightlist[i];
            }
        }
        min
    }

    /// `P_PlayerInSpecialSector` (p_spec.c:1019) — runs every tic from
    /// `P_PlayerThink` while the player's origin sits in a special sector
    /// (slime/nuke/strobe damage, secret counting, E1M8 exit damage).
    pub fn p_player_in_special_sector(&mut self, player: u32) {
        let p = player as usize;
        let mo = self.players[p].mo.unwrap() as usize;
        let sec = {
            let lvl = self.level.as_ref().unwrap();
            let sub = self.thinkers[mo].subsector.unwrap() as usize;
            lvl.subsectors[sub].sector.unwrap()
        };
        // Falling, not all the way down yet?
        if self.thinkers[mo].z != self.level.as_ref().unwrap().sectors[sec].floorheight {
            return;
        }
        match self.level.as_ref().unwrap().sectors[sec].special as i32 {
            5 => {
                // HELLSLIME DAMAGE
                if self.players[p].powers[info::PW_IRONFEET as usize] == 0
                    && self.leveltime & 0x1f == 0
                {
                    self.p_damage_mobj(mo as u32, None, None, 10);
                }
            }
            7 => {
                // NUKAGE DAMAGE
                if self.players[p].powers[info::PW_IRONFEET as usize] == 0
                    && self.leveltime & 0x1f == 0
                {
                    self.p_damage_mobj(mo as u32, None, None, 5);
                }
            }
            16 | 4 => {
                // SUPER HELLSLIME DAMAGE / STROBE HURT. The short-circuit
                // matters for the hash: a player WITHOUT ironfeet takes the
                // damage without rolling; a player WITH ironfeet rolls
                // P_Random every tic (p_spec.c:1051).
                let hurt = self.players[p].powers[info::PW_IRONFEET as usize] == 0
                    || self.random.p_random() < 5;
                if hurt && self.leveltime & 0x1f == 0 {
                    self.p_damage_mobj(mo as u32, None, None, 20);
                }
            }
            9 => {
                // SECRET SECTOR
                self.players[p].secretcount += 1;
                self.level.as_mut().unwrap().sectors[sec].special = 0;
            }
            11 => {
                // EXIT SUPER DAMAGE! (for the E1M8 finale)
                self.players[p].cheats &= !crate::p_mobj::CF_GODMODE;
                if self.leveltime & 0x1f == 0 {
                    self.p_damage_mobj(mo as u32, None, None, 20);
                }
                if self.players[p].health <= 10 {
                    crate::stubs::g_exit_level();
                }
            }
            other => {
                // C: I_Error("P_PlayerInSpecialSector: unknown special %i")
                eprintln!(
                    "I_Error: P_PlayerInSpecialSector: unknown special {}",
                    other
                );
            }
        }
    }
}
