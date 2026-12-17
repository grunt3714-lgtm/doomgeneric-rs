//! `r_plane.c` — the visplane machinery of the software renderer
//! (task 1908, milestone M2).
//!
//! A *visplane* is one (height, picnum, lightlevel) triple with a per-
//! column top/bottom mark: the BSP traversal accumulates every subsector
//! face into shared visplanes ([`Engine::r_find_plane`]), the wall
//! renderer splits them at seg boundaries ([`Engine::r_check_plane`],
//! called from `r_segs.rs`), and [`Engine::r_draw_planes`] walks the
//! finished planes left-to-right, turning each run of marked columns into
//! spans via [`Engine::r_make_spans`] / [`Engine::r_map_plane`].
//!
//! M3 (task 1908) wires the drawers: `R_MapPlane`'s `spanfunc()` calls
//! `r_draw.rs`' `R_DrawSpan` / `R_DrawSpanLow`, and `R_DrawPlanes`' sky
//! path resolves `R_GetColumn` into `dc_column` and calls `R_DrawColumn` /
//! `R_DrawColumnLow`. The wall-column `colfunc` call lands with
//! `R_RenderSegLoop` (M3, r_segs.rs).
//!
//! C keeps every symbol here as a file-scope global (r_plane.c:37-86);
//! the port's convention is `Engine` fields, declared in engine.rs under
//! "renderer plane/span state (task 1908 M2)".

use crate::engine::Engine;
use crate::m_fixed::{fixed_div, fixed_mul};
use crate::r_main::{SCREENHEIGHT, SCREENWIDTH};
use crate::tables_math::{finesine, finecosine, ANGLETOFINESHIFT};

/// `MAXVISPLANES` (r_plane.c:44).
pub const MAXVISPLANES: usize = 128;
/// `MAXOPENINGS` (r_plane.c:52): SCREENWIDTH*64.
pub const MAXOPENINGS: usize = SCREENWIDTH as usize * 64;
/// `LIGHTLEVELS` (r_main.h:61).
pub const LIGHTLEVELS: i32 = 16;
/// `LIGHTSEGSHIFT` (r_main.h:62).
pub const LIGHTSEGSHIFT: i32 = 4;
/// `MAXLIGHTSCALE` (r_main.h:64).
pub const MAXLIGHTSCALE: i32 = 48;
/// `LIGHTSCALESHIFT` (r_main.h:65).
pub const LIGHTSCALESHIFT: i32 = 12;
/// `MAXLIGHTZ` (r_main.h:66).
pub const MAXLIGHTZ: i32 = 128;
/// `LIGHTZSHIFT` (r_main.h:67).
pub const LIGHTZSHIFT: i32 = 20;
/// `NUMCOLORMAPS` (r_main.h:79).
pub const NUMCOLORMAPS: i32 = 32;
/// `ANGLETOSKYSHIFT` (r_sky.h:29).
pub const ANGLETOSKYSHIFT: i32 = 22;
/// `DISTMAP` (r_main.c:608).
pub const DISTMAP: i32 = 2;

//
// visplane_t byte layout (r_defs.h:443-449 and r_plane.c:431-441).
//
// The C struct is  { int height; int picnum; int lightlevel; int minx;
// int maxx; byte pad1; byte top[320]; byte pad2; byte pad3;
// byte bottom[320]; byte pad4; }.  The pads exist so the sentinel writes
// `top[maxx+1]` / `top[minx-1]` (r_plane.c:431-432) and the reads
// `top/bottom[x-1]` / `bottom[x]` at the plane edges (r_plane.c:436-441)
// land in a byte instead of running off the struct: `top[-1]` is pad1,
// `top[320]` is pad2, `bottom[-1]` is pad3, `bottom[320]` is pad4.
// `top`/`bottom` are BYTES, so the empty marker 0xff is the value 255
// and the `!= 0xff` comparisons are exact.
//
// The port models the payload as one byte array with the same offsets,
// so the C pointer arithmetic maps 1:1 onto [`VisPlane::top`] /
// [`VisPlane::bottom`] (x is -1..=320 for top, 0..=320 for bottom).
//
const VP_PAD1: usize = 0;
const VP_TOP: usize = 1; // top[i] -> bytes[1 + i]
const VP_PAD2: usize = VP_TOP + SCREENWIDTH as usize; // 321
const VP_PAD3: usize = VP_PAD2 + 1; // 322
const VP_BOTTOM: usize = VP_PAD3 + 1; // 323
const VP_PAD4: usize = VP_BOTTOM + SCREENWIDTH as usize; // 643
/// Total payload size: pad1 + top[320] + pad2 + pad3 + bottom[320] + pad4.
pub const VISPLANE_PAYLOAD: usize = VP_PAD4 + 1; // 644

/// `visplane_t` (r_defs.h:443). The five ints are real fields; the
/// pad/top/bottom payload is [`VISPLANE_PAYLOAD`] bytes at the C layout.
#[derive(Clone)]
pub struct VisPlane {
    /// `height` (fixed_t): the plane's world height.
    pub height: i32,
    /// `picnum`: flat index; `skyflatnum` marks the sky plane.
    pub picnum: i32,
    /// `lightlevel`: the sector's light level at find time.
    pub lightlevel: i32,
    /// `minx` / `maxx`: the marked column range; empty is
    /// `minx = SCREENWIDTH, maxx = -1` (set by `R_FindPlane`).
    pub minx: i32,
    pub maxx: i32,
    /// pad1, top[320], pad2, pad3, bottom[320], pad4 — see the module
    /// comment for the offset map.
    pub payload: [u8; VISPLANE_PAYLOAD],
}

impl VisPlane {
    /// C's static zero-initialisation: every byte 0. `R_FindPlane` /
    /// `R_CheckPlane` memset `top` to 0xff when they allocate a plane;
    /// `bottom` is never reset (faithful: C leaves stale bottoms too).
    pub fn new() -> Self {
        Self {
            height: 0,
            picnum: 0,
            lightlevel: 0,
            minx: 0,
            maxx: 0,
            payload: [0; VISPLANE_PAYLOAD],
        }
    }

    /// `pl->top[x]` for x in -1..=320 (x = -1 reads pad1, 320 reads
    /// pad2). Returns the raw byte; the empty marker is 0xff.
    #[inline]
    pub fn top(&self, x: i32) -> u8 {
        debug_assert!((-1..=SCREENWIDTH).contains(&x));
        self.payload[VP_TOP + x as usize]
    }

    /// `pl->top[x] = v` — same range as [`VisPlane::top`].
    #[inline]
    pub fn set_top(&mut self, x: i32, v: u8) {
        debug_assert!((-1..=SCREENWIDTH).contains(&x));
        self.payload[VP_TOP + x as usize] = v;
    }

    /// `pl->bottom[x]` for x in -1..=320 (x = -1 reads pad3, 320 reads
    /// pad4).
    #[inline]
    pub fn bottom(&self, x: i32) -> u8 {
        debug_assert!((-1..=SCREENWIDTH).contains(&x));
        self.payload[VP_BOTTOM + x as usize]
    }

    /// `pl->bottom[x] = v` — same range as [`VisPlane::bottom`].
    #[inline]
    pub fn set_bottom(&mut self, x: i32, v: u8) {
        debug_assert!((-1..=SCREENWIDTH).contains(&x));
        self.payload[VP_BOTTOM + x as usize] = v;
    }

    /// `memset (pl->top, 0xff, sizeof (pl->top))` (r_plane.c:249, 314):
    /// the 320 top bytes only — the pads are NOT memset, faithful to C.
    pub fn memset_top_empty(&mut self) {
        for b in self.payload.iter_mut().take(VP_TOP + SCREENWIDTH as usize) {
            *b = 0xff;
        }
    }
}

impl Default for VisPlane {
    fn default() -> Self {
        Self::new()
    }
}

impl Engine {
    /// Allocate the plane globals once (C's statics are zero-initialised
    /// at load). Called from `r_execute_set_view_size` (which fills
    /// yslope/distscale) and lazily from the per-frame paths.
    pub fn r_planes_alloc_once(&mut self) {
        if self.visplanes.is_empty() {
            self.visplanes = vec![VisPlane::new(); MAXVISPLANES];
            self.openings = vec![0; MAXOPENINGS];
            self.floorclip = vec![0; SCREENWIDTH as usize];
            self.ceilingclip = vec![0; SCREENWIDTH as usize];
            self.spanstart = vec![0; SCREENHEIGHT as usize];
            self.spanstop = vec![0; SCREENHEIGHT as usize];
            self.yslope = vec![0; SCREENHEIGHT as usize];
            self.distscale = vec![0; SCREENWIDTH as usize];
            self.cachedheight = vec![0; SCREENHEIGHT as usize];
            self.cacheddistance = vec![0; SCREENHEIGHT as usize];
            self.cachedxstep = vec![0; SCREENHEIGHT as usize];
            self.cachedystep = vec![0; SCREENHEIGHT as usize];
        }
    }

    /// `R_ClearPlanes` (r_plane.c:178-202). At the beginning of each
    /// frame: reset the per-column clips, the visplane/opening cursors
    /// and `cachedheight`, then compute the two base scales.
    ///
    /// Note the loop bound is `viewwidth`, not SCREENWIDTH — columns
    /// beyond it keep their previous values, exactly as in C (whose
    /// statics are only ever written inside the same bound).
    pub fn r_clear_planes(&mut self) {
        self.r_planes_alloc_once();

        // opening / clipping determination
        for i in 0..self.viewwidth {
            self.floorclip[i as usize] = self.viewheight as i16;
            self.ceilingclip[i as usize] = -1;
        }

        self.lastvisplane = 0;
        self.lastopening = 0;

        // texture calculation
        for v in self.cachedheight.iter_mut() {
            *v = 0;
        }

        // left to right mapping
        // C: angle = (viewangle-ANG90)>>ANGLETOFINESHIFT; (angle_t wrap)
        let angle = (self.viewangle as u32)
            .wrapping_sub(crate::tables_math::ANG90)
            >> ANGLETOFINESHIFT;
        // scale will be unit scale at SCREENWIDTH/2 distance
        self.basexscale = fixed_div(finecosine(angle as i32), self.centerxfrac);
        self.baseyscale = -fixed_div(finesine(angle as i32), self.centerxfrac);
    }

    /// `R_FindPlane` (r_plane.c:210-252): find (or allocate) the visplane
    /// for a (height, picnum, lightlevel) triple. Sky planes collapse to
    /// (0, skyflatnum, 0) so all sky shares one plane. Returns the level
    /// index into `visplanes`.
    pub fn r_find_plane(&mut self, height: i32, picnum: i32, lightlevel: i32) -> usize {
        self.r_planes_alloc_once();

        let mut height = height;
        let mut lightlevel = lightlevel;
        if picnum == self.skyflatnum {
            // all skys map together
            height = 0;
            lightlevel = 0;
        }

        // C scans [visplanes, lastvisplane) for a match.
        for i in 0..self.lastvisplane {
            if height == self.visplanes[i].height
                && picnum == self.visplanes[i].picnum
                && lightlevel == self.visplanes[i].lightlevel
            {
                return i;
            }
        }

        if self.lastvisplane == MAXVISPLANES {
            // C: I_Error ("R_FindPlane: no more visplanes") — the port's
            // equivalent of the C exit is a panic; the message is kept.
            panic!("R_FindPlane: no more visplanes");
        }

        let check = self.lastvisplane;
        self.lastvisplane += 1;

        let pl = &mut self.visplanes[check];
        pl.height = height;
        pl.picnum = picnum;
        pl.lightlevel = lightlevel;
        pl.minx = SCREENWIDTH;
        pl.maxx = -1;
        pl.memset_top_empty();

        check
    }

    /// `R_CheckPlane` (r_plane.c:258-317): extend `pl` over
    /// [start, stop]; if the intersection is unmarked the same plane is
    /// returned (widened to the union), otherwise a NEW plane for the
    /// intersection is allocated and its index returned. `pl` keeps the
    /// difference. Caller stores the result back into floorplane /
    /// ceilingplane.
    ///
    /// C has no MAXVISPLANES check on this path (a full table would write
    /// out of bounds); the port panics instead — unreachable on valid
    /// maps, where the seg loop keeps plane counts far below 128.
    pub fn r_check_plane(&mut self, pl: usize, start: i32, stop: i32) -> usize {
        self.r_planes_alloc_once();
        let (mut intrl, mut unionl, mut intrh, mut unionh);

        if start < self.visplanes[pl].minx {
            intrl = self.visplanes[pl].minx;
            unionl = start;
        } else {
            unionl = self.visplanes[pl].minx;
            intrl = start;
        }

        if stop > self.visplanes[pl].maxx {
            intrh = self.visplanes[pl].maxx;
            unionh = stop;
        } else {
            unionh = self.visplanes[pl].maxx;
            intrh = stop;
        }

        // Is the intersection [intrl, intrh] already marked?
        let mut x = intrl;
        while x <= intrh {
            if self.visplanes[pl].top(x) != 0xff {
                break;
            }
            x += 1;
        }

        if x > intrh {
            // use the same one
            self.visplanes[pl].minx = unionl;
            self.visplanes[pl].maxx = unionh;
            return pl;
        }

        // make a new visplane for the intersection
        if self.lastvisplane >= MAXVISPLANES {
            panic!("R_CheckPlane: no more visplanes");
        }
        let (h, p, l) = {
            let src = &self.visplanes[pl];
            (src.height, src.picnum, src.lightlevel)
        };
        {
            let last = &mut self.visplanes[self.lastvisplane];
            last.height = h;
            last.picnum = p;
            last.lightlevel = l;
        }

        let new = self.lastvisplane;
        self.lastvisplane += 1;

        let np = &mut self.visplanes[new];
        np.minx = start;
        np.maxx = stop;
        np.memset_top_empty();

        new
    }

    /// `R_MakeSpans` (r_plane.c:323-352): walk the column boundary at
    /// `x`, ending the spans that stop here and starting the ones that
    /// begin, using the `spanstart` per-row cursor.
    pub fn r_make_spans(&mut self, x: i32, t1: i32, b1: i32, t2: i32, b2: i32) {
        let mut t1 = t1;
        let mut b1 = b1;
        let mut t2 = t2;
        let mut b2 = b2;

        while t1 < t2 && t1 <= b1 {
            let s = self.spanstart[t1 as usize];
            self.r_map_plane(t1, s, x - 1);
            t1 += 1;
        }
        while b1 > b2 && b1 >= t1 {
            let s = self.spanstart[b1 as usize];
            self.r_map_plane(b1, s, x - 1);
            b1 -= 1;
        }

        while t2 < t1 && t2 <= b2 {
            self.spanstart[t2 as usize] = x;
            t2 += 1;
        }
        while b2 > b1 && b2 >= t2 {
            self.spanstart[b2 as usize] = x;
            b2 -= 1;
        }
    }

    /// `R_MapPlane` (r_plane.c:113-171): the BASIC PRIMITIVE — project
    /// one horizontal span of a plane at row `y` from column `x1` to
    /// `x2` into the span drawer's state (`ds_*`).
    ///
    /// Uses the globals planeheight, ds_source, basexscale, baseyscale,
    /// viewx, viewy (the C comment at r_plane.c:103-110).
    ///
    /// M2: the arithmetic is complete and faithful; the final
    /// `spanfunc()` call is a stub until M3 ports `R_DrawSpan`
    /// (r_draw.c). The RANGECHECK block (r_plane.c:124-132) is not
    /// compiled in the C build either and is omitted.
    pub fn r_map_plane(&mut self, y: i32, x1: i32, x2: i32) {
        let yu = y as usize;
        let distance;

        if self.planeheight != self.cachedheight[yu] {
            self.cachedheight[yu] = self.planeheight;
            distance = fixed_mul(self.planeheight, self.yslope[yu]);
            self.cacheddistance[yu] = distance;
            self.cachedxstep[yu] = fixed_mul(distance, self.basexscale);
            self.cachedystep[yu] = fixed_mul(distance, self.baseyscale);
            self.ds_xstep = self.cachedxstep[yu];
            self.ds_ystep = self.cachedystep[yu];
        } else {
            distance = self.cacheddistance[yu];
            self.ds_xstep = self.cachedxstep[yu];
            self.ds_ystep = self.cachedystep[yu];
        }

        let length = fixed_mul(distance, self.distscale[x1 as usize]);
        // C: angle = (viewangle + xtoviewangle[x1])>>ANGLETOFINESHIFT;
        // (unsigned wrap, logical shift)
        let angle = ((self.viewangle as u32)
            .wrapping_add(self.xtoviewangle[x1 as usize] as u32))
            >> ANGLETOFINESHIFT;
        self.ds_xfrac = self
            .viewx
            .wrapping_add(fixed_mul(finecosine(angle as i32), length));
        self.ds_yfrac = self
            .viewy
            .wrapping_neg()
            .wrapping_sub(fixed_mul(finesine(angle as i32), length));

        if let Some(fcm) = self.fixedcolormap {
            self.ds_colormap = fcm;
        } else {
            let mut index = (distance >> LIGHTZSHIFT) as u32;
            if index >= MAXLIGHTZ as u32 {
                index = (MAXLIGHTZ - 1) as u32;
            }
            // C: ds_colormap = planezlight[index]; — a pointer into the
            // COLORMAP lump. The port stores the byte offset; the row is
            // selected by `planezlight`.
            self.ds_colormap = match self.planezlight {
                Some(row) => self.zlight[row][index as usize],
                None => 0,
            };
        }

        self.ds_y = y;
        self.ds_x1 = x1;
        self.ds_x2 = x2;

        // high or low detail (r_plane.c:169-170): spanfunc() — the port
        // resolves the variant at the call site (r_main.c:698-711 assigns
        // R_DrawSpan / R_DrawSpanLow by detailshift; detailLevel defaults
        // to 0, m_menu.c:77).
        if self.detailshift == 0 {
            self.r_draw_span();
        } else {
            self.r_draw_span_low();
        }
    }

    /// `R_DrawPlanes` (r_plane.c:360-446): at the end of each frame,
    /// walk the visplanes and emit their spans. Sky planes go through
    /// the column path (per-column angle → texture column); regular
    /// flats go through [`Engine::r_make_spans`].
    ///
    /// M3: the drawers are wired (`spanfunc` / the sky `colfunc`);
    /// top/bottom marks arrive with `R_RenderSegLoop` (M3, r_segs.rs).
    /// The RANGECHECK overflow block (r_plane.c:369-381) is not compiled
    /// in the C build and is omitted.
    pub fn r_draw_planes(&mut self) {
        for pi in 0..self.lastvisplane {
            // Copy the plane's scalars out first: the sky path below
            // re-borrows rdata/wads for R_GetColumn, and the flat path
            // writes through `self`.
            let (minx, maxx, picnum, height, lightlevel) = {
                let pl = &self.visplanes[pi];
                (pl.minx, pl.maxx, pl.picnum, pl.height, pl.lightlevel)
            };

            if minx > maxx {
                continue;
            }

            // sky flat
            if picnum == self.skyflatnum {
                self.ds_iscale_sky();
                // Sky is always drawn full bright, i.e. colormaps[0] is
                // used. Because of this hack, sky is not affected by
                // INVUL inverse mapping.
                self.ds_colormap = 0; // C: dc_colormap = colormaps (base)
                self.ds_texturemid_sky();
                for x in minx..=maxx {
                    let yl = self.visplanes[pi].top(x) as i32;
                    let yh = self.visplanes[pi].bottom(x) as i32;

                    if yl <= yh {
                        // C: angle = (viewangle + xtoviewangle[x])
                        //        >>ANGLETOSKYSHIFT;
                        let angle = ((self.viewangle as u32)
                            .wrapping_add(self.xtoviewangle[x as usize] as u32))
                            >> ANGLETOSKYSHIFT;
                        // C: dc_yl = yl; dc_yh = yh; dc_x = x;
                        self.ds_yl = yl;
                        self.ds_yh = yh;
                        self.ds_x = x;
                        // C: dc_source = R_GetColumn (skytexture, angle);
                        // colfunc ();
                        self.colfunc_get_column(self.skytexture, angle as i32);
                    }
                }
                continue;
            }

            // regular flat
            let lumpnum =
                (self.rdata.firstflat + self.rdata.flattranslation[picnum as usize]) as usize;
            // C: ds_source = W_CacheLumpNum(lumpnum, PU_STATIC);
            self.wads.cache_lump_num(lumpnum, crate::w_wad::PU_STATIC);
            self.ds_source = Some(lumpnum);

            self.planeheight = (height - self.viewz).abs();
            let mut light = (lightlevel >> LIGHTSEGSHIFT) + self.extralight;

            if light >= LIGHTLEVELS {
                light = LIGHTLEVELS - 1;
            }

            if light < 0 {
                light = 0;
            }

            self.planezlight = Some(light as usize);

            // Sentinel the span walk's edge reads (r_plane.c:431-432);
            // these are the pad bytes of the C struct.
            self.visplanes[pi].set_top(maxx + 1, 0xff);
            self.visplanes[pi].set_top(minx - 1, 0xff);

            let stop = maxx + 1;

            for x in minx..=stop {
                let (t1, b1, t2, b2) = {
                    let pl = &self.visplanes[pi];
                    (
                        pl.top(x - 1) as i32,
                        pl.bottom(x - 1) as i32,
                        pl.top(x) as i32,
                        pl.bottom(x) as i32,
                    )
                };
                self.r_make_spans(x, t1, b1, t2, b2);
            }

            // C: W_ReleaseLumpNum(lumpnum);
            self.wads.release_lump_num(lumpnum);
        }
    }

    /// The sky path's `dc_iscale = pspriteiscale>>detailshift`
    /// (r_plane.c:392). M3's column drawer consumes `ds_*`; M2 keeps the
    /// assignment so the state matches C frame for frame.
    #[inline]
    fn ds_iscale_sky(&mut self) {
        // C: dc_iscale = pspriteiscale>>detailshift (r_plane.c:397).
        self.ds_iscale = self.pspriteiscale >> self.detailshift;
    }

    /// The sky path's `dc_texturemid = skytexturemid` (r_plane.c:399).
    #[inline]
    fn ds_texturemid_sky(&mut self) {
        // C: dc_texturemid = skytexturemid (r_plane.c:399).
        self.ds_texturemid = self.skytexturemid;
    }
}