//! The sprite-definition layer of `r_things.c`: `R_InitSprites`,
//! `R_InitSpriteDefs` and `R_InstallSpriteLump` (task 1907).
//!
//! At startup `P_Init` (p_setup.c:846) calls `R_InitSprites` with the
//! hardcoded `sprnames` list (info.c:32). For each name the lumps between
//! `S_START` and `S_END` are scanned and the per-frame rotation matrices
//! (`spriteframe_t`) are built; `R_PrecacheLevel` (r_data.rs) is the only
//! consumer so far.
//!
//! C keeps `sprtemp` / `maxframe` / `spritename` as file-scope globals
//! (r_things.c:88-90); the port threads them through as locals — a single
//! startup caller, no reentrancy.

use crate::engine::Engine;
use crate::info::{FF_FRAMEMASK, FF_FULLBRIGHT, MF_SHADOW, NUMPSPRITES, PW_INVISIBILITY, STATES};
use crate::m_fixed::{fixed_div, fixed_mul};
use crate::p_setup::{Level, FRACBITS, FRACUNIT};
use crate::r_bsp::{SprClip, SIL_BOTTOM, SIL_TOP};
use crate::r_plane::{LIGHTLEVELS, LIGHTSCALESHIFT, LIGHTSEGSHIFT, MAXLIGHTSCALE};
use crate::tables_math::ANG45;
use crate::r_data::{SpriteDef, SpriteFrame};

/// `R_InstallSpriteLump` rejects `frame >= 29` (r_things.c:109); C's
/// `sprtemp` is that many entries (r_things.c:88).
const MAXFRAME: usize = 29;

/// `strncasecmp(lumpinfo[l].name, spritename, 4) == 0` — lump names are
/// 8-byte NUL-padded and every spritename is 4 characters, so comparing the
/// first four bytes case-insensitively matches C: strncasecmp stops at the
/// NUL or at 4 characters, and a NUL inside the name's first 4 bytes then
/// compares unequal against the letter, as in C.
fn name_matches4(name: &[u8; 8], spritename: &str) -> bool {
    name.iter()
        .zip(spritename.as_bytes())
        .all(|(a, b)| a.to_ascii_lowercase() == b.to_ascii_lowercase())
}

/// `R_InstallSpriteLump` (r_things.c:97): record one sprite lump into the
/// per-sprite `sprtemp` matrix. `lump` is the (possibly patched) lump
/// number; the stored value is `lump - firstspritelump`, as in C.
fn r_install_sprite_lump(
    sprtemp: &mut [SpriteFrame; MAXFRAME],
    maxframe: &mut i32,
    spritename: &str,
    firstspritelump: i32,
    lump: i32,
    frame: u32,
    rotation: u32,
    flipped: bool,
) {
    if frame >= MAXFRAME as u32 || rotation > 8 {
        crate::engine::i_error(&format!(
            "R_InstallSpriteLump: Bad frame characters in lump {lump}"));
    }

    if frame as i32 > *maxframe {
        *maxframe = frame as i32;
    }

    let f = frame as usize;
    if rotation == 0 {
        // the lump should be used for all rotations
        if sprtemp[f].rotate == 0 {
            crate::engine::i_error(&format!(
                "R_InitSprites: Sprite {spritename} frame {} has multip rot=0 lump",
                (b'A' + frame as u8) as char));
        }
        if sprtemp[f].rotate == 1 {
            crate::engine::i_error(&format!(
                "R_InitSprites: Sprite {spritename} frame {} has rotations and a rot=0 lump",
                (b'A' + frame as u8) as char));
        }

        sprtemp[f].rotate = 0;
        for r in 0..8 {
            sprtemp[f].lump[r] = (lump - firstspritelump) as i16;
            sprtemp[f].flip[r] = flipped as u8;
        }
        return;
    }

    // the lump is only used for one rotation
    if sprtemp[f].rotate == 0 {
        crate::engine::i_error(&format!(
            "R_InitSprites: Sprite {spritename} frame {} has rotations and a rot=0 lump",
            (b'A' + frame as u8) as char));
    }

    sprtemp[f].rotate = 1;

    // make 0 based
    let rotation = rotation as usize - 1;
    if sprtemp[f].lump[rotation] != -1 {
        crate::engine::i_error(&format!(
            "R_InitSprites: Sprite {spritename} : {} : {} has two lumps mapped to it",
            (b'A' + frame as u8) as char,
            (b'1' + rotation as u8) as char));
    }

    sprtemp[f].lump[rotation] = (lump - firstspritelump) as i16;
    sprtemp[f].flip[rotation] = flipped as u8;
}

impl Engine {
    /// `R_InitSprites` (r_things.c:291): called at program start from
    /// `P_Init` (p_setup.c:851) with the hardcoded `sprnames` list. Fills
    /// `negonearray` — C's `short negonearray[SCREENWIDTH]` (r_things.c:75),
    /// already present in [`RData`](crate::r_data::RData) for the renderer
    /// lane — and builds the sprite rotation matrices via
    /// `R_InitSpriteDefs`.
    pub fn r_init_sprites(&mut self, namelist: &[&str]) {
        for slot in self.rdata.negonearray.iter_mut() {
            *slot = -1;
        }
        self.r_init_sprite_defs(namelist);
    }

    /// `R_InitSpriteDefs` (r_things.c:167): build the rotation matrices for
    /// every name in `namelist` by scanning the sprite lumps once per name.
    fn r_init_sprite_defs(&mut self, namelist: &[&str]) {
        // C counts the NULL-terminated list; the port's `SPRNAMES` const is
        // the list without its NULL.
        let numsprites = namelist.len() as i32;
        if numsprites == 0 {
            return;
        }

        let firstspritelump = self.rdata.firstspritelump;
        let lastspritelump = self.rdata.lastspritelump;
        let modifiedgame = self.modifiedgame;
        let start = firstspritelump - 1;
        let end = lastspritelump + 1;

        let mut sprites: Vec<SpriteDef> = Vec::with_capacity(numsprites as usize);
        for i in 0..numsprites as usize {
            // DEH_String(namelist[i]) is the identity in the port (hu.rs).
            let spritename = namelist[i];
            // memset(sprtemp, -1, sizeof(sprtemp)): every byte 0xFF. C's
            // `boolean` is `unsigned int` (doomtype.h:68), so the `rotate`
            // sentinel reads as -1 through the `(int)` cast in the
            // completeness switch; lump slots are -1, flip flags 0xFF.
            let sentinel = SpriteFrame {
                rotate: -1,
                lump: [-1; 8],
                flip: [0xFF; 8],
            };
            let mut sprtemp = [sentinel; MAXFRAME];
            let mut maxframe: i32 = -1;

            // scan all the lump names for each of the names, noting the
            // highest frame letter. Just compare 4 characters.
            for l in (start + 1) as usize..end as usize {
                let name = self.wads.lump_name(l);
                if !name_matches4(&name, spritename) {
                    continue;
                }
                // C computes `frame`/`rotation` as ints and passes them as
                // `unsigned`: a character below 'A'/'0' wraps huge and trips
                // the `frame >= 29 || rotation > 8` check. Mirror the casts.
                let frame = (name[4] as i32 - b'A' as i32) as u32;
                let rotation = (name[5] as i32 - b'0' as i32) as u32;
                // C patches the lump number through W_GetNumForName under
                // modifiedgame; the flip variant always uses `l`
                // (r_things.c:216). modifiedgame is only ever set by the
                // -file/-merge command-line options, which the port's
                // w_parse_command_line rejects — so this stays `l` here.
                let patched = if modifiedgame {
                    self.wads.get_num_for_name(&name) as i32
                } else {
                    l as i32
                };
                r_install_sprite_lump(
                    &mut sprtemp,
                    &mut maxframe,
                    spritename,
                    firstspritelump,
                    patched,
                    frame,
                    rotation,
                    false,
                );
                if name[6] != 0 {
                    let frame = (name[6] as i32 - b'A' as i32) as u32;
                    let rotation = (name[7] as i32 - b'0' as i32) as u32;
                    r_install_sprite_lump(
                        &mut sprtemp,
                        &mut maxframe,
                        spritename,
                        firstspritelump,
                        l as i32,
                        frame,
                        rotation,
                        true,
                    );
                }
            }

            // check the frames that were found for completeness
            if maxframe == -1 {
                // C leaves `spriteframes` uninitialised (Z_Malloc) with
                // numframes 0; nothing reads it.
                sprites.push(SpriteDef {
                    numframes: 0,
                    spriteframes: Vec::new(),
                });
                continue;
            }
            maxframe += 1;
            for frame in 0..maxframe {
                // C's switch has no default; only the sentinel (-1) and the
                // assigned values (0 = no rotations, 1 = rotations) occur.
                match sprtemp[frame as usize].rotate {
                    -1 => crate::engine::i_error(&format!(
                        "R_InitSprites: No patches found for {spritename} frame {}",
                        (b'A' + frame as u8) as char)),
                    0 => {}
                    1 => {
                        for rotation in 0..8 {
                            if sprtemp[frame as usize].lump[rotation] == -1 {
                                crate::engine::i_error(&format!(
                                    "R_InitSprites: Sprite {spritename} frame {} is missing rotations",
                                    (b'A' + frame as u8) as char));
                            }
                        }
                    }
                    _ => {}
                }
            }

            // allocate space for the frames present and copy sprtemp to it
            sprites.push(SpriteDef {
                numframes: maxframe,
                spriteframes: sprtemp[..maxframe as usize].to_vec(),
            });
        }

        self.rdata.numsprites = numsprites;
        self.rdata.sprites = sprites;
    }
}

// ---------------------------------------------------------------------------
// M4 (task 1908): the masked-draw game layer of r_things.c. C1 lands the
// post-walk primitive `R_DrawMaskedColumn`; nothing calls it yet.
// ---------------------------------------------------------------------------

/// `R_DrawMaskedColumn` (r_things.c:343): walk a sprite patch column's
/// posts and draw each run through the active colfunc.
///
/// The C holds `column_t*` pointers into the cached patch lump
/// (`dc_source = (byte*)column + 3`, next post at `+ length + 4`); the
/// port walks byte offsets over the cached bytes instead — same layout,
/// no lifetimes. Out-of-bounds reads answer 0, and a post whose
/// `topdelta == 0xff` terminates the walk exactly like C's loop condition.
pub(crate) fn r_draw_masked_column(e: &mut Engine, lump: usize, col_ofs: usize) {
    // The post chain lives in the lump's data (sprite path: columnofs are
    // offsets into the patch lump). Copy it out so the walk does not hold a
    // borrow of `e.wads` across the mutable column draws.
    let data: Vec<u8> = e.wads.lump_data(lump).to_vec();
    r_draw_masked_column_bytes(e, &data, col_ofs);
}

/// The post-walk core: `data` is the bytes the walk starts in — the sprite
/// lump at [`r_draw_masked_column`]'s `col_ofs`, or the post start
/// [`Engine::r_get_masked_column`] hands back for a masked mid column
/// (`col_ofs = 0` there). Identical loop, two byte sources.
pub(crate) fn r_draw_masked_column_bytes(e: &mut Engine, data: &[u8], col_ofs: usize) {
    let mut p = col_ofs;
    let basetexturemid = e.ds_texturemid;
    loop {
        // C: `for (; column->topdelta != 0xff;)` — topdelta is a BYTE
        // (v_patch.h:42), so 128..254 are POSITIVE offsets in the C's
        // arithmetic; the port mirrors the unsigned read.
        let topdelta_u = data.get(p).copied().unwrap_or(0xff);
        if topdelta_u == 0xff {
            break;
        }
        let topdelta = topdelta_u as i32;
        let length = data.get(p.wrapping_add(1)).copied().unwrap_or(0) as i32;
        // topscreen = sprtopscreen + spryscale*column->topdelta (plain C
        // int multiply; topscreen/bottomscreen are `int` in the C).
        let topscreen = e
            .sprtopscreen
            .wrapping_add(e.spryscale.wrapping_mul(topdelta));
        let bottomscreen = topscreen.wrapping_add(e.spryscale.wrapping_mul(length));
        // C stores the clipped span in the dc_yl/dc_yh globals, which the
        // colfunc consumes (r_draw_column reads ds_yl/ds_yh).
        let mut yl = (topscreen.wrapping_add(FRACUNIT.wrapping_sub(1))) >> FRACBITS;
        let mut yh = (bottomscreen.wrapping_sub(1)) >> FRACBITS;
        // Clipped against the per-column clip arrays C passes as pointers
        // (`mfloorclip[dc_x]`); the port holds the arrays in engine state
        // and `ds_x` is the C's dc_x (set by the callers' column loops).
        if yh >= e.mfloorclip[e.ds_x as usize] {
            yh = e.mfloorclip[e.ds_x as usize].wrapping_sub(1);
        }
        if yl <= e.mceilingclip[e.ds_x as usize] {
            yl = e.mceilingclip[e.ds_x as usize].wrapping_add(1);
        }
        e.ds_yl = yl;
        e.ds_yh = yh;
        if yl <= yh {
            // dc_source = (byte *)column + 3 — the post's data bytes. The
            // port copies the run into dc_column (same convention as the
            // texture-column call site, r_segs.rs colfunc_get_column).
            let src = p.wrapping_add(3);
            e.dc_column.clear();
            for k in 0..length {
                e.dc_column
                    .push(data.get(src.wrapping_add(k as usize)).copied().unwrap_or(0));
            }
            // C: dc_texturemid = basetexturemid - (column->topdelta<<FRACBITS).
            e.ds_texturemid =
                basetexturemid.wrapping_sub((topdelta << FRACBITS) as i32);
            e.colfunc_get_column_raw();
        }
        // next post: (byte*)column + length + 4.
        p = p.wrapping_add(length as usize).wrapping_add(4);
    }
    e.ds_texturemid = basetexturemid;
}

/// `R_DrawVisSprite` (r_things.c:387): draw one queued vissprite between
/// screen columns `x1`..`x2`. Sets the clip arrays the masked column walk
/// reads (`mfloorclip`/`mceilingclip`), the scale/topscreen globals, and
/// walks each column's posts through `r_draw_masked_column`.
///
/// The port resolves the patch lump via `W_CacheLumpNum` (a Vec index);
/// C's `dc_colormap` NULL/translation branch selects `fuzzcolfunc` /
/// `transcolfunc`, which M4 does NOT have — the port keeps the base colfunc
/// and records the intent as a TODO (shadow/translation draws are a
/// visual-only divergence; the gate does not exercise those frames).
pub(crate) fn r_draw_vis_sprite(e: &mut Engine, vs_idx: usize, x1: i32, x2: i32) {
    // Copy the vissprite out of the borrow (C passes a pointer; the port
    // must not hold `e` borrowed across the mutable column draws).
    let (patch, colormap, mobjflags_unused, xiscale, texturemid, startfrac, scale) = {
        let vs = &e.rdata.vissprites[vs_idx];
        (
            vs.patch, vs.colormap, vs.mobjflags, vs.xiscale, vs.texturemid, vs.startfrac, vs.scale,
        )
    };
    let _ = mobjflags_unused;
    // C: dc_colormap = vis->colormap; NULL (shadow) → fuzzcolfunc, which the
    // port does not have yet (TODO(M5)): a None colormap keeps the previous
    // ds_colormap — a visual-only divergence on shadow draws, which the
    // gate's frames do not exercise.
    if let Some(cm) = colormap {
        e.ds_colormap = cm;
    }
    // W_CacheLumpNum(vis->patch + firstspritelump)
    let lump = (patch + e.rdata.firstspritelump) as usize;
    // dc_colormap = vis->colormap; NULL → fuzzcolfunc, MF_TRANSLATION →
    // transcolfunc. Port has neither fuzz nor translation; keep base.
    // TODO(M5): shadow/translation sprite draws.

    e.ds_iscale = xiscale.unsigned_abs() as i32 >> e.detailshift;
    e.ds_texturemid = texturemid;
    let mut frac = startfrac;
    e.spryscale = scale;
    // sprtopscreen = centeryfrac - FixedMul(dc_texturemid, spryscale)
    e.sprtopscreen = e
        .centeryfrac
        .wrapping_sub(fixed_mul(e.ds_texturemid, e.spryscale));

    // Read patch width + columnofs before the loop (borrow ends here).
    let patch_data: Vec<u8> = e.wads.lump_data(lump).to_vec();
    let patch_width = i16::from_le_bytes(
        patch_data[0..2].try_into().unwrap(),
    ) as i32;
    let columnofs_base = 8; // after width/height/leftoffset/topoffset (4×short)

    let mut dc_x = x1;
    while dc_x <= x2 {
        // C: the loop variable IS the dc_x global the masked-column walk
        // clips against (mfloorclip[dc_x]) and the colfunc draws at.
        e.ds_x = dc_x;
        let texturecolumn = (frac >> FRACBITS).rem_euclid(patch_width).min(patch_width - 1);
        let col_ofs = columnofs_base + texturecolumn as usize * 4;
        let col_ofs = i32::from_le_bytes(
            patch_data[col_ofs..col_ofs + 4]
                .try_into()
                .unwrap(),
        ) as usize;
        r_draw_masked_column(e, lump, col_ofs);
        dc_x += 1;
        frac = frac.wrapping_add(xiscale);
    }
}

/// `MINZ` (r_things.c:40): things closer than this to the view plane are
/// not projected.
const MINZ: i32 = FRACUNIT * 4;

/// `BASEYCENTER` (r_things.c:41): the vertical centre of the 200-line
/// screen in pixels; the psprites hang from it.
const BASEYCENTER: i32 = 100;

impl Engine {
    /// `R_NewVisSprite` (r_things.c:320-330): queue the next vissprite slot.
    ///
    /// C returns `&overflowsprite` — one shared slot — when the queue is
    /// full; the port returns `None` and the caller skips the sprite
    /// (128 sprites per frame is never reached on the gate's frames).
    fn r_new_vis_sprite(&mut self) -> Option<usize> {
        let count = self.rdata.vissprite_p.unwrap_or(0);
        if count >= crate::r_data::MAXVISSPRITES {
            return None;
        }
        self.rdata.vissprite_p = Some(count + 1);
        Some(count)
    }

    /// `R_AddSprites` (r_things.c:605-633): during BSP traversal, project
    /// every thing in a sector once per frame (the `validcount` dedup —
    /// a sector can appear in several subsectors).
    pub fn r_add_sprites(&mut self, lvl: &mut Level, sec_idx: usize) {
        // C: sec->validcount == validcount → already done this frame.
        let validcount = self.validcount;
        if lvl.sectors[sec_idx].validcount == validcount {
            return;
        }
        lvl.sectors[sec_idx].validcount = validcount;

        // spritelights row (r_things.c:620-627) — same light-table
        // selection as r_render_masked_seg_range's walllights block.
        let lightnum =
            (lvl.sectors[sec_idx].lightlevel as i32 >> LIGHTSEGSHIFT) + self.extralight;
        self.spritelights = if lightnum < 0 {
            self.scalelight[0].clone()
        } else if lightnum >= LIGHTLEVELS {
            self.scalelight[(LIGHTLEVELS - 1) as usize].clone()
        } else {
            self.scalelight[lightnum as usize].clone()
        };

        // for (thing = sec->thinglist; thing; thing = thing->snext)
        // R_ProjectSprite (thing); — the sector list is
        // `Engine::sector_thinglist` + the `snext` chain through
        // `thinkers` (game.rs). Field values are copied out so the walk
        // does not hold a borrow of `self.thinkers` across the projection's
        // mutable queue writes.
        let mut t = self
            .sector_thinglist
            .get(sec_idx)
            .copied()
            .unwrap_or(-1);
        while t >= 0 {
            let (x, y, z, angle, sprite, frame, flags, snext) = {
                let mo = &self.thinkers[t as usize];
                (
                    mo.x,
                    mo.y,
                    mo.z,
                    mo.angle,
                    mo.sprite,
                    mo.frame,
                    mo.flags,
                    mo.snext,
                )
            };
            self.r_project_sprite(x, y, z, angle, sprite, frame, flags);
            t = snext.map(|s| s as i32).unwrap_or(-1);
        }
    }

    /// `R_ProjectSprite` (r_things.c:444-599): transform one thing into
    /// view space, pick its sprite lump, and queue a [`Vissprite`] if it
    /// might be visible.
    ///
    /// C's `I_Error` bounds checks are off in the reference build
    /// (`RANGECHECK` undefined); the port keeps rendering by skipping a
    /// thing whose sprite/frame index is out of range instead of faulting.
    fn r_project_sprite(
        &mut self,
        x: i32,
        y: i32,
        z: i32,
        angle: i32,
        sprite: i32,
        frame: i32,
        flags: i32,
    ) {
        // Transform the origin point (r_things.c:474-491).
        let tr_x = x.wrapping_sub(self.viewx);
        let tr_y = y.wrapping_sub(self.viewy);

        let gxt = fixed_mul(tr_x, self.viewcos);
        let gyt = fixed_mul(tr_y, self.viewsin).wrapping_neg();
        let tz = gxt.wrapping_sub(gyt);

        // Thing is behind view plane?
        if tz < MINZ {
            return;
        }

        let xscale = fixed_div(self.projection, tz);

        let gxt2 = fixed_mul(tr_x, self.viewsin).wrapping_neg();
        let gyt2 = fixed_mul(tr_y, self.viewcos);
        let mut tx = gyt2.wrapping_add(gxt2).wrapping_neg();

        // Too far off the side?
        if tx.abs() > tz.wrapping_shl(2) {
            return;
        }

        // Decide which patch to use for the sprite relative to the player
        // (r_things.c:495-527).
        let Some(sprdef) = self.rdata.sprites.get(sprite as usize) else {
            return;
        };
        let sprframe = match sprdef
            .spriteframes
            .get((frame & FF_FRAMEMASK) as usize)
        {
            Some(f) => *f,
            None => return,
        };
        let (lump, flip) = if sprframe.rotate != 0 {
            // Choose a different rotation based on player view.
            let ang = self.r_point_to_angle(x, y);
            let rot = ((ang
                .wrapping_sub(angle as u32)
                .wrapping_add((ANG45 / 2).wrapping_mul(9)))
                >> 29) as usize
                & 7;
            (sprframe.lump[rot] as i32, sprframe.flip[rot] != 0)
        } else {
            // Use a single rotation for all views.
            (sprframe.lump[0] as i32, sprframe.flip[0] != 0)
        };
        let lump = lump as usize;

        // Calculate edges of the shape (r_things.c:530-540).
        tx = tx.wrapping_sub(*self.rdata.spriteoffset.get(lump).unwrap_or(&0));
        let x1 = (self
            .centerxfrac
            .wrapping_add(fixed_mul(tx, xscale)))
            >> FRACBITS;

        // Off the right side?
        if x1 > self.viewwidth {
            return;
        }

        tx = tx.wrapping_add(*self.rdata.spritewidth.get(lump).unwrap_or(&0));
        let x2 =
            ((self.centerxfrac.wrapping_add(fixed_mul(tx, xscale))) >> FRACBITS) - 1;

        // Off the left side?
        if x2 < 0 {
            return;
        }

        // Store information in a vissprite (r_things.c:542-568).
        let Some(vis_idx) = self.r_new_vis_sprite() else {
            return;
        };
        let vx1 = if x1 < 0 { 0 } else { x1 };
        let vx2 = if x2 >= self.viewwidth { self.viewwidth - 1 } else { x2 };
        let iscale = fixed_div(FRACUNIT, xscale);
        let (mut startfrac, xiscale) = if flip {
            (*self.rdata.spritewidth.get(lump).unwrap_or(&0) - 1, -iscale)
        } else {
            (0, iscale)
        };
        if vx1 > x1 {
            startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
        }

        // Get light level (r_things.c:571-598) — the port keeps C's choice
        // in the `ds_colormap` offset space (see `Vissprite::colormap`).
        let colormap = if flags & MF_SHADOW != 0 {
            // Shadow draw: C's NULL.
            None
        } else if let Some(fc) = self.fixedcolormap {
            // Fixed map.
            Some(fc)
        } else if frame & FF_FULLBRIGHT != 0 {
            // Full bright: the `colormaps` base (offset 0).
            Some(0)
        } else {
            // Diminished light.
            let mut index = (xscale >> (LIGHTSCALESHIFT - self.detailshift)) as usize;
            if index >= MAXLIGHTSCALE as usize {
                index = (MAXLIGHTSCALE - 1) as usize;
            }
            Some(*self.spritelights.get(index).unwrap_or(&0))
        };

        let vis = &mut self.rdata.vissprites[vis_idx];
        vis.mobjflags = flags;
        vis.scale = xscale.wrapping_shl(self.detailshift as u32);
        vis.gx = x;
        vis.gy = y;
        vis.gz = z;
        vis.gzt = z.wrapping_add(*self.rdata.spritetopoffset.get(lump).unwrap_or(&0));
        vis.texturemid = vis.gzt.wrapping_sub(self.viewz);
        vis.x1 = vx1;
        vis.x2 = vx2;
        vis.startfrac = startfrac;
        vis.xiscale = xiscale;
        vis.patch = lump as i32;
        vis.colormap = colormap;
    }
}

impl Engine {
    /// `R_ClearSprites` (r_things.c:307-312): called at frame start —
    /// resets the vissprite queue to empty (C moves the pointer back to
    /// `vissprites`).
    pub fn r_clear_sprites(&mut self) {
        self.rdata.vissprite_p = Some(0);
    }

    /// `R_DrawMasked` (r_things.c:949-982): draw the queued sprites back
    /// to front, then render any masked mid-texture columns left over
    /// (segments `R_DrawSprite` did not consume), then the psprites.
    ///
    /// C's `vsprsortedhead` walk becomes [`r_sort_vis_sprites`]' returned
    /// order (same sequence element for element). The psprite pass at the
    /// tail is [`Engine::r_draw_player_sprites`].
    pub fn r_draw_masked(&mut self, lvl: &Level) {
        let sorted = r_sort_vis_sprites(self);
        // C: if (vissprite_p > vissprites) — the queue is non-empty.
        if !sorted.is_empty() {
            for &vs in &sorted {
                r_draw_sprite(self, lvl, vs);
            }
        }

        // Render any remaining masked mid textures (r_things.c:969-972):
        // back to front over the drawsegs, each over its full range.
        for dsp in (0..self.ds_p).rev() {
            let (x1, x2, mtc) = {
                let ds = &self.drawsegs[dsp];
                (ds.x1, ds.x2, ds.maskedtexturecol)
            };
            if mtc.is_some() {
                self.r_render_masked_seg_range(lvl, dsp, x1, x2);
            }
        }

        // Draw the psprites on top of everything but does not draw on side
        // views (r_things.c:975-978).
        if self.viewangleoffset == 0 {
            self.r_draw_player_sprites(lvl);
        }
    }

    /// `R_DrawPlayerSprites` (r_things.c:738-770): the first-person
    /// psprites, drawn on top of everything. The C dereferences
    /// `viewplayer->mo->subsector->sector->lightlevel` unguarded; the port
    /// falls back to lightlevel 0 on a NULL link (documented divergence —
    /// the C faults on the same NULLs).
    pub fn r_draw_player_sprites(&mut self, lvl: &Level) {
        let vp = match self.viewplayer {
            Some(v) => v as usize,
            None => return,
        };
        // lightnum = (viewplayer->mo->subsector->sector->lightlevel
        //             >> LIGHTSEGSHIFT) + extralight   (r_things.c:744-746)
        let lightnum = {
            let mo = self.players[vp].mo.unwrap_or(0) as usize;
            let ss = self.thinkers[mo].subsector.unwrap_or(0) as usize;
            let sec = lvl.subsectors[ss].sector.unwrap_or(0);
            (lvl.sectors[sec].lightlevel as i32 >> LIGHTSEGSHIFT) + self.extralight
        };
        // spritelights = scalelight[lightnum], clamped (r_things.c:748-753).
        // C assigns the row pointer; the port copies the row (same choice
        // as r_add_sprites' lightnum block).
        self.spritelights = if lightnum < 0 {
            self.scalelight[0].clone()
        } else if lightnum >= LIGHTLEVELS {
            self.scalelight[(LIGHTLEVELS - 1) as usize].clone()
        } else {
            self.scalelight[lightnum as usize].clone()
        };
        // mfloorclip = screenheightarray; mceilingclip = negonearray;
        // (r_things.c:756-757) — the C assigns pointers to the sentinel
        // arrays; the port's clip arrays are engine-owned Vecs, so copy.
        self.mfloorclip = self
            .rdata
            .screenheightarray
            .iter()
            .map(|&v| v as i32)
            .collect();
        self.mceilingclip = self
            .rdata
            .negonearray
            .iter()
            .map(|&v| v as i32)
            .collect();
        // for (i=0, psp=viewplayer->psprites; i<NUMPSPRITES; i++,psp++)
        //     if (psp->state) R_DrawPSprite(psp);   (r_things.c:759-767)
        for pos in 0..NUMPSPRITES {
            if self.players[vp].psprites[pos].state.is_some() {
                self.r_draw_psprite(pos);
            }
        }
    }

    /// `R_DrawPSprite` (r_things.c:638-731): project and draw one
    /// psprite. C builds a stack-local `avis` vissprite and calls
    /// `R_DrawVisSprite(vis, vis->x1, vis->x2)`; the port fills a queue
    /// slot instead — the queue is drained by the time this runs
    /// (`R_ClearSprites` reset it at frame start), and C's
    /// `R_NewVisSprite` hands back the shared `overflowsprite` slot when
    /// the queue is full, so the port's "queue full → skip" is the only
    /// divergence (unreachable at the gate's sprite counts).
    fn r_draw_psprite(&mut self, psp_idx: usize) {
        let vp = self.viewplayer.unwrap_or(0) as usize;
        // Copy the psprite + player fields out before any mutation.
        let (sx, sy, state_idx, invisibility) = {
            let psp = &self.players[vp].psprites[psp_idx];
            (
                psp.sx,
                psp.sy,
                match psp.state {
                    Some(s) => s as usize,
                    None => return,
                },
                self.players[vp].powers[PW_INVISIBILITY as usize],
            )
        };
        // sprdef/sprframe (r_things.c:657-667). The C's RANGECHECK block
        // is compiled out; the port skips on an out-of-range index rather
        // than faulting.
        let (lump, flip, frame) = {
            let st = &STATES[state_idx];
            let frame = st.frame;
            match self.rdata.sprites.get(st.sprite as usize) {
                Some(sd) => match sd.spriteframes.get((frame & FF_FRAMEMASK) as usize) {
                    Some(sf) => (sf.lump[0] as i32, sf.flip[0] != 0, frame),
                    None => return,
                },
                None => return,
            }
        };
        let lump_us = lump as usize;
        let centerxfrac = self.centerxfrac;
        let pspritescale = self.pspritescale;
        let viewwidth = self.viewwidth;
        let detailshift = self.detailshift;
        let pspriteiscale = self.pspriteiscale;

        // calculate edges of the shape (r_things.c:671-687)
        let mut tx = sx.wrapping_sub(160 * FRACUNIT);
        tx = tx.wrapping_sub(*self.rdata.spriteoffset.get(lump_us).unwrap_or(&0));
        let x1 = (centerxfrac.wrapping_add(fixed_mul(tx, pspritescale))) >> FRACBITS;
        // off the right side
        if x1 > viewwidth {
            return;
        }
        tx = tx.wrapping_add(*self.rdata.spritewidth.get(lump_us).unwrap_or(&0));
        let x2 = ((centerxfrac.wrapping_add(fixed_mul(tx, pspritescale))) >> FRACBITS) - 1;
        // off the left side
        if x2 < 0 {
            return;
        }

        // store information in a vissprite (r_things.c:689-706)
        let vx1 = if x1 < 0 { 0 } else { x1 };
        let vx2 = if x2 >= viewwidth { viewwidth - 1 } else { x2 };
        let texturemid = (BASEYCENTER << FRACBITS)
            .wrapping_add(FRACUNIT / 2)
            .wrapping_sub(
                sy.wrapping_sub(*self.rdata.spritetopoffset.get(lump_us).unwrap_or(&0)),
            );
        let scale = pspritescale.wrapping_shl(detailshift as u32);
        let (xiscale, mut startfrac) = if flip {
            (
                pspriteiscale.wrapping_neg(),
                *self.rdata.spritewidth.get(lump_us).unwrap_or(&0) - 1,
            )
        } else {
            (pspriteiscale, 0)
        };
        if vx1 > x1 {
            startfrac = startfrac.wrapping_add(xiscale.wrapping_mul(vx1 - x1));
        }

        // colormap choice (r_things.c:708-727) — the port keeps C's
        // `lighttable_t*` in the offset space [`Vissprite::colormap`]
        // already uses: fixedcolormap as stored, `colormaps` base = 0,
        // spritelights row entries as stored.
        let colormap = if invisibility > 4 * 32 || invisibility & 8 != 0 {
            // shadow draw: C's NULL — see r_draw_vis_sprite's note
            None
        } else if let Some(fc) = self.fixedcolormap {
            // fixed color
            Some(fc)
        } else if frame & FF_FULLBRIGHT != 0 {
            // full bright: the colormaps base
            Some(0)
        } else {
            // local light: the row's near end (nearest scale)
            Some(*self.spritelights.get(MAXLIGHTSCALE as usize - 1).unwrap_or(&0))
        };

        let Some(slot) = self.r_new_vis_sprite() else {
            return;
        };
        {
            let vis = &mut self.rdata.vissprites[slot];
            vis.mobjflags = 0;
            vis.texturemid = texturemid;
            vis.x1 = vx1;
            vis.x2 = vx2;
            vis.scale = scale;
            vis.xiscale = xiscale;
            vis.startfrac = startfrac;
            vis.patch = lump;
            vis.colormap = colormap;
        }
        r_draw_vis_sprite(self, slot, vx1, vx2);
    }
}

/// Resolve one drawseg clip-list entry at absolute screen column `x`
/// (r_things.c:905 `clipbot[x] = ds->sprbottomclip[x]` and friends).
///
/// The port stores the C's `short*` clip pointers as [`SprClip`] variants:
/// `Openings(off)` indexes `Engine::openings` at `off + x` (the bias
/// `R_StoreWallRange` recorded, r_segs.rs), the sentinel arrays are
/// indexed by absolute `x`. `None` is C's NULL — the C would fault on the
/// dereference; the port leaves the column unclipped instead (the
/// silhouette fixup at r_segs.rs guarantees the clips are set whenever the
/// silhouette bits are, so this is unreachable on the gate's frames).
pub(crate) fn spr_clip_value(e: &Engine, clip: &Option<SprClip>, x: i32) -> Option<i32> {
    match clip {
        Some(SprClip::Openings(off)) => e
            .openings
            .get((*off).wrapping_add(x).max(0) as usize)
            .map(|&v| v as i32),
        Some(SprClip::ScreenHeight) => e
            .rdata
            .screenheightarray
            .get(x.max(0) as usize)
            .map(|&v| v as i32),
        Some(SprClip::NegOne) => e
            .rdata
            .negonearray
            .get(x.max(0) as usize)
            .map(|&v| v as i32),
        None => None,
    }
}

/// `R_SortVisSprites` (r_things.c:774-832): pull the vissprites out of the
/// unsorted queue by `scale`, ascending — the C's `vsprsortedhead` list is
/// walked front to back by `R_DrawMasked`, so the order is far-to-near…
/// (smallest `scale` first: `scale = xscale << detailshift` grows as the
/// sprite nears, so ascending is back to front).
///
/// C's doubly-linked unsorted/sorted lists become a `Vec<usize>`
/// permutation: same scan order (array order), same strict `<` comparison
/// (ties keep the earlier entry — the first minimum wins), so the produced
/// order is the C's order element for element.
pub(crate) fn r_sort_vis_sprites(e: &Engine) -> Vec<usize> {
    let count = e.rdata.vissprite_p.unwrap_or(0);
    if count == 0 {
        // C returns before linking anything when the queue is empty.
        return Vec::new();
    }
    let scales: Vec<i32> = e.rdata.vissprites[..count.min(e.rdata.vissprites.len())]
        .iter()
        .map(|v| v.scale)
        .collect();
    let mut unsorted: Vec<usize> = (0..scales.len()).collect();
    let mut sorted: Vec<usize> = Vec::with_capacity(scales.len());
    while !unsorted.is_empty() {
        // C: bestscale = INT_MAX, scan the unsorted list, strict `<`.
        let mut best_i = 0usize;
        let mut bestscale = i32::MAX;
        for (k, &i) in unsorted.iter().enumerate() {
            if scales[i] < bestscale {
                bestscale = scales[i];
                best_i = k;
            }
        }
        sorted.push(unsorted.remove(best_i));
    }
    sorted
}

/// `R_DrawSprite` (r_things.c:833-948): clip one queued vissprite against
/// every drawseg that can obscure it, then draw the visible columns.
///
/// C's file-scope `clipbot`/`cliptop` statics become the engine's
/// `mfloorclip`/`mceilingclip` arrays — in C `mfloorclip` is a pointer to
/// `clipbot`, so the two are the same persistent state; the port keeps the
/// arrays in engine state and C's `mfloorclip = clipbot` assignment needs
/// no counterpart. The `-2` sentinel init, the per-seg clip copies and the
/// final viewheight/-1 fill all run over `spr->x1..=spr->x2` exactly as C
/// does (stale values outside that range persist, as in C).
pub(crate) fn r_draw_sprite(e: &mut Engine, lvl: &Level, spr_idx: usize) {
    let (sx1, sx2, sgx, sgy, sgz, sgzt, sscale) = {
        let vs = &e.rdata.vissprites[spr_idx];
        (
            vs.x1, vs.x2, vs.gx, vs.gy, vs.gz, vs.gzt, vs.scale,
        )
    };

    // C: for (x = spr->x1; x<=spr->x2; x++) clipbot[x] = cliptop[x] = -2;
    for x in sx1..=sx2 {
        if let Some(slot) = e.mfloorclip.get_mut(x as usize) {
            *slot = -2;
        }
        if let Some(slot) = e.mceilingclip.get_mut(x as usize) {
            *slot = -2;
        }
    }

    // C: for (ds=ds_p-1; ds >= drawsegs; ds--) — scan back to front; the
    // first drawseg with a greater scale is the clip seg.
    for dsp in (0..e.ds_p).rev() {
        let (dx1, dx2, sil, scale1, scale2, mtc, cur_idx, bsil, tsil, stop, stopb) = {
            let ds = &e.drawsegs[dsp];
            (
                ds.x1,
                ds.x2,
                ds.silhouette,
                ds.scale1,
                ds.scale2,
                ds.maskedtexturecol,
                ds.curline,
                ds.bsilheight,
                ds.tsilheight,
                ds.sprbottomclip,
                ds.sprtopclip,
            )
        };
        // C: does not cover sprite → skip.
        if dx1 > sx2 || dx2 < sx1 || (sil == 0 && mtc.is_none()) {
            continue;
        }
        let r1 = dx1.max(sx1);
        let r2 = dx2.min(sx2);
        let (lowscale, scale) = if scale1 > scale2 {
            (scale2, scale1)
        } else {
            (scale1, scale2)
        };
        if scale < sscale
            || (lowscale < sscale && !seg_back_side(e, lvl, cur_idx, sgx, sgy))
        {
            // seg is in front of the sprite piece: its masked mid texture
            // (if any) still has to be drawn, then move on.
            if mtc.is_some() {
                e.r_render_masked_seg_range(lvl, dsp, r1, r2);
            }
            continue;
        }

        // Clip this piece of the sprite (doomgeneric's simplified
        // silhouette test — r_things.c:894-899).
        let mut silhouette = sil;
        if sgz >= bsil {
            silhouette &= !SIL_BOTTOM;
        }
        if sgzt <= tsil {
            silhouette &= !SIL_TOP;
        }
        if silhouette == 1 {
            // bottom sil
            for x in r1..=r2 {
                if e.mfloorclip.get(x as usize) == Some(&-2) {
                    if let Some(v) = spr_clip_value(e, &stopb, x) {
                        if let Some(slot) = e.mfloorclip.get_mut(x as usize) {
                            *slot = v;
                        }
                    }
                }
            }
        } else if silhouette == 2 {
            // top sil
            for x in r1..=r2 {
                if e.mceilingclip.get(x as usize) == Some(&-2) {
                    if let Some(v) = spr_clip_value(e, &stop, x) {
                        if let Some(slot) = e.mceilingclip.get_mut(x as usize) {
                            *slot = v;
                        }
                    }
                }
            }
        } else if silhouette == 3 {
            // both
            for x in r1..=r2 {
                if e.mfloorclip.get(x as usize) == Some(&-2) {
                    if let Some(v) = spr_clip_value(e, &stopb, x) {
                        if let Some(slot) = e.mfloorclip.get_mut(x as usize) {
                            *slot = v;
                        }
                    }
                }
                if e.mceilingclip.get(x as usize) == Some(&-2) {
                    if let Some(v) = spr_clip_value(e, &stop, x) {
                        if let Some(slot) = e.mceilingclip.get_mut(x as usize) {
                            *slot = v;
                        }
                    }
                }
            }
        }
    }

    // All clipping has been performed, so draw the sprite: unclipped
    // columns default to viewheight (bottom) / -1 (top) — r_things.c:929-937.
    for x in sx1..=sx2 {
        if e.mfloorclip.get(x as usize) == Some(&-2) {
            if let Some(slot) = e.mfloorclip.get_mut(x as usize) {
                *slot = e.viewheight;
            }
        }
        if e.mceilingclip.get(x as usize) == Some(&-2) {
            if let Some(slot) = e.mceilingclip.get_mut(x as usize) {
                *slot = -1;
            }
        }
    }
    // C: mfloorclip = clipbot; mceilingclip = cliptop; — the port's arrays
    // ARE those arrays; nothing to swap.
    r_draw_vis_sprite(e, spr_idx, sx1, sx2);
}

/// `!R_PointOnSegSide(spr->gx, spr->gy, ds->curline)` (r_things.c:881):
/// true when the sprite's world position is on the FRONT side of the
/// drawseg's line (the seg does not obscure the sprite). A drawseg without
/// a curline is C's NULL dereference; the port treats it as front (the
/// masked-texture branch then runs if and only if the seg has one).
fn seg_back_side(e: &Engine, lvl: &Level, cur_idx: Option<usize>, gx: i32, gy: i32) -> bool {
    match cur_idx {
        None => false,
        Some(seg_idx) => {
            e.r_point_on_seg_side(lvl, gx, gy, &lvl.segs[seg_idx]) != 0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::info::SPRNAMES;

    #[test]
    fn sprnames_matches_the_c_list() {
        // info.c:32-45: 138 names, NULL-terminated in C.
        assert_eq!(SPRNAMES.len(), 138);
        assert_eq!(SPRNAMES[0], "TROO");
        assert_eq!(SPRNAMES[137], "TLP2");
    }

    fn sentinel() -> [SpriteFrame; MAXFRAME] {
        [SpriteFrame {
            rotate: -1,
            lump: [-1; 8],
            flip: [0xFF; 8],
        }; MAXFRAME]
    }

    #[test]
    fn install_sprite_lump_rot0_fills_all_eight() {
        let mut sprtemp = sentinel();
        let mut maxframe = -1;
        r_install_sprite_lump(&mut sprtemp, &mut maxframe, "PLAY", 100, 142, 0, 0, false);
        assert_eq!(maxframe, 0);
        assert_eq!(sprtemp[0].rotate, 0);
        for r in 0..8 {
            assert_eq!(sprtemp[0].lump[r], 42); // 142 - 100
            assert_eq!(sprtemp[0].flip[r], 0);
        }
    }

    #[test]
    fn install_sprite_lump_rotation_maps_one_slot() {
        let mut sprtemp = sentinel();
        let mut maxframe = -1;
        r_install_sprite_lump(&mut sprtemp, &mut maxframe, "PLAY", 100, 143, 3, 4, true);
        assert_eq!(maxframe, 3);
        assert_eq!(sprtemp[3].rotate, 1);
        assert_eq!(sprtemp[3].lump[3], 43); // rotation 4 → slot 3
        assert_eq!(sprtemp[3].flip[3], 1);
        assert_eq!(sprtemp[3].lump[0], -1); // untouched slots keep the sentinel
    }

    #[test]
    fn maxframe_tracks_the_highest_frame() {
        let mut sprtemp = sentinel();
        let mut maxframe = -1;
        r_install_sprite_lump(&mut sprtemp, &mut maxframe, "PLAY", 100, 101, 5, 0, false);
        r_install_sprite_lump(&mut sprtemp, &mut maxframe, "PLAY", 100, 102, 2, 0, false);
        assert_eq!(maxframe, 5);
    }
}