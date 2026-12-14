//! Ceilings — port of `ref/doomgeneric/doomgeneric/p_ceilng.c` (whole file:
//! `activeceilings[]`, `T_MoveCeiling`, `EV_DoCeiling`, `P_AddActiveCeiling`,
//! `P_RemoveActiveCeiling`, `P_ActivateInStasisCeiling`,
//! `EV_CeilingCrushStop`).
//!
//! Why this file exists: MAP13's cross special 6 (`EV_DoCeiling(line,
//! fastCrushAndRaise)` at leveltime 125, one-shot — `line->special = 0`)
//! printed `SPEC_UNIMPL` because the port had no ceiling subsystem at all;
//! the crusher ceiling on sector 218 never moved and the state trace
//! diverged. C's ceiling is a `ceiling_t` specials thinker (`T_MoveCeiling`)
//! spawned by `EV_DoCeiling`; the ceiling moves through the port's existing
//! `T_MovePlane` (`p_plats.rs`, `floor_or_ceiling == 1`).
//!
//! The port's `Thinker` carries the ceiling fields inline
//! (`spec = Some(SPEC_CEILING)`); `Engine::activeceilings` mirrors C's
//! `activeceilings[]` with thinker indices (the same convention as
//! `activeplats` in `p_plats.rs`). Removal follows the plat/door convention
//! (clear `spec` + clear the sector's `specialdata`). C's dormancy trick
//! (`thinker.function = NULL` in `EV_CeilingCrushStop`) is the port's
//! `direction == 0` stasis arm in `t_move_ceiling`, which no-ops — the same
//! approach `t_plat_raise` uses for `PLAT_IN_STASIS`. The world SFX
//! (`sfx_stnmov` every 8 tics except for silentCrushAndRaise, `sfx_pstop`
//! at the destination) use the port's `s_start_sound` lane like
//! `p_floor.rs` / `p_plats.rs` do.

use crate::engine::Engine;
use crate::game::Thinker;
use crate::info::{sfx_pstop, sfx_stnmov};
use crate::p_plats::{RES_CRUSHED, RES_PASTDEST};
use crate::p_setup::FRACUNIT;
use crate::p_spec::SPEC_CEILING;

/// `MAXCEILINGS` (p_spec.h:515): the C's `activeceilings[]` size.
pub const MAXCEILINGS: usize = 30;

/// `CEILSPEED` (p_spec.h:513): FRACUNIT per tic.
pub const CEILSPEED: i32 = FRACUNIT;

/// `ceiling_e` (p_spec.h:477-486): `ceiling->type` values.
pub const LOWER_TO_FLOOR: i32 = 0;
pub const RAISE_TO_HIGHEST: i32 = 1;
pub const LOWER_AND_CRUSH: i32 = 2;
pub const CRUSH_AND_RAISE: i32 = 3;
pub const FAST_CRUSH_AND_RAISE: i32 = 4;
pub const SILENT_CRUSH_AND_RAISE: i32 = 5;

impl Engine {
    /// `T_MoveCeiling` (p_ceilng.c:45) — the ceiling state machine. C's
    /// switch fallthroughs (silent plays `sfx_pstop` then falls into
    /// `direction = -1` going up, and into `speed = CEILSPEED` then
    /// `direction = 1` going down) are spelled out explicitly.
    pub fn t_move_ceiling(&mut self, i: u32) {
        let ti = i as usize;
        let (sector, speed, topheight, bottomheight, crush, direction, ceiling_type) = {
            let t = &self.thinkers[ti];
            (
                t.ceil_sector.unwrap(),
                t.ceil_speed,
                t.ceil_topheight,
                t.ceil_bottomheight,
                t.ceil_crush,
                t.ceil_direction,
                t.ceil_type,
            )
        };
        match direction {
            0 => {} // IN STASIS (C: thinker.function = NULL, never ticked)
            1 => {
                // UP
                let res = self.t_move_plane(sector, speed, topheight, false, 1, direction);
                // C: if (!(leveltime&7)) { silent: silent; default:
                // S_StartSound(&sector->soundorg, sfx_stnmov); }
                if self.leveltime & 7 == 0 && ceiling_type != SILENT_CRUSH_AND_RAISE {
                    self.s_start_sound(Self::sector_origin(sector), sfx_stnmov);
                }
                if res == RES_PASTDEST {
                    if ceiling_type == RAISE_TO_HIGHEST {
                        self.p_remove_active_ceiling(i);
                    } else {
                        // C: silentCrushAndRaise plays sfx_pstop and falls
                        // through into fastCrushAndRaise / crushAndRaise,
                        // which set direction = -1; default does nothing.
                        if ceiling_type == SILENT_CRUSH_AND_RAISE {
                            self.s_start_sound(Self::sector_origin(sector), sfx_pstop);
                        }
                        if matches!(
                            ceiling_type,
                            SILENT_CRUSH_AND_RAISE | FAST_CRUSH_AND_RAISE | CRUSH_AND_RAISE
                        ) {
                            self.thinkers[ti].ceil_direction = -1;
                        }
                    }
                }
            }
            -1 => {
                // DOWN
                let res = self.t_move_plane(sector, speed, bottomheight, crush, 1, direction);
                if self.leveltime & 7 == 0 && ceiling_type != SILENT_CRUSH_AND_RAISE {
                    self.s_start_sound(Self::sector_origin(sector), sfx_stnmov);
                }
                if res == RES_PASTDEST {
                    // C fallthroughs: silentCrushAndRaise plays sfx_pstop and
                    // falls into crushAndRaise (speed = CEILSPEED), which
                    // falls into fastCrushAndRaise (direction = 1).
                    match ceiling_type {
                        SILENT_CRUSH_AND_RAISE => {
                            self.s_start_sound(Self::sector_origin(sector), sfx_pstop);
                            self.thinkers[ti].ceil_speed = CEILSPEED;
                            self.thinkers[ti].ceil_direction = 1;
                        }
                        CRUSH_AND_RAISE => {
                            self.thinkers[ti].ceil_speed = CEILSPEED;
                            self.thinkers[ti].ceil_direction = 1;
                        }
                        FAST_CRUSH_AND_RAISE => {
                            self.thinkers[ti].ceil_direction = 1;
                        }
                        LOWER_AND_CRUSH | LOWER_TO_FLOOR => {
                            self.p_remove_active_ceiling(i);
                        }
                        _ => {}
                    }
                } else if res == RES_CRUSHED {
                    // C: the crushed branch is in the `else` of the
                    // pastdest check — it only runs when res != pastdest.
                    match ceiling_type {
                        SILENT_CRUSH_AND_RAISE | CRUSH_AND_RAISE | LOWER_AND_CRUSH => {
                            self.thinkers[ti].ceil_speed = CEILSPEED / 8;
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// `EV_DoCeiling` (p_ceilng.c:160) — move every tagged sector's ceiling
    /// up/down. Returns C's `rtn`: whether any sector was triggered.
    pub fn ev_do_ceiling(&mut self, line: usize, ceiling_type: i32) -> bool {
        let mut secnum: i32 = -1;
        let mut rtn = false;

        // Reactivate in-stasis ceilings...for certain types. C's switch
        // falls through into `default:` (a no-op), so only these three
        // types call P_ActivateInStasisCeiling.
        if matches!(
            ceiling_type,
            FAST_CRUSH_AND_RAISE | SILENT_CRUSH_AND_RAISE | CRUSH_AND_RAISE
        ) {
            self.p_activate_in_stasis_ceiling(line);
        }

        loop {
            secnum = self.p_find_sector_from_line_tag(line, secnum);
            if secnum < 0 {
                break;
            }
            let secnum = secnum as usize;
            // ALREADY MOVING? IF SO, KEEP GOING...
            if self.level.as_ref().unwrap().sectors[secnum].specialdata.is_some() {
                continue;
            }
            rtn = true;
            let idx = self.thinkers.len() as u32;
            let mut t = Thinker::default();
            t.spec = Some(SPEC_CEILING);
            t.ceil_sector = Some(secnum);
            t.ceil_crush = false;
            self.level.as_mut().unwrap().sectors[secnum].specialdata = Some(idx);
            let fh = self.level.as_ref().unwrap().sectors[secnum].floorheight;
            let ch = self.level.as_ref().unwrap().sectors[secnum].ceilingheight;
            match ceiling_type {
                FAST_CRUSH_AND_RAISE => {
                    t.ceil_crush = true;
                    t.ceil_topheight = ch;
                    t.ceil_bottomheight = fh + 8 * FRACUNIT;
                    t.ceil_direction = -1;
                    t.ceil_speed = CEILSPEED * 2;
                }
                // C: silentCrushAndRaise / crushAndRaise set crush and
                // topheight, then fall through into the lowerAndCrush /
                // lowerToFloor arm (bottomheight = floorheight [+8u unless
                // lowerToFloor], direction = -1, speed = CEILSPEED).
                SILENT_CRUSH_AND_RAISE | CRUSH_AND_RAISE => {
                    t.ceil_crush = true;
                    t.ceil_topheight = ch;
                    t.ceil_bottomheight = fh + 8 * FRACUNIT;
                    t.ceil_direction = -1;
                    t.ceil_speed = CEILSPEED;
                }
                LOWER_AND_CRUSH | LOWER_TO_FLOOR => {
                    t.ceil_bottomheight = if ceiling_type == LOWER_TO_FLOOR {
                        fh
                    } else {
                        fh + 8 * FRACUNIT
                    };
                    t.ceil_direction = -1;
                    t.ceil_speed = CEILSPEED;
                }
                RAISE_TO_HIGHEST => {
                    t.ceil_topheight = self.p_find_highest_ceiling_surrounding(secnum);
                    t.ceil_direction = 1;
                    t.ceil_speed = CEILSPEED;
                }
                // C's switch has no default (ceiling_e enum); out-of-range
                // values cannot occur.
                _ => {}
            }
            t.ceil_tag = self.level.as_ref().unwrap().sectors[secnum].tag as i32;
            t.ceil_type = ceiling_type;
            self.thinkers.push(t);
            self.p_add_active_ceiling(idx);
        }
        rtn
    }

    /// `P_AddActiveCeiling` (p_ceilng.c:240) — first free slot of
    /// `activeceilings`. C silently drops the ceiling when all 30 slots are
    /// full (no I_Error here, unlike p_plats.c).
    pub fn p_add_active_ceiling(&mut self, ceiling: u32) {
        for slot in 0..self.activeceilings.len() {
            if self.activeceilings[slot].is_none() {
                self.activeceilings[slot] = Some(ceiling);
                return;
            }
        }
        // C: loop ends, ceiling not registered — ported as the silent no-op.
    }

    /// `P_RemoveActiveCeiling` (p_ceilng.c:259) — free a ceiling: clear the
    /// sector's `specialdata`, mark the thinker deleted (the port's removal
    /// convention: clear `spec`), and free the `activeceilings` slot. C does
    /// nothing when the ceiling is not in the array (no I_Error).
    pub fn p_remove_active_ceiling(&mut self, ceiling: u32) {
        for slot in 0..self.activeceilings.len() {
            if self.activeceilings[slot] == Some(ceiling) {
                let ci = ceiling as usize;
                if let Some(sec) = self.thinkers[ci].ceil_sector {
                    self.level.as_mut().unwrap().sectors[sec].specialdata = None;
                }
                self.thinkers[ci].spec = None;
                self.activeceilings[slot] = None;
                return;
            }
        }
    }

    /// `P_ActivateInStasisCeiling` (p_ceilng.c:280) — wake every dormant
    /// ceiling with the line's tag (C also restores `thinker.function` to
    /// `T_MoveCeiling`; the port's stasis is the direction field alone).
    pub fn p_activate_in_stasis_ceiling(&mut self, line: usize) {
        let tag = self.level.as_ref().unwrap().lines[line].tag as i32;
        for slot in 0..self.activeceilings.len() {
            if let Some(ci) = self.activeceilings[slot] {
                let ti = ci as usize;
                let (ctag, cdir) = {
                    let t = &self.thinkers[ti];
                    (t.ceil_tag, t.ceil_direction)
                };
                if ctag == tag && cdir == 0 {
                    let old = self.thinkers[ti].ceil_olddirection;
                    self.thinkers[ti].ceil_direction = old;
                }
            }
        }
    }

    /// `EV_CeilingCrushStop` (p_ceilng.c:303) — put every moving ceiling
    /// with the line's tag into in-stasis (C: `thinker.function = NULL`,
    /// saved in `olddirection`). Returns C's `rtn`.
    pub fn ev_ceiling_crush_stop(&mut self, line: usize) -> bool {
        let tag = self.level.as_ref().unwrap().lines[line].tag as i32;
        let mut rtn = false;
        for slot in 0..self.activeceilings.len() {
            if let Some(ci) = self.activeceilings[slot] {
                let ti = ci as usize;
                let cdir = self.thinkers[ti].ceil_direction;
                if self.thinkers[ti].ceil_tag == tag && cdir != 0 {
                    self.thinkers[ti].ceil_olddirection = cdir;
                    self.thinkers[ti].ceil_direction = 0; // in-stasis
                    rtn = true;
                }
            }
        }
        rtn
    }
}