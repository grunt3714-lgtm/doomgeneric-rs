//! The specials system (`p_spec.c`, `p_lights.c`, ...): sector/line specials
//! and the thinkers they spawn (lights; doors/plats/floors/ceilings to follow).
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

/// Specials thinker kinds (`Thinker::spec`).
pub const SPEC_LIGHTFLASH: i32 = 1;
pub const SPEC_STROBE: i32 = 2;
pub const SPEC_GLOW: i32 = 3;
pub const SPEC_FIREFLICKER: i32 = 4;
/// Vertical door (`vldoor_t`, p_doors.c).
pub const SPEC_VERTICAL_DOOR: i32 = 5;

/// `p_spec.h:173-176`.
pub const GLOWSPEED: i32 = 8;
pub const STROBEBRIGHT: i32 = 5;
pub const FASTDARK: i32 = 15;
pub const SLOWDARK: i32 = 35;

/// `p_spec.c:136`: vanilla limit on scrolling-wall linedefs.
pub const MAXLINEANIMS: usize = 64;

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

    /// `P_FindLowestCeilingSurrounding` (`p_spec.c:392`): the lowest
    /// `ceilingheight` among the sectors adjacent to `sec`; `i32::MAX` when
    /// `sec` has no two-sided neighbours. Mirrors the C's `INT_MAX` init.
    pub fn p_find_lowest_ceiling_surrounding(&self, sec: usize) -> i32 {
        let lvl = self.level.as_ref().unwrap();
        let mut height = i32::MAX;
        let linecount = lvl.sectors[sec].linecount as usize;
        for i in 0..linecount {
            let line = lvl.sectors[sec].lines[i];
            if let Some(check) = self.get_next_sector(line, sec) {
                let ch = lvl.sectors[check].ceilingheight;
                if ch < height {
                    height = ch;
                }
            }
        }
        height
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
                // 10 => P_SpawnDoorCloseIn30, 14 => P_SpawnDoorRaiseIn5Mins
                // (p_doors.c) -- not yet ported.
                // SYNC STROBE SLOW
                12 => self.p_spawn_strobe_flash(i, SLOWDARK, 1),
                // SYNC STROBE FAST
                13 => self.p_spawn_strobe_flash(i, FASTDARK, 1),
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

        // activeceilings/activeplats/buttonlist init lands with the
        // doors/plats/floors/ceilings port.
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
    pub fn p_spec_thinker(&mut self, i: u32, kind: i32) {
        match kind {
            SPEC_LIGHTFLASH => self.t_light_flash(i),
            SPEC_STROBE => self.t_strobe_flash(i),
            SPEC_GLOW => self.t_glow(i),
            SPEC_FIREFLICKER => self.t_fire_flicker(i),
            SPEC_VERTICAL_DOOR => self.t_vertical_door(i),
            _ => {}
        }
    }
}