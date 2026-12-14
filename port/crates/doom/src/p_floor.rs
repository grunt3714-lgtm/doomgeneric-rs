//! Floors — port of `ref/doomgeneric/doomgeneric/p_floor.c`, task 1771.
//!
//! Why this file exists: demo-002/003/004 diverged at frame 2011
//! (leveltime 840) with `SPEC_UNIMPL cross special=38 line=106 lt=839`
//! on the port side — cross 38 is `EV_DoFloor(line, lowerFloorToLowest)`,
//! and the port had no floor system at all (only plats). C's floor is a
//! `floormove_t` specials thinker (`T_MoveFloor`) spawned by `EV_DoFloor`;
//! the floor moves through the port's existing `T_MovePlane`
//! (`p_plats.rs`).
//!
//! The port's `Thinker` carries the floor fields inline
//! (`spec = Some(SPEC_FLOOR)`); removal follows the plat/door convention
//! (clear `spec` + clear the sector's `specialdata`). C's world SFX
//! (`sfx_stnmov` every 8 tics, `sfx_pstop` at the destination) have no
//! port counterpart and are not part of the state hash, so those calls
//! are elided with comments.
//!
//! Not ported (the specials that need them stay `SPEC_UNIMPL`, so nothing
//! diverges silently):
//! - `raiseToTexture` (floor_e 5) needs the `textureheight[]` table, which
//!   the port does not carry (the port's `Side.bottomtexture` is the name,
//!   not the lump index). Cross 30/34/96 stay unimplemented.
//! - `donutRaise` (floor_e 11) needs `EV_DoDonut` (p_floor.c:479+); cross
//!   124-ish donut cases stay unimplemented. `T_MoveFloor`'s donutRaise
//!   destination arm IS ported so the state machine is complete.
//! - `EV_BuildStairs` (cross 5/8) lives in `p_ceilng.c`-adjacent later
//!   p_floor work; the ceiling subsystem itself landed in `p_ceil.rs`
//!   (cross 40/44/141's ceiling halves are now ported there).

use crate::engine::Engine;
use crate::game::Thinker;
use crate::info::{sfx_pstop, sfx_stnmov};
use crate::p_map::ML_TWOSIDED;
use crate::p_plats::RES_PASTDEST;
use crate::p_setup::FRACUNIT;
use crate::p_spec::{
    DONUT_RAISE, LOWER_AND_CHANGE, LOWER_FLOOR, LOWER_FLOOR_TO_LOWEST, RAISE_FLOOR,
    RAISE_FLOOR_24, RAISE_FLOOR_24_AND_CHANGE, RAISE_FLOOR_512, RAISE_FLOOR_CRUSH,
    RAISE_FLOOR_TO_NEAREST, RAISE_FLOOR_TURBO, RAISE_TO_TEXTURE, SPEC_FLOOR, TURBO_LOWER,
};

/// `FLOORSPEED` (p_spec.h:597): 1 unit per tic.
pub const FLOORSPEED: i32 = FRACUNIT;

impl Engine {
    /// `T_MoveFloor` (p_floor.c:202) — the floor state machine. Note C
    /// only handles `pastdest` here: a crushing floor ignores `crushed`
    /// and keeps moving toward its destination.
    pub fn t_move_floor(&mut self, i: u32) {
        let ti = i as usize;
        let (sector, speed, dest, crush, direction, floor_type) = {
            let t = &self.thinkers[ti];
            (
                t.floor_sector.unwrap(),
                t.floor_speed,
                t.floor_destheight,
                t.floor_crush,
                t.floor_direction,
                t.floor_type,
            )
        };
        let res = self.t_move_plane(sector, speed, dest, crush, 0, direction);
        // C: if (!(leveltime&7)) S_StartSound(&floor->sector->soundorg, sfx_stnmov);
        if self.leveltime & 7 == 0 {
            self.s_start_sound(Self::sector_origin(sector), sfx_stnmov);
        }
        if res == RES_PASTDEST {
            self.level.as_mut().unwrap().sectors[sector].specialdata = None;
            // C's switches have no `break` between the case body and
            // `default:` — the fallthrough is a no-op, so only the named
            // type changes the sector.
            if direction == 1 {
                if floor_type == DONUT_RAISE {
                    let ns = self.thinkers[ti].floor_newspecial as i16;
                    let tx = self.thinkers[ti].floor_texture as i16;
                    let sec = &mut self.level.as_mut().unwrap().sectors[sector];
                    sec.special = ns;
                    sec.floorpic = tx;
                }
            } else if direction == -1 {
                if floor_type == LOWER_AND_CHANGE {
                    let ns = self.thinkers[ti].floor_newspecial as i16;
                    let tx = self.thinkers[ti].floor_texture as i16;
                    let sec = &mut self.level.as_mut().unwrap().sectors[sector];
                    sec.special = ns;
                    sec.floorpic = tx;
                }
            }
            self.thinkers[ti].spec = None;
            self.s_start_sound(Self::sector_origin(sector), sfx_pstop);
        }
    }

    /// `EV_DoFloor` (p_floor.c:251) — move a tagged floor. Returns C's
    /// `rtn`: whether any sector was triggered.
    pub fn ev_do_floor(&mut self, line: usize, floor_type: i32) -> bool {
        let mut secnum: i32 = -1;
        let mut rtn = false;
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
            t.spec = Some(SPEC_FLOOR);
            t.floor_type = floor_type;
            t.floor_crush = false;
            t.floor_sector = Some(secnum);
            self.level.as_mut().unwrap().sectors[secnum].specialdata = Some(idx);
            let cur_fh = self.level.as_ref().unwrap().sectors[secnum].floorheight;
            match floor_type {
                LOWER_FLOOR => {
                    t.floor_direction = -1;
                    t.floor_speed = FLOORSPEED;
                    t.floor_destheight = self.p_find_highest_floor_surrounding(secnum);
                }
                LOWER_FLOOR_TO_LOWEST => {
                    t.floor_direction = -1;
                    t.floor_speed = FLOORSPEED;
                    t.floor_destheight = self.p_find_lowest_floor_surrounding(secnum);
                }
                TURBO_LOWER => {
                    t.floor_direction = -1;
                    t.floor_speed = FLOORSPEED * 4;
                    let mut dest = self.p_find_highest_floor_surrounding(secnum);
                    if dest != cur_fh {
                        dest += 8 * FRACUNIT;
                    }
                    t.floor_destheight = dest;
                }
                // C falls through raiseFloorCrush into raiseFloor; the
                // only differences are crush=true and the extra 8u.
                RAISE_FLOOR_CRUSH | RAISE_FLOOR => {
                    t.floor_crush = floor_type == RAISE_FLOOR_CRUSH;
                    t.floor_direction = 1;
                    t.floor_speed = FLOORSPEED;
                    let mut dest = self.p_find_lowest_ceiling_surrounding(secnum);
                    let ch = self.level.as_ref().unwrap().sectors[secnum].ceilingheight;
                    if dest > ch {
                        dest = ch;
                    }
                    dest -= 8 * FRACUNIT * (floor_type == RAISE_FLOOR_CRUSH) as i32;
                    t.floor_destheight = dest;
                }
                RAISE_FLOOR_TURBO => {
                    t.floor_direction = 1;
                    t.floor_speed = FLOORSPEED * 4;
                    t.floor_destheight = self.p_find_next_highest_floor(secnum, cur_fh);
                }
                RAISE_FLOOR_TO_NEAREST => {
                    t.floor_direction = 1;
                    t.floor_speed = FLOORSPEED;
                    t.floor_destheight = self.p_find_next_highest_floor(secnum, cur_fh);
                }
                RAISE_FLOOR_24 => {
                    t.floor_direction = 1;
                    t.floor_speed = FLOORSPEED;
                    t.floor_destheight = cur_fh + 24 * FRACUNIT;
                }
                RAISE_FLOOR_512 => {
                    t.floor_direction = 1;
                    t.floor_speed = FLOORSPEED;
                    t.floor_destheight = cur_fh + 512 * FRACUNIT;
                }
                RAISE_FLOOR_24_AND_CHANGE => {
                    t.floor_direction = 1;
                    t.floor_speed = FLOORSPEED;
                    t.floor_destheight = cur_fh + 24 * FRACUNIT;
                    // sec->floorpic = line->frontsector->floorpic;
                    // sec->special = line->frontsector->special;
                    let fs = self.level.as_ref().unwrap().lines[line].frontsector;
                    if let Some(fs) = fs {
                        let (fp, sp) = {
                            let s = &self.level.as_ref().unwrap().sectors[fs];
                            (s.floorpic, s.special)
                        };
                        let sec = &mut self.level.as_mut().unwrap().sectors[secnum];
                        sec.floorpic = fp;
                        sec.special = sp;
                    }
                }
                LOWER_AND_CHANGE => {
                    t.floor_direction = -1;
                    t.floor_speed = FLOORSPEED;
                    let dest = self.p_find_lowest_floor_surrounding(secnum);
                    t.floor_destheight = dest;
                    t.floor_texture =
                        self.level.as_ref().unwrap().sectors[secnum].floorpic as i32;
                    // Scan the sector's lines for a two-sided neighbour
                    // whose floor is already at dest; its floorpic and
                    // special are restored at the destination.
                    let linecount =
                        self.level.as_ref().unwrap().sectors[secnum].linecount as usize;
                    for i in 0..linecount {
                        let li = self.level.as_ref().unwrap().sectors[secnum].lines[i];
                        // C: twoSided(secnum, i) = the line's ML_TWOSIDED flag.
                        if self.level.as_ref().unwrap().lines[li].flags & ML_TWOSIDED == 0 {
                            continue;
                        }
                        // C: getSide(secnum,i,0)->sector-sectors == secnum
                        // picks the OTHER side of the line.
                        let s0 = self.level.as_ref().unwrap().lines[li].sidenum[0];
                        let other = {
                            let o0 = self.level.as_ref().unwrap().sides[s0 as usize].sector;
                            if o0 == Some(secnum) {
                                1
                            } else {
                                0
                            }
                        };
                        let sn = self.level.as_ref().unwrap().lines[li].sidenum[other];
                        if let Some(os) = self.level.as_ref().unwrap().sides[sn as usize].sector {
                            if self.level.as_ref().unwrap().sectors[os].floorheight == dest {
                                t.floor_texture =
                                    self.level.as_ref().unwrap().sectors[os].floorpic as i32;
                                t.floor_newspecial =
                                    self.level.as_ref().unwrap().sectors[os].special as i32;
                                break;
                            }
                        }
                    }
                }
                RAISE_TO_TEXTURE | DONUT_RAISE => {
                    // raiseToTexture needs textureheight[] and donutRaise
                    // needs EV_DoDonut — neither is ported; the specials
                    // that use them stay SPEC_UNIMPL, so this arm is
                    // unreachable. C's default path leaves dest at 0.
                    eprintln!("FLOOR_UNIMPL type={}", floor_type);
                }
                // C's switch has no default (floor_e enum); out-of-range
                // values cannot occur.
                _ => {}
            }
            self.thinkers.push(t);
        }
        rtn
    }
}