//! Vertical doors — `T_VerticalDoor` and friends from `p_doors.c`.
//!
//! A vertical door is a specials thinker that moves its sector's ceiling up
//! and/or down via `T_MovePlane` (`p_floor.rs`). The thinker lives in the
//! shared `thinkers` vec (`is_mobj = false`, `spec = Some(SPEC_VERTICAL_DOOR)`);
//! removal is a tombstone (`P_RemoveThinker` clears `is_mobj`/`spec`), which
//! keeps thinker indices stable and drops the door from the state hash (the
//! hash only walks `is_mobj` thinkers).
//!
//! Mirrored statement-for-statement from
//! `ref/doomgeneric/doomgeneric/p_doors.c:57` (`T_VerticalDoor`). Sound
//! (`S_StartSound`) is omitted: it consumes no RNG and the headless build's
//! `s_start_sound` is a no-op, so it cannot affect the demo state.

use crate::engine::Engine;
use crate::game::TICRATE;
use crate::p_floor::ResultE;
use crate::p_setup::FRACUNIT;

/// `vldoor_e` (`p_spec.h:327`).
pub const VLD_NORMAL: i32 = 0;
pub const VLD_CLOSE30THENOPEN: i32 = 1;
pub const VLD_CLOSE: i32 = 2;
pub const VLD_OPEN: i32 = 3;
pub const VLD_RAISEIN5MINS: i32 = 4;
pub const VLD_BLAZERAISE: i32 = 5;
pub const VLD_BLAZEOPEN: i32 = 6;
pub const VLD_BLAZECLOSE: i32 = 7;

/// `VDOORSPEED` (`p_spec.h:361`): `FRACUNIT*2`.
pub const VDOORSPEED: i32 = FRACUNIT * 2;
/// `VDOORWAIT` (`p_spec.h:362`).
pub const VDOORWAIT: i32 = 150;

impl Engine {
    /// `P_RemoveThinker` (`p_tick.c`): tombstone a thinker so `P_RunThinkers`
    /// skips it and the state hash (which walks `is_mobj` thinkers) ignores it.
    /// Indices stay stable (no `Vec::remove`), matching the C unlink+free.
    pub fn p_remove_thinker(&mut self, i: u32) {
        self.thinkers[i as usize].is_mobj = false;
        self.thinkers[i as usize].spec = None;
    }

    /// `T_VerticalDoor` (`p_doors.c:57`).
    pub fn t_vertical_door(&mut self, i: u32) {
        // Copy the door state out so the `&mut self` helpers below don't
        // conflict with a live borrow of `thinkers[i]`.
        let (mut direction, mut topcountdown, mut dtype, speed, tophheight, topwait, sector) = {
            let t = &self.thinkers[i as usize];
            (
                t.door_direction,
                t.door_topcountdown,
                t.door_type,
                t.door_speed,
                t.door_topheight,
                t.door_topwait,
                t.spec_sector.unwrap(),
            )
        };

        match direction {
            0 => {
                // WAITING
                topcountdown -= 1;
                if topcountdown == 0 {
                    match dtype {
                        VLD_BLAZERAISE => direction = -1, // time to go back down
                        VLD_NORMAL => direction = -1,     // time to go back down
                        VLD_CLOSE30THENOPEN => direction = 1,
                        _ => {}
                    }
                }
            }
            2 => {
                // INITIAL WAIT
                topcountdown -= 1;
                if topcountdown == 0 {
                    match dtype {
                        VLD_RAISEIN5MINS => {
                            direction = 1;
                            dtype = VLD_NORMAL;
                        }
                        _ => {}
                    }
                }
            }
            -1 => {
                // DOWN: lower the ceiling toward the floor.
                let dest = self.level.as_ref().unwrap().sectors[sector].floorheight;
                let res = self.t_move_plane(sector, speed, dest, false, 1, direction);
                if res == ResultE::PastDest {
                    match dtype {
                        VLD_BLAZERAISE | VLD_BLAZECLOSE | VLD_NORMAL | VLD_CLOSE => {
                            self.level.as_mut().unwrap().sectors[sector].specialdata = None;
                            self.p_remove_thinker(i); // unlink and free
                        }
                        VLD_CLOSE30THENOPEN => {
                            direction = 0;
                            topcountdown = 30 * TICRATE;
                        }
                        _ => {}
                    }
                } else if res == ResultE::Crushed {
                    match dtype {
                        VLD_BLAZECLOSE | VLD_CLOSE => {} // DO NOT GO BACK UP!
                        _ => direction = 1,
                    }
                }
            }
            1 => {
                // UP: raise the ceiling toward `topheight`.
                let res = self.t_move_plane(sector, speed, tophheight, false, 1, direction);
                if res == ResultE::PastDest {
                    match dtype {
                        VLD_BLAZERAISE | VLD_NORMAL => {
                            direction = 0; // wait at top
                            topcountdown = topwait;
                        }
                        VLD_CLOSE30THENOPEN | VLD_BLAZEOPEN | VLD_OPEN => {
                            self.level.as_mut().unwrap().sectors[sector].specialdata = None;
                            self.p_remove_thinker(i); // unlink and free
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }

        let t = &mut self.thinkers[i as usize];
        t.door_direction = direction;
        t.door_topcountdown = topcountdown;
        t.door_type = dtype;
    }

    /// `EV_VerticalDoor` (`p_doors.c:337`). Toggle an existing door thinker on
    /// the target sector, or spawn a new one. The key-lock checks
    /// (specials 26/27/28/32/33/34) are deferred until the `it_*card` /
    /// `it_*skull` constants are ported; the MANUALS new-door path (special 31
    /// etc.) is complete. `S_StartSound` is omitted (no RNG, no-op stub).
    pub fn ev_vertical_door(&mut self, line: usize, thing: u32) {
        // Only front sides can be used; the door sector is the line's back
        // sector (`sides[line->sidenum[side^1]].sector`, side = 0).
        let secnum = self
            .level
            .as_ref()
            .unwrap()
            .lines[line]
            .backsector
            .expect("vertical door line has a back sector");

        // If the sector already has an active thinker, toggle it (reusable
        // door specials). Special 31 zeroes `line->special` on first use, so
        // this path is only reached by specials 1/26/27/28/117.
        if let Some(door) = self.level.as_ref().unwrap().sectors[secnum].specialdata {
            let special = self.level.as_ref().unwrap().lines[line].special;
            if matches!(special, 1 | 26 | 27 | 28 | 117) {
                let direction = self.thinkers[door as usize].door_direction;
                if direction == -1 {
                    self.thinkers[door as usize].door_direction = 1; // go back up
                } else if self.thinkers[thing as usize].player.is_some() {
                    // Plats are not ported, so `specialdata` is always a door
                    // thinker here (the C `T_PlatRaise` branch is unreachable):
                    // start going down immediately (JDC: bad guys never close).
                    self.thinkers[door as usize].door_direction = -1;
                }
            }
            return;
        }

        // New door thinker (mirrors `p_doors.c:471`).
        let idx = self.thinkers.len() as u32;
        let mut t = crate::game::Thinker::default();
        t.is_mobj = false;
        t.spec = Some(crate::p_spec::SPEC_VERTICAL_DOOR);
        t.spec_sector = Some(secnum);
        t.door_direction = 1;
        t.door_speed = VDOORSPEED;
        t.door_topwait = VDOORWAIT;
        let special = self.level.as_ref().unwrap().lines[line].special;
        match special {
            1 | 26 | 27 | 28 => {
                t.door_type = VLD_NORMAL;
            }
            31 | 32 | 33 | 34 => {
                t.door_type = VLD_OPEN;
                self.level.as_mut().unwrap().lines[line].special = 0;
            }
            117 => {
                t.door_type = VLD_BLAZERAISE;
                t.door_speed = VDOORSPEED * 4;
            }
            118 => {
                t.door_type = VLD_BLAZEOPEN;
                self.level.as_mut().unwrap().lines[line].special = 0;
                t.door_speed = VDOORSPEED * 4;
            }
            _ => {}
        }
        // `door->topheight = P_FindLowestCeilingSurrounding(sec) - 4*FRACUNIT`.
        t.door_topheight = self.p_find_lowest_ceiling_surrounding(secnum) - 4 * FRACUNIT;
        self.thinkers.push(t);
        self.level.as_mut().unwrap().sectors[secnum].specialdata = Some(idx);
    }
}