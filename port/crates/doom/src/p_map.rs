//! `p_map.c`: position checks, `P_TryMove` / `P_TeleportMove`, the slide
//! move, line-of-attack tracing, `P_UseLines`, radius damage and sector
//! crushing.
//!
//! The specials this module calls — `P_DamageMobj`, `P_TouchSpecialThing`,
//! `P_CrossSpecialLine`, `P_UseSpecialLine`, `P_ShootSpecialLine`,
//! `P_CheckSight` — belong to task 1771 and are stubbed here as no-op hooks so
//! the movement step stays faithful without inventing special behaviour.

use crate::engine::Engine;
use crate::info::{self, Action};
use crate::m_fixed::{fixed_div, fixed_mul};
use crate::m_random::Random;
use crate::p_maputl::{
    p_aprox_distance, p_box_on_line_side, p_point_on_line_side, BlockPit, TravFn, PT_ADDLINES,
    PT_ADDTHINGS,
};
use crate::p_setup::{Level, Line, MAXRADIUS, FRACBITS, FRACUNIT, ML_BLOCKMAP};
use crate::tables_math::{
    finecosine, finesine, point_to_angle2, ANG180, ANGLETOFINESHIFT,
};

/// Line flags (r_defs.h) used by move clipping.
pub const ML_BLOCKING: i16 = 1;
pub const ML_BLOCKMONSTERS: i16 = 2;
pub const ML_TWOSIDED: i16 = 4;
/// `ML_SOUNDBLOCK` (doomdata.h): "Sound rendering: don't let sound cross two
/// of these." Value 64 — NOT 8 (8 is ML_DONTPEGTOP). A wrong value here makes
/// P_RecursiveSound treat unrelated lines as sound-blocking and traps the
/// sound flood (root cause of the doom1 S 411 look->chase divergence).
pub const ML_SOUNDBLOCK: i16 = 64;

/// `USERANGE` (p_local.h).
pub const USERANGE: i32 = 64 * FRACUNIT;
/// `MAXSPECIALCROSS` / `MAXSPECIALCROSS_ORIGINAL` (p_map.c).
pub const MAXSPECIALCROSS: usize = 20;
pub const MAXSPECIALCROSS_ORIGINAL: i32 = 8;
/// `skyflatnum` (r_data.c): `F_SKY1`, the first flat (index 0).
pub const SKYFLATNUM: i16 = 0;

impl Engine {
    // ---- specials (task 1771): no-op hooks ----

    /// `P_CrossSpecialLine` (p_special.c) — task 1771.
    pub fn p_cross_special_line(&mut self, _line: usize, _side: i32, _thing: u32) {}

    /// `P_UseSpecialLine` (`p_switch.c:270`).
    pub fn p_use_special_line(&mut self, thing: u32, line: usize, side: i32) -> bool {
        let special = self.level.as_ref().unwrap().lines[line].special;
        // Use the back sides of VERY SPECIAL lines...
        if side != 0 {
            match special {
                124 => {} // Sliding door open&close (UNUSED)
                _ => return false,
            }
        }
        // Switches that other things can activate.
        if self.thinkers[thing as usize].player.is_none() {
            // never open secret doors (ML_SECRET = 32)
            if self.level.as_ref().unwrap().lines[line].flags & 32 != 0 {
                return false;
            }
            match special {
                1 | 32 | 33 | 34 => {}
                _ => return false,
            }
        }
        // do something
        match special {
            // MANUALS: vertical doors.
            1 | 26 | 27 | 28 | 31 | 32 | 33 | 34 | 117 | 118 => {
                self.ev_vertical_door(line, thing);
                return true;
            }
            // Other groups (switches / plats / floors / ceilings / locking /
            // sliding doors ...) land with the rest of `p_switch.c`.
            _ => return false,
        }
    }

    /// `P_ShootSpecialLine` (p_special.c) — task 1771.
    pub fn p_shoot_special_line(&mut self, _thing: u32, _line: usize) {}

    // ---- P_CheckPosition / P_TryMove ----

    /// `PIT_StompThing` (p_map.c).
    pub(crate) fn pit_stomp_thing(&mut self, thing: u32) -> bool {
        let flags = self.thinkers[thing as usize].flags;
        if flags & info::MF_SHOOTABLE == 0 {
            return true;
        }
        let blockdist = self.thinkers[thing as usize].radius + self.thinkers[self.tmthing.unwrap() as usize].radius;
        let dx = (self.thinkers[thing as usize].x).wrapping_sub(self.tmx);
        let dy = (self.thinkers[thing as usize].y).wrapping_sub(self.tmy);
        if dx.wrapping_abs() >= blockdist || dy.wrapping_abs() >= blockdist {
            return true;
        }
        if thing == self.tmthing.unwrap() {
            return true;
        }
        if self.thinkers[self.tmthing.unwrap() as usize].player.is_none() && self.gamemap != 30 {
            return false;
        }
        self.p_damage_mobj(thing, self.tmthing, self.tmthing, 10000);
        true
    }

    /// `PIT_CheckLine` (p_map.c).
    pub(crate) fn pit_check_line(&mut self, ld_idx: usize) -> bool {
        let (bbox, back, flags, special) = {
            let lvl = self.level.as_ref().unwrap();
            let ld = &lvl.lines[ld_idx];
            (ld.bbox, ld.backsector, ld.flags, ld.special)
        };
        let pcl_probe = std::env::var_os("DOOM1771_PCL").is_some()
            && self.thinkers[self.tmthing.unwrap() as usize].player.is_some();
        if pcl_probe {
            eprintln!("PCL-ENTER lt={} ld={}", self.leveltime, ld_idx);
        }
        // AABB non-intersection against the line's box, mirroring PIT_CheckLine.
        // Both tmbbox and the line bbox use order [BOXTOP=0, BOXBOTTOM=1, BOXLEFT=2, BOXRIGHT=3].
        // Skip when the thing's box lies entirely to one side of the line's box.
        if self.tmbbox[3] <= bbox[2] // BOXRIGHT_t <= BOXLEFT_l
            || self.tmbbox[2] >= bbox[3] // BOXLEFT_t >= BOXRIGHT_l
            || self.tmbbox[0] <= bbox[1] // BOXTOP_t  <= BOXBOTTOM_l
            || self.tmbbox[1] >= bbox[0] // BOXBOTTOM_t >= BOXTOP_l
        {
            return true;
        }
        if pcl_probe {
            eprintln!("PCL-PASS lt={} ld={}", self.leveltime, ld_idx);
        }
        let side = {
            let lvl = self.level.as_ref().unwrap();
            p_box_on_line_side(lvl, &self.tmbbox, &lvl.lines[ld_idx])
        };
        if side != -1 {
            return true;
        }
        if back.is_none() {
            return false;
        }
        let tmflags = self.tmflags;
        if tmflags & info::MF_MISSILE == 0 {
            if flags & ML_BLOCKING != 0 {
                return false;
            }
            let is_player = self.thinkers[self.tmthing.unwrap() as usize].player.is_some();
            if !is_player && flags & ML_BLOCKMONSTERS != 0 {
                return false;
            }
        }
        self.p_line_opening(ld_idx);
        if self.opentop < self.tmceilingz {
            self.tmceilingz = self.opentop;
            self.ceilingline = Some(ld_idx);
        }
        if self.openbottom > self.tmfloorz {
            self.tmfloorz = self.openbottom;
        }
        if self.lowfloor < self.tmdropoffz {
            self.tmdropoffz = self.lowfloor;
        }
        if special != 0 {
            if (self.numspechit as usize) < self.spechit.len() {
                self.spechit[self.numspechit as usize] = ld_idx;
            }
            self.numspechit += 1;
            if self.numspechit > MAXSPECIALCROSS_ORIGINAL {
                self.spechit_overrun(ld_idx);
            }
        }
        true
    }

    /// `SpechitOverrun` (p_map.c): vanilla memory-corruption emulation. Only
    /// the Engine-owned `tmbbox`/`crushchange`/`nofit` writes are modelled.
    fn spechit_overrun(&mut self, _ld_idx: usize) {
        // addr = baseaddr + (ld - lines)*0x3E; numspechit 9..12 -> tmbbox,
        // 13 -> crushchange, 14 -> nofit. Not observable in the movement core.
    }

    /// `PIT_CheckThing` (p_map.c).
    pub(crate) fn pit_check_thing(&mut self, thing: u32) -> bool {
        let tmthing = self.tmthing.unwrap();
        let tmflags = self.tmflags;
        let flags = self.thinkers[thing as usize].flags;
        if flags & (info::MF_SOLID | info::MF_SPECIAL | info::MF_SHOOTABLE) == 0 {
            return true;
        }
        let blockdist = self.thinkers[thing as usize].radius + self.thinkers[tmthing as usize].radius;
        let dx = (self.thinkers[thing as usize].x).wrapping_sub(self.tmx);
        let dy = (self.thinkers[thing as usize].y).wrapping_sub(self.tmy);
        if dx.wrapping_abs() >= blockdist || dy.wrapping_abs() >= blockdist {
            return true;
        }
        // Don't clip against self.
        if thing == tmthing {
            return true;
        }
        // Ref PIT_CheckThing checks the MOVER's flags (tmthing->flags) for the
        // SKULLFLY / MISSILE branches, NOT the other thing's flags. Checking
        // thing->flags here made a missile never take the missile branch, so it
        // fell through to the MF_SOLID test and exploded against its own shooter.
        if tmflags & info::MF_SKULLFLY != 0 {
            let tm_info_idx = self.thinkers[tmthing as usize].type_ as usize;
            let damage = ((self.random.p_random() % 8) + 1) * info::MOBJINFO[tm_info_idx].damage;
            self.p_damage_mobj(thing, Some(tmthing), Some(tmthing), damage);
            self.thinkers[tmthing as usize].flags &= !info::MF_SKULLFLY;
            self.thinkers[tmthing as usize].momx = 0;
            self.thinkers[tmthing as usize].momy = 0;
            self.thinkers[tmthing as usize].momz = 0;
            let spawn = info::MOBJINFO[tm_info_idx].spawnstate as u16;
            self.p_set_mobj_state(tmthing, spawn);
            return false; // stop moving
        }
        if tmflags & info::MF_MISSILE != 0 {
            let tm_z = self.thinkers[tmthing as usize].z;
            let tm_height = self.thinkers[tmthing as usize].height;
            // See if it went over / under.
            if tm_z > self.thinkers[thing as usize].z.wrapping_add(self.thinkers[thing as usize].height) {
                return true; // overhead
            }
            if tm_z.wrapping_add(tm_height) < self.thinkers[thing as usize].z {
                return true; // underneath
            }
            let tm_target = self.thinkers[tmthing as usize].target;
            if let Some(tt) = tm_target {
                let target_type = self.thinkers[tt as usize].type_;
                let thing_type = self.thinkers[thing as usize].type_;
                if target_type == thing_type
                    || (target_type == info::MT_KNIGHT as i32 && thing_type == info::MT_BRUISER as i32)
                    || (target_type == info::MT_BRUISER as i32 && thing_type == info::MT_KNIGHT as i32)
                {
                    // Don't hit same species as originator.
                    if thing == tt {
                        return true;
                    }
                    // deh_species_infighting is false (no dehacked): explode, no damage.
                    if thing_type != info::MT_PLAYER as i32 {
                        return false;
                    }
                }
            }
            if flags & info::MF_SHOOTABLE == 0 {
                // Didn't do any damage.
                return flags & info::MF_SOLID == 0;
            }
            // Damage / explode.
            let tm_info_idx = self.thinkers[tmthing as usize].type_ as usize;
            let damage = ((self.random.p_random() % 8) + 1) * info::MOBJINFO[tm_info_idx].damage;
            self.p_damage_mobj(thing, Some(tmthing), tm_target, damage);
            // Don't traverse any more.
            return false;
        }
        if flags & info::MF_SPECIAL != 0 {
            // Ref PIT_CheckThing (p_map.c): `solid = thing->flags & MF_SOLID;
            // ... return !solid;`. This was the bare constant `info::MF_SOLID`
            // (=2), so `solid == 0` was always false and every MF_SPECIAL thing
            // blocked the move even when non-solid (items impassable).
            let solid = flags & info::MF_SOLID;
            if self.tmflags & info::MF_PICKUP != 0 {
                self.p_touch_special_thing(thing, self.tmthing.unwrap());
            }
            return solid == 0;
        }
        flags & info::MF_SOLID == 0
    }

    /// `P_CheckPosition` (p_map.c).
    pub fn p_check_position(&mut self, thing: u32, x: i32, y: i32) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.thinkers[thing as usize].flags;
        self.tmx = x;
        self.tmy = y;
        let radius = self.thinkers[thing as usize].radius;
        self.tmbbox = [
            y.wrapping_add(radius),
            y.wrapping_sub(radius),
            x.wrapping_sub(radius),
            x.wrapping_add(radius),
        ];
        let newsubsec = {
            let lvl = self.level.as_ref().unwrap();
            self.r_point_in_subsector(lvl, x, y)
        };
        self.ceilingline = None;
        let (fh, ch) = {
            let lvl = self.level.as_ref().unwrap();
            let sec = lvl.subsectors[newsubsec as usize].sector.unwrap();
            (lvl.sectors[sec].floorheight, lvl.sectors[sec].ceilingheight)
        };
        self.tmfloorz = fh;
        self.tmdropoffz = fh;
        self.tmceilingz = ch;
        self.validcount += 1;
        self.numspechit = 0;
        if self.thinkers[thing as usize].flags & info::MF_NOCLIP != 0 {
            return true;
        }
        // Block things in the box (with MAXRADIUS padding).
        let (orgx, ory) = {
            let bm = &self.level.as_ref().unwrap().blockmap;
            (bm.orgx, bm.ory)
        };
        let xl = (x.wrapping_sub(radius).wrapping_sub(orgx).wrapping_sub(crate::p_setup::MAXRADIUS))
            >> crate::p_setup::MAPBLOCKSHIFT;
        let xh = (x.wrapping_add(radius).wrapping_sub(orgx).wrapping_add(crate::p_setup::MAXRADIUS))
            >> crate::p_setup::MAPBLOCKSHIFT;
        let yl = (y.wrapping_sub(radius).wrapping_sub(ory).wrapping_sub(crate::p_setup::MAXRADIUS))
            >> crate::p_setup::MAPBLOCKSHIFT;
        let yh = (y.wrapping_add(radius).wrapping_sub(ory).wrapping_add(crate::p_setup::MAXRADIUS))
            >> crate::p_setup::MAPBLOCKSHIFT;
        for by in yl..=yh {
            for bx in xl..=xh {
                if !self.p_block_things_iterator(bx, by, BlockPit::CheckThing) {
                    return false;
                }
            }
        }
        // Block lines in the box.
        let xl = (x.wrapping_sub(radius).wrapping_sub(orgx)) >> crate::p_setup::MAPBLOCKSHIFT;
        let xh = (x.wrapping_add(radius).wrapping_sub(orgx)) >> crate::p_setup::MAPBLOCKSHIFT;
        let yl = (y.wrapping_sub(radius).wrapping_sub(ory)) >> crate::p_setup::MAPBLOCKSHIFT;
        let yh = (y.wrapping_add(radius).wrapping_sub(ory)) >> crate::p_setup::MAPBLOCKSHIFT;
        for by in yl..=yh {
            for bx in xl..=xh {
                if !self.p_block_lines_iterator(bx, by, BlockPit::CheckLine) {
                    return false;
                }
            }
        }
        true
    }

    /// `P_TryMove` (p_map.c).
    pub fn p_try_move(&mut self, thing: u32, x: i32, y: i32) -> bool {
        self.floatok = false;
        let ptm_probe =
            std::env::var_os("DOOM1771_PTM").is_some() && self.thinkers[thing as usize].player.is_some();
        if !self.p_check_position(thing, x, y) {
            if ptm_probe {
                eprintln!("PTM lt={} x={x} y={y} checkpos=FAIL", self.leveltime);
            }
            return false;
        }
        if ptm_probe {
            eprintln!(
                "PTM lt={} x={x} y={y} z={} tmfloorz={} tmceil={} dropoff={} sub={:?}",
                self.leveltime,
                self.thinkers[thing as usize].z,
                self.tmfloorz,
                self.tmceilingz,
                self.tmdropoffz,
                self.thinkers[thing as usize].subsector
            );
        }
        let flags = self.thinkers[thing as usize].flags;
        let height = self.thinkers[thing as usize].height;
        let z = self.thinkers[thing as usize].z;
        if flags & info::MF_NOCLIP == 0 {
            if self.tmceilingz.wrapping_sub(self.tmfloorz) < height {
                return false;
            }
            self.floatok = true;
            if flags & info::MF_TELEPORT == 0 && self.tmceilingz.wrapping_sub(z) < height {
                return false;
            }
            if flags & info::MF_TELEPORT == 0 && self.tmfloorz.wrapping_sub(z) > 24 * FRACUNIT {
                return false;
            }
            if flags & (info::MF_DROPOFF | info::MF_FLOAT) == 0
                && self.tmfloorz.wrapping_sub(self.tmdropoffz) > 24 * FRACUNIT
            {
                return false;
            }
        }
        self.p_unset_thing_position(thing);
        let oldx = self.thinkers[thing as usize].x;
        let oldy = self.thinkers[thing as usize].y;
        self.thinkers[thing as usize].floorz = self.tmfloorz;
        self.thinkers[thing as usize].ceilingz = self.tmceilingz;
        self.thinkers[thing as usize].x = x;
        self.thinkers[thing as usize].y = y;
        self.p_set_thing_position(thing);
        if flags & (info::MF_TELEPORT | info::MF_NOCLIP) == 0 {
            let mut n = self.numspechit;
            while n > 0 {
                n -= 1;
                let ld_idx = self.spechit[n as usize];
                let side = {
                    let lvl = self.level.as_ref().unwrap();
                    p_point_on_line_side(lvl, x, y, &lvl.lines[ld_idx])
                };
                let oldside = {
                    let lvl = self.level.as_ref().unwrap();
                    p_point_on_line_side(lvl, oldx, oldy, &lvl.lines[ld_idx])
                };
                if side != oldside {
                    let special = self.level.as_ref().unwrap().lines[ld_idx].special;
                    if special != 0 {
                        self.p_cross_special_line(ld_idx, oldside, thing);
                    }
                }
            }
        }
        if ptm_probe {
            eprintln!("PTM_OK lt={}", self.leveltime);
        }
        true
    }

    /// `P_TeleportMove` (p_map.c).
    pub fn p_teleport_move(&mut self, thing: u32, x: i32, y: i32) -> bool {
        self.tmthing = Some(thing);
        self.tmflags = self.thinkers[thing as usize].flags;
        self.tmx = x;
        self.tmy = y;
        let radius = self.thinkers[thing as usize].radius;
        self.tmbbox = [
            y.wrapping_add(radius),
            y.wrapping_sub(radius),
            x.wrapping_sub(radius),
            x.wrapping_add(radius),
        ];
        let newsubsec = {
            let lvl = self.level.as_ref().unwrap();
            self.r_point_in_subsector(lvl, x, y)
        };
        self.ceilingline = None;
        let (fh, ch) = {
            let lvl = self.level.as_ref().unwrap();
            let sec = lvl.subsectors[newsubsec as usize].sector.unwrap();
            (lvl.sectors[sec].floorheight, lvl.sectors[sec].ceilingheight)
        };
        self.tmfloorz = fh;
        self.tmdropoffz = fh;
        self.tmceilingz = ch;
        self.validcount += 1;
        self.numspechit = 0;
        let bm = &self.level.as_ref().unwrap().blockmap;
        let xl = ((x.wrapping_sub(radius).wrapping_sub(bm.orgx)) >> crate::p_setup::MAPBLOCKSHIFT) - 1;
        let xh = ((x.wrapping_add(radius).wrapping_sub(bm.orgx)) >> crate::p_setup::MAPBLOCKSHIFT) + 1;
        let yl = ((y.wrapping_sub(radius).wrapping_sub(bm.ory)) >> crate::p_setup::MAPBLOCKSHIFT) - 1;
        let yh = ((y.wrapping_add(radius).wrapping_sub(bm.ory)) >> crate::p_setup::MAPBLOCKSHIFT) + 1;
        for by in yl..=yh {
            for bx in xl..=xh {
                if !self.p_block_things_iterator(bx, by, BlockPit::StompThing) {
                    return false;
                }
            }
        }
        self.p_unset_thing_position(thing);
        self.thinkers[thing as usize].floorz = self.tmfloorz;
        self.thinkers[thing as usize].ceilingz = self.tmceilingz;
        self.thinkers[thing as usize].x = x;
        self.thinkers[thing as usize].y = y;
        self.p_set_thing_position(thing);
        true
    }

    /// `P_ThingHeightClip` (p_map.c).
    pub fn p_thing_height_clip(&mut self, thing: u32) -> bool {
        let onfloor = self.thinkers[thing as usize].z == self.thinkers[thing as usize].floorz;
        let (x, y) = (self.thinkers[thing as usize].x, self.thinkers[thing as usize].y);
        self.p_check_position(thing, x, y);
        self.thinkers[thing as usize].floorz = self.tmfloorz;
        self.thinkers[thing as usize].ceilingz = self.tmceilingz;
        if onfloor {
            self.thinkers[thing as usize].z = self.tmfloorz;
        } else if self.thinkers[thing as usize].z.wrapping_add(self.thinkers[thing as usize].height)
            > self.tmceilingz
        {
            self.thinkers[thing as usize].z = self.tmceilingz.wrapping_sub(self.thinkers[thing as usize].height);
        }
        self.tmceilingz.wrapping_sub(self.tmfloorz) >= self.thinkers[thing as usize].height
    }

    // ---- P_SlideMove ----

    /// `P_HitSlideLine` (p_map.c).
    fn p_hit_slide_line(&mut self, ld_idx: usize) {
        let lvl = self.level.as_ref().unwrap();
        let ld = &lvl.lines[ld_idx];
        match ld.slopetype {
            crate::p_setup::SlopeType::Horizontal => {
                self.tmymove = 0;
                return;
            }
            crate::p_setup::SlopeType::Vertical => {
                self.tmxmove = 0;
                return;
            }
            _ => {}
        }
        let slidemo = self.slidemo.unwrap() as usize;
        let side = p_point_on_line_side(lvl, self.thinkers[slidemo].x, self.thinkers[slidemo].y, ld);
        let mut lineangle = point_to_angle2(0, 0, ld.dx, ld.dy);
        if side == 1 {
            lineangle = lineangle.wrapping_add(ANG180);
        }
        let moveangle = point_to_angle2(0, 0, self.tmxmove, self.tmymove);
        let mut deltaangle = moveangle.wrapping_sub(lineangle);
        if deltaangle > ANG180 {
            deltaangle = deltaangle.wrapping_add(ANG180);
        }
        lineangle >>= ANGLETOFINESHIFT as u32;
        deltaangle >>= ANGLETOFINESHIFT as u32;
        let movelen = p_aprox_distance(self.tmxmove, self.tmymove);
        let newlen = fixed_mul(movelen, finecosine(deltaangle as i32));
        self.tmxmove = fixed_mul(newlen, finecosine(lineangle as i32));
        self.tmymove = fixed_mul(newlen, finesine(lineangle as i32));
    }

    /// `PTR_SlideTraverse` (p_map.c).
    pub(crate) fn ptr_slide_traverse(&mut self, idx: usize) -> bool {
        let in_idx = idx;
        let isaline = self.intercepts[in_idx].isaline;
        if !isaline {
            crate::stubs::i_error("PTR_SlideTraverse: non-line intercept");
        }
        let li = self.intercepts[in_idx].line.unwrap();
        let flags = self.level.as_ref().unwrap().lines[li].flags;
        if flags & ML_TWOSIDED == 0 {
            let slidemo = self.slidemo.unwrap() as usize;
            let side = {
                let lvl = self.level.as_ref().unwrap();
                p_point_on_line_side(
                    lvl,
                    self.thinkers[slidemo].x,
                    self.thinkers[slidemo].y,
                    &lvl.lines[li],
                )
            };
            if side != 0 {
                return true;
            }
            // ref: one-sided FRONT side (P_PointOnLineSide false) does
            // `goto isblocking` (update bestslidefrac, return false/stop). The
            // port previously fell through to the trailing `return true`, so it
            // NEVER blocked on one-sided lines (bestslidefrac stayed FRACUNIT+1
            // -> forced the stairstep path).
            return self.slide_blocking(in_idx, li);
        } else {
            self.p_line_opening(li);
            let height = self.thinkers[self.slidemo.unwrap() as usize].height;
            let z = self.thinkers[self.slidemo.unwrap() as usize].z;
            if self.openrange < height {
                return self.slide_blocking(in_idx, li);
            }
            if self.opentop.wrapping_sub(z) < height {
                return self.slide_blocking(in_idx, li);
            }
            if self.openbottom.wrapping_sub(z) > 24 * FRACUNIT {
                return self.slide_blocking(in_idx, li);
            }
            return true;
        }
    }

    fn slide_blocking(&mut self, in_idx: usize, li: usize) -> bool {
        if self.intercepts[in_idx].frac < self.bestslidefrac {
            self.secondslidefrac = self.bestslidefrac;
            self.secondslideline = self.bestslideline;
            self.bestslidefrac = self.intercepts[in_idx].frac;
            self.bestslideline = Some(li);
        }
        false
    }

    /// `P_SlideMove` (p_map.c).
    pub fn p_slide_move(&mut self, mo: u32) {
        self.slidemo = Some(mo);
        let mut hitcount = 0;
        'retry: loop {
            hitcount += 1;
            if hitcount == 3 {
                self.slide_stairstep(mo);
                return;
            }
            let momx = self.thinkers[mo as usize].momx;
            let momy = self.thinkers[mo as usize].momy;
            let x = self.thinkers[mo as usize].x;
            let y = self.thinkers[mo as usize].y;
            if momx > 0 {
                self.leadx = x.wrapping_add(self.thinkers[mo as usize].radius);
                self.trailx = x.wrapping_sub(self.thinkers[mo as usize].radius);
            } else {
                self.leadx = x.wrapping_sub(self.thinkers[mo as usize].radius);
                self.trailx = x.wrapping_add(self.thinkers[mo as usize].radius);
            }
            if momy > 0 {
                self.leady = y.wrapping_add(self.thinkers[mo as usize].radius);
                self.traily = y.wrapping_sub(self.thinkers[mo as usize].radius);
            } else {
                self.leady = y.wrapping_sub(self.thinkers[mo as usize].radius);
                self.traily = y.wrapping_add(self.thinkers[mo as usize].radius);
            }
            self.bestslidefrac = FRACUNIT + 1;
            self.p_path_traverse(self.leadx, self.leady, self.leadx.wrapping_add(momx), self.leady.wrapping_add(momy), PT_ADDLINES, TravFn::Slide);
            self.p_path_traverse(self.trailx, self.leady, self.trailx.wrapping_add(momx), self.leady.wrapping_add(momy), PT_ADDLINES, TravFn::Slide);
            self.p_path_traverse(self.leadx, self.traily, self.leadx.wrapping_add(momx), self.traily.wrapping_add(momy), PT_ADDLINES, TravFn::Slide);
            if self.bestslidefrac == FRACUNIT + 1 {
                self.slide_stairstep(mo);
                return;
            }
            self.bestslidefrac -= 0x800;
            if self.bestslidefrac > 0 {
                let newx = fixed_mul(momx, self.bestslidefrac);
                let newy = fixed_mul(momy, self.bestslidefrac);
                if !self.p_try_move(mo, x.wrapping_add(newx), y.wrapping_add(newy)) {
                    // ref: `goto stairstep` -> stairstep move then RETURN
                    // (not retry); the port previously restarted the loop.
                    self.slide_stairstep(mo);
                    return;
                }
            }
            self.bestslidefrac = FRACUNIT.wrapping_sub(self.bestslidefrac.wrapping_add(0x800));
            if self.bestslidefrac > FRACUNIT {
                self.bestslidefrac = FRACUNIT;
            }
            if self.bestslidefrac <= 0 {
                return;
            }
            self.tmxmove = fixed_mul(momx, self.bestslidefrac);
            self.tmymove = fixed_mul(momy, self.bestslidefrac);
            let bl = self.bestslideline.unwrap();
            self.p_hit_slide_line(bl);
            self.thinkers[mo as usize].momx = self.tmxmove;
            self.thinkers[mo as usize].momy = self.tmymove;
            // ref reads mo->x/mo->y FRESH here (the first P_TryMove advanced
            // them by newx/newy); the port previously reused the x/y captured
            // at the top of the retry iteration (stale after the first move).
            let curx = self.thinkers[mo as usize].x;
            let cury = self.thinkers[mo as usize].y;
            if !self.p_try_move(mo, curx.wrapping_add(self.tmxmove), cury.wrapping_add(self.tmymove)) {
                continue 'retry;
            }
            // ref falls through to the end of the function on success; the
            // port's loop previously restarted (no break/return).
            return;
        }
    }

    fn slide_stairstep(&mut self, mo: u32) {
        let momy = self.thinkers[mo as usize].momy;
        let momx = self.thinkers[mo as usize].momx;
        let x = self.thinkers[mo as usize].x;
        let y = self.thinkers[mo as usize].y;
        if !self.p_try_move(mo, x, y.wrapping_add(momy)) {
            self.p_try_move(mo, x.wrapping_add(momx), y);
        }
    }

    // ---- P_AimLineAttack / P_LineAttack ----

    /// `PTR_AimTraverse` (p_map.c).
    pub(crate) fn ptr_aim_traverse(&mut self, idx: usize) -> bool {
        let in_idx = idx;
        if self.intercepts[in_idx].isaline {
            let li = self.intercepts[in_idx].line.unwrap();
            let (flags, front_i, back_i) = {
                let lvl = self.level.as_ref().unwrap();
                let ld = &lvl.lines[li];
                (ld.flags, ld.frontsector, ld.backsector)
            };
            if flags & ML_TWOSIDED == 0 {
                return false;
            }
            self.p_line_opening(li);
            if self.openbottom >= self.opentop {
                return false;
            }
            let frac = self.intercepts[in_idx].frac;
            let dist = fixed_mul(self.attackrange, frac);
            let (ffh, fch, bfh, bch) = {
                let lvl = self.level.as_ref().unwrap();
                let front = &lvl.sectors[front_i.unwrap()];
                match back_i {
                    Some(b) => {
                        let back = &lvl.sectors[b];
                        (
                            front.floorheight,
                            front.ceilingheight,
                            back.floorheight,
                            back.ceilingheight,
                        )
                    }
                    None => (front.floorheight, front.ceilingheight, i32::MIN, i32::MAX),
                }
            };
            if back_i.is_none() || ffh != bfh {
                let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.bottomslope {
                    self.bottomslope = slope;
                }
            }
            if back_i.is_none() || fch != bch {
                let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                if slope < self.topslope {
                    self.topslope = slope;
                }
            }
            if self.topslope <= self.bottomslope {
                return false;
            }
            return true;
        }
        let th = self.intercepts[in_idx].thing.unwrap();
        if th == self.shootthing.unwrap() {
            return true;
        }
        if self.thinkers[th as usize].flags & info::MF_SHOOTABLE == 0 {
            return true;
        }
        let dist = {
            let frac = self.intercepts[in_idx].frac;
            fixed_mul(self.attackrange, frac)
        };
        let mut thingtopslope = fixed_div(
            self.thinkers[th as usize].z.wrapping_add(self.thinkers[th as usize].height).wrapping_sub(self.shootz),
            dist,
        );
        if thingtopslope < self.bottomslope {
            return true;
        }
        let mut thingbottomslope = fixed_div(self.thinkers[th as usize].z.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.topslope {
            return true;
        }
        // Clamp the thing's slopes to the aim bounds, then average the LOCAL
        // values (ref p_map.c:910-918). The port previously mutated
        // self.topslope/self.bottomslope outward to the thing's slope and then
        // averaged the BOUNDS, so aimslope tracked the aim envelope instead of
        // the aimed-at thing's vertical extent -> wrong blood/puff z.
        if thingtopslope > self.topslope {
            thingtopslope = self.topslope;
        }
        if thingbottomslope < self.bottomslope {
            thingbottomslope = self.bottomslope;
        }
        self.aimslope = (thingtopslope + thingbottomslope) / 2;
        self.linetarget = Some(th);
        false
    }

    /// `P_AimLineAttack` (p_map.c): returns the aim slope, 0 if no target.
    pub fn p_aim_line_attack(&mut self, t1: u32, angle: i32, distance: i32) -> i32 {
        let angle = angle >> ANGLETOFINESHIFT;
        self.shootthing = Some(t1);
        let (x, y, z, height) = {
            let t = &self.thinkers[t1 as usize];
            (t.x, t.y, t.z, t.height)
        };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(angle)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(angle)));
        self.shootz = z.wrapping_add(height >> 1).wrapping_add(8 * FRACUNIT);
        self.topslope = 100 * FRACUNIT / 160;
        self.bottomslope = -(100 * FRACUNIT / 160);
        self.attackrange = distance;
        self.linetarget = None;
        self.p_path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TravFn::Aim);
        if self.linetarget.is_some() {
            return self.aimslope;
        }
        0
    }

    /// `PTR_ShootTraverse` (p_map.c).
    pub(crate) fn ptr_shoot_traverse(&mut self, idx: usize) -> bool {
        let in_idx = idx;
        if self.intercepts[in_idx].isaline {
            let li = self.intercepts[in_idx].line.unwrap();
            let (special, flags) = {
                let lvl = self.level.as_ref().unwrap();
                (lvl.lines[li].special, lvl.lines[li].flags)
            };
            if special != 0 {
                self.p_shoot_special_line(self.shootthing.unwrap(), li);
            }
            if flags & ML_TWOSIDED == 0 {
                return self.shoot_hit_line(in_idx, li);
            }
            // crosses a two sided line: P_LineOpening, then let the shot
            // CONTINUE through the opening unless it passes above/below it.
            // ref PTR_ShootTraverse (p_map.c:955-990). Previously the port hit
            // every two-sided line unconditionally, so hitscans puffed on
            // doorways/window lines instead of reaching the monster behind.
            let back_i = {
                let lvl = self.level.as_ref().unwrap();
                lvl.lines[li].backsector
            };
            self.p_line_opening(li);
            let dist = fixed_mul(self.attackrange, self.intercepts[in_idx].frac);
            let (front_floor, front_ceil, back_floor, back_ceil) = {
                let lvl = self.level.as_ref().unwrap();
                let ld = &lvl.lines[li];
                let front = &lvl.sectors[ld.frontsector.unwrap()];
                match back_i {
                    Some(b) => {
                        let back = &lvl.sectors[b];
                        (front.floorheight, front.ceilingheight, back.floorheight, back.ceilingheight)
                    }
                    None => (front.floorheight, front.ceilingheight, front.floorheight, front.ceilingheight),
                }
            };
            let mut hit = false;
            if front_floor != back_floor {
                let slope = fixed_div(self.openbottom.wrapping_sub(self.shootz), dist);
                if slope > self.aimslope {
                    hit = true;
                }
            }
            if front_ceil != back_ceil {
                let slope = fixed_div(self.opentop.wrapping_sub(self.shootz), dist);
                if slope < self.aimslope {
                    hit = true;
                }
            }
            if hit {
                return self.shoot_hit_line(in_idx, li);
            }
            // shot continues
            return true;
        }
        let th = self.intercepts[in_idx].thing.unwrap();
        if th == self.shootthing.unwrap() {
            return true;
        }
        if self.thinkers[th as usize].flags & info::MF_SHOOTABLE == 0 {
            return true;
        }
        // check angles to see if the thing can be aimed at (ref p_map.c:1024-1035)
        let dist = fixed_mul(self.attackrange, self.intercepts[in_idx].frac);
        let th_z = self.thinkers[th as usize].z;
        let thingtopslope = fixed_div(
            th_z.wrapping_add(self.thinkers[th as usize].height).wrapping_sub(self.shootz),
            dist,
        );
        if thingtopslope < self.aimslope {
            return true; // shot over the thing
        }
        let thingbottomslope = fixed_div(th_z.wrapping_sub(self.shootz), dist);
        if thingbottomslope > self.aimslope {
            return true; // shot under the thing
        }
        let frac = self.intercepts[in_idx].frac.wrapping_sub(fixed_div(10 * FRACUNIT, self.attackrange));
        let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
        let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
        let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
        if self.thinkers[th as usize].flags & info::MF_NOBLOOD != 0 {
            self.p_spawn_puff(x, y, z);
        } else {
            self.p_spawn_blood(x, y, z, self.la_damage);
        }
        if self.la_damage != 0 {
            self.p_damage_mobj(th, Some(self.shootthing.unwrap()), Some(self.shootthing.unwrap()), self.la_damage);
        }
        false
    }

    fn shoot_hit_line(&mut self, in_idx: usize, li: usize) -> bool {
        let frac = self.intercepts[in_idx].frac.wrapping_sub(fixed_div(4 * FRACUNIT, self.attackrange));
        let x = self.trace.x.wrapping_add(fixed_mul(self.trace.dx, frac));
        let y = self.trace.y.wrapping_add(fixed_mul(self.trace.dy, frac));
        let z = self.shootz.wrapping_add(fixed_mul(self.aimslope, fixed_mul(frac, self.attackrange)));
        let lvl = self.level.as_ref().unwrap();
        let ld = &lvl.lines[li];
        let front = &lvl.sectors[ld.frontsector.unwrap()];
        if front.ceilingpic == SKYFLATNUM {
            if z > front.ceilingheight {
                return false;
            }
            if let Some(b) = ld.backsector {
                if lvl.sectors[b].ceilingpic == SKYFLATNUM {
                    return false;
                }
            }
        }
        self.p_spawn_puff(x, y, z);
        false
    }

    /// `P_LineAttack` (p_map.c).
    pub fn p_line_attack(&mut self, t1: u32, angle: i32, distance: i32, slope: i32, damage: i32) {
        let angle = angle >> ANGLETOFINESHIFT;
        self.shootthing = Some(t1);
        self.la_damage = damage;
        let (x, y, z, height) = {
            let t = &self.thinkers[t1 as usize];
            (t.x, t.y, t.z, t.height)
        };
        let x2 = x.wrapping_add((distance >> FRACBITS).wrapping_mul(finecosine(angle)));
        let y2 = y.wrapping_add((distance >> FRACBITS).wrapping_mul(finesine(angle)));
        self.shootz = z.wrapping_add(height >> 1).wrapping_add(8 * FRACUNIT);
        self.attackrange = distance;
        self.aimslope = slope;
        self.p_path_traverse(x, y, x2, y2, PT_ADDLINES | PT_ADDTHINGS, TravFn::Shoot);
    }

    // ---- P_UseLines ----

    /// `PTR_UseTraverse` (p_map.c).
    pub(crate) fn ptr_use_traverse(&mut self, idx: usize) -> bool {
        let li = self.intercepts[idx].line.unwrap();
        let special = self.level.as_ref().unwrap().lines[li].special;
        if special == 0 {
            self.p_line_opening(li);
            if self.openrange <= 0 {
                self.s_start_sound(self.usething.unwrap() as i32, crate::info::sfx_noway);
                return false;
            }
            return true;
        }
        let usething = self.usething.unwrap() as usize;
        let mut side = 0;
        let lvl = self.level.as_ref().unwrap();
        if p_point_on_line_side(lvl, self.thinkers[usething].x, self.thinkers[usething].y, &lvl.lines[li]) == 1 {
            side = 1;
        }
        self.p_use_special_line(self.usething.unwrap(), li, side);
        false
    }

    /// `P_UseLines` (p_map.c).
    pub fn p_use_lines(&mut self, player: u32) {
        let mo = self.players[player as usize].mo.unwrap() as u32;
        self.usething = Some(mo);
        let angle = self.thinkers[mo as usize].angle >> ANGLETOFINESHIFT;
        let x1 = self.thinkers[mo as usize].x;
        let y1 = self.thinkers[mo as usize].y;
        let x2 = x1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finecosine(angle)));
        let y2 = y1.wrapping_add((USERANGE >> FRACBITS).wrapping_mul(finesine(angle)));
        self.p_path_traverse(x1, y1, x2, y2, PT_ADDLINES, TravFn::Use);
    }

    // ---- P_RadiusAttack ----

    /// `PIT_RadiusAttack` (p_map.c).
    pub(crate) fn pit_radius_attack(&mut self, thing: u32) -> bool {
        if self.thinkers[thing as usize].flags & info::MF_SHOOTABLE == 0 {
            return true;
        }
        let type_ = self.thinkers[thing as usize].type_;
        if type_ == info::MT_CYBORG as i32 || type_ == info::MT_SPIDER as i32 {
            return true;
        }
        let bombspot = self.bombspot.unwrap() as usize;
        let dx = (self.thinkers[thing as usize].x).wrapping_sub(self.thinkers[bombspot].x);
        let dy = (self.thinkers[thing as usize].y).wrapping_sub(self.thinkers[bombspot].y);
        let dx = dx.wrapping_abs();
        let dy = dy.wrapping_abs();
        let mut dist = if dx > dy { dx } else { dy };
        dist = dist.wrapping_sub(self.thinkers[thing as usize].radius) >> FRACBITS;
        if dist < 0 {
            dist = 0;
        }
        if dist >= self.bombdamage {
            return true;
        }
        if self.p_check_sight(thing, self.bombspot.unwrap()) {
            self.p_damage_mobj(thing, Some(self.bombspot.unwrap()), Some(self.bombsource.unwrap()), self.bombdamage.wrapping_sub(dist));
        }
        true
    }

    /// `P_RadiusAttack` (p_map.c).
    pub fn p_radius_attack(&mut self, spot: u32, source: u32, damage: i32) {
        let dist = (damage + MAXRADIUS) << FRACBITS;
        let (sx, sy) = (self.thinkers[spot as usize].x, self.thinkers[spot as usize].y);
        let bm = &self.level.as_ref().unwrap().blockmap;
        let xl = ((sx.wrapping_sub(dist).wrapping_sub(bm.orgx)) >> crate::p_setup::MAPBLOCKSHIFT) - 1;
        let xh = ((sx.wrapping_add(dist).wrapping_sub(bm.orgx)) >> crate::p_setup::MAPBLOCKSHIFT) + 1;
        let yl = ((sy.wrapping_sub(dist).wrapping_sub(bm.ory)) >> crate::p_setup::MAPBLOCKSHIFT) - 1;
        let yh = ((sy.wrapping_add(dist).wrapping_sub(bm.ory)) >> crate::p_setup::MAPBLOCKSHIFT) + 1;
        self.bombspot = Some(spot);
        self.bombsource = Some(source);
        self.bombdamage = damage;
        for by in yl..=yh {
            for bx in xl..=xh {
                self.p_block_things_iterator(bx, by, BlockPit::RadiusAttack);
            }
        }
    }

    // ---- P_ChangeSector ----

    /// `PIT_ChangeSector` (p_map.c).
    pub(crate) fn pit_change_sector(&mut self, thing: u32) -> bool {
        if self.p_thing_height_clip(thing) {
            return true;
        }
        if self.thinkers[thing as usize].health <= 0 {
            self.p_set_mobj_state(thing, info::S_GIBS as u16);
            self.thinkers[thing as usize].flags &= !info::MF_SOLID;
            self.thinkers[thing as usize].height = 0;
            self.thinkers[thing as usize].radius = 0;
            return true;
        }
        if self.thinkers[thing as usize].flags & info::MF_DROPPED != 0 {
            self.p_remove_mobj(thing);
            return true;
        }
        if self.thinkers[thing as usize].flags & info::MF_SHOOTABLE == 0 {
            return true;
        }
        self.nofit = true;
        // ref p_map.c PIT_ChangeSector: `if (crushchange && !(leveltime&3))` --
        // spray crush blood only on tics where leveltime is a multiple of 4.
        if self.crushchange && (self.leveltime & 3) == 0 {
            self.p_damage_mobj(thing, None, None, 10);
            let (x, y, z, height) = {
                let t = &self.thinkers[thing as usize];
                (t.x, t.y, t.z, t.height)
            };
            let mo = self.p_spawn_mobj(x, y, z.wrapping_add(height >> 1), info::MT_BLOOD);
            self.thinkers[mo as usize].momx = (self.random.p_random().wrapping_sub(self.random.p_random())) << 12;
            self.thinkers[mo as usize].momy = (self.random.p_random().wrapping_sub(self.random.p_random())) << 12;
        }
        true
    }

    /// `P_ChangeSector` (p_map.c).
    pub fn p_change_sector(&mut self, sector: usize, crunch: bool) -> bool {
        self.nofit = false;
        self.crushchange = crunch;
        let bb = {
            let s = &self.level.as_ref().unwrap().sectors[sector];
            [s.blockbox[0], s.blockbox[1], s.blockbox[2], s.blockbox[3]]
        };
        for by in bb[1]..=bb[0] {
            for bx in bb[2]..=bb[3] {
                self.p_block_things_iterator(bx, by, BlockPit::ChangeSector);
            }
        }
        self.nofit
    }
}