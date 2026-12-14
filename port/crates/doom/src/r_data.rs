//! `r_data.c`: the texture / flat / sprite / colormap caches and the render
//! state the 3D loop reads. `R_InitData` fills the caches from the IWAD;
//! `R_GetColumn` returns one texture column (composite or single-patch);
//! `R_PrecacheLevel` touches every lump a level will draw.
//!
//! The C keeps all of this in file-scope globals; the port keeps it in
//! [`Render`], one field on [`Engine`](crate::engine::Engine). The C's
//! `short** texturecolumnlump` / `unsigned short** texturecolumnofs` /
//! `byte** texturecomposite` are per-texture arrays here as `Vec<Vec<_>>`.

use crate::engine::Engine;
use crate::p_setup::Level;
use crate::w_wad::Wads;

// ---- lump-name constants (r_data.c), null-padded to 8 bytes ----
const TEXTURE1: [u8; 8] = *b"TEXTURE1";
const TEXTURE2: [u8; 8] = *b"TEXTURE2";
const PNAMES: [u8; 8] = *b"PNAMES\0\0";
const COLORMAP: [u8; 8] = *b"COLORMAP";
const F_START: [u8; 8] = *b"F_START\0";
const F_END: [u8; 8] = *b"F_END\0\0\0";
const S_START: [u8; 8] = *b"S_START\0";
const S_END: [u8; 8] = *b"S_END\0\0\0";
const SKY: [u8; 8] = *b"SKY\0\0\0\0\0";

/// The cache tag the C passes; the port's Wads never evicts, so it is inert.
const PU_STATIC: i32 = 0;

/// One patch of a composite texture (`mappatch_t`, r_data.c).
#[derive(Clone, Copy, Debug, Default)]
pub struct MapPatch {
    pub originx: i16,
    pub originy: i16,
    /// The resolved patch lump (after `patchlookup[mpatch->patch - 1]`).
    pub patch: usize,
    pub stepdir: i16,
    pub colormap: i16,
}

/// One texture (`texture_t`, r_data.c). `next` chains the hash table.
#[derive(Clone, Debug, Default)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i32,
    pub height: i32,
    pub index: i32,
    pub next: Option<usize>,
    pub patchcount: i32,
    pub patches: Vec<MapPatch>,
}

/// A draw segment (r_defs.h `drawseg_s`).
#[derive(Clone, Copy, Debug, Default)]
pub struct DrawSeg {
    pub curline: Option<usize>,
    pub x1: i32,
    pub x2: i32,
    pub scale1: i32,
    pub scale2: i32,
    pub scalestep: i32,
    pub silhouette: i32,
    pub bsilheight: i32,
    pub tsilheight: i32,
    pub sprtopclip: Option<usize>,
    pub sprbottomclip: Option<usize>,
    pub maskedtexturecol: Option<i16>,
}

/// A visible sprite (r_defs.h `vissprite_s`).
#[derive(Clone, Copy, Debug, Default)]
pub struct VisSprite {
    pub prev: Option<usize>,
    pub next: Option<usize>,
    pub x1: i32,
    pub x2: i32,
    pub gx: i32,
    pub gy: i32,
    pub gz: i32,
    pub gzt: i32,
    pub startfrac: i32,
    pub scale: i32,
    pub xiscale: i32,
    pub texturemid: i32,
    pub patch: Option<usize>,
    pub colormap: Option<usize>,
    pub mobjflags: i32,
}

/// A visplane (r_defs.h `visplane_t`): `top`/`bottom` are `SCREENWIDTH`
/// longs each, filled by the 3D loop.
#[derive(Clone, Debug, Default)]
pub struct VisPlane {
    pub height: i32,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    pub top: Vec<i32>,
    pub bottom: Vec<i32>,
}

/// The renderer's mutable state.
#[derive(Clone, Debug, Default)]
pub struct Render {
    // ---- texture cache ----
    pub numtextures: i32,
    pub textures: Vec<Texture>,
    pub textures_hashtable: Vec<Option<usize>>,
    pub texturewidthmask: Vec<i32>,
    pub textureheight: Vec<i32>,
    pub texturecompositesize: Vec<i32>,
    /// `texturecolumnlump[tex]`: one `width`-long `i16` array per texture.
    pub texturecolumnlump: Vec<Vec<i16>>,
    /// `texturecolumnofs[tex]`: one `width`-long `u16` array per texture.
    pub texturecolumnofs: Vec<Vec<u16>>,
    /// `texturecomposite[tex]`: the composited block, `compositesize` bytes.
    pub texturecomposite: Vec<Vec<u8>>,
    pub texturetranslation: Vec<i16>,
    // ---- flat / patch / sprite caches ----
    pub firstflat: usize,
    pub lastflat: usize,
    pub numflats: i32,
    pub flattranslation: Vec<i16>,
    pub firstpatch: usize,
    pub lastpatch: usize,
    pub numpatches: i32,
    pub firstspritelump: usize,
    pub lastspritelump: usize,
    pub numspritelumps: i32,
    pub spritewidth: Vec<i32>,
    pub spriteoffset: Vec<i32>,
    pub spritetopoffset: Vec<i32>,
    // ---- colormaps ----
    pub colormaps: Vec<u8>,
    // ---- per-frame draw state (filled by the 3D loop) ----
    pub drawsegs: Vec<DrawSeg>,
    pub clipssegs: Vec<Option<usize>>,
    pub visplanes: Vec<Option<VisPlane>>,
    pub vissprites: Vec<VisSprite>,
    pub numvisplanes: i32,
}

/// Read `SHORT(data[at])`.
#[inline]
fn short(data: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([data[at], data[at + 1]])
}

/// Read `LONG(data[at])`.
#[inline]
fn long(data: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

/// `patch_t` width (`SHORT(patch[0])`).
#[inline]
fn patch_width(data: &[u8]) -> i32 {
    short(data, 0) as i32
}

/// `patch_t` column offset `LONG(columnofs[col])` (columnofs starts at byte 8).
#[inline]
fn patch_column_ofs(data: &[u8], col: i32) -> i32 {
    long(data, 8 + col as usize * 4)
}

/// `strncasecmp(texture->name, name, 8)` (r_data.c): case-insensitive over
/// the 8 bytes, stopping at the first NUL in either string — where C's
/// strncasecmp compares them and requires agreement.
fn name_eq(a: &[u8; 8], b: &[u8; 8]) -> bool {
    for i in 0..8 {
        if a[i] == 0 || b[i] == 0 {
            return a[i] == b[i];
        }
        if a[i].to_ascii_lowercase() != b[i].to_ascii_lowercase() {
            return false;
        }
    }
    true
}

fn name_str(n: &[u8; 8]) -> String {
    let end = n.iter().position(|&c| c == 0).unwrap_or(8);
    String::from_utf8_lossy(&n[..end]).into_owned()
}

impl Engine {
    /// `R_FlatNumForName` (r_data.c): `W_CheckNumForName(name) - firstflat`.
    pub fn r_flat_num_for_name(&self, name: &[u8; 8]) -> i16 {
        let i = self.wads.check_num_for_name(name);
        if i < 0 {
            crate::engine::i_error(&format!("R_FlatNumForName: {} not found", name_str(name)));
        }
        (i as usize).wrapping_sub(self.rd.firstflat) as i16
    }

    /// `R_CheckTextureNumForName` (r_data.c): hash-chain lookup, -1 if absent.
    pub fn r_check_texture_num_for_name(&self, name: &[u8; 8]) -> i32 {
        if name[0] == b'-' {
            return 0;
        }
        let n = self.rd.numtextures.max(0) as u32;
        if n == 0 {
            return -1;
        }
        let h = (Wads::lump_name_hash(name) % n) as usize;
        let mut t = self.rd.textures_hashtable.get(h).copied().flatten();
        while let Some(ti) = t {
            if name_eq(&self.rd.textures[ti].name, name) {
                return ti as i32;
            }
            t = self.rd.textures[ti].next;
        }
        -1
    }

    /// `R_TextureNumForName` (r_data.c): check or `I_Error`.
    pub fn r_texture_num_for_name(&self, name: &[u8; 8]) -> i32 {
        let i = self.r_check_texture_num_for_name(name);
        if i < 0 {
            crate::engine::i_error(&format!("R_TextureNumForName: {} not found", name_str(name)));
        }
        i
    }

    /// `R_InitData` (r_data.c): textures, flats, sprite lumps, colormaps.
    pub fn r_init_data(&mut self) {
        self.r_init_textures();
        self.r_init_flats();
        self.r_init_sprite_lumps();
        self.r_init_colormaps();
    }

    /// `R_InitTextures` (r_data.c).
    fn r_init_textures(&mut self) {
        // PNAMES -> patch lookup table. `nummappatches` is a LONG at offset
        // 0; the 8-byte names start at offset 4 (r_data.c).
        let pnames = self.wads.cache_lump_name(&PNAMES, PU_STATIC);
        let pdata = self.wads.lump_data(pnames).to_vec();
        let numpatches = long(&pdata, 0);
        let mut patchlookup = Vec::with_capacity(numpatches.max(0) as usize);
        for i in 0..numpatches.max(0) as usize {
            let mut nm = [0u8; 8];
            nm.copy_from_slice(&pdata[4 + i * 8..4 + (i + 1) * 8]);
            patchlookup.push(self.wads.check_num_for_name(&nm));
        }

        // TEXTURE1 (+ TEXTURE2): an offset directory. `LONG(data[0])` is the
        // texture count; directory entry k is `LONG(data[4 + 4k])`, a byte
        // offset to a packed `maptexture_t` within the same lump.
        let mut textures: Vec<Texture> = Vec::new();
        for tn in [TEXTURE1, TEXTURE2] {
            let lump = self.wads.check_num_for_name(&tn);
            if lump < 0 {
                continue;
            }
            self.wads.cache_lump_num(lump as usize, PU_STATIC);
            let data = self.wads.lump_data(lump as usize).to_vec();
            let count = long(&data, 0);
            for k in 0..count.max(0) as usize {
                let off = long(&data, 4 + k * 4) as usize;
                // r_data.c: `offset > maxoff` (the lump length) is a bad directory.
                if off > data.len() {
                    crate::engine::i_error("R_InitTextures: bad texture directory");
                }
                // maptexture_t (packed): name[8]@0, masked int@8, width@12,
                // height@14, obsolete int@16, patchcount short@20, patches@22.
                let mut name = [0u8; 8];
                name.copy_from_slice(&data[off..off + 8]);
                let _masked = long(&data, off + 8);
                let width = short(&data, off + 12) as i32;
                let height = short(&data, off + 14) as i32;
                let _obsolete = long(&data, off + 16);
                let patchcount = short(&data, off + 20) as i32;
                // mappatch_t (packed, 10 bytes): originx@0, originy@2,
                // patch@4, stepdir@6, colormap@8.
                let mut patches = Vec::with_capacity(patchcount.max(0) as usize);
                for j in 0..patchcount.max(0) as usize {
                    let po = off + 22 + j * 10;
                    let originx = short(&data, po);
                    let originy = short(&data, po + 2);
                    let pidx = short(&data, po + 4) as i32;
                    let stepdir = short(&data, po + 6);
                    let colormap = short(&data, po + 8);
                    let resolved = patchlookup[pidx as usize];
                    if resolved < 0 {
                        crate::engine::i_error("R_InitTextures: Missing patch in texture");
                    }
                    patches.push(MapPatch {
                        originx,
                        originy,
                        patch: resolved as usize,
                        stepdir,
                        colormap,
                    });
                }
                let index = textures.len() as i32;
                textures.push(Texture {
                    name,
                    width,
                    height,
                    index,
                    next: None,
                    patchcount,
                    patches,
                });
            }
        }

        let nt = textures.len();
        self.rd.numtextures = nt as i32;
        self.rd.textures = textures;
        self.rd.texturewidthmask = vec![0; nt];
        self.rd.textureheight = vec![0; nt];
        self.rd.texturecompositesize = vec![0; nt];
        self.rd.texturetranslation = vec![0; nt];
        self.rd.texturecolumnlump = vec![Vec::new(); nt];
        self.rd.texturecolumnofs = vec![Vec::new(); nt];
        self.rd.texturecomposite = vec![Vec::new(); nt];
        self.rd.textures_hashtable = vec![None; nt.max(1)];

        for i in 0..nt {
            let w = self.rd.textures[i].width;
            // r_data.c: j = 1; while (j*2 <= width) j <<= 1; mask = j-1.
            // (Not "smallest power of two >= width": for width 72 the C mask
            // is 63, and the port must reproduce that, quirk and all.)
            let mut j = 1i32;
            while j * 2 <= w {
                j <<= 1;
            }
            self.rd.texturewidthmask[i] = j - 1;
            self.rd.textureheight[i] = self.rd.textures[i].height << 16;
            self.rd.texturetranslation[i] = i as i16;
            self.rd.texturecolumnlump[i] = vec![0; w.max(0) as usize];
            self.rd.texturecolumnofs[i] = vec![0; w.max(0) as usize];
        }
        self.r_generate_texture_hash_table();
        for i in 0..nt {
            self.r_generate_lookup(i as i32);
        }
    }

    /// `GenerateTextureHashTable` (r_data.c). The C APPENDS each texture to
    /// the end of its hash chain — its comment is explicit: with duplicate
    /// names the first entry in the array must win, so new entries go last.
    fn r_generate_texture_hash_table(&mut self) {
        let n = self.rd.numtextures.max(0) as usize;
        for i in 0..n {
            let h = (Wads::lump_name_hash(&self.rd.textures[i].name) % n.max(1) as u32) as usize;
            self.rd.textures[i].next = None;
            match self.rd.textures_hashtable[h] {
                None => self.rd.textures_hashtable[h] = Some(i),
                Some(mut cur) => {
                    while let Some(nx) = self.rd.textures[cur].next {
                        cur = nx;
                    }
                    self.rd.textures[cur].next = Some(i);
                }
            }
        }
    }

    /// `R_GenerateLookup` (r_data.c).
    fn r_generate_lookup(&mut self, texnum: i32) {
        let ti = texnum as usize;
        self.rd.texturecomposite[ti] = Vec::new();
        self.rd.texturecompositesize[ti] = 0;
        let width = self.rd.textures[ti].width.max(0) as usize;
        let mut collump = vec![0i16; width];
        let mut colofs = vec![0u16; width];
        let mut patchcount = vec![0u8; width];

        for pi in 0..self.rd.textures[ti].patches.len() {
            let p = self.rd.textures[ti].patches[pi];
            self.wads.cache_lump_num(p.patch, PU_STATIC);
            let real = self.wads.lump_data(p.patch);
            let x1 = p.originx as i32;
            let x2 = x1 + patch_width(real);
            let mut x = if x1 < 0 { 0 } else { x1 };
            let x2c = x2.min(self.rd.textures[ti].width);
            while x < x2c {
                let xi = x as usize;
                patchcount[xi] += 1;
                collump[xi] = p.patch as i16;
                colofs[xi] = (patch_column_ofs(real, x - x1) + 3) as u16;
                x += 1;
            }
        }

        for x in 0..width {
            if patchcount[x] == 0 {
                // "column without a patch": the C prints and returns.
                return;
            }
            if patchcount[x] > 1 {
                collump[x] = -1;
                colofs[x] = self.rd.texturecompositesize[ti] as u16;
                // r_data.c: the composite must stay under 64k.
                if self.rd.texturecompositesize[ti] > 0x10000 - self.rd.textures[ti].height {
                    crate::engine::i_error(&format!("R_GenerateLookup: texture {} is >64k", texnum));
                }
                self.rd.texturecompositesize[ti] += self.rd.textures[ti].height;
            }
        }
        self.rd.texturecolumnlump[ti] = collump;
        self.rd.texturecolumnofs[ti] = colofs;
    }

    /// `R_GenerateComposite` (r_data.c).
    fn r_generate_composite(&mut self, texnum: i32) {
        let ti = texnum as usize;
        let height = self.rd.textures[ti].height;
        let size = self.rd.texturecompositesize[ti].max(0) as usize;
        let mut block = vec![0u8; size];
        for pi in 0..self.rd.textures[ti].patches.len() {
            let p = self.rd.textures[ti].patches[pi];
            self.wads.cache_lump_num(p.patch, PU_STATIC);
            let real = self.wads.lump_data(p.patch).to_vec();
            let x1 = p.originx as i32;
            let x2 = x1 + patch_width(&real);
            let mut x = if x1 < 0 { 0 } else { x1 };
            let x2c = x2.min(self.rd.textures[ti].width);
            while x < x2c {
                if self.rd.texturecolumnlump[ti][x as usize] >= 0 {
                    x += 1;
                    continue;
                }
                let col_ofs = patch_column_ofs(&real, x - x1);
                let dest = self.rd.texturecolumnofs[ti][x as usize] as usize;
                self.r_draw_column_in_cache(&real, col_ofs as usize, &mut block, dest, p.originy as i32, height);
                x += 1;
            }
        }
        self.rd.texturecomposite[ti] = block;
    }

    /// `R_DrawColumnInCache` (r_data.c).
    fn r_draw_column_in_cache(
        &mut self,
        patch: &[u8],
        coff: usize,
        cache: &mut Vec<u8>,
        cache_at: usize,
        originy: i32,
        cacheheight: i32,
    ) {
        let mut p = coff;
        loop {
            let topdelta = patch[p] as i32;
            if topdelta == 0xff {
                break;
            }
            let length = patch[p + 1] as i32;
            let source = p + 3;
            let mut position = originy + topdelta;
            let mut count = length;
            if position < 0 {
                count += position;
                position = 0;
            }
            if position + count > cacheheight {
                count = cacheheight - position;
            }
            if count > 0 {
                for k in 0..count {
                    let di = cache_at + position as usize + k as usize;
                    if di < cache.len() {
                        cache[di] = patch[source + k as usize];
                    }
                }
            }
            p += length as usize + 4;
        }
    }

    /// `R_GetColumn` (r_data.c): returns `(lump, ofs)`; `lump = None` means
    /// the bytes live in [`Render::texturecomposite`][ti] at `ofs`.
    pub fn r_get_column(&mut self, tex: i32, col: i32) -> (Option<usize>, usize) {
        let ti = tex as usize;
        let mask = self.rd.texturewidthmask[ti];
        let c = (col & mask) as usize;
        let lump = self.rd.texturecolumnlump[ti][c];
        let ofs = self.rd.texturecolumnofs[ti][c] as usize;
        if lump > 0 {
            return (Some(lump as usize), ofs);
        }
        if self.rd.texturecomposite[ti].is_empty() {
            self.r_generate_composite(tex);
        }
        (None, ofs)
    }

    /// `R_InitFlats` (r_data.c).
    fn r_init_flats(&mut self) {
        self.rd.firstflat = self.wads.get_num_for_name(&F_START) + 1;
        self.rd.lastflat = self.wads.get_num_for_name(&F_END) - 1;
        self.rd.numflats = self.rd.lastflat.wrapping_sub(self.rd.firstflat) as i32 + 1;
        self.rd.flattranslation = vec![0; self.rd.numflats.max(0) as usize];
        for i in 0..self.rd.numflats.max(0) as usize {
            self.rd.flattranslation[i] = i as i16;
        }
    }

    /// `R_InitSpriteLumps` (r_data.c).
    fn r_init_sprite_lumps(&mut self) {
        self.rd.firstspritelump = self.wads.get_num_for_name(&S_START) + 1;
        self.rd.lastspritelump = self.wads.get_num_for_name(&S_END) - 1;
        self.rd.numspritelumps = self.rd.lastspritelump.wrapping_sub(self.rd.firstspritelump) as i32 + 1;
        let n = self.rd.numspritelumps.max(0) as usize;
        self.rd.spritewidth = vec![0; n];
        self.rd.spriteoffset = vec![0; n];
        self.rd.spritetopoffset = vec![0; n];
        for i in 0..n {
            let lump = self.rd.firstspritelump + i;
            self.wads.cache_lump_num(lump, PU_STATIC);
            let data = self.wads.lump_data(lump);
            let width = short(data, 0) as i32;
            let leftoffset = short(data, 4) as i32;
            let topoffset = short(data, 6) as i32;
            self.rd.spritewidth[i] = width << 16;
            self.rd.spriteoffset[i] = leftoffset << 16;
            self.rd.spritetopoffset[i] = topoffset << 16;
        }
    }

    /// `R_InitColormaps` (r_data.c).
    fn r_init_colormaps(&mut self) {
        let lump = self.wads.cache_lump_name(&COLORMAP, PU_STATIC);
        let len = self.wads.lump_length(lump).max(0) as usize;
        self.rd.colormaps = self.wads.lump_data(lump)[..len].to_vec();
    }

    /// `R_PrecacheLevel` (r_data.c): touch every lump the level draws. The
    /// port's Wads never evicts, so this is an optimisation; the sprite walk
    /// is skipped (the port has no spritedef table yet) and the flat/texture
    /// walks are kept for parity.
    pub fn r_precache_level(&mut self, lvl: &Level) {
        // r_data.c: precaching is skipped entirely during demo playback.
        if self.demoplayback {
            return;
        }
        for s in &lvl.sectors {
            let fi = self.rd.firstflat + s.floorpic as usize;
            self.wads.cache_lump_num(fi, PU_STATIC);
            let ci = self.rd.firstflat + s.ceilingpic as usize;
            self.wads.cache_lump_num(ci, PU_STATIC);
        }
        for side in &lvl.sides {
            for tn in [&side.toptexture, &side.midtexture, &side.bottomtexture] {
                let t = self.r_check_texture_num_for_name(tn);
                if t >= 0 {
                    self.r_precache_texture(t as usize);
                }
            }
        }
        let sky = self.r_texture_num_for_name(&SKY);
        self.r_precache_texture(sky as usize);
    }

    /// Precache all columns of one texture (forces composite generation).
    fn r_precache_texture(&mut self, ti: usize) {
        let width = self.rd.textures[ti].width;
        for c in 0..width {
            let _ = self.r_get_column(ti as i32, c);
        }
    }
}
