//! The renderer's view setup and BSP walk: `R_InitTextureMapping`,
//! `R_ExecuteSetViewSize` (the sizes), `R_SetupFrame` (r_main.c) and
//! `R_RenderBSPNode` with its solid-seg clipping (r_bsp.c).
//!
//! Drawing is not ported yet. The walk calls `R_StoreWallRange` exactly
//! where the original does, and that function's first effect on the game
//! state is ported: the line is marked seen for the automap (`ML_MAPPED`),
//! up to the original's `MAXDRAWSEGS` limit.

use crate::angle::point_to_angle;
use crate::fixed::{fixed_div, fixed_mul, Fixed, FRACBITS, FRACUNIT};
use crate::level::{point_on_side, BackSector, BOXBOTTOM, BOXLEFT, BOXRIGHT, BOXTOP, NF_SUBSECTOR};
use crate::tables::{Angle, ANG180, ANG90, ANGLETOFINESHIFT, FINEANGLES, FINETANGENT};
use crate::world::World;

pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;
pub const FIELDOFVIEW: usize = 2048;
pub const MAXDRAWSEGS: usize = 256;
pub const ML_MAPPED: i16 = 256;

/// The view geometry `R_ExecuteSetViewSize` computes.
#[derive(Clone, Debug)]
pub struct ViewSize {
    pub scaledviewwidth: i32,
    pub viewwidth: i32,
    pub viewheight: i32,
    pub detailshift: i32,
    pub centerx: i32,
    pub centery: i32,
    pub centerxfrac: Fixed,
    pub centeryfrac: Fixed,
    /// `viewangletox[FINEANGLES/2]`.
    pub viewangletox: Vec<i32>,
    /// `xtoviewangle[SCREENWIDTH+1]`.
    pub xtoviewangle: Vec<Angle>,
    pub clipangle: Angle,
}

impl ViewSize {
    /// `R_ExecuteSetViewSize` for `setblocks` and `setdetail` (the sizes
    /// and `R_InitTextureMapping`).
    pub fn new(setblocks: i32, setdetail: i32) -> ViewSize {
        let (scaledviewwidth, viewheight) = if setblocks == 11 {
            (SCREENWIDTH, SCREENHEIGHT)
        } else {
            (setblocks * 32, (setblocks * 168 / 10) & !7)
        };
        let detailshift = setdetail;
        let viewwidth = scaledviewwidth >> detailshift;
        let centery = viewheight / 2;
        let centerx = viewwidth / 2;
        let mut v = ViewSize {
            scaledviewwidth,
            viewwidth,
            viewheight,
            detailshift,
            centerx,
            centery,
            centerxfrac: centerx << FRACBITS,
            centeryfrac: centery << FRACBITS,
            viewangletox: vec![0; FINEANGLES / 2],
            xtoviewangle: vec![0; SCREENWIDTH as usize + 1],
            clipangle: 0,
        };
        v.init_texture_mapping();
        v
    }

    /// `R_InitTextureMapping`.
    fn init_texture_mapping(&mut self) {
        let viewwidth = self.viewwidth;
        let centerxfrac = self.centerxfrac;
        // Use tangent table to generate viewangletox:
        //  viewangletox will give the next greatest x
        //  after the view angle.
        //
        // Calc focallength
        //  so FIELDOFVIEW angles covers SCREENWIDTH.
        let focallength = fixed_div(centerxfrac, FINETANGENT[FINEANGLES / 4 + FIELDOFVIEW / 2]);
        for i in 0..FINEANGLES / 2 {
            let t = if FINETANGENT[i] > FRACUNIT * 2 {
                -1
            } else if FINETANGENT[i] < -FRACUNIT * 2 {
                viewwidth + 1
            } else {
                let t = fixed_mul(FINETANGENT[i], focallength);
                let t = centerxfrac.wrapping_sub(t).wrapping_add(FRACUNIT - 1) >> FRACBITS;
                t.clamp(-1, viewwidth + 1)
            };
            self.viewangletox[i] = t;
        }
        // Scan viewangletox[] to generate xtoviewangle[]:
        //  xtoviewangle will give the smallest view angle
        //  that maps to x.
        for x in 0..=viewwidth {
            let mut i = 0;
            while self.viewangletox[i] > x {
                i += 1;
            }
            self.xtoviewangle[x as usize] = ((i as u32) << ANGLETOFINESHIFT).wrapping_sub(ANG90);
        }
        // Take out the fencepost cases from viewangletox.
        for t in self.viewangletox.iter_mut() {
            if *t == -1 {
                *t = 0;
            } else if *t == viewwidth + 1 {
                *t = viewwidth;
            }
        }
        self.clipangle = self.xtoviewangle[0];
    }
}

#[derive(Clone, Copy, Debug)]
struct ClipRange {
    first: i32,
    last: i32,
}

/// One `R_RenderPlayerView`'s BSP walk.
struct Walk<'a> {
    w: &'a mut World,
    vs: &'a ViewSize,
    viewx: Fixed,
    viewy: Fixed,
    viewangle: Angle,
    /// `solidsegs[0 .. newend]`.
    solidsegs: Vec<ClipRange>,
    /// The seg being clipped (`curline`).
    curline: usize,
    /// Drawsegs used (`ds_p - drawsegs`).
    drawsegs: usize,
}

impl Walk<'_> {
    /// `R_StoreWallRange`, as far as the game state sees it.
    fn store_wall_range(&mut self, _start: i32, _stop: i32) {
        // don't overflow and crash
        if self.drawsegs == MAXDRAWSEGS {
            return;
        }
        let linedef = self.w.level.segs[self.curline].linedef;
        // mark the segment as visible for auto map
        self.w.level.lines[linedef].flags |= ML_MAPPED;
        self.drawsegs += 1;
    }

    /// `R_ClipSolidWallSegment`.
    fn clip_solid_wall_segment(&mut self, first: i32, last: i32) {
        // Find the first range that touches the range
        //  (adjacent pixels are touching).
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                // Post is entirely visible (above start),
                //  so insert a new clippost.
                self.store_wall_range(first, last);
                self.solidsegs.insert(start, ClipRange { first, last });
                return;
            }
            // There is a fragment above *start.
            let sf = self.solidsegs[start].first;
            self.store_wall_range(first, sf - 1);
            // Now adjust the clip size.
            self.solidsegs[start].first = first;
        }
        // Bottom contained in start?
        if last <= self.solidsegs[start].last {
            return;
        }
        let mut next = start;
        let mut crunch = false;
        while last >= self.solidsegs[next + 1].first - 1 {
            // There is a fragment between two posts.
            let (a, b) = (self.solidsegs[next].last + 1, self.solidsegs[next + 1].first - 1);
            self.store_wall_range(a, b);
            next += 1;
            if last <= self.solidsegs[next].last {
                // Bottom is contained in next.
                // Adjust the clip size.
                self.solidsegs[start].last = self.solidsegs[next].last;
                crunch = true;
                break;
            }
        }
        if !crunch {
            // There is a fragment after *next.
            let a = self.solidsegs[next].last + 1;
            self.store_wall_range(a, last);
            // Adjust the clip size.
            self.solidsegs[start].last = last;
        }
        // Remove start+1 to next from the clip list,
        // because start now covers their area.
        if next == start {
            // Post just extended past the bottom of one post.
            return;
        }
        self.solidsegs.drain(start + 1..=next);
    }

    /// `R_ClipPassWallSegment`: clips the given range of columns, but does
    /// not include it in the clip list.
    fn clip_pass_wall_segment(&mut self, first: i32, last: i32) {
        // Find the first range that touches the range
        //  (adjacent pixels are touching).
        let mut start = 0;
        while self.solidsegs[start].last < first - 1 {
            start += 1;
        }
        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first - 1 {
                // Post is entirely visible (above start).
                self.store_wall_range(first, last);
                return;
            }
            // There is a fragment above *start.
            let sf = self.solidsegs[start].first;
            self.store_wall_range(first, sf - 1);
        }
        // Bottom contained in start?
        if last <= self.solidsegs[start].last {
            return;
        }
        while last >= self.solidsegs[start + 1].first - 1 {
            // There is a fragment between two posts.
            let (a, b) = (self.solidsegs[start].last + 1, self.solidsegs[start + 1].first - 1);
            self.store_wall_range(a, b);
            start += 1;
            if last <= self.solidsegs[start].last {
                return;
            }
        }
        // There is a fragment after *next.
        let a = self.solidsegs[start].last + 1;
        self.store_wall_range(a, last);
    }

    fn point_to_angle(&self, x: Fixed, y: Fixed) -> Angle {
        point_to_angle(self.viewx, self.viewy, x, y)
    }

    /// `R_AddLine`: clips the given segment and adds any visible pieces to
    /// the line list.
    fn add_line(&mut self, segi: usize, frontsector: usize) {
        self.curline = segi;
        let seg = self.w.level.segs[segi];
        let v1 = self.w.level.vertexes[seg.v1];
        let v2 = self.w.level.vertexes[seg.v2];
        // OPTIMIZE: quickly reject orthogonal back sides.
        let mut angle1 = self.point_to_angle(v1.x, v1.y);
        let mut angle2 = self.point_to_angle(v2.x, v2.y);
        // Clip to view edges.
        // OPTIMIZE: make constant out of 2*clipangle (FIELDOFVIEW).
        let span = angle1.wrapping_sub(angle2);
        // Back side? I.e. backface culling?
        if span >= ANG180 {
            return;
        }
        // Global angle needed by segcalc.
        angle1 = angle1.wrapping_sub(self.viewangle);
        angle2 = angle2.wrapping_sub(self.viewangle);
        let clipangle = self.vs.clipangle;
        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            // Totally off the left edge?
            if tspan >= span {
                return;
            }
            angle1 = clipangle;
        }
        tspan = clipangle.wrapping_sub(angle2);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            // Totally off the left edge?
            if tspan >= span {
                return;
            }
            angle2 = clipangle.wrapping_neg();
        }
        // The seg is in the view range,
        // but not necessarily visible.
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let x1 = self.vs.viewangletox[a1];
        let x2 = self.vs.viewangletox[a2];
        // Does not cross a pixel?
        if x1 == x2 {
            return;
        }
        let back = match seg.backsector {
            // Single sided line?
            BackSector::None => {
                self.clip_solid_wall_segment(x1, x2 - 1);
                return;
            }
            BackSector::Sector(b) => b,
            BackSector::Null => {
                self.w.unimplemented.get_or_insert_with(|| "R_AddLine: null backsector".into());
                return;
            }
        };
        let l = &self.w.level;
        let (bs, fs) = (&l.sectors[back], &l.sectors[frontsector]);
        // Closed door.
        if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
            self.clip_solid_wall_segment(x1, x2 - 1);
            return;
        }
        // Window.
        if bs.ceilingheight != fs.ceilingheight || bs.floorheight != fs.floorheight {
            self.clip_pass_wall_segment(x1, x2 - 1);
            return;
        }
        // Reject empty lines used for triggers
        //  and special events.
        // Identical floor and ceiling on both sides,
        // identical light levels on both sides,
        // and no middle texture.
        if bs.ceilingpic == fs.ceilingpic
            && bs.floorpic == fs.floorpic
            && bs.lightlevel == fs.lightlevel
            && l.sides[seg.sidedef].midtexture == 0
        {
            return;
        }
        self.clip_pass_wall_segment(x1, x2 - 1);
    }

    /// `R_CheckBBox`: checks BSP node/subtree bounding box. Returns true if
    /// some part of the bbox might be visible.
    fn check_bbox(&self, bspcoord: &[Fixed; 4]) -> bool {
        const CHECKCOORD: [[usize; 4]; 12] = [
            [3, 0, 2, 1],
            [3, 0, 2, 0],
            [3, 1, 2, 0],
            [0, 0, 0, 0],
            [2, 0, 2, 1],
            [0, 0, 0, 0],
            [3, 1, 3, 0],
            [0, 0, 0, 0],
            [2, 0, 3, 1],
            [2, 1, 3, 1],
            [2, 1, 3, 0],
            [0, 0, 0, 0],
        ];
        // Find the corners of the box
        // that define the edges from current viewpoint.
        let boxx = if self.viewx <= bspcoord[BOXLEFT] {
            0
        } else if self.viewx < bspcoord[BOXRIGHT] {
            1
        } else {
            2
        };
        let boxy = if self.viewy >= bspcoord[BOXTOP] {
            0
        } else if self.viewy > bspcoord[BOXBOTTOM] {
            1
        } else {
            2
        };
        let boxpos = (boxy << 2) + boxx;
        if boxpos == 5 {
            return true;
        }
        let c = CHECKCOORD[boxpos];
        let (x1, y1, x2, y2) = (bspcoord[c[0]], bspcoord[c[1]], bspcoord[c[2]], bspcoord[c[3]]);
        // check clip list for an open space
        let mut angle1 = self.point_to_angle(x1, y1).wrapping_sub(self.viewangle);
        let mut angle2 = self.point_to_angle(x2, y2).wrapping_sub(self.viewangle);
        let span = angle1.wrapping_sub(angle2);
        // Sitting on a line?
        if span >= ANG180 {
            return true;
        }
        let clipangle = self.vs.clipangle;
        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            // Totally off the left edge?
            if tspan >= span {
                return false;
            }
            angle1 = clipangle;
        }
        tspan = clipangle.wrapping_sub(angle2);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            // Totally off the left edge?
            if tspan >= span {
                return false;
            }
            angle2 = clipangle.wrapping_neg();
        }
        // Find the first clippost
        //  that touches the source post
        //  (adjacent pixels are touching).
        let a1 = (angle1.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let a2 = (angle2.wrapping_add(ANG90) >> ANGLETOFINESHIFT) as usize;
        let sx1 = self.vs.viewangletox[a1];
        let mut sx2 = self.vs.viewangletox[a2];
        // Does not cross a pixel.
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;
        let mut start = 0;
        while self.solidsegs[start].last < sx2 {
            start += 1;
        }
        if sx1 >= self.solidsegs[start].first && sx2 <= self.solidsegs[start].last {
            // The clippost contains the new span.
            return false;
        }
        true
    }

    /// `R_Subsector`: determine floor/ceiling planes, add sprites of
    /// things in sector, draw one or more line segments.
    fn subsector(&mut self, num: usize) {
        let sub = self.w.level.subsectors[num];
        let frontsector = sub.sector;
        // Planes and sprites are drawing only.
        let first = sub.firstline as u16 as usize;
        for segi in first..first + sub.numlines.max(0) as usize {
            self.add_line(segi, frontsector);
        }
    }

    /// `R_RenderBSPNode`: renders all subsectors below a given node,
    /// traversing subtree recursively.
    fn render_bsp_node(&mut self, bspnum: i32) {
        // Found a subsector?
        if bspnum & i32::from(NF_SUBSECTOR) != 0 {
            if bspnum == -1 {
                self.subsector(0);
            } else {
                self.subsector((bspnum & !i32::from(NF_SUBSECTOR)) as usize);
            }
            return;
        }
        let bsp = self.w.level.nodes[bspnum as usize];
        // Decide which side the view point is on.
        let side = point_on_side(self.viewx, self.viewy, &bsp);
        // Recursively divide front space.
        self.render_bsp_node(i32::from(bsp.children[side]));
        // Possibly divide back space.
        if self.check_bbox(&bsp.bbox[side ^ 1]) {
            self.render_bsp_node(i32::from(bsp.children[side ^ 1]));
        }
    }
}

/// `R_RenderPlayerView` for player `pn`, as far as it changes the game
/// state: `R_SetupFrame`'s `validcount++` and the lines it marks seen.
pub fn render_player_view(w: &mut World, vs: &ViewSize, pn: usize) {
    let mo = w.players[pn].mo.expect("player has a mobj");
    let (viewx, viewy, viewangle) = {
        let m = w.mo(mo);
        (m.x, m.y, m.angle)
    };
    // R_SetupFrame
    w.validcount += 1;
    // R_ClearClipSegs
    let solidsegs = vec![
        ClipRange { first: -0x7fff_ffff, last: -1 },
        ClipRange { first: vs.viewwidth, last: 0x7fff_ffff },
    ];
    let start = w.level.nodes.len() as i32 - 1;
    let mut walk = Walk { w, vs, viewx, viewy, viewangle, solidsegs, curline: 0, drawsegs: 0 };
    // The head node is the last node output.
    walk.render_bsp_node(start);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn view_sizes() {
        let v = ViewSize::new(10, 0);
        assert_eq!((v.viewwidth, v.viewheight, v.centerx), (320, 168, 160));
        let v = ViewSize::new(11, 1);
        assert_eq!((v.viewwidth, v.viewheight), (160, 200));
        let v = ViewSize::new(10, 0);
        // 90 degree field of view: the clip angle is just over 45 degrees.
        assert!(v.clipangle > crate::tables::ANG45 && v.clipangle < crate::tables::ANG45 + (1 << 24));
        // viewangletox runs from the right edge to the left.
        assert!(v.viewangletox.windows(2).all(|w| w[0] >= w[1]));
        assert_eq!((v.viewangletox[0], v.viewangletox[FINEANGLES / 2 - 1]), (320, 0));
    }
}
