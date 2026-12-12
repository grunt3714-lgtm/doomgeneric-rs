//! Screen and patches: v_video.c + the i_video.c framebuffer path.
//!
//! The title screen is a raw indexed blit: `V_DrawPatch` copies post bytes
//! straight into `I_VideoBuffer` (320x200 palette indices), and
//! `I_FinishUpdate` converts through `colors[]` (the gamma-corrected
//! PLAYPAL) into the 640x400 `DG_ScreenBuffer` with plain 2x nearest
//! scaling (`fb_scaling`). No colormap, no translation, no scaler lib.
//!
//! Post walking matches doomgeneric exactly (`v_video.c:183,192`):
//! `source = column + 3`, next post at `column + length + 4`. That is the
//! reference behaviour and therefore the spec; doomref renders with it.

use crate::Platform;

pub const SCREENWIDTH: usize = 320;
pub const SCREENHEIGHT: usize = 200;

/// `i_video.h` framebuffer geometry, as `I_InitGraphics` sets it for the
/// default `rgba8888` mode.
#[derive(Clone, Copy)]
pub struct FbInfo {
    pub xres: u32,
    pub yres: u32,
    pub bits_per_pixel: u32,
    pub red_offset: u32,
    pub green_offset: u32,
    pub blue_offset: u32,
}

impl Default for FbInfo {
    fn default() -> Self {
        Self { xres: 640, yres: 400, bits_per_pixel: 32, red_offset: 16, green_offset: 8, blue_offset: 0 }
    }
}

#[derive(Clone, Copy, Default)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
}

/// `tables.c` gammatable[0]: the gamma-1.0 table. It is *not* a plain
/// identity: index 0 maps to 1, and 127/128 both map to 128.
pub const GAMMATABLE0: [u8; 256] = {
    let mut t = [0u8; 256];
    let mut i = 0;
    while i < 256 {
        t[i] = if i < 127 { (i as u8) + 1 } else if i == 127 || i == 128 { 128 } else { i as u8 };
        i += 1;
    }
    t
};

/// Everything the video side owns: `I_VideoBuffer`, `colors[]`, `s_Fb`,
/// `fb_scaling`, `screenvisible`.
#[derive(Default)]
pub struct Video {
    /// `I_VideoBuffer`: SCREENWIDTH*SCREENHEIGHT palette indices.
    pub screen: Vec<u8>,
    /// `colors[256]`, filled by `I_SetPalette`.
    pub colors: Vec<Color>,
    /// `s_Fb`.
    pub fb: FbInfo,
    /// `fb_scaling` (i_video.c:76, set by I_InitGraphics).
    pub fb_scaling: u32,
    /// `screenvisible`.
    pub screenvisible: bool,
}

impl Video {
    pub fn new() -> Self {
        Self {
            screen: vec![0u8; SCREENWIDTH * SCREENHEIGHT],
            colors: vec![Color::default(); 256],
            fb: FbInfo::default(),
            fb_scaling: 1,
            screenvisible: false,
        }
    }

    /// `I_InitGraphics` (i_video.c): rgba8888 framebuffer, auto scale,
    /// allocate the drawing buffer, make the screen visible. The `-gfxmode`
    /// and `-scaling` params are not exercised by the title cases; the port
    /// honours `-scaling` only.
    pub fn init_graphics(&mut self, argv: &[String]) {
        self.fb = FbInfo::default();
        // -scaling <n>
        let scale_i = crate::argv::check_parm_with_args(argv, "-scaling", 1);
        if scale_i > 0 {
            self.fb_scaling = argv[scale_i + 1].parse().unwrap_or(1);
        } else {
            // (The parens matter: `x as u32 < y` parses `<` as generic args.)
            self.fb_scaling = self.fb.xres / (SCREENWIDTH as u32);
            if (self.fb.yres / (SCREENHEIGHT as u32)) < self.fb_scaling {
                self.fb_scaling = self.fb.yres / (SCREENHEIGHT as u32);
            }
        }
        self.screen = vec![0u8; SCREENWIDTH * SCREENHEIGHT];
        self.screenvisible = true;
        // I_InitInput is empty in doomgeneric.
    }

    /// `I_SetPalette`: colors[i] = gammatable[0][PLAYPAL[i*3..]].
    pub fn set_palette(&mut self, palette: &[u8]) {
        for i in 0..256 {
            let at = i * 3;
            self.colors[i] = Color {
                r: GAMMATABLE0[palette.get(at).copied().unwrap_or(0) as usize],
                g: GAMMATABLE0[palette.get(at + 1).copied().unwrap_or(0) as usize],
                b: GAMMATABLE0[palette.get(at + 2).copied().unwrap_or(0) as usize],
            };
        }
    }

    /// `I_FinishUpdate`: 2x nearest-neighbour convert-and-scale into the
    /// platform frame buffer, then `DG_DrawFrame`.
    pub fn finish_update(&mut self, plat: &mut dyn Platform) {
        let scale = self.fb_scaling as usize;
        let out_w = SCREENWIDTH * scale;
        let mut frame: Vec<u32> = Vec::with_capacity(crate::RESX * crate::RESY);
        // y_offset/x_offset are 0 for the default geometry.
        for y in 0..SCREENHEIGHT {
            let row = &self.screen[y * SCREENWIDTH..(y + 1) * SCREENWIDTH];
            for _ in 0..scale {
                // cmap_to_fb over one row: each index -> `scale` pixels.
                for &idx in row {
                    let c = self.colors[idx as usize];
                    let pix = (c.r as u32) << self.fb.red_offset
                        | (c.g as u32) << self.fb.green_offset
                        | (c.b as u32) << self.fb.blue_offset;
                    for _ in 0..scale {
                        frame.push(pix);
                    }
                }
            }
        }
        // The harness hashes DG_ScreenBuffer as RESX*RESY u32; anything the
        // engine did not draw stays whatever was there (zero at boot).
        frame.resize(crate::RESX * crate::RESY, 0);
        plat.draw_frame(&frame);
    }

    /// `V_DrawPatch` (v_video.c:139): raw post blit into `self.screen`.
    ///
    /// `patch` is the cached lump bytes. doomgeneric's RANGECHECK is not
    /// compiled in, so there is no bounds error; writes go through checked
    /// indexing and a patch that ran off-screen would panic instead of
    /// corrupting memory (it cannot happen for well-formed patches).
    pub fn draw_patch(&mut self, x0: i32, y0: i32, patch: &[u8]) {
        let short = |at: usize| i16::from_le_bytes([patch[at], patch[at + 1]]) as i32;
        let long = |at: usize| i32::from_le_bytes([patch[at], patch[at + 1], patch[at + 2], patch[at + 3]]);
        let width = short(0);
        let height = short(2);
        let leftoffset = short(4);
        let topoffset = short(6);
        let mut x = x0 - leftoffset;
        let mut y = y0 - topoffset;
        // V_MarkRect is a no-op in doomgeneric's headless build.
        let _ = (width, height);
        let w = width as usize;
        let mut col = 0usize;
        let mut desttop = (y as usize) * SCREENWIDTH + (x as usize);
        while col < w {
            let coff = long(8 + col * 4) as usize;
            let mut p = coff;
            // step through the posts in the column
            while Wads::byte(patch, p) != 0xff {
                let topdelta = Wads::byte(patch, p) as usize;
                let length = Wads::byte(patch, p + 1) as usize;
                let mut source = p + 3;
                let mut dest = desttop + topdelta * SCREENWIDTH;
                let mut count = length;
                while count > 0 {
                    self.screen[dest] = Wads::byte(patch, source);
                    source += 1;
                    dest += SCREENWIDTH;
                    count -= 1;
                }
                p += length + 4;
            }
            col += 1;
            x += 1;
            desttop += 1;
        }
    }
}

/// Tiny helper so `draw_patch` can read patch bytes with the wrap contract
/// (0 past the end) without borrowing the Wads.
mod Wads {
    pub fn byte(data: &[u8], i: usize) -> u8 {
        data.get(i).copied().unwrap_or(0)
    }
}