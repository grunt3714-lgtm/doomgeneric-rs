//! `r_bsp.c` — the BSP traversal and the clip/draw lists (task 1908, M1).
//!
//! Ported line-for-line from `ref/doomgeneric/doomgeneric/r_bsp.c`. The
//! per-frame state (the clip/draw lists and the traversal cursors) lives on
//! `Engine` — C keeps them as file-scope globals (r_bsp.c:41-85), and the
//! port's convention is that every renderer global is an `Engine` field.
//!
//! Milestone scope (M1): the traversal BUILDS the clip/draw lists; nothing
//! is drawn yet. `R_FindPlane`/`R_AddSprites` (r_bsp.c:505-523, the plane
//! and sprite hooks inside `R_Subsector`) land with M2/M4 and are marked
//! with TODOs; `R_StoreWallRange` itself is in `r_segs.rs`.

use crate::engine::Engine;
use crate::p_setup::Level;
use crate::tables_math::{ANG90, ANG180};

/// `MAXSEGS` (r_bsp.c:81): the solid-clip list capacity.
pub const MAXSEGS: usize = 32;

/// `MAXDRAWSEGS` (r_defs.h:51): the draw-segment list capacity.
pub const MAXDRAWSEGS: usize = 256;

/// `SIL_*` (r_defs.h:46-49): silhouette bits.
pub const SIL_NONE: i32 = 0;
pub const SIL_BOTTOM: i32 = 1;
pub const SIL_TOP: i32 = 2;
pub const SIL_BOTH: i32 = 3;

/// Line flags the renderer reads/writes (doomdata.h:58,60,67). The port's
/// `Line.flags` is `i16`; every renderer flag fits.
pub const ML_DONTPEGTOP: i16 = 8;
pub const ML_DONTPEGBOTTOM: i16 = 16;
pub const ML_MAPPED: i16 = 256;

/// `m_bbox.h:31-34`: the node bbox index order — NOT left/right/top/bottom.
pub const BOXTOP: usize = 0;
pub const BOXBOTTOM: usize = 1;
pub const BOXLEFT: usize = 2;
pub const BOXRIGHT: usize = 3;

/// `checkcoord` (r_bsp.c:358-370): `int checkcoord[12][4]` with eleven
/// initialized rows; row 11 is zero-initialized and never indexed
/// (`boxpos = (boxy<<2)+boxx` reaches at most 10, and 5 returns early).
pub const CHECKCOORD: [[i32; 4]; 12] = [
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

/// `clipseg_t` (r_bsp.c:78-80): one solid clip range.
#[derive(Clone, Copy, Default)]
pub struct ClipRange {
    pub first: i32,
    pub last: i32,
}

/// Which of the sprite-clip sources a drawseg points at. C stores
/// `short*` (NULL / `screenheightarray` / `negonearray`, r_defs.h:323;
/// or a run copied into `openings` by `R_StoreWallRange`, r_segs.c:
/// 714-729); the port stores the source as a tag plus, for the openings
/// case, the element offset.
#[derive(Clone, Copy, PartialEq, Eq, Default)]
pub enum SprClip {
    /// `screenheightarray` (r_main.c:712).
    #[default]
    ScreenHeight,
    /// `negonearray` (r_main.c:713).
    NegOne,
    /// A run copied into `openings` (r_segs.c:719/727): C stores the
    /// biased pointer `lastopening - start`, so the consumer (M4's
    /// `R_DrawSprite`) reads `openings[(offset + x) as usize]` for the
    /// absolute column x.
    Openings(i32),
}

/// `drawseg_t` (r_defs.h:308-331): one drawn wall range.
///
/// C does not zero `drawsegs` — fields the silhouette/sprite logic never
/// sets are read only behind their guard bits, so the port's zero/`None`
/// defaults are unobservable. `scalestep` is left unset by the C for a
/// single-column range (r_segs.c:437-447) and never read there.
#[derive(Clone, Copy, Default)]
pub struct DrawSeg {
    /// `seg_t*` this range came from (index into `Level::segs`).
    pub curline: Option<usize>,
    pub x1: i32,
    pub x2: i32,
    pub scale1: i32,
    pub scale2: i32,
    pub scalestep: i32,
    /// `silhouette`: SIL_* bits (0-3).
    pub silhouette: i32,
    /// do not draw sprites above this height (`bsilheight`).
    pub bsilheight: i32,
    /// do not draw sprites below this height (`tsilheight`).
    pub tsilheight: i32,
    /// sprite clip lists (NULL → `None`).
    pub sprtopclip: Option<SprClip>,
    pub sprbottomclip: Option<SprClip>,
    /// column offsets into the masked-texture table (NULL → `None`);
    /// the allocation lands with M2 (`openings`/`lastopening`).
    pub maskedtexturecol: Option<i32>,
}

impl Engine {
    /// `R_ClearDrawSegs` (r_bsp.c:113-116).
    pub fn r_clear_draw_segs(&mut self) {
        self.ds_p = 0;
    }

    /// `R_ClearClipSegs` (r_bsp.c:104-111).
    pub fn r_clear_clip_segs(&mut self) {
        self.solidsegs[0].first = -0x7fff_ffff;
        self.solidsegs[0].last = -1;
        self.solidsegs[1].first = self.viewwidth;
        self.solidsegs[1].last = 0x7fff_ffff;
        self.newend = 2;
    }

    /// `R_ClipSolidWallSegment` (r_bsp.c:120-250).
    ///
    /// C's `goto crunch` becomes an explicit flag; the pointer arithmetic
    /// becomes index arithmetic over `solidsegs` (the list is kept sorted by
    /// `first`, terminated by `solidsegs[1].last == i32::MAX`, which is what
    /// bounds both scans).
    pub fn r_clip_solid_wall_segment(&mut self, lvl: &mut Level, first: i32, last: i32) {
        // Find the first range that touches this range
        //  (adjacent pixels are touching).
        let mut start = 0usize;
        while self.solidsegs[start].last < first.wrapping_sub(1) {
            start += 1;
        }

        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first.wrapping_sub(1) {
                // post is entirely visible (above start),
                //  so insert a new clip post.
                self.r_store_wall_range(lvl, first, last);
                let mut next = self.newend;
                self.newend += 1;
                while next != start {
                    self.solidsegs[next] = self.solidsegs[next - 1];
                    next -= 1;
                }
                self.solidsegs[next].first = first;
                self.solidsegs[next].last = last;
                return;
            }

            // There is a fragment above *start.
            self.r_store_wall_range(
                lvl,
                first,
                self.solidsegs[start].first.wrapping_sub(1),
            );
            // Now adjust the clip size.
            self.solidsegs[start].first = first;
        }

        // Bottom contained in start?
        if last <= self.solidsegs[start].last {
            return;
        }

        let mut next = start;
        let mut crunched = false;
        while last >= self.solidsegs[next + 1].first.wrapping_sub(1) {
            // There is a fragment between two posts.
            self.r_store_wall_range(
                lvl,
                self.solidsegs[next].last.wrapping_add(1),
                self.solidsegs[next + 1].first.wrapping_sub(1),
            );
            next += 1;
            if last <= self.solidsegs[next].last {
                // Bottom is contained in next.
                //  Adjust the clip size.
                self.solidsegs[start].last = self.solidsegs[next].last;
                crunched = true;
                break;
            }
        }
        if !crunched {
            // There is a fragment after *next.
            self.r_store_wall_range(lvl, self.solidsegs[next].last.wrapping_add(1), last);
            // Adjust the clip size.
            self.solidsegs[start].last = last;
        }

        // crunch:
        if next == start {
            // Post has just extended past the bottom of one post.
            return;
        }
        // C: while (next++ != newend) { *++start = *next; } newend = start+1;
        // — the condition post-increments `next`, the body pre-increments
        // `start` before copying.
        let mut s = start;
        let mut n = next;
        while n != self.newend {
            n += 1;
            s += 1;
            self.solidsegs[s] = self.solidsegs[n];
        }
        self.newend = s + 1;
    }

    /// `R_ClipPassWallSegment` (r_bsp.c:253-357... the pass variant that
    /// walks the clip list without inserting posts).
    pub fn r_clip_pass_wall_segment(&mut self, lvl: &mut Level, first: i32, last: i32) {
        // Find the first range that touches this range
        //  (adjacent pixels are touching).
        let mut start = 0usize;
        while self.solidsegs[start].last < first.wrapping_sub(1) {
            start += 1;
        }

        if first < self.solidsegs[start].first {
            if last < self.solidsegs[start].first.wrapping_sub(1) {
                // post is entirely visible (above start),
                //  so insert a new clip post.
                self.r_store_wall_range(lvl, first, last);
                return;
            }

            // There is a fragment above *start.
            self.r_store_wall_range(
                lvl,
                first,
                self.solidsegs[start].first.wrapping_sub(1),
            );
        }

        // Bottom contained in start?
        if last <= self.solidsegs[start].last {
            return;
        }

        while last >= self.solidsegs[start + 1].first.wrapping_sub(1) {
            // There is a fragment between two posts.
            self.r_store_wall_range(
                lvl,
                self.solidsegs[start].last.wrapping_add(1),
                self.solidsegs[start + 1].first.wrapping_sub(1),
            );
            start += 1;
            if last <= self.solidsegs[start].last {
                return;
            }
        }

        // There is a fragment after *start.
        self.r_store_wall_range(lvl, self.solidsegs[start].last.wrapping_add(1), last);
    }

    /// `R_AddLine` (r_bsp.c:163-250 area — the seg→clip-range converter).
    ///
    /// All angle arithmetic wraps in `angle_t` (u32) exactly as the C; the
    /// port stores angles as `i32` bit patterns and casts at the arithmetic.
    pub fn r_add_line(&mut self, lvl: &mut Level, line: usize) {
        // C: curline = line; (r_bsp.c:261) — R_StoreWallRange reads the
        // global cursor.
        self.curline = Some(line);
        let seg = &lvl.segs[line];
        let (v1, v2) = (seg.v1, seg.v2);
        let angle1 = self.r_point_to_angle(lvl.vertexes[v1].x, lvl.vertexes[v1].y);
        let angle2 = self.r_point_to_angle(lvl.vertexes[v2].x, lvl.vertexes[v2].y);
        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return;
        }
        // The seg's first-vertex angle, for the segcalc in R_StoreWallRange.
        self.rw_angle1 = angle1;
        let viewangle = self.viewangle as u32;
        let mut angle1 = angle1.wrapping_sub(viewangle);
        let mut angle2 = angle2.wrapping_sub(viewangle);
        let clipangle = self.clipangle as u32;

        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            // Fully covered.
            angle1 = clipangle;
        }
        tspan = clipangle.wrapping_sub(angle2);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return;
            }
            // Fully covered.
            angle2 = clipangle.wrapping_neg();
        }

        angle1 = angle1.wrapping_add(ANG90) >> 19;
        angle2 = angle2.wrapping_add(ANG90) >> 19;
        let x1 = self.viewangletox[angle1 as usize];
        let x2 = self.viewangletox[angle2 as usize];

        // In front of each other?
        if x1 == x2 {
            return;
        }

        // Any 2-sided line with a different floor or ceiling height at the
        //  back will have a different drawn wall length.
        self.backsector = seg.backsector;
        let back = match self.backsector {
            None => {
                self.r_clip_solid_wall_segment(lvl, x1, x2 - 1);
                return;
            }
            Some(b) => b,
        };
        let front = self
            .frontsector
            .expect("R_AddLine: frontsector unset (R_Subsector must run first)");
        let (fs, bs) = (&lvl.sectors[front], &lvl.sectors[back]);
        if bs.ceilingheight <= fs.floorheight || bs.floorheight >= fs.ceilingheight {
            self.r_clip_solid_wall_segment(lvl, x1, x2 - 1);
            return;
        }
        if bs.ceilingheight != fs.ceilingheight || bs.floorheight != fs.floorheight {
            self.r_clip_pass_wall_segment(lvl, x1, x2 - 1);
            return;
        }
        // The line looks the same down both sides, so it is not a wall
        if bs.ceilingpic == fs.ceilingpic
            && bs.floorpic == fs.floorpic
            && bs.lightlevel == fs.lightlevel
            && lvl.segs[line].sidedef.map_or(true, |sd| lvl.sides[sd].midtexture_num == 0)
        {
            return;
        }
        self.r_clip_pass_wall_segment(lvl, x1, x2 - 1);
    }

    /// `R_CheckBBox` (r_bsp.c:376-484): could the bbox be in the viewing
    /// frustrum? Read-only — scans the solid-clip list, mutates nothing.
    pub fn r_check_bbox(&self, bspcoord: [i32; 4]) -> bool {
        let boxx;
        let boxy;

        if self.viewx <= bspcoord[BOXLEFT] {
            boxx = 0;
        } else if self.viewx < bspcoord[BOXRIGHT] {
            boxx = 1;
        } else {
            boxx = 2;
        }
        if self.viewy >= bspcoord[BOXTOP] {
            boxy = 0;
        } else if self.viewy > bspcoord[BOXBOTTOM] {
            boxy = 1;
        } else {
            boxy = 2;
        }
        let boxpos = ((boxy as i32) << 2) + boxx as i32;
        if boxpos == 5 {
            // Contains the view position.
            return true;
        }

        let x1 = bspcoord[CHECKCOORD[boxpos as usize][0] as usize];
        let y1 = bspcoord[CHECKCOORD[boxpos as usize][1] as usize];
        let x2 = bspcoord[CHECKCOORD[boxpos as usize][2] as usize];
        let y2 = bspcoord[CHECKCOORD[boxpos as usize][3] as usize];

        let viewangle = self.viewangle as u32;
        let clipangle = self.clipangle as u32;
        let mut angle1 = self.r_point_to_angle(x1, y1).wrapping_sub(viewangle);
        let mut angle2 = self.r_point_to_angle(x2, y2).wrapping_sub(viewangle);

        let span = angle1.wrapping_sub(angle2);
        if span >= ANG180 {
            return true;
        }

        let mut tspan = angle1.wrapping_add(clipangle);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            // Fully covered.
            angle1 = clipangle;
        }
        tspan = clipangle.wrapping_sub(angle2);
        if tspan > clipangle.wrapping_mul(2) {
            tspan = tspan.wrapping_sub(clipangle.wrapping_mul(2));
            if tspan >= span {
                return false;
            }
            // Fully covered.
            angle2 = clipangle.wrapping_neg();
        }

        angle1 = angle1.wrapping_add(ANG90) >> 19;
        angle2 = angle2.wrapping_add(ANG90) >> 19;
        let sx1 = self.viewangletox[angle1 as usize];
        let mut sx2 = self.viewangletox[angle2 as usize];

        // No visible columns have any effect.
        if sx1 == sx2 {
            return false;
        }
        sx2 -= 1;

        // Start must be <= sx2; the scan terminates at solidsegs[1]
        // (last == i32::MAX) because sx2 <= viewwidth < i32::MAX.
        let mut start = 0usize;
        while self.solidsegs[start].last < sx2 {
            start += 1;
        }
        // Note that this and the next test could be combined to speed things up.
        if sx1 >= self.solidsegs[start].first && sx2 <= self.solidsegs[start].last {
            // The box is completely clipped.
            return false;
        }

        true
    }

    /// `R_Subsector` (r_bsp.c:490-545): process the segs of one subsector.
    ///
    /// M2 scope: the visplane accumulation (`R_FindPlane`, r_bsp.c:505-521)
    /// lands here; the sprite hookup (`R_AddSprites`, r_bsp.c:523) stays
    /// M4.
    pub fn r_subsector(&mut self, lvl: &mut Level, num: i32) {
        self.sscount += 1;

        // The C reads sub->sector / sub->firstline / sub->numlines; copy
        // them out so the `lvl` borrow ends before the R_AddLine calls.
        let (sector, firstline, numlines) = {
            let sub = &lvl.subsectors[num as usize];
            (sub.sector, sub.firstline, sub.numlines)
        };
        self.frontsector = sector;

        // Accumulate visplanes (r_bsp.c:505-521): the subsector's floor
        // and ceiling join the shared plane list when they are on the
        // visible side of the view point. A sky ceiling always joins (its
        // height is irrelevant — R_FindPlane folds all sky into one
        // (0, skyflatnum, 0) plane).
        let sector_idx = sector.expect("R_Subsector: subsector without sector");
        let (fh, fp, ch, cp, light) = {
            let fs = &lvl.sectors[sector_idx];
            (
                fs.floorheight,
                i32::from(fs.floorpic),
                fs.ceilingheight,
                i32::from(fs.ceilingpic),
                i32::from(fs.lightlevel),
            )
        };
        self.floorplane = if fh < self.viewz {
            Some(self.r_find_plane(fh, fp, light))
        } else {
            None
        };
        self.ceilingplane = if ch > self.viewz || cp == self.skyflatnum {
            Some(self.r_find_plane(ch, cp, light))
        } else {
            None
        };
        // R_AddSprites(frontsector) (r_bsp.c:528) — projects the sector's
        // things into the vissprite queue during BSP traversal.
        if let Some(sec) = sector {
            self.r_add_sprites(lvl, sec);
        }

        let mut line = firstline as usize;
        let mut count = numlines as i32;
        // C: while (count--) R_AddLine(line++);
        while count > 0 {
            self.r_add_line(lvl, line);
            line += 1;
            count -= 1;
        }
    }

    /// `R_RenderBSPNode` (r_bsp.c:549-573): recursively divide front space.
    pub fn r_render_bsp_node(&mut self, lvl: &mut Level, bspnum: i32) {
        if bspnum & (crate::p_setup::NF_SUBSECTOR as i32) != 0 {
            // It is a subsector.
            if bspnum == -1 {
                // It is the last node.
                self.r_subsector(lvl, 0);
            } else {
                self.r_subsector(lvl, bspnum & !(crate::p_setup::NF_SUBSECTOR as i32));
            }
            return;
        }

        // Note that children[0] is the front node.
        // Split the node.
        let (ch0, ch1, bbox0, bbox1) = {
            let bsp = &lvl.nodes[bspnum as usize];
            (
                bsp.children[0] as i32,
                bsp.children[1] as i32,
                bsp.bbox[0],
                bsp.bbox[1],
            )
        };
        let side = self.r_point_on_side(lvl, self.viewx, self.viewy, {
            let bsp = &lvl.nodes[bspnum as usize];
            bsp
        }) as usize;

        // Recursively divide front space, then gate the back space on the
        // BACK child's bbox: C is `R_RenderBSPNode (bsp->children[side]);`
        // then `if (R_CheckBBox (bsp->bbox[side^1])) R_RenderBSPNode
        // (bsp->children[side^1]);` — bbox[j] is the bounding box of
        // children[j], so the tested box is bbox[side^1], not bbox[side].
        let (front, back, bbox) = if side == 0 {
            (ch0, ch1, bbox1)
        } else {
            (ch1, ch0, bbox0)
        };
        self.r_render_bsp_node(lvl, front);

        // Check to see if it is visible.
        if self.r_check_bbox(bbox) {
            // It is, so recursively divide the back portion.
            self.r_render_bsp_node(lvl, back);
        }
    }
}