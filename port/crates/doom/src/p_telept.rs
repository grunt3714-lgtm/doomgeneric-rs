//! Teleport specials — port of `ref/doomgeneric/doomgeneric/p_telept.c`
//! (`EV_Teleport`); the mover `P_TeleportMove` (ref p_map.c:131) lives in
//! `p_map.rs` beside the other PIT machinery.
//!
//! Why: demo-002/003/004 diverged at frame 2055 (leveltime 862) with
//! `SPEC_UNIMPL cross special=126 line=2321 lt=861` — a monster-only
//! teleport line. Cross specials 39/97 teleport any thing; 125/126 only
//! monsters (the port's cross gate already restricts those, like C's).
//!
//! C's `S_StartSound(fog, sfx_telept)` has no port counterpart and is not
//! state-hashed, so it is elided.

use crate::engine::Engine;
use crate::info;
use crate::stubs::EXE_FINAL;
use crate::tables_math::{finecosine, finesine, ANGLETOFINESHIFT};

impl Engine {
    /// `EV_Teleport` (p_telept.c:33): teleport `thing` to the
    /// `MT_TELEPORTMAN` standing in a sector tagged like the line.
    /// Returns C's `return 0` / `return 1`: 1 = teleported (the caller
    /// stops looking), 0 = no teleport man found, or the move was blocked
    /// by a shootable thing at the destination.
    pub fn ev_teleport(&mut self, line: usize, side: i32, thing: u32) -> bool {
        // line is one-sided?
        if side == 1 {
            return false;
        }
        let tag = self.level.as_ref().unwrap().lines[line].tag;
        let numsectors = self.level.as_ref().unwrap().sectors.len();
        for i in 0..numsectors {
            if self.level.as_ref().unwrap().sectors[i].tag != tag {
                continue;
            }
            // C restarts the thinker scan for every matching sector; find
            // the teleport man in this one.
            let found = self
                .thinkers
                .iter()
                .enumerate()
                .find(|(_, t)| {
                    if !t.is_mobj || t.type_ != info::MT_TELEPORTMAN as i32 {
                        return false;
                    }
                    let sub = t.subsector.unwrap() as usize;
                    self.level.as_ref().unwrap().subsectors[sub].sector.unwrap() == i
                });
            let mi = match found {
                Some((mi, _)) => mi,
                None => continue,
            };
            let (mx, my, mang) = {
                let m = &self.thinkers[mi];
                (m.x, m.y, m.angle)
            };
            let th = thing as usize;
            let (oldx, oldy, oldz) = {
                let t = &self.thinkers[th];
                (t.x, t.y, t.z)
            };
            if !self.p_teleport_move(thing, mx, my) {
                return false;
            }
            if self.gameversion != EXE_FINAL {
                self.thinkers[th].z = self.thinkers[th].floorz;
            }
            let z = self.thinkers[th].z;
            if let Some(p) = self.thinkers[th].player {
                let vh = self.players[p as usize].viewheight;
                self.players[p as usize].viewz = z + vh;
            }
            // spawn teleport fog at source, play sfx_telept at it
            let fog = self.p_spawn_mobj(oldx, oldy, oldz, info::MT_TFOG);
            self.s_start_sound(fog as i32, info::sfx_telept);
            let an = mang >> ANGLETOFINESHIFT;
            // spawn teleport fog at destination, play sfx_telept at it
            let fog = self.p_spawn_mobj(
                mx.wrapping_add(20 * finecosine(an)),
                my.wrapping_add(20 * finesine(an)),
                z,
                info::MT_TFOG,
            );
            self.s_start_sound(fog as i32, info::sfx_telept);
            if self.thinkers[th].player.is_some() {
                self.thinkers[th].reactiontime = 18;
            }
            self.thinkers[th].angle = mang;
            self.thinkers[th].momx = 0;
            self.thinkers[th].momy = 0;
            self.thinkers[th].momz = 0;
            return true;
        }
        false
    }
}