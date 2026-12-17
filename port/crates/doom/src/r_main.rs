//! `r_main.c`: the view-setup globals and the geometry helpers the renderer
//! and the gameplay code share — `R_PointOnSide`, `R_PointToAngle`/`2`,
//! `R_PointToDist`, `R_PointInSubsector`, `R_SetupFrame`, and the
//! `R_SetViewSize` / `R_ExecuteSetViewSize` window math.
//!
//! The per-frame rendering (`R_RenderBSPNode`, sprite/flat drawing) is a
//! later task; [`Engine::r_render_player_view`] runs `R_SetupFrame` and stops.

use crate::engine::Engine;
use crate::m_fixed::{fixed_div, fixed_mul};
use crate::p_setup::{Level, FRACUNIT, NF_SUBSECTOR};
use crate::tables::FINETANGENT;
use crate::tables_math::{
    finesine, finecosine, slope_div, ANG90, ANG180, ANG270, ANGLETOFINESHIFT, FINEANGLES, FINEMASK,
};

/// `FIELDOFVIEW` (r_main.c).
pub const FIELDOFVIEW: i32 = 2048;
/// `SCREENWIDTH` / `SCREENHEIGHT` (i_video.h:27-28): the PLAY-FIELD size —
/// not the platform framebuffer (640x400; `video.rs` 2x-nearest-scales the
/// 320x200 screen into it). These were 640/400 here, which doubled
/// `viewwidth`/`viewheight`/`viewwindow*` and oversize-d the `xtoviewangle`
/// table; latent until task 1908 (M1) made them live.
pub const SCREENWIDTH: i32 = 320;
pub const SCREENHEIGHT: i32 = 200;

impl Engine {
    /// `R_PointOnSide` (r_main.c): 0 = front, 1 = back of a node dividing line.
    pub fn r_point_on_side(&self, lvl: &Level, x: i32, y: i32, node: &crate::p_setup::Node) -> i32 {
        if node.dx == 0 {
            if x <= node.x {
                return (node.dy > 0) as i32;
            }
            return (node.dy < 0) as i32;
        }
        if node.dy == 0 {
            if y <= node.y {
                return (node.dx < 0) as i32;
            }
            return (node.dx > 0) as i32;
        }
        let dx = x.wrapping_sub(node.x);
        let dy = y.wrapping_sub(node.y);
        if (node.dy ^ node.dx ^ dx ^ dy) & i32::MIN != 0 {
            if (node.dy ^ dx) & i32::MIN != 0 {
                return 1;
            }
            return 0;
        }
        let left = fixed_mul(node.dy >> 16, dx);
        let right = fixed_mul(dy, node.dx >> 16);
        if right < left {
            0
        } else {
            1
        }
    }

    /// `R_PointOnSegSide` (r_main.c:199-229): 0 = front, 1 = back of a
    /// seg's line — the sprite-occlusion test R_DrawSprite runs per
    /// screen column. Same shape as `R_PointOnSide` above, but the
    /// endpoints come from the seg's two vertices (`line->v1/v2` in the
    /// C, `Seg::v1/v2` indices into `Level::vertexes` here).
    pub fn r_point_on_seg_side(&self, lvl: &Level, x: i32, y: i32, seg: &crate::p_setup::Seg) -> i32 {
        let pv1 = &lvl.vertexes[seg.v1];
        let pv2 = &lvl.vertexes[seg.v2];
        let lx = pv1.x;
        let ly = pv1.y;
        let ldx = pv2.x.wrapping_sub(lx);
        let ldy = pv2.y.wrapping_sub(ly);
        if ldx == 0 {
            if x <= lx {
                return (ldy > 0) as i32;
            }
            return (ldy < 0) as i32;
        }
        if ldy == 0 {
            if y <= ly {
                return (ldx < 0) as i32;
            }
            return (ldx > 0) as i32;
        }
        let dx = x.wrapping_sub(lx);
        let dy = y.wrapping_sub(ly);
        if (ldy ^ ldx ^ dx ^ dy) & i32::MIN != 0 {
            if (ldy ^ dx) & i32::MIN != 0 {
                return 1;
            }
            return 0;
        }
        let left = fixed_mul(ldy >> 16, dx);
        let right = fixed_mul(dy, ldx >> 16);
        if right < left {
            0
        } else {
            1
        }
    }

    /// `R_PointInSubsector` (r_main.c): BSP-descent to the containing subsector.
    pub fn r_point_in_subsector(&self, lvl: &Level, x: i32, y: i32) -> u32 {
        if lvl.nodes.is_empty() {
            return 0;
        }
        let mut nodenum = (lvl.nodes.len() as u32).wrapping_sub(1);
        while nodenum & NF_SUBSECTOR as u32 == 0 {
            let node = &lvl.nodes[nodenum as usize];
            let side = self.r_point_on_side(lvl, x, y, node);
            nodenum = node.children[side as usize] as u32;
        }
        nodenum & !NF_SUBSECTOR as u32
    }

    /// `R_PointToAngle` (r_main.c): the angle from the view origin to (x, y).
    /// Eight octants, each returning a `tantoangle[SlopeDiv(..)]` arc-tangent
    /// LUT value; all arithmetic wraps in angle_t (u32), exactly as the C.
    pub fn r_point_to_angle(&self, x: i32, y: i32) -> u32 {
        let ta = |i: u32| crate::tables::TANTOANGLE[i as usize];
        let mut x = x.wrapping_sub(self.viewx);
        let mut y = y.wrapping_sub(self.viewy);
        if x == 0 && y == 0 {
            return 0;
        }
        if x >= 0 {
            // x >= 0
            if y >= 0 {
                // y >= 0
                if x > y {
                    // octant 0
                    return ta(slope_div(y as u32, x as u32));
                } else {
                    // octant 1
                    return ANG90.wrapping_sub(1).wrapping_sub(ta(slope_div(x as u32, y as u32)));
                }
            } else {
                // y < 0
                y = y.wrapping_neg();
                if x > y {
                    // octant 8
                    return ta(slope_div(y as u32, x as u32)).wrapping_neg();
                } else {
                    // octant 7
                    return ANG270.wrapping_add(ta(slope_div(x as u32, y as u32)));
                }
            }
        } else {
            // x < 0
            x = x.wrapping_neg();
            if y >= 0 {
                // y >= 0
                if x > y {
                    // octant 3
                    return ANG180.wrapping_sub(1).wrapping_sub(ta(slope_div(y as u32, x as u32)));
                } else {
                    // octant 2
                    return ANG90.wrapping_add(ta(slope_div(x as u32, y as u32)));
                }
            } else {
                // y < 0
                y = y.wrapping_neg();
                if x > y {
                    // octant 4
                    return ANG180.wrapping_add(ta(slope_div(y as u32, x as u32)));
                } else {
                    // octant 5
                    return ANG270.wrapping_sub(1).wrapping_sub(ta(slope_div(x as u32, y as u32)));
                }
            }
        }
    }

    /// `R_PointToAngle2` (r_main.c).
    pub fn r_point_to_angle2(&mut self, x1: i32, y1: i32, x2: i32, y2: i32) -> u32 {
        self.viewx = x1;
        self.viewy = y1;
        crate::tables_math::point_to_angle2(x1, y1, x2, y2)
    }

    /// `R_PointToDist` (r_main.c).
    pub fn r_point_to_dist(&self, x: i32, y: i32) -> i32 {
        let mut dx = x.wrapping_sub(self.viewx).wrapping_abs();
        let mut dy = y.wrapping_sub(self.viewy).wrapping_abs();
        if dy > dx {
            std::mem::swap(&mut dx, &mut dy);
        }
        let frac = if dx != 0 { fixed_div(dy, dx) } else { 0 };
        // C (r_main.c:408): tantoangle[frac>>DBITS] with DBITS =
        // FRACBITS-SLOPEBITS = 16-11 = 5 — the full 2049-entry table.
        // Shifting by SLOPEBITS (11) instead indexes only the first 33
        // entries and skews every R_PointToDist result (and every scale
        // derived from rw_distance via R_ScaleFromGlobalAngle's den).
        let angle = ((crate::tables::TANTOANGLE[(frac >> 5) as usize] as u32) + ANG90) >> 19;
        fixed_div(dx, finesine(angle as i32))
    }

    /// `R_InitTextureMapping` (r_main.c:538-608): the view-angle <-> screen-x
    /// tables. `viewwidth` must be set first (R_ExecuteSetViewSize) — the
    /// clamps and the `xtoviewangle` scan are in play-field columns.
    pub fn r_init_texture_mapping(&mut self) {
        let focallength =
            fixed_div(self.centerxfrac, FINETANGENT[(FINEANGLES / 4 + FIELDOFVIEW / 2) as usize]);
        self.viewangletox.resize((FINEANGLES / 2) as usize, 0);
        self.xtoviewangle.resize((SCREENWIDTH + 1) as usize, 0);

        // Fill viewangletox: the screen column each fine angle maps to,
        // clamped to [-1, viewwidth+1] (r_main.c:556-573).
        for i in 0..(FINEANGLES / 2) as usize {
            let fine = FINETANGENT[i];
            let t;
            if fine > 2 * FRACUNIT {
                t = -1;
            } else if fine < -(2 * FRACUNIT) {
                t = self.viewwidth + 1;
            } else {
                let tmp = fixed_mul(fine, focallength);
                // C: (centerxfrac - t + FRACUNIT-1) >> FRACBITS — the
                // arithmetic shift on a negative fixed is intentional.
                let mut v = (self.centerxfrac - tmp + FRACUNIT - 1) >> FRACBITS_SHIFT;
                if v < -1 {
                    v = -1;
                }
                if v > self.viewwidth + 1 {
                    v = self.viewwidth + 1;
                }
                t = v;
            }
            self.viewangletox[i] = t;
        }

        // xtoviewangle[x] = the fine angle of the first column that is <= x.
        // The scan runs BEFORE the fencepost fixup below — order matters.
        for x in 0..=(self.viewwidth as usize) {
            let mut i = 0usize;
            while self.viewangletox[i] > x as i32 {
                i += 1;
            }
            // C: (i<<ANGLETOFINESHIFT)-ANG90 — wraps in angle_t.
            self.xtoviewangle[x] = ((i as i32) << 19).wrapping_sub(ANG90 as i32);
        }

        // Take out the fencepost cases (r_main.c:592-601). C computes `t`
        // twice in this loop and never reads it — dead; only the fixup
        // matters, and it is ported.
        for i in 0..(FINEANGLES / 2) as usize {
            if self.viewangletox[i] == -1 {
                self.viewangletox[i] = 0;
            } else if self.viewangletox[i] == self.viewwidth + 1 {
                self.viewangletox[i] = self.viewwidth;
            }
        }

        self.clipangle = self.xtoviewangle[0];
    }

    /// `R_SetViewSize` (r_main.c).
    pub fn r_set_view_size(&mut self, blocks: i32, detail: i32) {
        self.setsizeneeded = true;
        self.setblocks = blocks;
        self.setdetail = detail;
    }

    /// `R_ExecuteSetViewSize` (r_main.c): the window geometry.
    pub fn r_execute_set_view_size(&mut self) {
        self.setsizeneeded = false;
        if self.setblocks == 11 {
            self.scaledviewwidth = SCREENWIDTH;
            self.viewheight = SCREENHEIGHT;
        } else {
            self.scaledviewwidth = self.setblocks * 32;
            self.viewheight = (self.setblocks * 168 / 10) & !7;
        }
        self.detailshift = self.setdetail;
        self.viewwidth = self.scaledviewwidth >> self.detailshift;
        self.centery = self.viewheight / 2;
        self.centerx = self.viewwidth / 2;
        self.centerxfrac = self.centerx << 16;
        self.centeryfrac = self.centery << 16;
        self.projection = self.centerxfrac;
        // C r_main.c:713: R_InitBuffer (scaledviewwidth, viewheight) sets
        // viewwindowx/viewwindowy. The port had its own formula here
        // ((SCREENHEIGHT-viewheight)/2 = 16 for setblocks=10); doomgeneric's
        // R_InitBuffer answers 0 for a full-width window — latent until M3
        // made the drawers live (same class as M1's missing r_set_view_size).
        self.r_init_buffer(self.scaledviewwidth, self.viewheight);
        self.r_init_texture_mapping();

        // C r_main.c:698-711 assigns the colfunc/spanfunc pointer set
        // here (Normal vs Low by detailshift). The port resolves the
        // variant at the call sites instead; the drawer itself lands with
        // M3 (r_draw.c). detailLevel defaults to 0 (m_menu.c:77), so the
        // harness always runs the Normal variants.

        // C r_main.c:717-719 psprite scales follow; the C calls
        // R_InitBuffer here — the port runs it above, before
        // R_InitTextureMapping, matching the C's order (r_main.c:713).

        // psprite scales (r_main.c:717-719)
        self.pspriteiscale = FRACUNIT * SCREENWIDTH / self.viewwidth;
        self.pspritescale = FRACUNIT * self.viewwidth / SCREENWIDTH;

        // thing clipping (r_main.c:721-723): C fills
        // screenheightarray[i] = viewheight and hands out pointers to it;
        // the port's SprClip enum carries the same information as a tag
        // (M1), but R_DrawPlayerSprites (r_things.c:756) assigns the array
        // to mfloorclip, so it must hold C's value.
        for slot in self.rdata.screenheightarray.iter_mut() {
            *slot = self.viewheight as i16;
        }

        // planes (r_main.c:725-737)
        self.r_planes_alloc_once();
        for i in 0..self.viewheight {
            let mut dy = ((i - self.viewheight / 2) << 16) + FRACUNIT / 2;
            dy = dy.abs();
            self.yslope[i as usize] =
                fixed_div(((self.viewwidth << self.detailshift) / 2) * FRACUNIT, dy);
        }

        for i in 0..self.viewwidth {
            let cosadj =
                finecosine((self.xtoviewangle[i as usize] >> ANGLETOFINESHIFT) as i32).abs();
            self.distscale[i as usize] = fixed_div(FRACUNIT, cosadj);
        }

        // Calculate the light levels to use for each level / scale
        // combination (r_main.c:739-756). C stores `colormaps + level*256`
        // pointers; the port stores the byte offset into the cached
        // COLORMAP lump (the draw layer adds the base).
        for i in 0..crate::r_plane::LIGHTLEVELS {
            let startmap = ((crate::r_plane::LIGHTLEVELS - 1 - i) * 2)
                * crate::r_plane::NUMCOLORMAPS
                / crate::r_plane::LIGHTLEVELS;
            let row: Vec<i32> = (0..crate::r_plane::MAXLIGHTSCALE)
                .map(|j| {
                    let mut level = startmap
                        - j * SCREENWIDTH / (self.viewwidth << self.detailshift)
                        / crate::r_plane::DISTMAP;
                    if level < 0 {
                        level = 0;
                    }
                    if level >= crate::r_plane::NUMCOLORMAPS {
                        level = crate::r_plane::NUMCOLORMAPS - 1;
                    }
                    level * 256
                })
                .collect();
            if i as usize >= self.scalelight.len() {
                self.scalelight.resize((i + 1) as usize, Vec::new());
            }
            self.scalelight[i as usize] = row;
        }
    }

    /// `R_InitLightTables` (r_main.c:610-638): only the zlight table —
    /// scalelight changes with the view size and is built by
    /// [`Engine::r_execute_set_view_size`]. C stores `colormaps + level*
    /// 256` pointers; the port stores the byte offset into the cached
    /// COLORMAP lump, which is address-independent pure arithmetic.
    pub fn r_init_light_tables(&mut self) {
        use crate::r_plane::{DISTMAP, LIGHTLEVELS, LIGHTZSHIFT, MAXLIGHTZ, NUMCOLORMAPS};
        let mut zlight = Vec::with_capacity(LIGHTLEVELS as usize);
        for i in 0..LIGHTLEVELS {
            let startmap = ((LIGHTLEVELS - 1 - i) * 2) * NUMCOLORMAPS / LIGHTLEVELS;
            let mut row = Vec::with_capacity(MAXLIGHTZ as usize);
            for j in 0..MAXLIGHTZ {
                let scale = fixed_div((SCREENWIDTH / 2 * FRACUNIT), (j + 1) << LIGHTZSHIFT)
                    >> crate::r_plane::LIGHTSCALESHIFT;
                let mut level = startmap - scale / DISTMAP;
                if level < 0 {
                    level = 0;
                }
                if level >= NUMCOLORMAPS {
                    level = NUMCOLORMAPS - 1;
                }
                row.push(level * 256);
            }
            zlight.push(row);
        }
        self.zlight = zlight;
    }

    /// `R_SetupFrame` (r_main.c): latch the view globals for a player.
    pub fn r_setup_frame(&mut self, player: u32) {
        self.viewplayer = Some(player);
        let mo = self.players[player as usize].mo.unwrap() as u32;
        self.viewx = self.thinkers[mo as usize].x;
        self.viewy = self.thinkers[mo as usize].y;
        self.viewangle = self.thinkers[mo as usize].angle.wrapping_add(self.viewangleoffset);
        self.viewz = self.players[player as usize].viewz;
        // C: extralight = player->extralight; (r_main.c:843) — consumed by
        // the M3 light-table block.
        self.extralight = self.players[player as usize].extralight;
        self.viewsin = finesine((self.viewangle >> 19) as i32);
        self.viewcos = finecosine((self.viewangle >> 19) as i32);
        self.framecount += 1;
        self.validcount += 1;
        // C: sscount = 0; (r_main.c:850) — subsectors visited this frame.
        self.sscount = 0;
        // C r_main.c:852-865: the invulnerability/infrared fixedcolormap
        // override. sizeof(lighttable_t) is 1 (r_defs.h:298 — it is a
        // byte), so the offset is player->fixedcolormap*256 into the
        // COLORMAP lump; walllights then points at the fixed row for every
        // scale index. INVERSECOLORMAP (32) lands one past the 8192-byte
        // lump — C reads zone slack there, the port's drawer answers 0
        // (r_draw.rs module doc).
        let pfcm = self.players[player as usize].fixedcolormap;
        if pfcm != 0 {
            let off = pfcm.wrapping_mul(256);
            self.fixedcolormap = Some(off);
            self.scalelightfixed = vec![off; crate::r_plane::MAXLIGHTSCALE as usize];
            self.walllights = self.scalelightfixed.clone();
        } else {
            self.fixedcolormap = None;
        }
    }

    /// `R_RenderPlayerView` (r_main.c:863-891): the per-frame renderer
    /// entry. M1 (task 1908): setup + the BSP traversal that BUILDS the
    /// clip/draw lists; `R_ClearPlanes`/`R_ClearSprites` (M2/M4),
    /// `R_DrawPlanes` (M2) and `R_DrawMasked` (M4) land with their
    /// milestones. The C's four `NetUpdate()` calls are kept — in the
    /// harness the clock only moves in sleeps, so they are state no-ops.
    pub fn r_render_player_view(&mut self, lvl: &mut Level, player: u32) {
        // Find view origin.
        self.r_setup_frame(player);

        // Clear buffers.
        self.r_clear_clip_segs();
        self.r_clear_draw_segs();
        self.r_clear_planes();
        self.r_clear_sprites();

        // check for new console commands.
        self.net_update();

        // The head node is the last node output.
        self.r_render_bsp_node(lvl, lvl.nodes.len() as i32 - 1);

        // Check for new console commands.
        self.net_update();

        self.r_draw_planes();

        // Check for new console commands.
        self.net_update();

        self.r_draw_masked(lvl);

        // Check for new console commands.
        self.net_update();
    }

    /// `R_ScaleFromGlobalAngle` (r_main.c:449-478): the scale factor for a
    /// column at a global view angle. `rw_normalangle`/`rw_distance` are
    /// the segcalc state `R_StoreWallRange` leaves behind.
    pub fn r_scale_from_global_angle(&self, visangle: u32) -> i32 {
        let anglea = ANG90.wrapping_add(visangle.wrapping_sub(self.viewangle as u32));
        let angleb = ANG90.wrapping_add(visangle.wrapping_sub(self.rw_normalangle));
        let sinea = finesine((anglea >> 19) as i32);
        let sineb = finesine((angleb >> 19) as i32);
        let num = fixed_mul(self.projection, sineb) << self.detailshift;
        let den = fixed_mul(self.rw_distance, sinea);
        let mut scale;
        if den > num >> 16 {
            scale = fixed_div(num, den);
            if scale > 64 * FRACUNIT {
                scale = 64 * FRACUNIT;
            } else if scale < 256 {
                scale = 256;
            }
        } else {
            scale = 64 * FRACUNIT;
        }
        scale
    }
}

/// `FRACBITS` shift used by `R_InitTextureMapping`.
const FRACBITS_SHIFT: i32 = 16;