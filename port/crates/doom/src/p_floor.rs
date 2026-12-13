//! Plane (floor/ceiling) movement — `T_MovePlane` from `p_floor.c`.
//!
//! This is the core mover shared by doors, ceilings, plats and floors: it
//! moves a sector's floor or ceiling toward `dest` by `speed`, calling
//! `P_ChangeSector` after each step to handle crushing. Mirrored
//! statement-for-statement from `ref/doomgeneric/doomgeneric/p_floor.c:42`.

use crate::engine::Engine;

/// The reference `result_e` (`p_spec.h:600`): `{ ok, crushed, pastdest }`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResultE {
    Ok,
    Crushed,
    PastDest,
}

impl Engine {
    /// `T_MovePlane` (`p_floor.c:42`).
    ///
    /// `floor_or_ceiling`: 0 = floor, 1 = ceiling.
    /// `direction`: -1 = down, 1 = up.
    ///
    /// Fixed-point arithmetic uses wrapping ops to match the C build's
    /// `-fwrapv` semantics (the reference relies on signed wrap-around).
    pub fn t_move_plane(
        &mut self,
        sector: usize,
        speed: i32,
        dest: i32,
        crush: bool,
        floor_or_ceiling: i32,
        direction: i32,
    ) -> ResultE {
        match floor_or_ceiling {
            // ---- FLOOR ----
            0 => match direction {
                -1 => {
                    // DOWN
                    let lastpos = self.level.as_ref().unwrap().sectors[sector].floorheight;
                    if lastpos.wrapping_sub(speed) < dest {
                        self.level.as_mut().unwrap().sectors[sector].floorheight = dest;
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].floorheight = lastpos;
                            self.p_change_sector(sector, crush);
                            // ref: `//return crushed;` (commented out)
                        }
                        return ResultE::PastDest;
                    } else {
                        self.level.as_mut().unwrap().sectors[sector].floorheight =
                            lastpos.wrapping_sub(speed);
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].floorheight = lastpos;
                            self.p_change_sector(sector, crush);
                            return ResultE::Crushed;
                        }
                    }
                }
                1 => {
                    // UP
                    let lastpos = self.level.as_ref().unwrap().sectors[sector].floorheight;
                    if lastpos.wrapping_add(speed) > dest {
                        self.level.as_mut().unwrap().sectors[sector].floorheight = dest;
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].floorheight = lastpos;
                            self.p_change_sector(sector, crush);
                            // ref: `//return crushed;` (commented out)
                        }
                        return ResultE::PastDest;
                    } else {
                        // COULD GET CRUSHED
                        self.level.as_mut().unwrap().sectors[sector].floorheight =
                            lastpos.wrapping_add(speed);
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            if crush {
                                return ResultE::Crushed;
                            }
                            self.level.as_mut().unwrap().sectors[sector].floorheight = lastpos;
                            self.p_change_sector(sector, crush);
                            return ResultE::Crushed;
                        }
                    }
                }
                _ => {}
            },
            // ---- CEILING ----
            1 => match direction {
                -1 => {
                    // DOWN
                    let lastpos = self.level.as_ref().unwrap().sectors[sector].ceilingheight;
                    if lastpos.wrapping_sub(speed) < dest {
                        self.level.as_mut().unwrap().sectors[sector].ceilingheight = dest;
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].ceilingheight = lastpos;
                            self.p_change_sector(sector, crush);
                            // ref: `//return crushed;` (commented out)
                        }
                        return ResultE::PastDest;
                    } else {
                        // COULD GET CRUSHED
                        self.level.as_mut().unwrap().sectors[sector].ceilingheight =
                            lastpos.wrapping_sub(speed);
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            if crush {
                                return ResultE::Crushed;
                            }
                            self.level.as_mut().unwrap().sectors[sector].ceilingheight = lastpos;
                            self.p_change_sector(sector, crush);
                            return ResultE::Crushed;
                        }
                    }
                }
                1 => {
                    // UP
                    let lastpos = self.level.as_ref().unwrap().sectors[sector].ceilingheight;
                    if lastpos.wrapping_add(speed) > dest {
                        self.level.as_mut().unwrap().sectors[sector].ceilingheight = dest;
                        let flag = self.p_change_sector(sector, crush);
                        if flag {
                            self.level.as_mut().unwrap().sectors[sector].ceilingheight = lastpos;
                            self.p_change_sector(sector, crush);
                            // ref: `//return crushed;` (commented out)
                        }
                        return ResultE::PastDest;
                    } else {
                        self.level.as_mut().unwrap().sectors[sector].ceilingheight =
                            lastpos.wrapping_add(speed);
                        // ref: an `#if 0` UNUSED crush block follows here, so
                        // P_ChangeSector is still called (its side effects on
                        // things matter) but its result is ignored.
                        self.p_change_sector(sector, crush);
                    }
                }
                _ => {}
            },
            _ => {}
        }
        ResultE::Ok
    }
}