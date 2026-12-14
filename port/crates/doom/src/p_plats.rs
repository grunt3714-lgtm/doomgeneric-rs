//! Plats (elevators) — port of `ref/doomgeneric/doomgeneric/p_plats.c` and
//! `T_MovePlane` (`p_floor.c:42`), task 1771.
//!
//! Why this file exists: the demo hashes diverged at S 419 (the freedoom1
//! demos) / S 1359 (freedoom2) because the port had none of C's plat system.
//! C's `EV_DoPlat` spawns a `plat_t` as a thinker and registers it in
//! `activeplats[]`; `T_PlatRaise` runs the up/down/waiting/in_stasis state
//! machine moving the sector floor through `T_MovePlane`. The `perpetualRaise`
//! plat rolls `P_Random()&1` per activation (`p_plats.c:236`) — C consumed a
//! random AND moved a floor at exactly that tic while the port did neither,
//! so `prndindex` and the sector heights flipped together.
//!
//! The port's `Thinker` carries the plat fields inline (`spec =
//! Some(SPEC_PLAT)`); `Engine::activeplats` mirrors C's `activeplats[]` with
//! thinker indices. C's world SFX (`S_StartSound`) have no port counterpart
//! and are not part of the state hash, so those calls are elided with
//! comments. An in_stasis plat keeps `spec = Some(SPEC_PLAT)` and simply
//! no-ops in `t_plat_raise` (C achieves the same dormancy by setting
//! `thinker.function = NULL`).

use crate::engine::Engine;
use crate::game::{Thinker, TICRATE};
use crate::info::{sfx_pstart, sfx_pstop, sfx_stnmov};
use crate::p_setup::FRACUNIT;
// The floor finders (p_find_lowest/highest/next_highest_floor,
// p_find_sector_from_line_tag) are Engine methods in p_spec.rs — called via
// `self.`, not importable as items.
use crate::p_spec::SPEC_PLAT;

/// `PLATWAIT` (p_spec.h): seconds a plat waits at each end.
pub const PLATWAIT: i32 = 3;
/// `PLATSPEED` (p_spec.h): base movement rate, FRACUNIT per tic.
pub const PLATSPEED: i32 = FRACUNIT;
/// `MAXPLATS` (p_local.h): the C's `activeplats[]` size.
pub const MAXPLATS: usize = 30;

/// `plat_e` (p_spec.h): `plat->status` values.
pub const PLAT_UP: i32 = 0;
pub const PLAT_DOWN: i32 = 1;
pub const PLAT_WAITING: i32 = 2;
pub const PLAT_IN_STASIS: i32 = 3;

/// `plattype_e` (p_spec.h): `plat->type` values.
pub const PLAT_PERPETUAL: i32 = 0;
/// downWaitUpStay
pub const PLAT_DWUS: i32 = 1;
/// raiseAndChange
pub const PLAT_RAISECHANGE: i32 = 2;
/// raiseToNearestAndChange
pub const PLAT_RAISENEAREST: i32 = 3;
/// blazeDWUS
pub const PLAT_BLAZE: i32 = 4;

/// `result_e` (p_spec.h): `T_MovePlane` returns.
pub const RES_OK: i32 = 0;
pub const RES_CRUSHED: i32 = 1;
pub const RES_PASTDEST: i32 = 2;

impl Engine {
    /// `T_MovePlane` (p_floor.c:42) — move a sector's floor
    /// (`floor_or_ceiling == 0`) or ceiling (`== 1`) toward `dest`, calling
    /// `P_ChangeSector` on every height change.
    ///
    /// C's asymmetric crush handling is ported as-is: floor UP restores and
    /// returns crushed when blocked — unless `crush`, in which case it
    /// returns crushed WITHOUT restoring; floor DOWN always restores and
    /// returns crushed; ceiling DOWN mirrors floor UP; ceiling UP's crush
    /// check is `#if 0`'d out in C, so a blocked ceiling UP neither restores
    /// nor reports.
    pub fn t_move_plane(
        &mut self,
        sector: usize,
        speed: i32,
        dest: i32,
        crush: bool,
        floor_or_ceiling: i32,
        direction: i32,
    ) -> i32 {
        match floor_or_ceiling {
            0 => match direction {
                -1 => {
                    // FLOOR DOWN
                    let lastpos = self.level.as_ref().unwrap().sectors[sector].floorheight;
                    if lastpos.wrapping_sub(speed) < dest {
                        self.level.as_mut().unwrap().sectors[sector].floorheight = dest;
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].floorheight = lastpos;
                            self.p_change_sector(sector, crush);
                            // C: //return crushed; (commented out)
                        }
                        return RES_PASTDEST;
                    } else {
                        self.level.as_mut().unwrap().sectors[sector].floorheight =
                            lastpos.wrapping_sub(speed);
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].floorheight = lastpos;
                            self.p_change_sector(sector, crush);
                            return RES_CRUSHED;
                        }
                    }
                }
                1 => {
                    // FLOOR UP
                    let lastpos = self.level.as_ref().unwrap().sectors[sector].floorheight;
                    if lastpos.wrapping_add(speed) > dest {
                        self.level.as_mut().unwrap().sectors[sector].floorheight = dest;
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].floorheight = lastpos;
                            self.p_change_sector(sector, crush);
                        }
                        return RES_PASTDEST;
                    } else {
                        // COULD GET CRUSHED
                        self.level.as_mut().unwrap().sectors[sector].floorheight =
                            lastpos.wrapping_add(speed);
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            if crush {
                                return RES_CRUSHED; // no restore — C returns here
                            }
                            self.level.as_mut().unwrap().sectors[sector].floorheight = lastpos;
                            self.p_change_sector(sector, crush);
                            return RES_CRUSHED;
                        }
                    }
                }
                _ => {}
            },
            1 => match direction {
                -1 => {
                    // CEILING DOWN
                    let lastpos = self.level.as_ref().unwrap().sectors[sector].ceilingheight;
                    if lastpos.wrapping_sub(speed) < dest {
                        self.level.as_mut().unwrap().sectors[sector].ceilingheight = dest;
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].ceilingheight = lastpos;
                            self.p_change_sector(sector, crush);
                        }
                        return RES_PASTDEST;
                    } else {
                        self.level.as_mut().unwrap().sectors[sector].ceilingheight =
                            lastpos.wrapping_sub(speed);
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            if crush {
                                return RES_CRUSHED;
                            }
                            self.level.as_mut().unwrap().sectors[sector].ceilingheight = lastpos;
                            self.p_change_sector(sector, crush);
                            return RES_CRUSHED;
                        }
                    }
                }
                1 => {
                    // CEILING UP
                    let lastpos = self.level.as_ref().unwrap().sectors[sector].ceilingheight;
                    if lastpos.wrapping_add(speed) > dest {
                        self.level.as_mut().unwrap().sectors[sector].ceilingheight = dest;
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].ceilingheight = lastpos;
                            self.p_change_sector(sector, crush);
                        }
                        return RES_PASTDEST;
                    } else {
                        self.level.as_mut().unwrap().sectors[sector].ceilingheight =
                            lastpos.wrapping_add(speed);
                        let _flag = self.p_change_sector(sector, crush);
                        // C's crush check here is #if 0'd out ("UNUSED") — a
                        // blocked ceiling UP neither restores nor reports.
                    }
                }
                _ => {}
            },
            _ => {}
        }
        RES_OK
    }

    /// `EV_DoPlat` (p_plats.c:128) — spawn (or re-activate) the plats tagged
    /// by `line`. `amount` matters only for `PLAT_RAISECHANGE`. Returns C's
    /// `rtn`: true iff at least one plat was spawned (the in_stasis
    /// re-activation happens regardless and does not set it).
    pub fn ev_do_plat(&mut self, line: usize, plat_type: i32, amount: i32) -> bool {
        let mut secnum: i32 = -1;
        let mut rtn = false;

        // Activate all <type> plats in in_stasis.
        if plat_type == PLAT_PERPETUAL {
            let tag = self.level.as_ref().unwrap().lines[line].tag as i32;
            self.p_activate_in_stasis(tag);
        }

        loop {
            secnum = self.p_find_sector_from_line_tag(line, secnum);
            if secnum < 0 {
                break;
            }
            let secnum = secnum as usize;

            // A sector with a special thinker already running is skipped.
            if self.level.as_ref().unwrap().sectors[secnum].specialdata.is_some() {
                continue;
            }

            rtn = true;
            // C: plat = Z_Malloc(...); P_AddThinker(&plat->thinker);
            let idx = self.thinkers.len() as u32;
            let mut t = Thinker::default();
            t.spec = Some(SPEC_PLAT);
            let tag = self.level.as_ref().unwrap().lines[line].tag as i32;
            t.plat_tag = tag;
            t.plat_sector = Some(secnum);
            t.plat_type = plat_type;
            t.plat_crush = false;
            self.level.as_mut().unwrap().sectors[secnum].specialdata = Some(idx);

            match plat_type {
                PLAT_RAISENEAREST => {
                    // speed = PLATSPEED/2; floorpic from the line's side
                    // sector; high = next highest floor; wait = 0; up; and
                    // "NO MORE DAMAGE, IF APPLICABLE".
                    let side_sec = {
                        let lvl = self.level.as_ref().unwrap();
                        lvl.lines[line].sidenum[0] as usize
                    };
                    let fpic = {
                        let lvl = self.level.as_ref().unwrap();
                        let s = lvl.sides[side_sec].sector.unwrap();
                        lvl.sectors[s].floorpic
                    };
                    let fh = self.level.as_ref().unwrap().sectors[secnum].floorheight;
                    t.plat_speed = PLATSPEED / 2;
                    t.plat_high = self.p_find_next_highest_floor(secnum, fh);
                    t.plat_wait = 0;
                    t.plat_status = PLAT_UP;
                    let lvl = self.level.as_mut().unwrap();
                    lvl.sectors[secnum].floorpic = fpic;
                    lvl.sectors[secnum].special = 0;
                    self.s_start_sound(Self::sector_origin(secnum), sfx_stnmov);
                }
                PLAT_RAISECHANGE => {
                    let side_sec = {
                        let lvl = self.level.as_ref().unwrap();
                        lvl.lines[line].sidenum[0] as usize
                    };
                    let fpic = {
                        let lvl = self.level.as_ref().unwrap();
                        let s = lvl.sides[side_sec].sector.unwrap();
                        lvl.sectors[s].floorpic
                    };
                    let fh = self.level.as_ref().unwrap().sectors[secnum].floorheight;
                    t.plat_speed = PLATSPEED / 2;
                    t.plat_high = fh.wrapping_add(amount.wrapping_mul(FRACUNIT));
                    t.plat_wait = 0;
                    t.plat_status = PLAT_UP;
                    self.level.as_mut().unwrap().sectors[secnum].floorpic = fpic;
                    self.s_start_sound(Self::sector_origin(secnum), sfx_stnmov);
                }
                PLAT_DWUS | PLAT_BLAZE => {
                    t.plat_speed = if plat_type == PLAT_DWUS {
                        PLATSPEED * 4
                    } else {
                        PLATSPEED * 8
                    };
                    let low = self.p_find_lowest_floor_surrounding(secnum);
                    let fh = self.level.as_ref().unwrap().sectors[secnum].floorheight;
                    t.plat_low = if low > fh { fh } else { low };
                    t.plat_high = fh;
                    t.plat_wait = TICRATE * PLATWAIT;
                    t.plat_status = PLAT_DOWN;
                    self.s_start_sound(Self::sector_origin(secnum), sfx_pstart);
                }
                PLAT_PERPETUAL => {
                    t.plat_speed = PLATSPEED;
                    let low = self.p_find_lowest_floor_surrounding(secnum);
                    let fh = self.level.as_ref().unwrap().sectors[secnum].floorheight;
                    t.plat_low = if low > fh { fh } else { low };
                    let high = self.p_find_highest_floor_surrounding(secnum);
                    t.plat_high = if high < fh { fh } else { high };
                    t.plat_wait = TICRATE * PLATWAIT;
                    // p_plats.c:236 — THE roll the port was missing: a
                    // perpetual plat starts up or down at random, and the
                    // random consumption is part of the demo hash.
                    t.plat_status = self.random.p_random() & 1;
                    self.s_start_sound(Self::sector_origin(secnum), sfx_pstart);
                }
                _ => {}
            }

            self.thinkers.push(t);
            self.p_add_active_plat(idx);
            if std::env::var_os("DOOM1771_SPEC").is_some() {
                eprintln!(
                    "PLAT_SPAWN sec={} type={} tag={} status={} lt={}",
                    secnum, plat_type, tag, t.plat_status, self.leveltime
                );
            }
        }
        if std::env::var_os("DOOM1771_SPEC").is_some() && !rtn {
            eprintln!("PLAT_NONE line={} type={} lt={}", line, plat_type, self.leveltime);
        }
        rtn
    }

    /// `T_PlatRaise` (p_plats.c:30) — the plat state machine, ticked as a
    /// specials thinker.
    pub fn t_plat_raise(&mut self, i: u32) {
        let ti = i as usize;
        let (status, crush, plat_type, speed, high, low, wait, sector) = {
            let t = &self.thinkers[ti];
            (
                t.plat_status,
                t.plat_crush,
                t.plat_type,
                t.plat_speed,
                t.plat_high,
                t.plat_low,
                t.plat_wait,
                t.plat_sector.unwrap(),
            )
        };
        match status {
            PLAT_UP => {
                let res = self.t_move_plane(sector, speed, high, crush, 0, 1);
                if (plat_type == PLAT_RAISECHANGE || plat_type == PLAT_RAISENEAREST)
                    && self.leveltime & 7 == 0
                {
                    self.s_start_sound(Self::sector_origin(sector), sfx_stnmov);
                }
                if res == RES_CRUSHED && !crush {
                    self.thinkers[ti].plat_count = wait;
                    self.thinkers[ti].plat_status = PLAT_DOWN;
                    self.s_start_sound(Self::sector_origin(sector), sfx_pstart);
                } else if res == RES_PASTDEST {
                    self.thinkers[ti].plat_count = wait;
                    self.thinkers[ti].plat_status = PLAT_WAITING;
                    self.s_start_sound(Self::sector_origin(sector), sfx_pstop);
                    match plat_type {
                        PLAT_BLAZE | PLAT_DWUS | PLAT_RAISECHANGE | PLAT_RAISENEAREST => {
                            self.p_remove_active_plat(i);
                        }
                        _ => {}
                    }
                }
            }
            PLAT_DOWN => {
                let res = self.t_move_plane(sector, speed, low, false, 0, -1);
                if res == RES_PASTDEST {
                    self.thinkers[ti].plat_count = wait;
                    self.thinkers[ti].plat_status = PLAT_WAITING;
                    self.s_start_sound(Self::sector_origin(sector), sfx_pstop);
                }
            }
            PLAT_WAITING => {
                self.thinkers[ti].plat_count -= 1;
                if self.thinkers[ti].plat_count == 0 {
                    let fh =
                        self.level.as_ref().unwrap().sectors[self.thinkers[ti].plat_sector.unwrap()]
                            .floorheight;
                    self.thinkers[ti].plat_status =
                        if fh == low { PLAT_UP } else { PLAT_DOWN };
                    self.s_start_sound(Self::sector_origin(sector), sfx_pstart);
                }
                // C falls through to `case in_stasis: break;` — nothing more.
            }
            PLAT_IN_STASIS => {}
            _ => {}
        }
    }

    /// `P_ActivateInStasis` (p_plats.c:247) — wake every dormant plat with
    /// `tag` (C sets `thinker.function` back to `T_PlatRaise`; the port's
    /// in_stasis dormancy is the status field alone).
    pub fn p_activate_in_stasis(&mut self, tag: i32) {
        for slot in 0..self.activeplats.len() {
            if let Some(pi) = self.activeplats[slot] {
                let ti = pi as usize;
                let (ptag, pstatus) = {
                    let t = &self.thinkers[ti];
                    (t.plat_tag, t.plat_status)
                };
                if ptag == tag && pstatus == PLAT_IN_STASIS {
                    let old = self.thinkers[ti].plat_oldstatus;
                    self.thinkers[ti].plat_status = old;
                }
            }
        }
    }

    /// `EV_StopPlat` (p_plats.c:262) — put every active plat with the line's
    /// tag into in_stasis (C: `thinker.function = NULL`).
    pub fn ev_stop_plat(&mut self, line: usize) {
        let tag = self.level.as_ref().unwrap().lines[line].tag as i32;
        for slot in 0..self.activeplats.len() {
            if let Some(pi) = self.activeplats[slot] {
                let ti = pi as usize;
                let st = self.thinkers[ti].plat_status;
                if self.thinkers[ti].plat_tag == tag && st != PLAT_IN_STASIS {
                    self.thinkers[ti].plat_oldstatus = st;
                    self.thinkers[ti].plat_status = PLAT_IN_STASIS;
                }
            }
        }
    }

    /// `P_AddActivePlat` (p_plats.c:279) — first free slot of `activeplats`.
    pub fn p_add_active_plat(&mut self, plat: u32) {
        for slot in 0..self.activeplats.len() {
            if self.activeplats[slot].is_none() {
                self.activeplats[slot] = Some(plat);
                return;
            }
        }
        // C: I_Error("EV_DoPlat: can't find free active plat slot")
        eprintln!("I_Error: EV_DoPlat: can't find free active plat slot");
    }

    /// `P_RemoveActivePlat` (p_plats.c:290) — free a plat: clear the sector's
    /// `specialdata`, mark the thinker deleted (the port's removal convention:
    /// clear `spec`), and free the `activeplats` slot.
    pub fn p_remove_active_plat(&mut self, plat: u32) {
        for slot in 0..self.activeplats.len() {
            if self.activeplats[slot] == Some(plat) {
                let pi = plat as usize;
                if let Some(sec) = self.thinkers[pi].plat_sector {
                    self.level.as_mut().unwrap().sectors[sec].specialdata = None;
                }
                self.thinkers[pi].spec = None;
                self.activeplats[slot] = None;
                return;
            }
        }
        // C: I_Error("P_RemoveActivePlat: plat not in activeplats")
        eprintln!("I_Error: P_RemoveActivePlat: plat not in activeplats");
    }
}