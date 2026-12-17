//! `r_draw.c`: the four pixel drawers — [`Engine::r_draw_column`] /
//! [`Engine::r_draw_column_low`] (wall columns) and [`Engine::r_draw_span`] /
//! [`Engine::r_draw_span_low`] (plane spans) — plus `R_InitBuffer`'s window
//! geometry ([`Engine::r_init_buffer`]).
//!
//! These are doomgeneric's modified variants, not vanilla's: `columnofs[i]`
//! is `viewwindowx + i` (a plain byte index), `viewwindowy` is 0 for a
//! full-width window, and `R_DrawSpan` uses the packed position/step
//! arithmetic. The `#if 0` unrolled loops are dead in the C and not ported;
//! the fuzz / translated-column drawers belong to M4 (sprites / status bar).
//!
//! ## The framebuffer model
//!
//! C reaches pixels through `ylookup[y] + columnofs[x]` pointers, where
//! `ylookup[i] = I_VideoBuffer + (i+viewwindowy)*SCREENWIDTH` (filled only
//! for rows `0..viewheight`) and `columnofs[i] = viewwindowx + i`. The port
//! computes the same byte offsets arithmetically — identical values, no
//! tables. `I_VideoBuffer` is a 320x200 zone block and the port's screen is
//! exactly that size: a write outside it lands in C's zone slack —
//! unobservable — so the port DROPS out-of-range writes (never clamps: the
//! offset itself is the faithful quantity, and clamping would move the
//! write into the visible screen).
//!
//! ## Source and colormap bytes
//!
//! C's `dc_source` is a `byte*` into a texture column; the port copies the
//! resolved column into `dc_column` at the call site (same bytes, no
//! lifetime tangle). Out-of-range reads answer 0 — the port's `wrap_z_zone`
//! convention (`Wads::lump_byte`), the same one M2's flat caching uses. The
//! COLORMAP lump is read at `dc_colormap + byte`, the offset the light
//! tables store (`level*256`; `fixedcolormap` is
//! `player->fixedcolormap*256*sizeof(lighttable_t)` = `*256` because
//! `lighttable_t` is `byte`, r_defs.h:298).
//!
//! Inside the drawer loops only disjoint FIELD borrows are taken
//! (`self.dc_column`, `self.wads`, `&mut self.video.screen`) — an
//! `&self`-wide method call there would conflict with the held screen
//! borrow, which is why the reads are inlined.

use crate::engine::Engine;
use crate::r_main::{SCREENHEIGHT, SCREENWIDTH};

/// `SBARHEIGHT` (r_draw.c:45).
pub const SBARHEIGHT: i32 = 32;

impl Engine {
    /// `R_InitBuffer` (r_draw.c:776-801), called by `R_ExecuteSetViewSize`
    /// with `scaledviewwidth` and `viewheight`. `columnofs` is filled
    /// linearly (`viewwindowx + i`) in the C, so the drawers compute it
    /// inline; `ylookup` has no analogue (see the module doc).
    pub fn r_init_buffer(&mut self, width: i32, height: i32) {
        self.viewwindowx = (SCREENWIDTH - width) >> 1;
        // C: viewwindowy = 0 when the window is the full screen width —
        // the harness always is (setblocks=10 -> scaledviewwidth=320).
        self.viewwindowy = if width == SCREENWIDTH {
            0
        } else {
            (SCREENHEIGHT - SBARHEIGHT - height) >> 1
        };
    }

    /// C: `ylookup[y] + columnofs[x]` — the screen byte offset, or `None`
    /// when the write would leave the 320x200 screen (C lands in zone
    /// slack; the port drops it — see the module doc).
    #[inline]
    fn fb_offset(&self, y: i32, x: i32) -> Option<usize> {
        let off = (y + self.viewwindowy)
            .wrapping_mul(SCREENWIDTH)
            .wrapping_add(self.viewwindowx)
            .wrapping_add(x);
        usize::try_from(off)
            .ok()
            .filter(|o| *o < self.video.screen.len())
    }

    /// `R_DrawColumn` (r_draw.c:102-145), the active variant.
    ///
    /// ```c
    /// count = dc_yh - dc_yl;              // < 0 -> return
    /// fracstep = dc_iscale;
    /// frac = dc_texturemid + (dc_yl-centery)*fracstep;   // plain multiply
    /// dest = ylookup[dc_yl] + columnofs[dc_x];
    /// do {
    ///     *dest = dc_colormap[dc_source[(frac>>FRACBITS)&127]];
    ///     dest += SCREENWIDTH;
    ///     frac += fracstep;
    /// } while (count--);
    /// ```
    pub fn r_draw_column(&mut self) {
        let count = self.ds_yh.wrapping_sub(self.ds_yl);
        if count < 0 {
            return;
        }
        let fracstep = self.ds_iscale;
        let mut frac = self
            .ds_texturemid
            .wrapping_add((self.ds_yl.wrapping_sub(self.centery)).wrapping_mul(fracstep));
        let base = self.fb_offset(self.ds_yl, self.ds_x);
        let colormaps = self.rdata.colormaps;
        let cm_off = self.ds_colormap;
        let screen = &mut self.video.screen;
        // do { ... } while (count--): runs count+1 times for count >= 0.
        let mut k = count;
        let mut row = 0i32;
        loop {
            let idx = ((frac >> 16) & 127) as usize;
            // C: dc_source[idx] — the column slice runs to the end of its
            // owning buffer exactly like the C pointer; past the end 0.
            let px = self.dc_column.get(idx).copied().unwrap_or(0);
            if let (Some(base), Some(lump)) = (base, colormaps) {
                let data = self.wads.lump_data(lump);
                let v = data
                    .get(cm_off.wrapping_add(px as i32) as usize)
                    .copied()
                    .unwrap_or(0);
                let off = base.wrapping_add((row * SCREENWIDTH) as usize);
                if let Some(o) = usize::try_from(off).ok().filter(|o| *o < screen.len()) {
                    screen[o] = v;
                }
            }
            let old = k;
            k = k.wrapping_sub(1);
            frac = frac.wrapping_add(fracstep);
            row += 1;
            if old == 0 {
                break;
            }
        }
    }

    /// `R_DrawColumnLow` (r_draw.c:208-251): blocky mode — the same pixel
    /// written to screen columns `2*x` and `2*x+1`. Never runs in the
    /// harness (detailLevel = 0), ported for faithfulness.
    ///
    /// C indexes `columnofs[2*dc_x]` / `columnofs[2*dc_x+1]`, past the
    /// `width`-entry table for `dc_x >= width/2` — out-of-bounds reads of
    /// adjacent memory in the C; the port applies the same linear formula
    /// (`viewwindowx + x`) the in-bounds entries use.
    pub fn r_draw_column_low(&mut self) {
        let count = self.ds_yh.wrapping_sub(self.ds_yl);
        if count < 0 {
            return;
        }
        let fracstep = self.ds_iscale;
        let mut frac = self
            .ds_texturemid
            .wrapping_add((self.ds_yl.wrapping_sub(self.centery)).wrapping_mul(fracstep));
        let x = self.ds_x.wrapping_mul(2);
        let o1 = self.fb_offset(self.ds_yl, x);
        let o2 = self.fb_offset(self.ds_yl, x.wrapping_add(1));
        let colormaps = self.rdata.colormaps;
        let cm_off = self.ds_colormap;
        let screen = &mut self.video.screen;
        let mut k = count;
        let mut row = 0i32;
        loop {
            let idx = ((frac >> 16) & 127) as usize;
            let px = self.dc_column.get(idx).copied().unwrap_or(0);
            if let Some(lump) = colormaps {
                let data = self.wads.lump_data(lump);
                let v = data
                    .get(cm_off.wrapping_add(px as i32) as usize)
                    .copied()
                    .unwrap_or(0);
                for o in [o1, o2].into_iter().flatten() {
                    let off = o.wrapping_add((row * SCREENWIDTH) as usize);
                    if let Some(off) = usize::try_from(off).ok().filter(|o| *o < screen.len()) {
                        screen[off] = v;
                    }
                }
            }
            let old = k;
            k = k.wrapping_sub(1);
            frac = frac.wrapping_add(fracstep);
            row += 1;
            if old == 0 {
                break;
            }
        }
    }

    /// `R_DrawSpan` (r_draw.c:590-639), the active variant.
    ///
    /// The packed position/step walk: x in the top 16 bits, y in the
    /// bottom 16; each step takes one pixel along the span
    /// (`count = ds_x2 - ds_x1` — NOT +1, the C's own off-by-one that
    /// `R_MakeSpans` makes harmless: spans always satisfy `x2 >= x1`).
    pub fn r_draw_span(&mut self) {
        let position = ((self.ds_xfrac.wrapping_shl(10) as u32) & 0xffff_0000)
            | ((self.ds_yfrac >> 6) as u32 & 0x0000_ffff);
        let step = ((self.ds_xstep.wrapping_shl(10) as u32) & 0xffff_0000)
            | ((self.ds_ystep >> 6) as u32 & 0x0000_ffff);
        let count = self.ds_x2.wrapping_sub(self.ds_x1);
        let base = self.fb_offset(self.ds_y, self.ds_x1);
        let flat = self.ds_source;
        let colormaps = self.rdata.colormaps;
        let cm_off = self.ds_colormap;
        let screen = &mut self.video.screen;
        let mut position = position;
        // do { ... } while (count--): runs count+1 times (count >= 0 from
        // R_MakeSpans; a negative count would wrap like the C's).
        let mut k = count;
        let mut i = 0usize;
        loop {
            let ytemp = (position >> 4) & 0x0fc0;
            let xtemp = position >> 26;
            let spot = (xtemp | ytemp) as usize;
            if let (Some(base), Some(flat_l), Some(cm_l)) = (base, flat, colormaps) {
                // Flats are 64x64 = 4096 bytes; spot is at most 0x0fc0|0x3f.
                let px = self.wads.lump_data(flat_l).get(spot).copied().unwrap_or(0);
                let data = self.wads.lump_data(cm_l);
                let v = data
                    .get(cm_off.wrapping_add(px as i32) as usize)
                    .copied()
                    .unwrap_or(0);
                let off = base.wrapping_add(i);
                if let Some(o) = usize::try_from(off).ok().filter(|o| *o < screen.len()) {
                    screen[o] = v;
                }
            }
            position = position.wrapping_add(step);
            let old = k;
            k = k.wrapping_sub(1);
            i += 1;
            if old == 0 {
                break;
            }
        }
    }

    /// `R_DrawSpanLow` (r_draw.c:719-767): blocky mode — the same pixel
    /// written twice per step (screen columns `2*x1+2i`, `2*x1+2i+1`).
    /// The C mutates `ds_x1`/`ds_x2` (globals) before the loop; nothing
    /// reads them afterwards, so the port keeps the doubling local.
    pub fn r_draw_span_low(&mut self) {
        let position = ((self.ds_xfrac.wrapping_shl(10) as u32) & 0xffff_0000)
            | ((self.ds_yfrac >> 6) as u32 & 0x0000_ffff);
        let step = ((self.ds_xstep.wrapping_shl(10) as u32) & 0xffff_0000)
            | ((self.ds_ystep >> 6) as u32 & 0x0000_ffff);
        let count = self.ds_x2.wrapping_sub(self.ds_x1);
        let x1 = self.ds_x1.wrapping_mul(2);
        let base = self.fb_offset(self.ds_y, x1);
        let flat = self.ds_source;
        let colormaps = self.rdata.colormaps;
        let cm_off = self.ds_colormap;
        let screen = &mut self.video.screen;
        let mut position = position;
        let mut k = count;
        let mut i = 0usize;
        loop {
            let ytemp = (position >> 4) & 0x0fc0;
            let xtemp = position >> 26;
            let spot = (xtemp | ytemp) as usize;
            if let (Some(base), Some(flat_l), Some(cm_l)) = (base, flat, colormaps) {
                let px = self.wads.lump_data(flat_l).get(spot).copied().unwrap_or(0);
                let data = self.wads.lump_data(cm_l);
                let v = data
                    .get(cm_off.wrapping_add(px as i32) as usize)
                    .copied()
                    .unwrap_or(0);
                for d in [0usize, 1] {
                    let off = base.wrapping_add(i.wrapping_mul(2).wrapping_add(d));
                    if let Some(o) = usize::try_from(off).ok().filter(|o| *o < screen.len()) {
                        screen[o] = v;
                    }
                }
            }
            position = position.wrapping_add(step);
            let old = k;
            k = k.wrapping_sub(1);
            i += 1;
            if old == 0 {
                break;
            }
        }
    }
}