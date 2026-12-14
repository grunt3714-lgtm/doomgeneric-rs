//! Doors — port of `ref/doomgeneric/doomgeneric/p_doors.c`, task 1771.
//!
//! Why this file exists: the freedoom2 demos (001/007) diverged at frame
//! 1359 with `sector#239.ceilingheight` as the ONLY differing field — the
//! reference raises a door ceiling from 0 by VDOORSPEED (2 units) per tic
//! while the port never animated it, because the port had no door system at
//! all (only plats). C's door is a `vldoor_t` specials thinker
//! (`T_VerticalDoor`) spawned by `EV_DoDoor` / `EV_VerticalDoor` /
//! `P_SpawnDoorCloseIn30` / `P_SpawnDoorRaiseIn5Mins`; the ceiling moves
//! through the port's existing `T_MovePlane` (`p_plats.rs`).
//!
//! The port's `Thinker` carries the door fields inline
//! (`spec = Some(SPEC_DOOR)`); removal follows the plat convention (clear
//! `spec` + clear the sector's `specialdata`). C's world SFX
//! (`S_StartSound`) have no port counterpart and are not part of the state
//! hash, so those calls are elided with comments.
//!
//! Known deviations (none reachable in the demo cases):
//! - C's `p_enemy.c:577` (last keen dies -> `EV_DoDoor` on a junk line with
//!   `tag = 666`) and `p_enemy.c:1740` (E1/E4 exit -> `EV_DoDoor` tag 666)
//!   are not ported: the port has no keen logic and `G_ExitLevel` is still
//!   a stub.
//! - `EV_VerticalDoor`'s "specialdata is neither a door nor a plat"
//!   fallback writes `direction = -1` into raw memory at the `vldoor_t`
//!   offset (C: "Now we're in trouble"). The port prints the same message
//!   and does not corrupt a thinker.

use crate::engine::Engine;
use crate::game::{Thinker, TICRATE};
use crate::info::{self, sfx_bdcls, sfx_bdopn, sfx_dorcls, sfx_doropn, sfx_oof};
use crate::p_inter::{
    IT_BLUESKULL, IT_BLUECARD, IT_REDSKULL, IT_REDCARD, IT_YELLOWSKULL, IT_YELLOWCARD,
};
use crate::p_setup::FRACUNIT;
use crate::p_plats::{RES_CRUSHED, RES_PASTDEST};
use crate::p_spec::{SPEC_DOOR, SPEC_PLAT, VLD_CLOSE, VLD_CLOSE30THENOPEN, VLD_NORMAL, VLD_OPEN, VLD_RAISEIN5MINS, VLD_BLAZE_CLOSE, VLD_BLAZE_OPEN, VLD_BLAZE_RAISE};

/// `VDOORSPEED` (p_spec.h:361): 2 units per tic.
pub const VDOORSPEED: i32 = FRACUNIT * 2;
/// `VDOORWAIT` (p_spec.h:362): tics a raise/close door waits at the top.
pub const VDOORWAIT: i32 = 150;

/// `d_englsh.h:122-127` — the locked-door messages. Not state-hashed; set
/// for fidelity where C sets them.
const PD_BLUEO: &str = "You need a blue key to activate this object";
const PD_REDO: &str = "You need a red key to activate this object";
const PD_YELLOWO: &str = "You need a yellow key to activate this object";
const PD_BLUEK: &str = "You need a blue key to open this door";
const PD_REDK: &str = "You need a red key to open this door";
const PD_YELLOWK: &str = "You need a yellow key to open this door";

impl Engine {
    /// `T_VerticalDoor` (p_doors.c:57) — the door state machine.
    ///
    /// `door->direction`: 0 = waiting at top, 1 = up, -1 = down,
    /// 2 = initial wait (the 5-minute door). The countdown pre-decrement
    /// (`!--door->topcountdown`) fires when it reaches 0.
    pub fn t_vertical_door(&mut self, i: u32) {
        let ti = i as usize;
        let (direction, sector) = {
            let t = &self.thinkers[ti];
            (t.door_direction, t.door_sector.unwrap())
        };
        match direction {
            0 => {
                // WAITING
                self.thinkers[ti].door_topcountdown -= 1;
                if self.thinkers[ti].door_topcountdown == 0 {
                    let door_type = self.thinkers[ti].door_type;
                    let sector = self.thinkers[ti].door_sector.unwrap();
                    match door_type {
                        // time to go back down
                        VLD_BLAZE_RAISE => {
                            self.thinkers[ti].door_direction = -1;
                            self.s_start_sound(Self::sector_origin(sector), sfx_bdcls);
                        }
                        VLD_NORMAL => {
                            self.thinkers[ti].door_direction = -1;
                            self.s_start_sound(Self::sector_origin(sector), sfx_dorcls);
                        }
                        VLD_CLOSE30THENOPEN => {
                            self.thinkers[ti].door_direction = 1;
                            self.s_start_sound(Self::sector_origin(sector), sfx_doropn);
                        }
                        _ => {}
                    }
                }
            }
            2 => {
                // INITIAL WAIT (the raise-in-5-minutes door)
                self.thinkers[ti].door_topcountdown -= 1;
                if self.thinkers[ti].door_topcountdown == 0 {
                    if self.thinkers[ti].door_type == VLD_RAISEIN5MINS {
                        let sector = self.thinkers[ti].door_sector.unwrap();
                        self.thinkers[ti].door_direction = 1;
                        self.thinkers[ti].door_type = VLD_NORMAL;
                        self.s_start_sound(Self::sector_origin(sector), sfx_doropn);
                    }
                }
            }
            -1 => {
                // DOWN — to the sector's own floorheight (read every tic)
                let (speed, door_type) = {
                    let t = &self.thinkers[ti];
                    (t.door_speed, t.door_type)
                };
                let fh = self.level.as_ref().unwrap().sectors[sector].floorheight;
                let res = self.t_move_plane(sector, speed, fh, false, 1, -1);
                if res == RES_PASTDEST {
                    match door_type {
                        // unlink and free; the blaze path then plays bdcls
                        VLD_BLAZE_RAISE | VLD_BLAZE_CLOSE => {
                            self.p_remove_door(i);
                            self.s_start_sound(Self::sector_origin(sector), sfx_bdcls);
                        }
                        VLD_NORMAL | VLD_CLOSE => {
                            self.p_remove_door(i);
                        }
                        VLD_CLOSE30THENOPEN => {
                            self.thinkers[ti].door_direction = 0;
                            self.thinkers[ti].door_topcountdown = 30 * TICRATE;
                        }
                        _ => {}
                    }
                } else if res == RES_CRUSHED {
                    match door_type {
                        // DO NOT GO BACK UP!
                        VLD_BLAZE_CLOSE | VLD_CLOSE => {}
                        _ => {
                            self.thinkers[ti].door_direction = 1;
                            self.s_start_sound(Self::sector_origin(sector), sfx_doropn);
                        }
                    }
                }
            }
            1 => {
                // UP — to door->topheight
                let (speed, door_type, topwait) = {
                    let t = &self.thinkers[ti];
                    (t.door_speed, t.door_type, t.door_topwait)
                };
                let toph = self.thinkers[ti].door_topheight;
                let res = self.t_move_plane(sector, speed, toph, false, 1, 1);
                if res == RES_PASTDEST {
                    match door_type {
                        VLD_BLAZE_RAISE | VLD_NORMAL => {
                            // wait at top
                            self.thinkers[ti].door_direction = 0;
                            self.thinkers[ti].door_topcountdown = topwait;
                        }
                        // unlink and free
                        VLD_CLOSE30THENOPEN | VLD_BLAZE_OPEN | VLD_OPEN => {
                            self.p_remove_door(i);
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }

    /// The port's `P_RemoveThinker` for a door: clear the sector's
    /// `specialdata` and mark the thinker deleted (the removal convention
    /// shared with plats — clear `spec`).
    fn p_remove_door(&mut self, i: u32) {
        let ti = i as usize;
        if let Some(sec) = self.thinkers[ti].door_sector {
            self.level.as_mut().unwrap().sectors[sec].specialdata = None;
        }
        self.thinkers[ti].spec = None;
    }

    /// `EV_DoDoor` (p_doors.c:251) — move a tagged door up/down. Returns
    /// C's `rtn`: whether any sector was triggered.
    pub fn ev_do_door(&mut self, line: usize, door_type: i32) -> bool {
        let mut secnum: i32 = -1;
        let mut rtn = false;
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
            // C: door = Z_Malloc(...); P_AddThinker(&door->thinker);
            let idx = self.thinkers.len() as u32;
            let mut t = Thinker::default();
            t.spec = Some(SPEC_DOOR);
            t.door_sector = Some(secnum);
            t.door_type = door_type;
            t.door_topwait = VDOORWAIT;
            t.door_speed = VDOORSPEED;
            self.level.as_mut().unwrap().sectors[secnum].specialdata = Some(idx);
            match door_type {
                VLD_BLAZE_CLOSE => {
                    let low = self.p_find_lowest_ceiling_surrounding(secnum);
                    t.door_topheight = low - 4 * FRACUNIT;
                    t.door_direction = -1;
                    t.door_speed = VDOORSPEED * 4;
                    self.s_start_sound(Self::sector_origin(secnum), sfx_bdcls);
                }
                VLD_CLOSE => {
                    let low = self.p_find_lowest_ceiling_surrounding(secnum);
                    t.door_topheight = low - 4 * FRACUNIT;
                    t.door_direction = -1;
                    self.s_start_sound(Self::sector_origin(secnum), sfx_dorcls);
                }
                VLD_CLOSE30THENOPEN => {
                    t.door_topheight =
                        self.level.as_ref().unwrap().sectors[secnum].ceilingheight;
                    t.door_direction = -1;
                    self.s_start_sound(Self::sector_origin(secnum), sfx_dorcls);
                }
                VLD_BLAZE_RAISE | VLD_BLAZE_OPEN => {
                    t.door_direction = 1;
                    let low = self.p_find_lowest_ceiling_surrounding(secnum);
                    t.door_topheight = low - 4 * FRACUNIT;
                    t.door_speed = VDOORSPEED * 4;
                    let ceilingheight =
                        self.level.as_ref().unwrap().sectors[secnum].ceilingheight;
                    if t.door_topheight != ceilingheight {
                        self.s_start_sound(Self::sector_origin(secnum), sfx_bdopn);
                    }
                }
                VLD_NORMAL | VLD_OPEN => {
                    t.door_direction = 1;
                    let low = self.p_find_lowest_ceiling_surrounding(secnum);
                    t.door_topheight = low - 4 * FRACUNIT;
                    let ceilingheight =
                        self.level.as_ref().unwrap().sectors[secnum].ceilingheight;
                    if t.door_topheight != ceilingheight {
                        self.s_start_sound(Self::sector_origin(secnum), sfx_doropn);
                    }
                }
                _ => {}
            }
            self.thinkers.push(t);
        }
        rtn
    }

    /// `EV_DoLockedDoor` (p_doors.c:194) — a locked door, opened by a
    /// player holding the right card/skull. Returns 0 (C's `return 0`)
    /// for a non-player or a missing key; the key message is set for
    /// fidelity (not state-hashed).
    pub fn ev_do_locked_door(&mut self, line: usize, door_type: i32, thing: u32) -> bool {
        let p = match self.thinkers[thing as usize].player {
            Some(p) => p as usize,
            None => return false,
        };
        let special = self.level.as_ref().unwrap().lines[line].special as i32;
        match special {
            // Blue Lock
            99 | 133 => {
                if self.players[p].cards[IT_BLUECARD as usize] == 0
                    && self.players[p].cards[IT_BLUESKULL as usize] == 0
                {
                    self.players[p].message = Some(PD_BLUEO.to_string());
                    self.s_start_sound(-1, sfx_oof);
                    return false;
                }
            }
            // Red Lock
            134 | 135 => {
                if self.players[p].cards[IT_REDCARD as usize] == 0
                    && self.players[p].cards[IT_REDSKULL as usize] == 0
                {
                    self.players[p].message = Some(PD_REDO.to_string());
                    self.s_start_sound(-1, sfx_oof);
                    return false;
                }
            }
            // Yellow Lock
            136 | 137 => {
                if self.players[p].cards[IT_YELLOWCARD as usize] == 0
                    && self.players[p].cards[IT_YELLOWSKULL as usize] == 0
                {
                    self.players[p].message = Some(PD_YELLOWO.to_string());
                    self.s_start_sound(-1, sfx_oof);
                    return false;
                }
            }
            _ => {}
        }
        self.ev_do_door(line, door_type)
    }

    /// `EV_VerticalDoor` (p_doors.c:336) — open/close a door manually, no
    /// tag lookup: the sector is the line's BACK side (`sidenum[1]`,
    /// `side^1` with `side = 0`).
    pub fn ev_vertical_door(&mut self, line: usize, thing: u32) {
        // Check for locks.
        let special = self.level.as_ref().unwrap().lines[line].special as i32;
        let player = self.thinkers[thing as usize].player;
        match special {
            // Blue Lock
            26 | 32 => {
                let p = match player {
                    Some(p) => p as usize,
                    None => return,
                };
                if self.players[p].cards[IT_BLUECARD as usize] == 0
                    && self.players[p].cards[IT_BLUESKULL as usize] == 0
                {
                    self.players[p].message = Some(PD_BLUEK.to_string());
                    self.s_start_sound(-1, sfx_oof);
                    return;
                }
            }
            // Yellow Lock
            27 | 34 => {
                let p = match player {
                    Some(p) => p as usize,
                    None => return,
                };
                if self.players[p].cards[IT_YELLOWCARD as usize] == 0
                    && self.players[p].cards[IT_YELLOWSKULL as usize] == 0
                {
                    self.players[p].message = Some(PD_YELLOWK.to_string());
                    self.s_start_sound(-1, sfx_oof);
                    return;
                }
            }
            // Red Lock
            28 | 33 => {
                let p = match player {
                    Some(p) => p as usize,
                    None => return,
                };
                if self.players[p].cards[IT_REDCARD as usize] == 0
                    && self.players[p].cards[IT_REDSKULL as usize] == 0
                {
                    self.players[p].message = Some(PD_REDK.to_string());
                    self.s_start_sound(-1, sfx_oof);
                    return;
                }
            }
            _ => {}
        }

        // if the sector has an active thinker, use it.
        // C: `sec = sides[line->sidenum[side^1]].sector;` with side = 0.
        // A one-sided line (-1) or a NULL sector is C undefined behavior
        // (a crash); the port's bounds-checked index panics the same way.
        let back = self.level.as_ref().unwrap().lines[line].sidenum[1];
        let sec = {
            let lvl = self.level.as_ref().unwrap();
            lvl.sides[back as usize].sector.unwrap()
        };

        if let Some(sd) = self.level.as_ref().unwrap().sectors[sec].specialdata {
            // C type-puns `door->direction` over the thinker's memory;
            // for a plat that field IS `plat->wait` (see the doomgeneric
            // comment at p_doors.c:427). The port keys on `spec` instead.
            let kind = self.thinkers[sd as usize].spec;
            match special {
                // ONLY FOR "RAISE" DOORS, NOT "OPEN"s
                1 | 26 | 27 | 28 | 117 => {
                    if kind == Some(SPEC_PLAT) {
                        // Erm, this is a plat, not a door: the direction
                        // field corresponds to the wait field.
                        let w = self.thinkers[sd as usize].plat_wait;
                        if w == -1 {
                            self.thinkers[sd as usize].plat_wait = 1;
                        } else {
                            // JDC: bad guys never close doors
                            if player.is_none() {
                                return;
                            }
                            self.thinkers[sd as usize].plat_wait = -1;
                        }
                    } else if kind == Some(SPEC_DOOR) {
                        if self.thinkers[sd as usize].door_direction == -1 {
                            // go back up
                            self.thinkers[sd as usize].door_direction = 1;
                        } else {
                            // JDC: bad guys never close doors
                            if player.is_none() {
                                return;
                            }
                            // start going down immediately
                            self.thinkers[sd as usize].door_direction = -1;
                        }
                    } else {
                        // This isn't a door OR a plat — C prints and still
                        // writes `direction = -1` into raw memory; the port
                        // prints the same line and corrupts nothing.
                        eprintln!(
                            "EV_VerticalDoor: Tried to close something that wasn't a door."
                        );
                    }
                    return;
                }
                _ => {}
            }
        }

        // for proper sound (C: 117/118 -> bdopn; 1/31 -> doropn; default -> doropn)
        match special {
            117 | 118 => self.s_start_sound(Self::sector_origin(sec), sfx_bdopn),
            _ => self.s_start_sound(Self::sector_origin(sec), sfx_doropn),
        }

        // new door thinker
        let idx = self.thinkers.len() as u32;
        let mut t = Thinker::default();
        t.spec = Some(SPEC_DOOR);
        t.door_sector = Some(sec);
        t.door_direction = 1;
        t.door_speed = VDOORSPEED;
        t.door_topwait = VDOORWAIT;
        self.level.as_mut().unwrap().sectors[sec].specialdata = Some(idx);
        let mut clear_line = false;
        match special {
            1 | 26 | 27 | 28 => t.door_type = VLD_NORMAL,
            31 | 32 | 33 | 34 => {
                t.door_type = VLD_OPEN;
                clear_line = true;
            }
            // blazing door raise
            117 => {
                t.door_type = VLD_BLAZE_RAISE;
                t.door_speed = VDOORSPEED * 4;
            }
            // blazing door open
            118 => {
                t.door_type = VLD_BLAZE_OPEN;
                clear_line = true;
                t.door_speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        // find the top of the movement range
        let low = self.p_find_lowest_ceiling_surrounding(sec);
        t.door_topheight = low - 4 * FRACUNIT;
        self.thinkers.push(t);
        if clear_line {
            self.level.as_mut().unwrap().lines[line].special = 0;
        }
    }

    /// `P_SpawnDoorCloseIn30` (p_doors.c:519) — sector special 10: wait
    /// 30 seconds, then close (vld_normal with direction 0).
    pub fn p_spawn_door_close_in_30(&mut self, sec: usize) {
        let idx = self.thinkers.len() as u32;
        let mut t = Thinker::default();
        t.spec = Some(SPEC_DOOR);
        t.door_sector = Some(sec);
        t.door_direction = 0;
        t.door_type = VLD_NORMAL;
        t.door_speed = VDOORSPEED;
        t.door_topcountdown = 30 * TICRATE;
        self.level.as_mut().unwrap().sectors[sec].specialdata = Some(idx);
        self.level.as_mut().unwrap().sectors[sec].special = 0;
        self.thinkers.push(t);
    }

    /// `P_SpawnDoorRaiseIn5Mins` (p_doors.c:541) — sector special 14:
    /// wait 5 minutes (direction 2), then raise as a normal door.
    pub fn p_spawn_door_raise_in_5_mins(&mut self, sec: usize) {
        let idx = self.thinkers.len() as u32;
        let mut t = Thinker::default();
        t.spec = Some(SPEC_DOOR);
        t.door_sector = Some(sec);
        t.door_direction = 2;
        t.door_type = VLD_RAISEIN5MINS;
        t.door_speed = VDOORSPEED;
        let low = self.p_find_lowest_ceiling_surrounding(sec);
        t.door_topheight = low - 4 * FRACUNIT;
        t.door_topwait = VDOORWAIT;
        t.door_topcountdown = 5 * 60 * TICRATE;
        self.level.as_mut().unwrap().sectors[sec].specialdata = Some(idx);
        self.level.as_mut().unwrap().sectors[sec].special = 0;
        self.thinkers.push(t);
    }
}