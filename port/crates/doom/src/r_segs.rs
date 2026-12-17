//! `r_segs.c` — wall-range storage (task 1908; M1 slice + M2 plane hooks).
//!
//! `R_StoreWallRange` (r_segs.c:371-743) builds one `drawseg_t` per visible
//! wall span. The M1 slice ported everything that writes list state — the
//! scale computation, the texture-boundary/silhouette logic, `rw_offset` and
//! the view-plane mark corrections. M2 added the plane hooks: the two
//! `R_CheckPlane` calls (r_segs.c:705-709), the masked-texture allocation
//! (`lastopening`/`maskedtexturecol`, r_segs.c:603-610) and the sprite-clip
//! table copies into `openings` (r_segs.c:714-729). Still deferred, with
//! TODOs at the point of use:
//!
//! - the per-column stepping values (`worldtop >>= 4`, `topstep`/`topfrac`/
//!   `bottomstep`/`bottomfrac`, `pixhigh`/`pixlow`, r_segs.c:676-700) —
//!   consumed only by `R_RenderSegLoop` (M3);
//! - `R_RenderSegLoop` itself (r_segs.c:711) — M3's column drawing; it is
//!   what marks the visplane top/bottom bytes, so until it lands no plane
//!   ever has a marked column and `R_DrawPlanes` emits nothing.
//!
//! The lighting block (`lightnum`/`walllights`, r_segs.c:634-651) is M3 —
//! it only picks a light table for the column drawer.

use crate::engine::Engine;
use crate::m_fixed::fixed_mul;
use crate::p_setup::Level;
use crate::r_bsp::{
    SprClip, MAXDRAWSEGS, ML_DONTPEGBOTTOM, ML_DONTPEGTOP, ML_MAPPED, SIL_BOTH, SIL_BOTTOM,
    SIL_TOP,
};
use crate::tables_math::{finesine, ANG90, ANG180};

impl Engine {
    /// `R_StoreWallRange` (r_segs.c:371-743), M1 slice — see the module
    /// docs for what is deferred and why.
    pub fn r_store_wall_range(&mut self, lvl: &mut Level, start: i32, stop: i32) {
        // Don't overflow and crash (r_segs.c:379-381). The C returns —
        // it does not error.
        if self.ds_p == MAXDRAWSEGS {
            return;
        }

        // C: sidedef = curline->sidedef; linedef = curline->linedef;
        // (r_segs.c:390-391). The traversal cursors are indices into the
        // level; copy the seg's fields out so the borrow ends early.
        let cur_idx = self
            .curline
            .expect("R_StoreWallRange: curline unset (R_AddLine must run first)");
        let (v1, seg_angle, seg_offset, sd_idx, ld_idx) = {
            let seg = &lvl.segs[cur_idx];
            (seg.v1, seg.angle, seg.offset, seg.sidedef, seg.linedef)
        };
        self.sidedef = sd_idx;
        self.linedef = ld_idx;
        let sd_idx = sd_idx.expect("R_StoreWallRange: seg without sidedef");
        let ld_idx = ld_idx.expect("R_StoreWallRange: seg without linedef");

        // Mark the segment as visible for the automap (r_segs.c:395).
        // `lines[].flags` is not part of the state hash, and the C reference
        // sets the same bit, so this is invisible to the checks either way.
        lvl.lines[ld_idx].flags |= ML_MAPPED;

        // Calculate rw_distance for scale calculation (r_segs.c:398-407).
        self.rw_normalangle = (seg_angle as u32).wrapping_add(ANG90);
        // C: offsetangle = abs(rw_normalangle-rw_angle1); — the unsigned
        // difference converts to int, then abs; the ANG90 clamp below
        // absorbs the INT_MIN corner (C's abs(INT_MIN) is UB).
        let diff = self.rw_normalangle.wrapping_sub(self.rw_angle1) as i32;
        let mut offsetangle = diff.wrapping_abs() as u32;
        if offsetangle > ANG90 {
            offsetangle = ANG90;
        }
        let distangle = ANG90.wrapping_sub(offsetangle);
        let hyp = self.r_point_to_dist(lvl.vertexes[v1].x, lvl.vertexes[v1].y);
        let sineval = finesine((distangle >> 19) as i32);
        self.rw_distance = fixed_mul(hyp, sineval);

        let dsp = self.ds_p;
        self.rw_x = start;
        self.drawsegs[dsp].x1 = start;
        self.drawsegs[dsp].x2 = stop;
        self.drawsegs[dsp].curline = self.curline;
        self.rw_stopx = stop + 1;

        // Calculate scale at both ends and step (r_segs.c:415-447).
        self.rw_scale = self.r_scale_from_global_angle(
            (self.viewangle as u32).wrapping_add(self.xtoviewangle[start as usize] as u32),
        );
        self.drawsegs[dsp].scale1 = self.rw_scale;
        if stop > start {
            let scale2 = self.r_scale_from_global_angle(
                (self.viewangle as u32).wrapping_add(self.xtoviewangle[stop as usize] as u32),
            );
            self.drawsegs[dsp].scale2 = scale2;
            self.rw_scalestep = (scale2 - self.rw_scale) / (stop - start);
            self.drawsegs[dsp].scalestep = self.rw_scalestep;
        } else {
            // C's `#if 0` "stretched line bug" block is dead; scale2 =
            // scale1, and scalestep is left unset (never read for a
            // single-column range).
            self.drawsegs[dsp].scale2 = self.drawsegs[dsp].scale1;
        }

        // Calculate texture boundaries and decide if floor/ceiling marks
        // are needed (r_segs.c:449-457).
        let front_idx = self
            .frontsector
            .expect("R_StoreWallRange: frontsector unset (R_Subsector must run first)");
        let (fs_floor, fs_ceil, fs_floorpic, fs_ceilpic, fs_light) = {
            let fs = &lvl.sectors[front_idx];
            (
                fs.floorheight,
                fs.ceilingheight,
                fs.floorpic,
                fs.ceilingpic,
                fs.lightlevel,
            )
        };
        self.worldtop = fs_ceil.wrapping_sub(self.viewz);
        self.worldbottom = fs_floor.wrapping_sub(self.viewz);

        self.midtexture = 0;
        self.toptexture = 0;
        self.bottomtexture = 0;
        self.maskedtexture = false;
        self.drawsegs[dsp].maskedtexturecol = None;

        let (sd_mid, sd_top, sd_bottom, sd_rowoffset, sd_textureoffset) = {
            let sd = &lvl.sides[sd_idx];
            (
                sd.midtexture_num,
                sd.toptexture_num,
                sd.bottomtexture_num,
                sd.rowoffset,
                sd.textureoffset,
            )
        };
        let linedef_flags = lvl.lines[ld_idx].flags;

        if self.backsector.is_none() {
            // Single-sided line (r_segs.c:459-486): terminal, must mark
            // both ends.
            self.midtexture = self.rdata.texturetranslation[sd_mid as usize];
            self.markfloor = true;
            self.markceiling = true;
            if linedef_flags & ML_DONTPEGBOTTOM != 0 {
                // Bottom of texture at bottom.
                let vtop = fs_floor.wrapping_add(self.rdata.textureheight[sd_mid as usize]);
                self.rw_midtexturemid = vtop.wrapping_sub(self.viewz);
            } else {
                // Top of texture at top.
                self.rw_midtexturemid = self.worldtop;
            }
            self.rw_midtexturemid = self.rw_midtexturemid.wrapping_add(sd_rowoffset);

            self.drawsegs[dsp].silhouette = SIL_BOTH;
            self.drawsegs[dsp].sprtopclip = Some(SprClip::ScreenHeight);
            self.drawsegs[dsp].sprbottomclip = Some(SprClip::NegOne);
            self.drawsegs[dsp].bsilheight = i32::MAX;
            self.drawsegs[dsp].tsilheight = i32::MIN;
        } else {
            // Two-sided line (r_segs.c:488-613).
            let back_idx = self.backsector.expect("backsector just checked");
            let (bs_floor, bs_ceil, bs_floorpic, bs_ceilpic, bs_light) = {
                let bs = &lvl.sectors[back_idx];
                (
                    bs.floorheight,
                    bs.ceilingheight,
                    bs.floorpic,
                    bs.ceilingpic,
                    bs.lightlevel,
                )
            };

            self.drawsegs[dsp].sprtopclip = None;
            self.drawsegs[dsp].sprbottomclip = None;
            self.drawsegs[dsp].silhouette = 0;

            if fs_floor > bs_floor {
                self.drawsegs[dsp].silhouette = SIL_BOTTOM;
                self.drawsegs[dsp].bsilheight = fs_floor;
            } else if bs_floor > self.viewz {
                self.drawsegs[dsp].silhouette = SIL_BOTTOM;
                self.drawsegs[dsp].bsilheight = i32::MAX;
                // C's commented-out sprbottomclip line stays commented.
            }

            if fs_ceil < bs_ceil {
                self.drawsegs[dsp].silhouette |= SIL_TOP;
                self.drawsegs[dsp].tsilheight = fs_ceil;
            } else if bs_ceil < self.viewz {
                self.drawsegs[dsp].silhouette |= SIL_TOP;
                self.drawsegs[dsp].tsilheight = i32::MIN;
            }

            if bs_ceil <= fs_floor {
                self.drawsegs[dsp].sprbottomclip = Some(SprClip::NegOne);
                self.drawsegs[dsp].bsilheight = i32::MAX;
                self.drawsegs[dsp].silhouette |= SIL_BOTTOM;
            }

            if bs_floor >= fs_ceil {
                self.drawsegs[dsp].sprtopclip = Some(SprClip::ScreenHeight);
                self.drawsegs[dsp].tsilheight = i32::MIN;
                self.drawsegs[dsp].silhouette |= SIL_TOP;
            }

            self.worldhigh = bs_ceil.wrapping_sub(self.viewz);
            self.worldlow = bs_floor.wrapping_sub(self.viewz);

            // Hack to allow height changes in outdoor areas.
            if i32::from(fs_ceilpic) == self.skyflatnum
                && i32::from(bs_ceilpic) == self.skyflatnum
            {
                self.worldtop = self.worldhigh;
            }

            // Same plane on both sides?
            self.markfloor = !(self.worldlow == self.worldbottom
                && bs_floorpic == fs_floorpic
                && bs_light == fs_light);

            self.markceiling = !(self.worldhigh == self.worldtop
                && bs_ceilpic == fs_ceilpic
                && bs_light == fs_light);

            if bs_ceil <= fs_floor || bs_floor >= fs_ceil {
                // Closed door.
                self.markceiling = true;
                self.markfloor = true;
            }

            if self.worldhigh < self.worldtop {
                // Top texture.
                self.toptexture = self.rdata.texturetranslation[sd_top as usize];
                if linedef_flags & ML_DONTPEGTOP != 0 {
                    // Top of texture at top.
                    self.rw_toptexturemid = self.worldtop;
                } else {
                    // Bottom of texture.
                    let vtop = bs_ceil.wrapping_add(self.rdata.textureheight[sd_top as usize]);
                    self.rw_toptexturemid = vtop.wrapping_sub(self.viewz);
                }
            }
            if self.worldlow > self.worldbottom {
                // Bottom texture.
                self.bottomtexture = self.rdata.texturetranslation[sd_bottom as usize];
                if linedef_flags & ML_DONTPEGBOTTOM != 0 {
                    // Bottom of texture at bottom, top of texture at top.
                    self.rw_bottomtexturemid = self.worldtop;
                } else {
                    // Top of texture at top.
                    self.rw_bottomtexturemid = self.worldlow;
                }
            }
            self.rw_toptexturemid = self.rw_toptexturemid.wrapping_add(sd_rowoffset);
            self.rw_bottomtexturemid = self.rw_bottomtexturemid.wrapping_add(sd_rowoffset);

            // Allocate space for masked texture tables (r_segs.c:603-610).
            if sd_mid != 0 {
                // Masked midtexture.
                self.maskedtexture = true;
                // C: ds_p->maskedtexturecol = maskedtexturecol =
                //   lastopening - rw_x; lastopening += rw_stopx - rw_x;
                // The stored value is an element offset biased by -rw_x,
                // so the consumer (R_RenderSegLoop, M3) indexes with the
                // absolute column x: openings[(offset + x)]. C's global
                // `maskedtexturecol` has no other reader in this build.
                self.drawsegs[dsp].maskedtexturecol =
                    Some(self.lastopening as i32 - self.rw_x);
                self.lastopening += (self.rw_stopx - self.rw_x) as usize;
            }
        }

        // Calculate rw_offset (only needed for textured lines,
        // r_segs.c:615-651).
        self.segtextured =
            self.midtexture != 0 || self.toptexture != 0 || self.bottomtexture != 0 || self.maskedtexture;
        if self.segtextured {
            let mut offsetangle = self.rw_normalangle.wrapping_sub(self.rw_angle1);
            if offsetangle > ANG180 {
                offsetangle = offsetangle.wrapping_neg();
            }
            if offsetangle > ANG90 {
                offsetangle = ANG90;
            }
            let sineval = finesine((offsetangle >> 19) as i32);
            self.rw_offset = fixed_mul(hyp, sineval);
            if self.rw_normalangle.wrapping_sub(self.rw_angle1) < ANG180 {
                self.rw_offset = self.rw_offset.wrapping_neg();
            }
            self.rw_offset = self.rw_offset.wrapping_add(sd_textureoffset).wrapping_add(seg_offset);
            self.rw_centerangle = ANG90
                .wrapping_add(self.viewangle as u32)
                .wrapping_sub(self.rw_normalangle);

            // TODO(M3): the light-table block (r_segs.c:634-651) —
            //   lightnum from frontsector->lightlevel >> LIGHTSEGSHIFT +
            //   extralight, walllights = scalelight[...]. Needs the light
            //   tables built by R_ExecuteSetViewSize.
        }

        // If a floor/ceiling plane is on the wrong side of the view plane,
        // it is definitely invisible and doesn't need to be marked
        // (r_segs.c:662-674).
        if fs_floor >= self.viewz {
            // Above view plane.
            self.markfloor = false;
        }
        if fs_ceil <= self.viewz && i32::from(fs_ceilpic) != self.skyflatnum {
            // Below view plane.
            self.markceiling = false;
        }

        // TODO(M3): the stepping values (r_segs.c:676-700: worldtop/
        //   worldbottom >>= 4, topstep/topfrac/bottomstep/bottomfrac,
        //   pixhigh/pixlow) — consumed by R_RenderSegLoop only.

        // Render it (r_segs.c:704-709): split this seg's column range off
        // the current visplanes. markceiling/markfloor true here implies
        // R_Subsector allocated the plane — the wrong-side tests above
        // mirror R_Subsector's R_FindPlane guards exactly — so the Option
        // is always Some when the flag is set.
        if self.markceiling {
            let pl = self
                .ceilingplane
                .expect("markceiling without ceilingplane");
            self.ceilingplane = Some(self.r_check_plane(pl, self.rw_x, self.rw_stopx - 1));
        }
        if self.markfloor {
            let pl = self.floorplane.expect("markfloor without floorplane");
            self.floorplane = Some(self.r_check_plane(pl, self.rw_x, self.rw_stopx - 1));
        }

        // TODO(M3): R_RenderSegLoop() (r_segs.c:711).

        // Save sprite clipping info (r_segs.c:714-729): copy the per-
        // column clip values into `openings` so sprites behind this seg
        // clip correctly. The stored offset is biased by -start (C's
        // pointer arithmetic `lastopening - start`), so the consumer
        // (R_DrawSprite, M4) indexes with the absolute column x.
        if ((self.drawsegs[dsp].silhouette & SIL_TOP) != 0 || self.maskedtexture)
            && self.drawsegs[dsp].sprtopclip.is_none()
        {
            for i in start..self.rw_stopx {
                self.openings[self.lastopening + (i - start) as usize] =
                    self.ceilingclip[i as usize];
            }
            self.drawsegs[dsp].sprtopclip = Some(SprClip::Openings(self.lastopening as i32 - start));
            self.lastopening += (self.rw_stopx - start) as usize;
        }

        if ((self.drawsegs[dsp].silhouette & SIL_BOTTOM) != 0 || self.maskedtexture)
            && self.drawsegs[dsp].sprbottomclip.is_none()
        {
            for i in start..self.rw_stopx {
                self.openings[self.lastopening + (i - start) as usize] =
                    self.floorclip[i as usize];
            }
            self.drawsegs[dsp].sprbottomclip = Some(SprClip::Openings(self.lastopening as i32 - start));
            self.lastopening += (self.rw_stopx - start) as usize;
        }

        // Masked-texture silhouette fixup (r_segs.c:732-741).
        if self.maskedtexture && (self.drawsegs[dsp].silhouette & SIL_TOP) == 0 {
            self.drawsegs[dsp].silhouette |= SIL_TOP;
            self.drawsegs[dsp].tsilheight = i32::MIN;
        }
        if self.maskedtexture && (self.drawsegs[dsp].silhouette & SIL_BOTTOM) == 0 {
            self.drawsegs[dsp].silhouette |= SIL_BOTTOM;
            self.drawsegs[dsp].bsilheight = i32::MAX;
        }

        self.ds_p += 1;
    }
}