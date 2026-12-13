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
}