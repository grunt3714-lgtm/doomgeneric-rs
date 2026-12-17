//! `r_segs.c` — wall-range storage (task 1908; M1 slice + M2 plane hooks).
//!
//! `R_StoreWallRange` (r_segs.c:371-743) builds one `drawseg_t` per visible
//! wall span. The M1 slice ported everything that writes list state — the
//! scale computation, the texture-boundary/silhouette logic, `rw_offset` and
//! the view-plane mark corrections. M2 added the plane hooks: the two
//! `R_CheckPlane` calls (r_segs.c:705-709), the masked-texture allocation
//! (`lastopening`/`maskedtexturecol`, r_segs.c:603-610) and the sprite-clip
//! table copies into `openings` (r_segs.c:714-729).
//!
//! M3 (task 1908) completes the file: the light-table block (`lightnum`/
//! `walllights`, r_segs.c:634-651), the per-column stepping values
//! (r_segs.c:676-700) and [`Engine::r_render_seg_loop`] itself
//! (r_segs.c:199-368) — which marks the visplane top/bottom bytes and
//! calls the column drawers, so `R_DrawPlanes` now emits.

use crate::engine::Engine;
use crate::m_fixed::{fixed_mul, FRACBITS};
use crate::p_setup::Level;
use crate::r_bsp::{
    SprClip, MAXDRAWSEGS, ML_DONTPEGBOTTOM, ML_DONTPEGTOP, ML_MAPPED, SIL_BOTH, SIL_BOTTOM,
    SIL_TOP,
};
use crate::r_plane::{LIGHTLEVELS, LIGHTSCALESHIFT, LIGHTSEGSHIFT, MAXLIGHTSCALE};
use crate::tables_math::{finesine, ANG90, ANG180, ANGLETOFINESHIFT};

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

            // C r_segs.c:634-651: pick the column drawer's light table —
            // skipped when fixedcolormap (R_SetupFrame already pointed
            // walllights at the fixed row). The port holds a COPY of the
            // chosen row (C holds a lighttable_t*).
            if self.fixedcolormap.is_none() {
                let (v1x, v1y, v2x, v2y) = {
                    let l = &lvl.lines[ld_idx];
                    let pv1 = &lvl.vertexes[l.v1 as usize];
                    let pv2 = &lvl.vertexes[l.v2 as usize];
                    (pv1.x, pv1.y, pv2.x, pv2.y)
                };
                // C: frontsector->lightlevel is int; the port stores it
                // i16 — sign-extend before the shift so the arithmetic
                // is i32 like the C's.
                let mut lightnum = (fs_light as i32 >> LIGHTSEGSHIFT) + self.extralight;
                if v1y == v2y {
                    lightnum -= 1;
                } else if v1x == v2x {
                    lightnum += 1;
                }
                self.walllights = if lightnum < 0 {
                    self.scalelight[0].clone()
                } else if lightnum >= LIGHTLEVELS {
                    self.scalelight[(LIGHTLEVELS - 1) as usize].clone()
                } else {
                    self.scalelight[lightnum as usize].clone()
                };
            }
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

        // C r_segs.c:676-700: the per-column stepping values for
        // R_RenderSegLoop. worldtop/worldbottom are >>4 here (the loop
        // works in 1/16-unit rows); pixhigh/pixlow exist only for a
        // two-sided wall with a texture tier — the C leaves them
        // uninitialized otherwise, but the loop reads them only when the
        // matching tier texture is set (the same condition), so the
        // port's zero init is unobservable.
        let mut worldtop = self.worldtop >> 4;
        let mut worldbottom = self.worldbottom >> 4;
        self.topstep = fixed_mul(self.rw_scalestep, worldtop).wrapping_neg();
        self.topfrac = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldtop, self.rw_scale));
        self.bottomstep = fixed_mul(self.rw_scalestep, worldbottom).wrapping_neg();
        self.bottomfrac =
            (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldbottom, self.rw_scale));
        if self.backsector.is_some() {
            let worldhigh = self.worldhigh >> 4;
            let worldlow = self.worldlow >> 4;
            if worldhigh < worldtop {
                self.pixhigh = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldhigh, self.rw_scale));
                self.pixhighstep = fixed_mul(self.rw_scalestep, worldhigh).wrapping_neg();
            }
            if worldlow > worldbottom {
                self.pixlow = (self.centeryfrac >> 4).wrapping_sub(fixed_mul(worldlow, self.rw_scale));
                self.pixlowstep = fixed_mul(self.rw_scalestep, worldlow).wrapping_neg();
            }
        }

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

        // Render the columns (r_segs.c:711).
        self.r_render_seg_loop(lvl);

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

    /// C: `dc_source = R_GetColumn(tex, column); colfunc();` — the port
    /// resolves the column into `dc_column` (C keeps the `byte*`) and
    /// calls the drawer variant by detailshift (r_main.c:698-711 assigns
    /// the pointer set; the port resolves it at the call site).
    pub(crate) fn colfunc_get_column(&mut self, tex: i32, column: i32) {
        let col = self.rdata.r_get_column(tex, column, &mut self.wads);
        let bytes: &[u8] = match col {
            crate::r_data::ColumnRef::Lump(b) => b,
            crate::r_data::ColumnRef::Composite(b) => b,
        };
        self.dc_column.clear();
        self.dc_column.extend_from_slice(bytes);
        if self.detailshift == 0 {
            self.r_draw_column();
        } else {
            self.r_draw_column_low();
        }
    }

    /// Same call, but the column bytes are already in `dc_column`:
    /// the sprite path (M4/C1) fills them from the cached patch lump
    /// instead of resolving a texture column first.
    pub(crate) fn colfunc_get_column_raw(&mut self) {
        if self.detailshift == 0 {
            self.r_draw_column();
        } else {
            self.r_draw_column_low();
        }
    }

    /// `R_RenderSegLoop` (r_segs.c:199-368) — doomgeneric's version,
    /// NOT vanilla's: the plane marking comes first, the wall tiers
    /// update the clips as they draw, there is no `goto texturestart`
    /// (single-sided is `if (midtexture)`), and the stepping values
    /// advance at the body end.
    ///
    /// `HEIGHTBITS`/`HEIGHTUNIT` (r_segs.c:196-197): 12 / 4096.
    pub fn r_render_seg_loop(&mut self, _lvl: &Level) {
        // C locals: yl, yh, mid, texturecolumn, top, bottom, index, angle.
        while self.rw_x < self.rw_stopx {
            let rw_x = self.rw_x;
            let ceilingclip_x = self.ceilingclip[rw_x as usize] as i32;
            let floorclip_x = self.floorclip[rw_x as usize] as i32;

            // mark floor / ceiling areas
            // C: yl = (topfrac+HEIGHTUNIT-1)>>HEIGHTBITS;
            let mut yl = (self.topfrac.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
            // no space above wall?
            if yl < ceilingclip_x + 1 {
                yl = ceilingclip_x + 1;
            }

            if self.markceiling {
                let top = ceilingclip_x + 1;
                let mut bottom = yl - 1;
                if bottom >= floorclip_x {
                    bottom = floorclip_x - 1;
                }
                if top <= bottom {
                    let pl = self.ceilingplane.expect("markceiling without ceilingplane");
                    // C: ceilingplane->top[rw_x] = top; — int->byte
                    // truncation; marked values are 0..=viewheight-1.
                    self.visplanes[pl].set_top(rw_x, top as u8);
                    self.visplanes[pl].set_bottom(rw_x, bottom as u8);
                }
            }

            // C: yh = bottomfrac>>HEIGHTBITS;
            let mut yh = self.bottomfrac >> HEIGHTBITS;
            if yh >= floorclip_x {
                yh = floorclip_x - 1;
            }

            if self.markfloor {
                let mut top = yh + 1;
                let bottom = floorclip_x - 1;
                // doomgeneric: the clip clamp adjusts the LOCAL top —
                // there is no `floorclip[rw_x] = bottom` write (vanilla
                // has one; doomgeneric dropped it).
                if top <= ceilingclip_x {
                    top = ceilingclip_x + 1;
                }
                if top <= bottom {
                    let pl = self.floorplane.expect("markfloor without floorplane");
                    self.visplanes[pl].set_top(rw_x, top as u8);
                    self.visplanes[pl].set_bottom(rw_x, bottom as u8);
                }
            }

            // texturecolumn and lighting are independent of wall tiers
            let mut texturecolumn = 0i32;
            if self.segtextured {
                // C: angle = (rw_centerangle + xtoviewangle[rw_x])
                //        >>ANGLETOFINESHIFT;  (u32, logical shift)
                let angle = self
                    .rw_centerangle
                    .wrapping_add(self.xtoviewangle[rw_x as usize] as u32)
                    >> ANGLETOFINESHIFT;
                // C: texturecolumn = rw_offset-FixedMul(finetangent[angle],
                //    rw_distance); texturecolumn >>= FRACBITS;
                //
                // finetangent has FINEANGLES/2 = 4096 entries (tables.h)
                // but angle spans 0..8191 at shift 19 — the C reads past
                // the table for angle >= 4096. Tangent is pi-periodic, so
                // the wrapped index is the mathematically identical
                // value; the C's OOB bytes are adjacent rodata, and the
                // gate is the witness for whether a visible column ever
                // samples them.
                let tang = crate::tables::FINETANGENT[(angle as usize) & (FINETANGENT_LEN - 1)];
                texturecolumn = self
                    .rw_offset
                    .wrapping_sub(fixed_mul(tang, self.rw_distance));
                texturecolumn >>= FRACBITS;
                // calculate lighting
                // C: index = rw_scale>>LIGHTSCALESHIFT; — fixed_t >>,
                // then the unsigned clamp (a negative rw_scale wraps to a
                // huge index and clamps to the last entry).
                let mut index = (self.rw_scale >> LIGHTSCALESHIFT) as u32;
                if index >= MAXLIGHTSCALE as u32 {
                    index = MAXLIGHTSCALE as u32 - 1;
                }
                // C: dc_colormap = walllights[index];
                self.ds_colormap = self
                    .walllights
                    .get(index as usize)
                    .copied()
                    .unwrap_or(0);
                self.ds_x = rw_x;
                // C: dc_iscale = 0xffffffffu / (unsigned)rw_scale;
                self.ds_iscale = (0xFFFF_FFFFu32 / (self.rw_scale as u32)) as i32;
            }
            // C's else sets texturecolumn = 0 "purely to shut up the
            // compiler" — the port initialises it to 0.

            // draw the wall tiers
            if self.midtexture != 0 {
                // single sided line
                self.ds_yl = yl;
                self.ds_yh = yh;
                self.ds_texturemid = self.rw_midtexturemid;
                self.colfunc_get_column(self.midtexture, texturecolumn);
                self.ceilingclip[rw_x as usize] = self.viewheight as i16;
                self.floorclip[rw_x as usize] = -1;
            } else {
                // two sided line
                if self.toptexture != 0 {
                    // top wall
                    // C: mid = pixhigh>>HEIGHTBITS; pixhigh += pixhighstep;
                    let mut mid = self.pixhigh >> HEIGHTBITS;
                    self.pixhigh = self.pixhigh.wrapping_add(self.pixhighstep);
                    if mid >= floorclip_x {
                        mid = floorclip_x - 1;
                    }
                    if mid >= yl {
                        self.ds_yl = yl;
                        self.ds_yh = mid;
                        self.ds_texturemid = self.rw_toptexturemid;
                        self.colfunc_get_column(self.toptexture, texturecolumn);
                        self.ceilingclip[rw_x as usize] = mid as i16;
                    } else {
                        self.ceilingclip[rw_x as usize] = (yl - 1) as i16;
                    }
                } else {
                    // no top wall
                    if self.markceiling {
                        self.ceilingclip[rw_x as usize] = (yl - 1) as i16;
                    }
                }

                if self.bottomtexture != 0 {
                    // bottom wall
                    let mut mid = (self.pixlow.wrapping_add(HEIGHTUNIT - 1)) >> HEIGHTBITS;
                    self.pixlow = self.pixlow.wrapping_add(self.pixlowstep);
                    // no space above wall? — C re-reads ceilingclip here:
                    // the top tier above may have just written it.
                    let cc = self.ceilingclip[rw_x as usize] as i32;
                    if mid <= cc {
                        mid = cc + 1;
                    }
                    if mid <= yh {
                        self.ds_yl = mid;
                        self.ds_yh = yh;
                        self.ds_texturemid = self.rw_bottomtexturemid;
                        self.colfunc_get_column(self.bottomtexture, texturecolumn);
                        self.floorclip[rw_x as usize] = mid as i16;
                    } else {
                        self.floorclip[rw_x as usize] = (yh + 1) as i16;
                    }
                } else {
                    // no bottom wall
                    if self.markfloor {
                        self.floorclip[rw_x as usize] = (yh + 1) as i16;
                    }
                }

                if self.maskedtexture {
                    // save texturecol for backdrawing of masked mid
                    // texture. The stored offset is biased by -rw_x (M2
                    // convention), so the write indexes openings[(offset
                    // + x)]; fixed_t -> short truncates like the C.
                    let offset = self.drawsegs[self.ds_p]
                        .maskedtexturecol
                        .expect("maskedtexture without maskedtexturecol");
                    let idx = (offset + rw_x) as usize;
                    if idx < self.openings.len() {
                        self.openings[idx] = texturecolumn as i16;
                    }
                }
            }

            // C body-end stepping (r_segs.c:358-360).
            self.rw_scale = self.rw_scale.wrapping_add(self.rw_scalestep);
            self.topfrac = self.topfrac.wrapping_add(self.topstep);
            self.bottomfrac = self.bottomfrac.wrapping_add(self.bottomstep);
            self.rw_x = rw_x + 1;
        }
    }

    /// `R_RenderMaskedSegRange` (r_segs.c:96-180), M4/C3: draws the masked
    /// mid-texture columns of one drawseg range — the wall column a sprite
    /// stands in front of, back-drawn when the seg is nearer than the
    /// sprite (`R_DrawSprite`) or left over at the end of the frame
    /// (`R_DrawMasked`).
    ///
    /// C's globals become engine state (the pattern the seg loop already
    /// uses): `curline`'s seg fields are copied out of the level, the
    /// light-table selection runs as in `r_store_wall_range`, and
    /// `maskedtexturecol` is the biased offset into `Engine::openings`
    /// `R_StoreWallRange` recorded (consumer indexes absolute column x).
    /// Each drawn column is fetched with `R_GetColumn - 3` semantics
    /// ([`Engine::r_get_masked_column`] — the post start) and walked by
    /// [`crate::r_things::r_draw_masked_column_bytes`], then reset to the
    /// C's `SHRT_MAX` sentinel so the frame's leftover pass skips it.
    ///
    /// Divergences (all C-fault paths, unreachable on the gate's frames):
    /// a seg without curline/sidedef/linedef, or a drawseg without
    /// `maskedtexturecol`, returns instead of dereferencing NULL; a
    /// one-sided line's NULL `backsector` falls back to the front sector's
    /// heights (masked mids are two-sided by construction); `dc_iscale`'s
    /// unsigned division guards `spryscale == 0` (C would divide by zero).
    pub fn r_render_masked_seg_range(&mut self, lvl: &Level, dsi: usize, x1: i32, x2: i32) {
        // curline = ds->curline; the seg's load-time fields (r_segs.c:107-110).
        let cur_idx = match self.drawsegs[dsi].curline {
            Some(c) => c,
            None => return,
        };
        let mtc_off = match self.drawsegs[dsi].maskedtexturecol {
            Some(m) => m,
            None => return,
        };
        let (v1, v2, sd_idx, ld_idx, fs_idx, bs_idx) = {
            let seg = &lvl.segs[cur_idx];
            (
                seg.v1,
                seg.v2,
                seg.sidedef,
                seg.linedef,
                seg.frontsector,
                seg.backsector,
            )
        };
        let (sd_mid, sd_rowoffset) = {
            let sd = &lvl.sides[sd_idx.expect("R_RenderMaskedSegRange: seg without sidedef")];
            (sd.midtexture_num, sd.rowoffset)
        };
        let texnum = self.rdata.texturetranslation[sd_mid as usize];
        let linedef_flags = lvl.lines[ld_idx.expect("R_RenderMaskedSegRange: seg without linedef")].flags;
        let fs_idx = fs_idx.expect("R_RenderMaskedSegRange: seg without frontsector");
        let (fs_floor, fs_ceil, fs_light) = {
            let fs = &lvl.sectors[fs_idx];
            (fs.floorheight, fs.ceilingheight, fs.lightlevel)
        };
        // C: backsector is NULL for one-sided lines and would fault here;
        // masked mids are two-sided by construction, so the fallback only
        // keeps the port rendering on malformed maps.
        let (bs_floor, bs_ceil) = match bs_idx {
            Some(b) => (lvl.sectors[b].floorheight, lvl.sectors[b].ceilingheight),
            None => (fs_floor, fs_ceil),
        };

        // Light-table selection (r_segs.c:115-124) — same shape as
        // r_store_wall_range's block.
        let pv1 = &lvl.vertexes[v1];
        let pv2 = &lvl.vertexes[v2];
        let mut lightnum = (fs_light as i32 >> LIGHTSEGSHIFT) + self.extralight;
        if pv1.y == pv2.y {
            lightnum -= 1;
        } else if pv1.x == pv2.x {
            lightnum += 1;
        }
        if lightnum < 0 {
            self.walllights = self.scalelight[0].clone();
        } else if lightnum >= LIGHTLEVELS {
            self.walllights = self.scalelight[(LIGHTLEVELS - 1) as usize].clone();
        } else {
            self.walllights = self.scalelight[lightnum as usize].clone();
        }

        // rw_scalestep / spryscale (r_segs.c:126-128).
        self.rw_scalestep = self.drawsegs[dsi].scalestep;
        let mut spryscale = self.drawsegs[dsi].scale1.wrapping_add(
            (x1 - self.drawsegs[dsi].x1).wrapping_mul(self.rw_scalestep),
        );

        // mfloorclip = ds->sprbottomclip; mceilingclip = ds->sprtopclip
        // (r_segs.c:133-134). C assigns pointers; the port's clip arrays
        // are persistent engine state, so fill them over the drawn range
        // (the masked-column walk reads `mfloorclip[dc_x]` per post).
        let (stopb, stop) = (
            self.drawsegs[dsi].sprbottomclip,
            self.drawsegs[dsi].sprtopclip,
        );
        let vals_b: Vec<Option<i32>> =
            (x1..=x2).map(|x| crate::r_things::spr_clip_value(self, &stopb, x)).collect();
        let vals_t: Vec<Option<i32>> =
            (x1..=x2).map(|x| crate::r_things::spr_clip_value(self, &stop, x)).collect();
        for (k, dc_x) in (x1..=x2).enumerate() {
            if let (Some(slot), Some(v)) = (self.mfloorclip.get_mut(dc_x as usize), vals_b[k]) {
                *slot = v;
            }
            if let (Some(slot), Some(v)) = (self.mceilingclip.get_mut(dc_x as usize), vals_t[k]) {
                *slot = v;
            }
        }

        // dc_texturemid (r_segs.c:139-149).
        let mut dc_texturemid = if linedef_flags & ML_DONTPEGBOTTOM != 0 {
            // Bottom of texture at bottom.
            fs_floor
                .max(bs_floor)
                .wrapping_add(self.rdata.textureheight[texnum as usize])
                .wrapping_sub(self.viewz)
        } else {
            // Top of texture at top.
            fs_ceil.min(bs_ceil).wrapping_sub(self.viewz)
        };
        dc_texturemid = dc_texturemid.wrapping_add(sd_rowoffset);
        self.ds_texturemid = dc_texturemid;
        if let Some(fc) = self.fixedcolormap {
            // C: dc_colormap = fixedcolormap; (r_segs.c:151-152).
            self.ds_colormap = fc;
        }

        for dc_x in x1..=x2 {
            // C: the loop variable IS the dc_x global (mfloorclip[dc_x]
            // reads and the colfunc's draw position hang off it).
            self.ds_x = dc_x;
            self.spryscale = spryscale;
            let mtc = self
                .openings
                .get((mtc_off.wrapping_add(dc_x)).max(0) as usize)
                .copied()
                .unwrap_or(i16::MAX) as i32;
            if mtc != i16::MAX as i32 {
                if self.fixedcolormap.is_none() {
                    // C: index = spryscale>>LIGHTSCALESHIFT, clamped
                    // (r_segs.c:157-161) — unsigned in C, so a negative
                    // spryscale wraps huge and clamps; the u32 mirrors that.
                    let mut index = (spryscale >> LIGHTSCALESHIFT) as u32;
                    if index >= MAXLIGHTSCALE as u32 {
                        index = (MAXLIGHTSCALE - 1) as u32;
                    }
                    self.ds_colormap = self.walllights[index as usize];
                }
                // sprtopscreen / dc_iscale (r_segs.c:163-164). dc_iscale is
                // a vestige the masked walk never reads; the guard stands in
                // for C's unsigned divide-by-zero.
                self.sprtopscreen =
                    self.centeryfrac.wrapping_sub(fixed_mul(self.ds_texturemid, spryscale));
                self.ds_iscale = if spryscale as u32 == 0 {
                    -1
                } else {
                    (0xffff_ffffu32 / spryscale as u32) as i32
                };
                // col = R_GetColumn(texnum, maskedtexturecol[dc_x]) - 3;
                // R_DrawMaskedColumn(col); (r_segs.c:165-166). Copy the post
                // chain out so the walk does not hold a borrow across the
                // mutable column draws.
                let bytes: Vec<u8> = {
                    let col = self.rdata.r_get_masked_column(texnum, mtc, &mut self.wads);
                    match col {
                        crate::r_data::ColumnRef::Lump(b) => b.to_vec(),
                        crate::r_data::ColumnRef::Composite(b) => b.to_vec(),
                    }
                };
                crate::r_things::r_draw_masked_column_bytes(self, &bytes, 0);
                // maskedtexturecol[dc_x] = SHRT_MAX (r_segs.c:167): the
                // frame's leftover pass must skip this column.
                if let Some(slot) = self
                    .openings
                    .get_mut((mtc_off.wrapping_add(dc_x)).max(0) as usize)
                {
                    *slot = i16::MAX;
                }
            }
            spryscale = spryscale.wrapping_add(self.rw_scalestep);
        }
    }
}

/// `HEIGHTBITS`/`HEIGHTUNIT` (r_segs.c:196-197).
const HEIGHTBITS: i32 = 12;
const HEIGHTUNIT: i32 = 1 << HEIGHTBITS;

/// `FINETANGENT.len()` — the mask for the pi-periodic index (see the
/// seg loop's comment on the C's out-of-range reads).
const FINETANGENT_LEN: usize = crate::tables::FINETANGENT.len();