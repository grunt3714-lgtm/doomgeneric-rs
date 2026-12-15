//! `P_ArchiveWorld` / `P_UnArchiveWorld` (ref `p_saveg.c:1484-1572`).
//!
//! The world section of a `.dsg` save: every sector, then every linedef (and
//! the sidedefs its sidenums reach). **No padding anywhere in this section** —
//! every field is a 16-bit LE word (`saveg_write16`), in the C's field order:
//!
//! * sectors — `numsectors` iterations, 14 bytes each: `floorheight >>
//!   FRACBITS`, `ceilingheight >> FRACBITS`, `floorpic`, `ceilingpic`,
//!   `lightlevel`, `special`, `tag` (p_saveg.c:1493-1502).
//! * lines — `numlines` iterations: `flags`, `special`, `tag`, then for
//!   `j = 0,1`: **skip when `li->sidenum[j] == -1`**, else from
//!   `sides[sidenum[j]]`: `textureoffset >> FRACBITS`, `rowoffset >>
//!   FRACBITS`, `toptexture`, `bottomtexture`, `midtexture` — 10 bytes per
//!   present side (p_saveg.c:1506-1524).
//!
//! `numsectors` / `numlines` are the C globals set by `P_LoadSectors` /
//! `P_LoadLineDefs` (p_setup.c:272, 401) — the loaded map's sector/linedef
//! counts, i.e. `level.sectors.len()` / `level.lines.len()` in the port (not
//! `totallines`, which is a different, per-sector-summed count).
//!
//! `P_UnArchiveWorld` (p_saveg.c:1532-1572) mirrors the write exactly: the
//! heights come back as `saveg_read16() << FRACBITS` (the ref shifts — the
//! stored word is the `>> FRACBITS` truncation), and each restored sector has
//! its `specialdata` and `soundtarget` zeroed. The port's `Engine.sectors` —
//! the `game::Sector` subset the state hash reads, normally kept in step with
//! `level.sectors` by `Engine::sync_sector_state` once per frame — is
//! refreshed here for every restored sector with the same conversions.
//!
//! # Sidedef texture numbers
//!
//! The file stores the sidedef's three textures as *texture numbers*: the C
//! resolves the names once at map load (`R_TextureNumForName`,
//! p_setup.c:491-493) and `P_ArchiveWorld` writes the stored shorts. The
//! port's [`Side`](crate::p_setup::Side) still carries only the 8-byte names —
//! the renderer's `textures[]` table is the renderer task's (see `p_setup.rs`
//! module docs) — so [`texture_index_map`] rebuilds the same table straight
//! from the WAD's TEXTURE1/TEXTURE2 directory: the index is the entry's
//! directory position (r_data.c:421, 551-606), a name lookup returns the
//! **first** directory entry with that name (the hash chain is built in
//! directory order and scanned from the head, r_data.c:429-441, 755-763), and
//! the `"-NoTexture"` marker resolves to 0 (r_data.c:750).
//! `unarchive_world` consumes the three words without restoring them: the
//! names are the source of truth and gameplay never changes them in the port
//! (`P_ChangeSwitchTexture` does not swap textures here). When the renderer
//! lands a texture table, this local resolution should be replaced by it.
//!
//! Source of truth: `ref/doomgeneric/doomgeneric/p_saveg.c:1484-1572`,
//! `r_data.c:404-443, 451-626, 744-787`, and the port structs in
//! `port/crates/doom/src/p_setup.rs` (`Sector`, `Line`, `Side`).

use std::collections::HashMap;

use crate::engine::{i_error, Engine};
use crate::p_setup::FRACBITS;
use crate::w_wad::Wads;

use super::{SaveReader, SaveWriter};

/// `saveg_read16() << FRACBITS` (p_saveg.c:1543): a stored 16-bit word back
/// into fixed. Done through i64 so the shift can never trip a debug overflow
/// check (the same trick as `p_setup.rs`'s `fx`); the result always fits
/// `i32` for an `i16` input.
fn fx(v: i16) -> i32 {
    ((v as i64) << FRACBITS) as i32
}

/// `P_ArchiveWorld` (p_saveg.c:1484).
///
/// The C loops the globals `sectors`/`numsectors` and `lines`/`numlines` —
/// the loaded map; no level is loaded at the title screen, where those
/// globals are 0/NULL and both loops are no-ops. The early return mirrors
/// that (and `G_DoSaveGame` is level-only in the harness cases anyway).
pub fn archive_world(w: &mut SaveWriter, e: &Engine) {
    let Some(level) = e.level.as_ref() else {
        return;
    };

    // The texture numbers the sidedef records hold (module docs above).
    let texnums = texture_index_map(&e.wads);

    // do sectors (p_saveg.c:1493)
    for i in 0..level.numsectors() {
        let sec = &level.sectors[i as usize];
        w.write16((sec.floorheight >> FRACBITS) as i16);
        w.write16((sec.ceilingheight >> FRACBITS) as i16);
        w.write16(sec.floorpic);
        w.write16(sec.ceilingpic);
        w.write16(sec.lightlevel);
        w.write16(sec.special); // needed?
        w.write16(sec.tag); // needed?
    }

    // do lines (p_saveg.c:1506)
    let secdump = std::env::var_os("DOOM1048_SECDUMP").is_some();
    for i in 0..level.numlines() {
        let li = &level.lines[i as usize];
        if secdump {
            eprint!("SECDUMP line {i} flags={} special={} tag={}", li.flags, li.special, li.tag);
            for j in 0..2 {
                if li.sidenum[j] == -1 {
                    continue;
                }
                let si = &level.sides[li.sidenum[j] as usize];
                eprint!(
                    " | side {} off={} row={} top={} bot={} mid={}",
                    li.sidenum[j],
                    (si.textureoffset >> FRACBITS),
                    (si.rowoffset >> FRACBITS),
                    texture_num(&texnums, &si.toptexture),
                    texture_num(&texnums, &si.bottomtexture),
                    texture_num(&texnums, &si.midtexture)
                );
            }
            eprintln!();
        }
        w.write16(li.flags);
        w.write16(li.special);
        w.write16(li.tag);
        for j in 0..2 {
            if li.sidenum[j] == -1 {
                continue;
            }
            let si = &level.sides[li.sidenum[j] as usize];
            w.write16((si.textureoffset >> FRACBITS) as i16);
            w.write16((si.rowoffset >> FRACBITS) as i16);
            w.write16(texture_num(&texnums, &si.toptexture));
            w.write16(texture_num(&texnums, &si.bottomtexture));
            w.write16(texture_num(&texnums, &si.midtexture));
        }
    }
}

/// `P_UnArchiveWorld` (p_saveg.c:1532).
///
/// As at the title screen there is no level to restore into; the C's globals
/// are untouched and nothing is read. (A truncated savegame past this point
/// is a harness fault — the reads panic, as [`SaveReader`] documents.)
pub fn unarchive_world(r: &mut SaveReader, e: &mut Engine) {
    let Some(level) = e.level.as_mut() else {
        return;
    };

    // do sectors (p_saveg.c:1541)
    for i in 0..level.numsectors() {
        let sec = &mut level.sectors[i as usize];
        sec.floorheight = fx(r.read16());
        sec.ceilingheight = fx(r.read16());
        sec.floorpic = r.read16();
        sec.ceilingpic = r.read16();
        sec.lightlevel = r.read16();
        sec.special = r.read16();
        sec.tag = r.read16();
        sec.specialdata = None; // sec->specialdata = 0
        sec.soundtarget = None; // sec->soundtarget = 0
    }

    // do lines (p_saveg.c:1555)
    for i in 0..level.numlines() {
        let li = &mut level.lines[i as usize];
        li.flags = r.read16();
        li.special = r.read16();
        li.tag = r.read16();
        for j in 0..2 {
            if li.sidenum[j] == -1 {
                continue;
            }
            let si = &mut level.sides[li.sidenum[j] as usize];
            si.textureoffset = fx(r.read16());
            si.rowoffset = fx(r.read16());
            // The file's texture numbers are derived from the sidedef's
            // names (module docs); consume them to keep the stream aligned,
            // the names staying the source of truth.
            let _toptexture = r.read16();
            let _bottomtexture = r.read16();
            let _midtexture = r.read16();
        }
    }

    // Refresh the state-hash view (`Engine.sectors` / `Engine.numsectors`)
    // from the restored sectors: the C's global `sectors`/`numsectors` ARE
    // the live map, and the port mirrors them exactly the way
    // `Engine::sync_sector_state` does once per frame (engine.rs) — heights
    // stay fixed_t, the shorts widen to i32. Idempotent with the per-frame
    // sync; it just makes the view correct between the load and the next
    // `doomgeneric_tick`.
    let view: Vec<crate::game::Sector> = e
        .level
        .as_ref()
        .expect("level restored above")
        .sectors
        .iter()
        .map(|s| crate::game::Sector {
            floorheight: s.floorheight,
            ceilingheight: s.ceilingheight,
            lightlevel: s.lightlevel as i32,
            special: s.special as i32,
            floorpic: s.floorpic as i32,
            ceilingpic: s.ceilingpic as i32,
        })
        .collect();
    e.numsectors = view.len() as i32;
    e.sectors = view;
}

/// Canonical key for the `strncasecmp(a, b, 8)` name comparison
/// (r_data.c:759): ASCII case-folded, stopped at the first NUL — once either
/// name ends, the rest is irrelevant, so truncating both at their NULs and
/// comparing is equivalent.
fn tex_name_key(name: &[u8; 8]) -> [u8; 8] {
    let mut key = *name;
    if let Some(z) = key.iter().position(|&c| c == 0) {
        key[z..].fill(0);
    }
    for b in key.iter_mut() {
        if b.is_ascii_lowercase() {
            *b = b.to_ascii_uppercase();
        }
    }
    key
}

/// The texture name -> number table `R_InitTextures` builds (r_data.c:404-443,
/// 551-606): the index is the entry's position in the TEXTURE1 directory,
/// then TEXTURE2's (commercial IWADs only), and a name lookup returns the
/// **first** directory entry with that name.
///
/// The port does not carry the renderer's `textures[]` table yet (renderer
/// task; `p_setup.rs` keeps the sidedefs' names instead), but the savegame
/// stores the numbers, so the table is rebuilt here straight from the WAD.
/// `DEH_String` is the identity for the harness cases, so the lump names are
/// literal.
fn texture_index_map(wads: &Wads) -> HashMap<[u8; 8], i32> {
    let mut map = HashMap::new();
    let mut index: i32 = 0;

    // TEXTURE1 is mandatory (the C's W_CacheLumpName I_Errors without it);
    // TEXTURE2 only exists in the commercial IWADs.
    let texture1 = wads.get_num_for_name(b"TEXTURE1");
    let texture2 = wads.check_num_for_name(b"TEXTURE2");
    let mut lumps = vec![(texture1, wads.lump_length(texture1))];
    if texture2 >= 0 {
        lumps.push((texture2 as usize, wads.lump_length(texture2 as usize)));
    }

    for (lump, maxoff) in lumps {
        let data = match wads.read_lump(lump) {
            Ok(d) => d,
            Err(err) => i_error(&format!("R_InitTextures: TEXTURE lump {lump}: {err}")),
        };
        // Header: the entry count (LONG at offset 0); the directory of int
        // offsets follows at offset 4 (`directory = maptex+1`, an `int*`).
        let count =
            i32::from_le_bytes(data[0..4].try_into().expect("TEXTURE header")).max(0);
        for i in 0..count {
            let at = 4 + i as usize * 4;
            let offset =
                i32::from_le_bytes(data[at..at + 4].try_into().expect("directory")) as i32;
            if offset > maxoff {
                i_error("R_InitTextures: bad texture directory");
            }
            // maptexture_t (PACKEDATTR, r_data.c:74): name[8] at the entry,
            // then masked(4) width(2) height(2) obsolete(4) patchcount(2);
            // only the name keys the table.
            let o = offset as usize;
            let name: [u8; 8] = data[o..o + 8].try_into().expect("texture name");
            // First entry in directory order wins (the hash chain's scan
            // order, r_data.c:423-441), hence `or_insert`.
            map.entry(tex_name_key(&name)).or_insert(index);
            index += 1;
        }
    }
    map
}

/// `R_TextureNumForName` (r_data.c:775) for one sidedef texture name: the
/// `"-NoTexture"` marker resolves to 0 (r_data.c:750); a missing name is the
/// C's I_Error — which could only already have fired at map load, since the
/// C resolves every sidedef name there (p_setup.c:491-493).
fn texture_num(map: &HashMap<[u8; 8], i32>, name: &[u8; 8]) -> i16 {
    if name.first() == Some(&b'-') {
        return 0;
    }
    match map.get(&tex_name_key(name)) {
        Some(&i) => i as i16,
        None => {
            let n = name.iter().position(|&c| c == 0).unwrap_or(8);
            let s = String::from_utf8_lossy(&name[..n]).into_owned();
            i_error(&format!("R_TextureNumForName: {s} not found"));
        }
    }
}