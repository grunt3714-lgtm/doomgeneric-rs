//! `r_data.c`: the refresh module's data I/O and caching — `R_InitData` and
//! the caches it builds for the (not-yet-ported) renderer.
//!
//! `R_InitData` (r_data.c:712) locates every lump the renderer will use:
//!  - `R_InitTextures` composes `TEXTURE1`/`TEXTURE2` against `PNAMES` into a
//!    texture list and, per texture, a column directory (`texturecolumnlump` /
//!    `texturecolumnofs`) plus the composite bookkeeping
//!    (`texturecompositesize` / `texturewidthmask` / `textureheight`);
//!  - `R_InitFlats` locates the flat range (`F_START`+1 .. `F_END`-1) and its
//!    translation table;
//!  - `R_InitSpriteLumps` reads the width/offset header of every sprite lump
//!    (`S_START`+1 .. `S_END`-1) so rendering need not cache the whole patch;
//!  - `R_InitColormaps` caches the `COLORMAP` light table.
//!
//! The render working state the renderer lane consumes (`drawsegs`,
//! `vissprites`, `visplanes`, the clip arrays) is declared here too so the
//! state exists; it stays zeroed until tasks 1906-1908 port the drawing code.
//!
//! Nothing in this module is read by the game simulation or the state hash
//! yet, so running it leaves every trace line unchanged (the title trace and
//! the `diff-demo-video` divergence both stay as they were).

use crate::p_setup::{FRACBITS, FRACUNIT};
use crate::r_main::SCREENWIDTH;
use crate::w_wad::{Wads, PU_CACHE, PU_STATIC};

/// `MAXDRAWSEGS` (r_defs.h).
pub const MAXDRAWSEGS: usize = 256;
/// `MAXVISSPRITES` (r_things.h).
pub const MAXVISSPRITES: usize = 128;
/// `MAXVISPLANES` (r_plane.c).
pub const MAXVISPLANES: usize = 128;
/// `SCREENWIDTH` as an array length.
const SW: usize = SCREENWIDTH as usize;

/// Little-endian `short` at `at`, 0 past the end (the `SHORT` macro on x86;
/// the `wrap_z_zone` contract answers 0 for out-of-range reads).
fn short_at(data: &[u8], at: usize) -> i16 {
    i16::from_le_bytes([
        *data.get(at).unwrap_or(&0),
        *data.get(at + 1).unwrap_or(&0),
    ])
}

/// Little-endian `int` at `at`, 0 past the end (the `LONG` macro).
fn long_at(data: &[u8], at: usize) -> i32 {
    i32::from_le_bytes([
        *data.get(at).unwrap_or(&0),
        *data.get(at + 1).unwrap_or(&0),
        *data.get(at + 2).unwrap_or(&0),
        *data.get(at + 3).unwrap_or(&0),
    ])
}

/// `SHORT(x) << FRACBITS`: a raw 16-bit value into fixed, through `i64` so a
/// large short cannot overflow the shift (as p_setup does).
fn to_fixed(v: i16) -> i32 {
    ((v as i64) << FRACBITS) as i32
}

/// `strncasecmp(a, b, 8)` over 8-byte names: case-insensitive, stops at a
/// difference or a NUL in either (NUL against NUL ends equal).
fn name_eq8(a: &[u8; 8], b: &[u8]) -> bool {
    for i in 0..8 {
        let x = a[i];
        let y = *b.get(i).unwrap_or(&0);
        if x.to_ascii_lowercase() != y.to_ascii_lowercase() {
            return false;
        }
        if x == 0 {
            return true;
        }
    }
    true
}

/// `texpatch_t` (r_data.c): one patch placement inside a texture. The C keeps
/// `patch` as the resolved lump number (`patchlookup[...]`).
#[derive(Clone, Copy, Default)]
pub struct TexPatch {
    pub originx: i16,
    pub originy: i16,
    pub patch: i32,
}

/// `texture_s` (r_data.c): a composed wall texture. `next` chains textures
/// with the same hash bucket (index into [`RData::textures`]); `index` is the
/// texture's position in the array.
#[derive(Clone, Default)]
pub struct Texture {
    pub name: [u8; 8],
    pub width: i16,
    pub height: i16,
    pub index: i32,
    pub next: Option<usize>,
    pub patchcount: i16,
    pub patches: Vec<TexPatch>,
}

/// `spriteframe_t` (r_defs.h:395-403): one frame of a sprite — whether it
/// has rotations, the eight lump slots (one per view angle, stored relative
/// to `firstspritelump`, -1 = none) and their flip flags. C's `boolean` is
/// `unsigned int` (doomtype.h:68), so the `memset(sprtemp,-1,...)` sentinel
/// reads as -1 through C's `(int)` cast; the port's `rotate` is i32 with
/// -1/0/1.
#[derive(Clone, Copy, Default, Debug)]
pub struct SpriteFrame {
    pub rotate: i32,
    pub lump: [i16; 8],
    pub flip: [u8; 8],
}

/// `spritedef_t` (r_defs.h:414-417): one sprite's frames, built at startup
/// by `R_InitSpriteDefs` (r_things.rs); `R_PrecacheLevel` is the only
/// consumer so far.
#[derive(Clone, Default, Debug)]
pub struct SpriteDef {
    pub numframes: i32,
    pub spriteframes: Vec<SpriteFrame>,
}

/// `drawseg_s` (r_defs.h): a clipped wall span. The pointer fields
/// (`curline`, the three clip lists) are set by the renderer (tasks 1906-1908);
/// `None` = NULL.
#[derive(Clone, Copy, Default)]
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
    pub maskedtexturecol: Option<usize>,
}

/// `vissprite_s` (r_defs.h): a sprite queued for drawing. `prev`/`next` link
/// the sort list; `colormap` is a light-table lump index.
#[derive(Clone, Copy, Default)]
pub struct Vissprite {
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
    pub patch: i32,
    /// C's `vis->colormap` (a `lighttable_t*`): the port keeps it in the
    /// same offset space as `Engine::ds_colormap` — `None` = C's NULL
    /// (shadow → fuzzcolfunc), `Some(off)` = the light-table offset
    /// (`fixedcolormap`, the `colormaps` base 0 for FF_FULLBRIGHT, or a
    /// `spritelights[index]` row entry). Consumed by the colfunc selection
    /// in M5; `R_DrawVisSprite` currently keeps the base colfunc.
    pub colormap: Option<i32>,
    pub mobjflags: i32,
}

/// `visplane_t` (r_defs.h): a floor/ceiling plane span. The C pads `top` and
/// `bottom` so `[minx-1]`/`[maxx+1]` are in bounds; the port bounds-checks
/// instead, so the pad bytes are omitted (they carry no state).
#[derive(Clone)]
pub struct VisPlane {
    pub height: i32,
    pub picnum: i32,
    pub lightlevel: i32,
    pub minx: i32,
    pub maxx: i32,
    pub top: [u8; SW],
    pub bottom: [u8; SW],
}

impl Default for VisPlane {
    fn default() -> Self {
        Self {
            height: 0,
            picnum: 0,
            lightlevel: 0,
            minx: 0,
            maxx: 0,
            top: [0; SW],
            bottom: [0; SW],
        }
    }
}

/// Everything `R_InitData` produces, plus the render working state that exists
/// for the renderer lane. Zeroed/empty until [`RData::r_init_data`] runs.
pub struct RData {
    // ---- R_InitTextures ----
    /// `numtextures`.
    pub numtextures: i32,
    /// `textures[]` (the C's `texture_t**`).
    pub textures: Vec<Texture>,
    /// `textures_hashtable[]`: bucket head (index into `textures`, `None` =
    /// NULL). Chains hang off `Texture::next`.
    pub textures_hashtable: Vec<Option<usize>>,
    /// `texturewidthmask[]`: per texture, `2^k - 1` with `2^k >= width`.
    pub texturewidthmask: Vec<i32>,
    /// `textureheight[]`: per texture, `height << FRACBITS`.
    pub textureheight: Vec<i32>,
    /// `texturecompositesize[]`: composite block size in bytes per texture.
    pub texturecompositesize: Vec<i32>,
    /// `texturecolumnlump[]`: per texture, per column, the patch lump (or -1
    /// for a composited column).
    pub texturecolumnlump: Vec<Vec<i16>>,
    /// `texturecolumnofs[]`: per texture, per column, the byte offset of the
    /// column inside its lump (or inside the composite block).
    pub texturecolumnofs: Vec<Vec<u16>>,
    /// `texturecomposite[]`: the composited column block, built lazily by
    /// `R_GenerateComposite` (task 1906's `R_GetColumn` triggers it).
    pub texturecomposite: Vec<Option<Vec<u8>>>,
    /// `texturetranslation[]`: global-animation translation (`[i] = i`).
    pub texturetranslation: Vec<i32>,

    // ---- R_InitFlats ----
    /// `firstflat` (`F_START` + 1).
    pub firstflat: i32,
    /// `lastflat` (`F_END` - 1).
    pub lastflat: i32,
    /// `numflats`.
    pub numflats: i32,
    /// `flattranslation[]` (`[i] = i`).
    pub flattranslation: Vec<i32>,

    /// `firstpatch` / `lastpatch` / `numpatches`: declared by r_data.c but
    /// never assigned by doomgeneric (dead globals); kept at 0.
    pub firstpatch: i32,
    pub lastpatch: i32,
    pub numpatches: i32,

    // ---- R_InitSpriteLumps ----
    /// `firstspritelump` (`S_START` + 1).
    pub firstspritelump: i32,
    /// `lastspritelump` (`S_END` - 1).
    pub lastspritelump: i32,
    /// `numspritelumps`.
    pub numspritelumps: i32,
    /// `spritewidth[]` / `spriteoffset[]` / `spritetopoffset[]` (fixed).
    pub spritewidth: Vec<i32>,
    pub spriteoffset: Vec<i32>,
    pub spritetopoffset: Vec<i32>,

    // ---- R_InitSpriteDefs / R_PrecacheLevel (task 1907) ----
    /// `numsprites` (r_things.c:86; extern in r_state.h:69): the count of
    /// `sprites[]`, set by `R_InitSpriteDefs` at startup.
    pub numsprites: i32,
    /// `sprites[]` (r_things.c:85): the per-sprite rotation matrices built
    /// at startup; `R_PrecacheLevel` is the only consumer so far.
    pub sprites: Vec<SpriteDef>,
    /// `flatmemory` / `texturememory` / `spritememory` (r_data.c:796-798):
    /// the byte totals `R_PrecacheLevel` accumulates per call. Not read by
    /// the state hash; kept for fidelity (and the renderer lane).
    pub flatmemory: i32,
    pub texturememory: i32,
    pub spritememory: i32,

    // ---- R_InitColormaps ----
    /// `colormaps`: the cached `COLORMAP` lump index (`None` = not loaded).
    pub colormaps: Option<usize>,

    // ---- render working state (exists for tasks 1906-1908; inert now) ----
    /// `drawsegs[MAXDRAWSEGS]` (r_bsp.c).
    pub drawsegs: Vec<DrawSeg>,
    /// `ds_p` (r_bsp.c): next free drawseg (`None` = not initialised).
    pub ds_p: Option<usize>,
    /// `vissprites[MAXVISSPRITES]` (r_things.c).
    pub vissprites: Vec<Vissprite>,
    /// `vissprite_p` (r_things.c).
    pub vissprite_p: Option<usize>,
    /// `vsprsortedhead` (r_things.c): the sort-list sentinel.
    pub vsprsortedhead: Vissprite,
    /// `visplanes[MAXVISPLANES]` (r_plane.c).
    pub visplanes: Vec<VisPlane>,
    /// `lastvisplane` / `floorplane` / `ceilingplane` (r_plane.c).
    pub lastvisplane: Option<usize>,
    pub floorplane: Option<usize>,
    pub ceilingplane: Option<usize>,
    /// `negonearray` / `screenheightarray` (r_things.c / r_main.c): the clip
    /// arrays. Filled by the renderer's init (not ported); zeroed here.
    pub negonearray: [i16; SW],
    pub screenheightarray: [i16; SW],
}

/// The bytes `R_GetColumn` resolves a column to: C returns a `byte*` into
/// either the cached patch lump or the lazily-built composite block, and the
/// port hands back a borrow of the same bytes from whichever owner holds
/// them, so the column is never copied.
pub enum ColumnRef<'s, 'w> {
    /// Patch column: the cached patch lump's bytes from `ofs`.
    Lump(&'w [u8]),
    /// Composited column: the texture's composite block from `ofs`.
    Composite(&'s [u8]),
}

impl RData {
    /// Zeroed state, matching the C's zero-initialised globals and static
    /// arrays. `R_InitData` fills the caches; the render arrays stay zero.
    pub fn new() -> Self {
        Self {
            numtextures: 0,
            textures: Vec::new(),
            textures_hashtable: Vec::new(),
            texturewidthmask: Vec::new(),
            textureheight: Vec::new(),
            texturecompositesize: Vec::new(),
            texturecolumnlump: Vec::new(),
            texturecolumnofs: Vec::new(),
            texturecomposite: Vec::new(),
            texturetranslation: Vec::new(),
            firstflat: 0,
            lastflat: 0,
            numflats: 0,
            flattranslation: Vec::new(),
            firstpatch: 0,
            lastpatch: 0,
            numpatches: 0,
            firstspritelump: 0,
            lastspritelump: 0,
            numspritelumps: 0,
            spritewidth: Vec::new(),
            spriteoffset: Vec::new(),
            spritetopoffset: Vec::new(),
            numsprites: 0,
            sprites: Vec::new(),
            flatmemory: 0,
            texturememory: 0,
            spritememory: 0,
            colormaps: None,
            drawsegs: vec![DrawSeg::default(); MAXDRAWSEGS],
            ds_p: None,
            vissprites: vec![Vissprite::default(); MAXVISSPRITES],
            vissprite_p: None,
            vsprsortedhead: Vissprite::default(),
            visplanes: vec![VisPlane::default(); MAXVISPLANES],
            lastvisplane: None,
            floorplane: None,
            ceilingplane: None,
            negonearray: [0; SW],
            screenheightarray: [0; SW],
        }
    }

    /// `R_InitData` (r_data.c:712): locate every lump the renderer uses.
    /// Must run after the IWAD is added and the hash table is built. The
    /// C's progress `printf(".")` goes to stdout, which the runner discards,
    /// so the port prints nothing.
    pub fn r_init_data(&mut self, wads: &mut Wads) {
        self.r_init_textures(wads);
        self.r_init_flats(wads);
        self.r_init_sprite_lumps(wads);
        self.r_init_colormaps(wads);
    }

    /// `R_InitTextures` (r_data.c:447): compose `TEXTURE1`/`TEXTURE2` against
    /// `PNAMES`, build the per-column directory and the hash table.
    fn r_init_textures(&mut self, wads: &mut Wads) {
        // PNAMES: nummappatches, then 8-byte names; resolve each to a lump.
        let pnames = wads.cache_lump_name(b"PNAMES", PU_STATIC);
        let pdata = wads.lump_data(pnames).to_vec();
        let nummappatches = long_at(&pdata, 0) as usize;
        let mut patchlookup: Vec<i32> = Vec::with_capacity(nummappatches);
        for i in 0..nummappatches {
            let at = 4 + i * 8;
            let mut name = [0u8; 8];
            for j in 0..8 {
                name[j] = *pdata.get(at + j).unwrap_or(&0);
            }
            patchlookup.push(wads.check_num_for_name(&name));
        }
        // W_ReleaseLumpName("PNAMES"): a no-op retag in the port.

        // TEXTURE1 (and TEXTURE2 when present): a count, then a directory of
        // byte offsets into the same lump.
        let tex1 = wads.cache_lump_name(b"TEXTURE1", PU_STATIC);
        let tex1_data = wads.lump_data(tex1).to_vec();
        let numtextures1 = long_at(&tex1_data, 0);
        let maxoff1 = wads.lump_length(tex1);

        let have_tex2 = wads.check_num_for_name(b"TEXTURE2") != -1;
        let (tex2, tex2_data, numtextures2, maxoff2) = if have_tex2 {
            let t = wads.cache_lump_name(b"TEXTURE2", PU_STATIC);
            let d = wads.lump_data(t).to_vec();
            let n2 = long_at(&d, 0);
            let m2 = wads.lump_length(t);
            (Some(t), d, n2, m2)
        } else {
            (None, Vec::new(), 0, 0)
        };

        let numtextures = numtextures1 + numtextures2;
        self.numtextures = numtextures;
        self.textures.clear();
        self.textures.resize(numtextures as usize, Texture::default());
        self.texturewidthmask = vec![0; numtextures as usize];
        self.textureheight = vec![0; numtextures as usize];
        self.texturecompositesize = vec![0; numtextures as usize];
        self.texturecolumnlump = vec![Vec::new(); numtextures as usize];
        self.texturecolumnofs = vec![Vec::new(); numtextures as usize];
        self.texturecomposite = vec![None; numtextures as usize];

        for i in 0..numtextures {
            // Switch to the second texture file at numtextures1.
            let (data, maxoff, dir_at) = if i < numtextures1 {
                (&tex1_data, maxoff1, 4 + (i as usize) * 4)
            } else {
                (
                    &tex2_data,
                    maxoff2,
                    4 + (i as usize - numtextures1 as usize) * 4,
                )
            };
            let offset = long_at(data, dir_at) as usize;
            if offset as i32 > maxoff {
                crate::engine::i_error("R_InitTextures: bad texture directory");
            }
            // maptexture_t at `data[offset]`.
            let base = offset;
            let width = short_at(data, base + 12);
            let height = short_at(data, base + 14);
            let patchcount = short_at(data, base + 20);
            let mut name = [0u8; 8];
            for j in 0..8 {
                name[j] = *data.get(base + j).unwrap_or(&0);
            }
            let mut patches = Vec::with_capacity(patchcount as usize);
            for j in 0..patchcount as usize {
                let p = base + 22 + j * 10;
                let originx = short_at(data, p);
                let originy = short_at(data, p + 2);
                let idx = short_at(data, p + 4) as usize;
                let lump = *patchlookup.get(idx).unwrap_or(&-1);
                if lump == -1 {
                    let s = String::from_utf8_lossy(&name).into_owned();
                    crate::engine::i_error(&format!(
                        "R_InitTextures: Missing patch in texture {s}"
                    ));
                }
                patches.push(TexPatch {
                    originx,
                    originy,
                    patch: lump,
                });
            }
            let t = &mut self.textures[i as usize];
            t.name = name;
            t.width = width;
            t.height = height;
            t.patchcount = patchcount;
            t.patches = patches;
            t.index = i;
            t.next = None;

            self.texturecolumnlump[i as usize] = vec![0; width as usize];
            self.texturecolumnofs[i as usize] = vec![0; width as usize];

            // texturewidthmask: smallest 2^k - 1 that is >= width.
            let mut j: i32 = 1;
            while j * 2 <= width as i32 {
                j <<= 1;
            }
            self.texturewidthmask[i as usize] = j - 1;
            self.textureheight[i as usize] = to_fixed(height);
        }

        // Precalculate the column directories.
        for i in 0..numtextures {
            self.r_generate_lookup(i, wads);
        }

        // texturetranslation[i] = i (the +1 slot stays 0, as in the C).
        self.texturetranslation = vec![0; (numtextures + 1) as usize];
        for i in 0..numtextures {
            self.texturetranslation[i as usize] = i;
        }

        self.generate_texture_hash_table();

        // W_ReleaseLumpName("TEXTURE1"/"TEXTURE2"): no-op retags.
        let _ = tex2;
    }

    /// `GenerateTextureHashTable` (r_data.c:398): bucket by `W_LumpNameHash`,
    /// appending each texture to the end of its bucket's chain so the earliest
    /// texture with a name wins the lookup (the C walks a `texture_t**` to the
    /// chain's NULL end; here the bucket head is `textures_hashtable[key]`).
    fn generate_texture_hash_table(&mut self) {
        let n = self.numtextures as usize;
        self.textures_hashtable = vec![None; n];
        for i in 0..n {
            self.textures[i].index = i as i32;
            self.textures[i].next = None;
            let key = (Wads::lump_name_hash(&self.textures[i].name) as usize) % n.max(1);
            match self.textures_hashtable[key] {
                None => self.textures_hashtable[key] = Some(i),
                Some(head) => {
                    let mut cur = head;
                    while let Some(nx) = self.textures[cur].next {
                        cur = nx;
                    }
                    self.textures[cur].next = Some(i);
                }
            }
        }
    }

    /// `R_GenerateLookup` (r_data.c:301): count the columns covered by more
    /// than one patch, fill the single-patch lump/offset, and size the
    /// composite block for the multi-patch columns.
    fn r_generate_lookup(&mut self, texnum: i32, wads: &mut Wads) {
        let ti = texnum as usize;
        // Composited texture not created yet.
        self.texturecomposite[ti] = None;
        self.texturecompositesize[ti] = 0;

        let width = self.textures[ti].width as usize;
        let height = self.textures[ti].height;
        let patchcount = self.textures[ti].patchcount as usize;

        // patchcount[width], zeroed.
        let mut pcount = vec![0u8; width];

        // Snapshot the patch list (borrowed immutably) to avoid holding a
        // borrow of self across the &mut wads calls.
        let patches: Vec<TexPatch> = self.textures[ti].patches[..patchcount.min(self.textures[ti].patches.len())].to_vec();
        let tex_width = self.textures[ti].width as i32;

        for p in patches.iter() {
            wads.cache_lump_num(p.patch as usize, PU_CACHE);
            let data = wads.lump_data(p.patch as usize);
            let x1 = p.originx as i32;
            let x2 = x1 + short_at(data, 0) as i32; // patch width
            let mut x = if x1 < 0 { 0 } else { x1 };
            let x2c = if x2 > tex_width { tex_width } else { x2 };
            while x < x2c {
                let xi = x as usize;
                pcount[xi] = pcount[xi].wrapping_add(1);
                self.texturecolumnlump[ti][xi] = p.patch as i16;
                // columnofs[x - x1] is an int at patch offset 8 + 4*(x-x1).
                let coff = long_at(data, 8 + 4 * (x - x1) as usize);
                self.texturecolumnofs[ti][xi] = (coff.wrapping_add(3)) as u16;
                x += 1;
            }
        }

        for x in 0..width {
            if pcount[x] == 0 {
                // C: printf("R_GenerateLookup: column without a patch (%s)\n")
                // then return. stdout is discarded by the runner; the early
                // return is what matters.
                return;
            }
            if pcount[x] > 1 {
                self.texturecolumnlump[ti][x] = -1;
                self.texturecolumnofs[ti][x] = self.texturecompositesize[ti] as u16;
                if self.texturecompositesize[ti] > 0x10000 - height as i32 {
                    crate::engine::i_error(&format!(
                        "R_GenerateLookup: texture {texnum} is >64k"
                    ));
                }
                self.texturecompositesize[ti] += height as i32;
            }
        }
    }

    /// `R_DrawColumnInCache` (r_data.c:170): clip and copy one column's posts
    /// from a patch into a cached composite column. doomgeneric reads the post
    /// payload at `+3` and strides `length + 4`; replicated verbatim.
    fn r_draw_column_in_cache(
        &self,
        patch: &[u8],
        col_start: usize,
        cache: &mut [u8],
        cache_at: usize,
        originy: i32,
        cacheheight: i32,
    ) {
        let mut p = col_start;
        loop {
            if p >= patch.len() {
                break;
            }
            let topdelta = patch[p];
            if topdelta == 0xff {
                break;
            }
            let length = patch[p + 1.min(patch.len() - 1)] as i32;
            let mut count = length;
            let mut position = originy + topdelta as i32;
            if position < 0 {
                count += position;
                position = 0;
            }
            if position + count > cacheheight {
                count = cacheheight - position;
            }
            if count > 0 {
                let src = p + 3;
                for k in 0..count {
                    let b = *patch.get(src + k as usize).unwrap_or(&0);
                    let dst = cache_at + position as usize + k as usize;
                    if let Some(slot) = cache.get_mut(dst) {
                        *slot = b;
                    }
                }
            }
            p = p + length as usize + 4;
        }
    }

    /// `R_GenerateComposite` (r_data.c:204): build the composited column block
    /// for a texture. Called lazily by `R_GetColumn` (task 1906); implemented
    /// here so the composite cache exists.
    pub fn r_generate_composite(&mut self, texnum: i32, wads: &mut Wads) {
        let ti = texnum as usize;
        let size = self.texturecompositesize[ti] as usize;
        let height = self.textures[ti].height as i32;
        let tex_width = self.textures[ti].width as i32;
        let mut block = vec![0u8; size];

        let patches: Vec<TexPatch> = self.textures[ti].patches.clone();
        for p in patches.iter() {
            wads.cache_lump_num(p.patch as usize, PU_CACHE);
            let data = wads.lump_data(p.patch as usize);
            let x1 = p.originx as i32;
            let x2 = x1 + short_at(data, 0) as i32;
            let mut x = if x1 < 0 { 0 } else { x1 };
            let x2c = if x2 > tex_width { tex_width } else { x2 };
            while x < x2c {
                let xi = x as usize;
                if self.texturecolumnlump[ti][xi] >= 0 {
                    x += 1;
                    continue;
                }
                let coff = long_at(data, 8 + 4 * (x - x1) as usize) as usize;
                let cache_at = self.texturecolumnofs[ti][xi] as usize;
                // Copy through a temporary so the &block borrow ends cleanly.
                let mut tmp = std::mem::take(&mut block);
                self.r_draw_column_in_cache(data, coff, &mut tmp, cache_at, p.originy as i32, height);
                block = tmp;
                x += 1;
            }
        }
        self.texturecomposite[ti] = Some(block);
        // Z_ChangeTag(block, PU_CACHE): the port keeps the block; no-op.
    }

    /// `R_GetColumn` (r_data.c:383): resolve one column of a texture to its
    /// bytes. C returns `W_CacheLumpNum(lump, PU_CACHE) + ofs` when the column
    /// is a patch column, and the lazily-composited block plus `ofs` when it
    /// is composite (`lump <= 0`); the port hands back a borrow of the same
    /// bytes from whichever owner holds them, so the column is never copied.
    pub fn r_get_column<'s, 'w>(
        &'s mut self,
        tex: i32,
        col: i32,
        wads: &'w mut Wads,
    ) -> ColumnRef<'s, 'w> {
        let ti = tex as usize;
        // C: col &= texturewidthmask[tex] (two's-complement AND; a negative
        // col lands inside the mask exactly as in C).
        let col = col & self.texturewidthmask[ti];
        let lump = self.texturecolumnlump[ti][col as usize];
        let ofs = self.texturecolumnofs[ti][col as usize] as usize;

        // C: if (lump > 0) return W_CacheLumpNum(lump, PU_CACHE) + ofs;
        if lump > 0 {
            wads.cache_lump_num(lump as usize, PU_CACHE);
            return ColumnRef::Lump(&wads.lump_data(lump as usize)[ofs..]);
        }

        // C: if (!texturecomposite[tex]) R_GenerateComposite(tex);
        if self.texturecomposite[ti].is_none() {
            self.r_generate_composite(tex, wads);
        }
        match self.texturecomposite[ti] {
            Some(ref block) => ColumnRef::Composite(&block[ofs..]),
            None => crate::engine::i_error(&format!(
                "R_GetColumn: texture {tex} has no composite block"
            )),
        }
    }

    /// The column's bytes the way `R_DrawMaskedColumn` consumes them
    /// (r_things.c:407 in C: `R_GetColumn(texnum, col) - 3` — the post
    /// start: `topdelta`@0, pixel data@+3, stride `+length+4`).
    ///
    /// [`Engine::r_get_column`] returns the column at the stored offset,
    /// which is post+3 (the data start — the C stores `columnofs+3`,
    /// r_data.c:338, and the port mirrors that on its single-patch path),
    /// so the masked walk needs the bytes 3 earlier:
    /// - lump path: the patch lump holds the whole post chain, so
    ///   `lump_data[lump][ofs-3..]` is the post start — C's exact pointer
    ///   (`ofs >= 11` always: the column table starts after the header).
    /// - composite path: C reads the 3 bytes before the decoded run inside
    ///   the same block allocation and then "walks" them as posts — raw
    ///   pixels, terminating on a 0xff byte or running off the end (C's
    ///   undefined behavior). The port runs the same walk with
    ///   out-of-bounds reads → 0 and no panics, which is what C effectively
    ///   does on this data. `ofs < 3` (where C would read before the
    ///   allocation) clamps to 0. In practice masked mids are single-patch
    ///   → lump path.
    pub fn r_get_masked_column<'s, 'w>(
        &'s mut self,
        tex: i32,
        col: i32,
        wads: &'w mut Wads,
    ) -> ColumnRef<'s, 'w> {
        let ti = tex as usize;
        // C: `col &= texturewidthmask[texnum]` (r_data.c:391).
        let col = col & self.texturewidthmask[ti];
        let lump = self.texturecolumnlump[ti][col as usize];
        let ofs = self.texturecolumnofs[ti][col as usize] as usize;

        if lump > 0 {
            wads.cache_lump_num(lump as usize, PU_CACHE);
            let start = ofs.saturating_sub(3);
            return ColumnRef::Lump(&wads.lump_data(lump as usize)[start..]);
        }
        if self.texturecomposite[ti].is_none() {
            self.r_generate_composite(tex, wads);
        }
        match self.texturecomposite[ti] {
            Some(ref block) => {
                let start = ofs.saturating_sub(3);
                ColumnRef::Composite(&block[start..])
            }
            None => crate::engine::i_error(&format!(
                "R_GetMaskedColumn: texture {tex} has no composite block"
            )),
        }
    }

    /// `R_InitFlats` (r_data.c:637): locate the flat range and its translation
    /// table.
    fn r_init_flats(&mut self, wads: &mut Wads) {
        self.firstflat = wads.get_num_for_name(b"F_START") as i32 + 1;
        self.lastflat = wads.get_num_for_name(b"F_END") as i32 - 1;
        self.numflats = self.lastflat - self.firstflat + 1;
        self.flattranslation = vec![0; (self.numflats + 1).max(0) as usize];
        for i in 0..self.numflats {
            self.flattranslation[i as usize] = i;
        }
    }

    /// `R_InitSpriteLumps` (r_data.c:663): read each sprite lump's width and
    /// offsets so rendering need not cache the whole patch for the header.
    fn r_init_sprite_lumps(&mut self, wads: &mut Wads) {
        self.firstspritelump = wads.get_num_for_name(b"S_START") as i32 + 1;
        self.lastspritelump = wads.get_num_for_name(b"S_END") as i32 - 1;
        self.numspritelumps = self.lastspritelump - self.firstspritelump + 1;
        let n = self.numspritelumps.max(0) as usize;
        self.spritewidth = vec![0; n];
        self.spriteoffset = vec![0; n];
        self.spritetopoffset = vec![0; n];
        for i in 0..self.numspritelumps {
            let lump = (self.firstspritelump + i) as usize;
            wads.cache_lump_num(lump, PU_CACHE);
            let data = wads.lump_data(lump);
            // patch_t: width@0, height@2, leftoffset@4, topoffset@6.
            self.spritewidth[i as usize] = to_fixed(short_at(data, 0));
            self.spriteoffset[i as usize] = to_fixed(short_at(data, 4));
            self.spritetopoffset[i as usize] = to_fixed(short_at(data, 6));
        }
    }

    /// `R_InitColormaps` (r_data.c:700): cache the `COLORMAP` light table.
    fn r_init_colormaps(&mut self, wads: &mut Wads) {
        let lump = wads.get_num_for_name(b"COLORMAP");
        wads.cache_lump_num(lump, PU_STATIC);
        self.colormaps = Some(lump);
    }

    /// `R_CheckTextureNumForName` (r_data.c:771): hash-chain lookup; the
    /// `"-"` NoTexture marker maps to 0, absent names to -1.
    pub fn r_check_texture_num_for_name(&self, name: &[u8]) -> i32 {
        if name.first() == Some(&b'-') {
            return 0;
        }
        let n = self.numtextures as usize;
        if n == 0 {
            return -1;
        }
        let mut nb = [0u8; 8];
        for (d, s) in nb.iter_mut().zip(name.iter().take(8)) {
            *d = *s;
        }
        let key = (Wads::lump_name_hash(&nb) as usize) % n;
        let mut cur = self.textures_hashtable.get(key).copied().flatten();
        while let Some(idx) = cur {
            if name_eq8(&self.textures[idx].name, name) {
                return self.textures[idx].index;
            }
            cur = self.textures[idx].next;
        }
        -1
    }

    /// `R_TextureNumForName` (r_data.c:795): check, else `I_Error`.
    pub fn r_texture_num_for_name(&self, name: &[u8]) -> i32 {
        let i = self.r_check_texture_num_for_name(name);
        if i == -1 {
            let s = String::from_utf8_lossy(name).into_owned();
            crate::engine::i_error(&format!("R_TextureNumForName: {s} not found"));
        }
        i
    }
}

impl crate::engine::Engine {
    /// `R_Init` (r_main.c:767-787): load the renderer's data caches, then
    /// set the view size, light tables and sky mid. Previously an empty
    /// stub (the renderer was not ported); now it populates the r_data
    /// caches.
    pub fn r_init(&mut self) {
        self.rdata.r_init_data(&mut self.wads);
        // C's order: R_InitData, R_InitPointToAngle, R_InitTables (ported
        // elsewhere), R_SetViewSize(screenblocks, detailLevel),
        // R_InitPlanes (a no-op, r_plane.c:94-97), R_InitLightTables,
        // R_InitSkyMap, R_InitTranslationTables (r_init_data builds the
        // translation tables), framecount = 0.
        //
        // R_SetViewSize only latches setblocks/setdetail/setsizeneeded —
        // WITHOUT it, setblocks stays 0 and the first
        // R_ExecuteSetViewSize builds viewwidth=0, silently emptying
        // every plane/sprite scale table. C reaches the first draw with
        // setblocks=10 (screenblocks default, m_menu.c:78) and
        // detailLevel=0 (m_menu.c:77), so the harness runs the Normal
        // draw variants.
        self.r_set_view_size(self.screenblocks, self.detail_level);
        self.r_init_light_tables();
        // R_InitSkyMap (r_sky.c:47-51) sets only skytexturemid; the sky
        // flat itself resolves per-level in G_InitNew.
        self.skytexturemid = 100 * FRACUNIT;
        self.r_init_texture_mapping();
    }

    /// `R_PrecacheLevel` (r_data.c:800): preload all the graphics a level
    /// uses — the sectors' flats, the sidedefs' and sky's textures, and the
    /// live mobjs' sprites — tallying lump sizes into
    /// [`RData::flatmemory`] / `texturememory` / `spritememory`. Called from
    /// [`Engine::load_level`](Self::load_level) behind the `precache` flag
    /// (p_setup.c:835).
    ///
    /// Nothing here is observable in the state hash: the caches are
    /// read-through of the same file bytes, and the counters are not hashed.
    /// Demo playback never reaches it — `demoplayback` early-returns
    /// (r_data.c:811), and demo init loads the level with `precache=false`
    /// (g_game.c:2208). Task 1907.
    pub fn r_precache_level(&mut self) {
        if self.demoplayback {
            return;
        }

        // Precache flats. (r_data.c:813)
        let lvl = self
            .level
            .as_ref()
            .expect("R_PrecacheLevel: level present (called from load_level)");
        let numsectors = lvl.sectors.len() as i32;
        let numflats = self.rdata.numflats;
        let mut flatpresent = vec![false; numflats as usize];
        for i in 0..numsectors {
            let sec = &lvl.sectors[i as usize];
            // C indexes unchecked (`flatpresent[sectors[i].floorpic]`); a
            // negative or out-of-range pic is malformed-map territory, where
            // the port panics instead of corrupting memory.
            flatpresent[sec.floorpic as usize] = true;
            flatpresent[sec.ceilingpic as usize] = true;
        }
        let mut flatmemory = 0;
        for i in 0..numflats {
            if flatpresent[i as usize] {
                let lump = (self.rdata.firstflat + i) as usize;
                flatmemory += self.wads.lump_length(lump);
                self.wads.cache_lump_num(lump, PU_CACHE);
            }
        }
        self.rdata.flatmemory = flatmemory;

        // Precache textures. (r_data.c:842)
        let numsides = lvl.numsides();
        let numtextures = self.rdata.numtextures;
        let mut texturepresent = vec![false; numtextures as usize];
        for i in 0..numsides {
            let side = &lvl.sides[i as usize];
            texturepresent[side.toptexture_num as usize] = true;
            texturepresent[side.midtexture_num as usize] = true;
            texturepresent[side.bottomtexture_num as usize] = true;
        }
        // Sky texture is always present. (r_data.c:852's note: F_SKY1 is the
        // flat name; the sky texture is a wall texture with an
        // episode-dependent name.) The port resolves `skytexture` in
        // G_InitNew before the level loads, clamped to >= 0 (game.rs).
        texturepresent[self.skytexture as usize] = true;
        let mut texturememory = 0;
        for i in 0..numtextures {
            if !texturepresent[i as usize] {
                continue;
            }
            let tex = &self.rdata.textures[i as usize];
            for j in 0..tex.patchcount as usize {
                // C caches `texture->patches[j].patch` — the patch's own
                // lump number, as stored by R_InitTextures (r_data.c:640).
                let lump = tex.patches[j].patch as usize;
                texturememory += self.wads.lump_length(lump);
                self.wads.cache_lump_num(lump, PU_CACHE);
            }
        }
        self.rdata.texturememory = texturememory;

        // Precache sprites. (r_data.c:877)
        let numsprites = self.rdata.numsprites;
        let mut spritepresent = vec![false; numsprites as usize];
        for t in self.thinkers.iter() {
            if t.is_mobj {
                // C: `th->function.acp1 == P_MobjThinker` → the mobj's
                // current-state sprite (set by P_SetMobjState / P_SpawnMobj).
                spritepresent[t.sprite as usize] = true;
            }
        }
        let mut spritememory = 0;
        for i in 0..numsprites {
            if !spritepresent[i as usize] {
                continue;
            }
            let def = &self.rdata.sprites[i as usize];
            for j in 0..def.numframes as usize {
                let sf = &def.spriteframes[j];
                for k in 0..8 {
                    // C adds `firstspritelump` unconditionally: an unfilled
                    // rotation slot (-1) lands on the S_START marker lump.
                    // Mirrored as-is (r_data.c:900).
                    let lump = (self.rdata.firstspritelump + sf.lump[k] as i32) as usize;
                    spritememory += self.wads.lump_length(lump);
                    self.wads.cache_lump_num(lump, PU_CACHE);
                }
            }
        }
        self.rdata.spritememory = spritememory;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    /// Locate freedoom1.wad the way the sibling test modules do: skip rather
    /// than fail outside the test image.
    fn iwad_path() -> Option<PathBuf> {
        let mut cands = Vec::new();
        if let Ok(dir) = std::env::var("DOOM_IWAD_DIR") {
            cands.push(PathBuf::from(dir).join("freedoom1.wad"));
        }
        cands.push(PathBuf::from("/opt/freedoom/freedoom1.wad"));
        cands.into_iter().find(|p| p.is_file())
    }

    fn loaded() -> Option<(RData, Wads)> {
        let path = iwad_path()?;
        let mut wads = Wads::new();
        wads.add_file(path.to_str()?).ok()?;
        let mut rd = RData::new();
        rd.r_init_data(&mut wads);
        Some((rd, wads))
    }

    /// A patch column (`lump > 0`) resolves to the cached patch lump's bytes
    /// from `ofs` — C's `W_CacheLumpNum(lump, PU_CACHE) + ofs`.
    #[test]
    fn r_get_column_patch_columns_return_lump_bytes() {
        let Some((mut rd, mut wads)) = loaded() else { return };
        let mut checked = 0;
        'outer: for ti in 0..rd.numtextures as usize {
            for col in 0..rd.textures[ti].width as usize {
                let lump = rd.texturecolumnlump[ti][col];
                if lump <= 0 {
                    continue;
                }
                let ofs = rd.texturecolumnofs[ti][col] as usize;
                // Cache first so the expected bytes can be copied out before
                // the call re-borrows wads mutably.
                wads.cache_lump_num(lump as usize, PU_CACHE);
                let expected: Vec<u8> = wads.lump_data(lump as usize)[ofs..].to_vec();
                {
                    let got = rd.r_get_column(ti as i32, col as i32, &mut wads);
                    assert!(
                        matches!(got, ColumnRef::Lump(_)),
                        "tex {ti} col {col}: expected Lump for lump {lump}"
                    );
                    let got_s = match got {
                        ColumnRef::Lump(b) | ColumnRef::Composite(b) => b,
                    };
                    assert_eq!(got_s, expected.as_slice(), "tex {ti} col {col}");
                }
                checked += 1;
                if checked >= 64 {
                    break 'outer;
                }
            }
        }
        assert!(checked > 0, "no patch column found in freedoom1.wad");
    }

    /// C: `col &= texturewidthmask[tex]` — a negative column folds onto the
    /// masked column (two's-complement AND), so `-1` and `mask` agree.
    #[test]
    fn r_get_column_masks_negative_columns_like_c() {
        let Some((mut rd, mut wads)) = loaded() else { return };
        if rd.numtextures == 0 || rd.textures[0].width == 0 {
            return;
        }
        let mask = rd.texturewidthmask[0];
        let a: Vec<u8> = {
            let g = rd.r_get_column(0, -1, &mut wads);
            match g {
                ColumnRef::Lump(b) | ColumnRef::Composite(b) => b.to_vec(),
            }
        };
        let b: Vec<u8> = {
            let g = rd.r_get_column(0, mask, &mut wads);
            match g {
                ColumnRef::Lump(b) | ColumnRef::Composite(b) => b.to_vec(),
            }
        };
        assert_eq!(a, b, "col -1 and col mask must resolve to the same bytes");
    }

    /// A composite column (`lump <= 0`) generates the block lazily on first
    /// use (C: `if (!texturecomposite[tex]) R_GenerateComposite(tex)`) and
    /// resolves inside it from `ofs`.
    #[test]
    fn r_get_column_generates_composite_lazily() {
        let Some((mut rd, mut wads)) = loaded() else { return };
        // Prefer a genuine composite column if this wad has one.
        let mut found: Option<(usize, usize)> = None;
        'scan: for ti in 0..rd.numtextures as usize {
            if rd.texturecompositesize[ti] <= 0 {
                continue;
            }
            for col in 0..rd.textures[ti].width as usize {
                if rd.texturecolumnlump[ti][col] <= 0 {
                    found = Some((ti, col));
                    break 'scan;
                }
            }
        }
        if let Some((ti, col)) = found {
            let ofs = rd.texturecolumnofs[ti][col] as usize;
            assert!(
                rd.texturecomposite[ti].is_none(),
                "the block must not exist before the first call"
            );
            let copy: Vec<u8> = {
                let g = rd.r_get_column(ti as i32, col as i32, &mut wads);
                assert!(matches!(g, ColumnRef::Composite(_)));
                match g {
                    ColumnRef::Lump(b) | ColumnRef::Composite(b) => b.to_vec(),
                }
            };
            let block = rd.texturecomposite[ti].clone().expect("generated block");
            assert_eq!(block.len() as i32, rd.texturecompositesize[ti]);
            assert_eq!(copy, block[ofs..]);
            return;
        }
        // No genuine composite column in this wad: synthesise the lazy path on
        // texture 0 — clear one column's patch and its ofs (what
        // R_GenerateLookup leaves for composite columns), then let
        // R_GetColumn build the block.
        let w = rd.textures[0].width as i64;
        let h = rd.textures[0].height as i64;
        if w * h > i16::MAX as i64 {
            return; // compositesize is a short in C too; skip the synthetic
        }
        rd.texturecolumnlump[0][0] = -1;
        rd.texturecolumnofs[0][0] = 0;
        rd.texturecomposite[0] = None;
        rd.texturecompositesize[0] = (w * h) as i32;
        let _copy: Vec<u8> = {
            let g = rd.r_get_column(0, 0, &mut wads);
            assert!(matches!(g, ColumnRef::Composite(_)));
            match g {
                ColumnRef::Lump(b) | ColumnRef::Composite(b) => b.to_vec(),
            }
        };
        assert!(rd.texturecomposite[0].is_some(), "the block must be generated");
        assert_eq!(
            rd.texturecomposite[0].as_ref().unwrap().len(),
            (w * h) as usize
        );
    }
}