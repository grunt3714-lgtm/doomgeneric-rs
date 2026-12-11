//! Line of sight checks: p_sight.c.

use crate::fixed::{fixed_div, fixed_mul, Fixed, FRACBITS};
use crate::level::{BackSector, ML_TWOSIDED, NF_SUBSECTOR};
use crate::maputl::DivLine;
use crate::world::World;

/// The state `P_CheckSight` shares with its helpers.
struct Sight {
    /// eye z of looker
    sightzstart: Fixed,
    /// slopes to top and bottom of target
    topslope: Fixed,
    bottomslope: Fixed,
    /// from t1 to t2
    strace: DivLine,
    t2x: Fixed,
    t2y: Fixed,
}

/// `P_DivlineSide`: 0 front, 1 back, 2 on.
fn divline_side(x: Fixed, y: Fixed, node: &DivLine) -> i32 {
    if node.dx == 0 {
        if x == node.x {
            return 2;
        }
        if x <= node.x {
            return i32::from(node.dy > 0);
        }
        return i32::from(node.dy < 0);
    }
    if node.dy == 0 {
        // The original compares x with node->y here.
        if x == node.y {
            return 2;
        }
        if y <= node.y {
            return i32::from(node.dx < 0);
        }
        return i32::from(node.dx > 0);
    }
    let dx = x.wrapping_sub(node.x);
    let dy = y.wrapping_sub(node.y);
    let left = (node.dy >> FRACBITS).wrapping_mul(dx >> FRACBITS);
    let right = (dy >> FRACBITS).wrapping_mul(node.dx >> FRACBITS);
    if right < left {
        return 0; // front side
    }
    if left == right {
        return 2;
    }
    1 // back side
}

/// `P_InterceptVector2`.
fn intercept_vector2(v2: &DivLine, v1: &DivLine) -> Fixed {
    let den = fixed_mul(v1.dy >> 8, v2.dx).wrapping_sub(fixed_mul(v1.dx >> 8, v2.dy));
    if den == 0 {
        return 0;
    }
    let num = fixed_mul(v1.x.wrapping_sub(v2.x) >> 8, v1.dy)
        .wrapping_add(fixed_mul(v2.y.wrapping_sub(v1.y) >> 8, v1.dx));
    fixed_div(num, den)
}

impl World {
    /// `P_CrossSubsector`: returns true if strace crosses the given
    /// subsector successfully.
    fn cross_subsector(&mut self, s: &mut Sight, num: usize) -> bool {
        let sub = self.level.subsectors[num];
        let first = sub.firstline as u16 as usize;
        let count = sub.numlines.max(0) as usize;
        for segi in first..first + count {
            let seg = self.level.segs[segi];
            let li = seg.linedef;
            // allready checked other side?
            if self.level.lines[li].validcount == self.validcount {
                continue;
            }
            self.level.lines[li].validcount = self.validcount;
            let line = &self.level.lines[li];
            let v1 = self.level.vertexes[line.v1];
            let v2 = self.level.vertexes[line.v2];
            let s1 = divline_side(v1.x, v1.y, &s.strace);
            let s2 = divline_side(v2.x, v2.y, &s.strace);
            // line isn't crossed?
            if s1 == s2 {
                continue;
            }
            let divl = DivLine { x: v1.x, y: v1.y, dx: v2.x.wrapping_sub(v1.x), dy: v2.y.wrapping_sub(v1.y) };
            let s1 = divline_side(s.strace.x, s.strace.y, &divl);
            let s2 = divline_side(s.t2x, s.t2y, &divl);
            // line isn't crossed?
            if s1 == s2 {
                continue;
            }
            // Backsector may be NULL if this is an "impassible
            // glass" hack line.
            if line.backsector.is_none() {
                return false;
            }
            // stop because it is not two sided anyway
            // might do this after updating validcount?
            if line.flags & ML_TWOSIDED == 0 {
                return false;
            }
            // crosses a two sided line
            let front = &self.level.sectors[seg.frontsector];
            let back = match seg.backsector {
                BackSector::Sector(b) => &self.level.sectors[b],
                _ => {
                    self.unimplemented.get_or_insert_with(|| "P_CrossSubsector: null backsector".into());
                    return false;
                }
            };
            // no wall to block sight with?
            if front.floorheight == back.floorheight && front.ceilingheight == back.ceilingheight {
                continue;
            }
            // possible occluder
            // because of ceiling height differences
            let opentop = front.ceilingheight.min(back.ceilingheight);
            // because of ceiling height differences
            let openbottom = front.floorheight.max(back.floorheight);
            // quick test for totally closed doors
            if openbottom >= opentop {
                return false; // stop
            }
            let frac = intercept_vector2(&s.strace, &divl);
            if front.floorheight != back.floorheight {
                let slope = fixed_div(openbottom.wrapping_sub(s.sightzstart), frac);
                if slope > s.bottomslope {
                    s.bottomslope = slope;
                }
            }
            if front.ceilingheight != back.ceilingheight {
                let slope = fixed_div(opentop.wrapping_sub(s.sightzstart), frac);
                if slope < s.topslope {
                    s.topslope = slope;
                }
            }
            if s.topslope <= s.bottomslope {
                return false; // stop
            }
        }
        // passed the subsector ok
        true
    }

    /// `P_CrossBSPNode`: returns true if strace crosses the given node
    /// successfully.
    fn cross_bsp_node(&mut self, s: &mut Sight, bspnum: i32) -> bool {
        if bspnum & i32::from(NF_SUBSECTOR) != 0 {
            if bspnum == -1 {
                return self.cross_subsector(s, 0);
            }
            return self.cross_subsector(s, (bspnum & !i32::from(NF_SUBSECTOR)) as usize);
        }
        let bsp = self.level.nodes[bspnum as usize];
        let dl = DivLine { x: bsp.x, y: bsp.y, dx: bsp.dx, dy: bsp.dy };
        // decide which side the start point is on
        let mut side = divline_side(s.strace.x, s.strace.y, &dl);
        if side == 2 {
            side = 0; // an "on" should cross both sides
        }
        // cross the starting side
        if !self.cross_bsp_node(s, i32::from(bsp.children[side as usize])) {
            return false;
        }
        // the partition plane is crossed here
        if side == divline_side(s.t2x, s.t2y, &dl) {
            // the line doesn't touch the other side
            return true;
        }
        // cross the ending side
        self.cross_bsp_node(s, i32::from(bsp.children[(side ^ 1) as usize]))
    }

    /// `P_CheckSight`: returns true if a straight line between t1 and t2
    /// is unobstructed. Uses REJECT.
    pub fn check_sight(&mut self, t1: usize, t2: usize) -> bool {
        let (a, b) = (self.mo(t1).clone(), self.mo(t2).clone());
        // First check for trivial rejection.
        // Determine subsector entries in REJECT table.
        let s1 = self.level.subsectors[a.subsector].sector;
        let s2 = self.level.subsectors[b.subsector].sector;
        let pnum = s1 * self.level.sectors.len() + s2;
        let bytenum = pnum >> 3;
        let bitnum = 1u8 << (pnum & 7);
        // Check in REJECT table.
        if self.level.rejectmatrix.get(bytenum).copied().unwrap_or(0) & bitnum != 0 {
            // can't possibly be connected
            return false;
        }
        // An unobstructed LOS is possible.
        // Now look from eyes of t1 to any part of t2.
        self.validcount += 1;
        let sightzstart = a.z.wrapping_add(a.height).wrapping_sub(a.height >> 2);
        let mut s = Sight {
            sightzstart,
            topslope: b.z.wrapping_add(b.height).wrapping_sub(sightzstart),
            bottomslope: b.z.wrapping_sub(sightzstart),
            strace: DivLine { x: a.x, y: a.y, dx: b.x.wrapping_sub(a.x), dy: b.y.wrapping_sub(a.y) },
            t2x: b.x,
            t2y: b.y,
        };
        // the head node is the last node output
        let start = self.level.nodes.len() as i32 - 1;
        self.cross_bsp_node(&mut s, start)
    }
}
