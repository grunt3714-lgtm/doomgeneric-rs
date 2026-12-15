//! `P_ArchiveSpecials` / `P_UnArchiveSpecials` (ref `p_saveg.c:1704-1890`).
//!
//! Byte-exact port of the specials section of the savegame: one tagged
//! record per live specials thinker, then the `tc_endspecials` terminator.
//!
//! * [`archive_specials`] walks `e.thinkers` **in order** (the port's Vec is
//!   spawn-ordered, matching the C `thinkercap` walk oldest-first; the port's
//!   removal convention leaves deleted thinkers in place with `spec == None`,
//!   which C removes from the list outright). Mobj thinkers (`is_mobj`) are
//!   skipped — in C their `P_MobjThinker` function matches none of the
//!   if-chain arms. Dispatch is on `Thinker::spec`
//!   (`crate::p_spec`: `SPEC_LIGHTFLASH=1, SPEC_STROBE=2, SPEC_GLOW=3,
//!   SPEC_FIREFLICKER=4, SPEC_PLAT=5, SPEC_DOOR=6, SPEC_FLOOR=7,
//!   SPEC_CEILING=8`) to the ref's `specials_e` tag + struct:
//!   - `SPEC_CEILING` → `tc_ceiling=0` + `saveg_write_ceiling_t` (:944)
//!   - `SPEC_DOOR` → `tc_door=1` + `saveg_write_vldoor_t` (:1011)
//!   - `SPEC_FLOOR` → `tc_floor=2` + `saveg_write_floormove_t` (:1075)
//!   - `SPEC_PLAT` → `tc_plat=3` + `saveg_write_plat_t` (:1151)
//!   - `SPEC_LIGHTFLASH` → `tc_flash=4` + `saveg_write_lightflash_t` (:1221)
//!   - `SPEC_STROBE` → `tc_strobe=5` + `saveg_write_strobe_t` (:1276)
//!   - `SPEC_GLOW` → `tc_glow=6` + `saveg_write_glow_t` (:1325)
//!   - **`SPEC_FIREFLICKER` (and `None`) → write NOTHING.** The ref's
//!     `P_ArchiveSpecials` is an if-chain with no default case: a
//!     `T_FireFlicker` thinker matches no tag and is silently skipped. The
//!     port reproduces that skip byte-for-byte.
//!
//!   Per record: tag byte, then `write_pad()`, then the struct. Every struct
//!   begins with the `saveg_write_thinker_t` triple (`prev`, `next`,
//!   `function`, p_saveg.c:285): `prev`/`next` of a linked thinker are never
//!   NULL → `writep(true)`. `function` is the one exception in the whole
//!   tree — `EV_CeilingCrushStop` (p_ceilng.c:316) sets it to NULL for an
//!   in-stasis ceiling, so a stasis ceiling's function word is `0`. The
//!   port's stasis representation is `ceil_direction == 0` (p_ceil.rs,
//!   spec stays `Some(SPEC_CEILING)` and the `activeceilings` slot is kept),
//!   so the archive emits `writep(ceil_direction != 0)` for ceilings and
//!   `writep(true)` for every other kind (plats/doors/floors/lights are
//!   never NULL-functioned in this tree). This also covers the ref's
//!   `function == NULL` + found-in-`activeceilings` arm (:1712-1725), which
//!   writes the SAME `tc_ceiling` record as a normal ceiling.
//!
//!   `sector` is the sector **index** (`sector - sectors`, written
//!   unconditionally); `crush` flags are 4-byte ints (the port stores
//!   `bool`); `floormove_t->texture` is **16-bit** while its neighbours are
//!   32-bit.
//! * [`unarchive_specials`] mirrors the read (p_saveg.c:1793-1890): tag,
//!   `read_pad()`, the struct fields into a fresh `Thinker`, then the ref's
//!   fixups — `sector->specialdata = this` for ceiling/door/floor/plat
//!   (mirroring the spawn functions in `p_ceil.rs` / `p_doors.rs` /
//!   `p_floor.rs` / `p_plats.rs`), `P_AddThinker` (the port's
//!   `thinkers.push`), `P_AddActiveCeiling` for ceilings and
//!   `P_AddActivePlat` for plats. The ref's thinker function-pointer
//!   restoration (`function.acp1 = T_MoveCeiling` / `T_PlatRaise`, guarded
//!   by "read pointer word was non-zero") is a **no-op** in the port: the
//!   port discriminates by `spec`, and the in-stasis state a NULL function
//!   would encode lives in the record's own `ceil_direction` field.
//!   Unknown tag → the port's `i_error` convention (`eprintln!`).
//!   `tc_endspecials=7` terminates.
//!
//! Source of truth: `ref/doomgeneric/doomgeneric/p_saveg.c` (writers/readers
//! read directly), the spawn functions in `p_ceil.rs` / `p_doors.rs` /
//! `p_floor.rs` / `p_plats.rs` / `p_spec.rs` as the rebuild templates.

use crate::engine::Engine;
use crate::game::Thinker;
use crate::p_spec::{
    SPEC_CEILING, SPEC_DOOR, SPEC_FLOOR, SPEC_GLOW, SPEC_LIGHTFLASH, SPEC_PLAT, SPEC_STROBE,
};
use super::SaveReader;
use super::SaveWriter;

/// `specials_e` (p_saveg.c:1678-1689).
const TC_CEILING: u8 = 0;
const TC_DOOR: u8 = 1;
const TC_FLOOR: u8 = 2;
const TC_PLAT: u8 = 3;
const TC_FLASH: u8 = 4;
const TC_STROBE: u8 = 5;
const TC_GLOW: u8 = 6;
const TC_ENDSPECIALS: u8 = 7;

/// `P_ArchiveSpecials` (p_saveg.c:1704).
pub fn archive_specials(w: &mut SaveWriter, e: &Engine) {
    // Save off the current specials thinkers, in list order. Mobj thinkers
    // are skipped (C: their function matches no if-chain arm).
    for t in &e.thinkers {
        if t.is_mobj {
            continue;
        }
        match t.spec {
            Some(SPEC_CEILING) => {
                w.write8(TC_CEILING);
                w.write_pad();
                write_ceiling(w, t);
            }
            Some(SPEC_DOOR) => {
                w.write8(TC_DOOR);
                w.write_pad();
                write_door(w, t);
            }
            Some(SPEC_FLOOR) => {
                w.write8(TC_FLOOR);
                w.write_pad();
                write_floor(w, t);
            }
            Some(SPEC_PLAT) => {
                w.write8(TC_PLAT);
                w.write_pad();
                write_plat(w, t);
            }
            Some(SPEC_LIGHTFLASH) => {
                w.write8(TC_FLASH);
                w.write_pad();
                write_lightflash(w, t);
            }
            Some(SPEC_STROBE) => {
                w.write8(TC_STROBE);
                w.write_pad();
                write_strobe(w, t);
            }
            Some(SPEC_GLOW) => {
                w.write8(TC_GLOW);
                w.write_pad();
                write_glow(w, t);
            }
            // SPEC_FIREFLICKER: the ref's if-chain has no default — a
            // T_FireFlicker thinker writes no record at all. `None`: a
            // thinker the port has "removed" (spec cleared on removal), which
            // C would have unlinked from the thinkercap already. Both write
            // nothing, byte-for-byte.
            _ => {}
        }
    }

    // Add a terminating marker.
    w.write8(TC_ENDSPECIALS);
}

/// The `saveg_write_thinker_t` triple (p_saveg.c:285): `prev`, `next`,
/// `function`. `prev`/`next` of a linked thinker are never NULL; `function`
/// is NULL only for an in-stasis ceiling (p_ceilng.c:316) — pass
/// `function_present = ceil_direction != 0` for ceiling records, `true` for
/// everything else.
fn write_thinker_triple(w: &mut SaveWriter, function_present: bool) {
    w.writep(true);
    w.writep(true);
    w.writep(function_present);
}

/// `saveg_write_ceiling_t` (p_saveg.c:944).
fn write_ceiling(w: &mut SaveWriter, t: &Thinker) {
    write_thinker_triple(w, t.ceil_direction != 0);

    // ceiling_e type
    w.write_enum(t.ceil_type);
    // sector_t* sector — the index (`sector - sectors`)
    w.write32(t.ceil_sector.expect("ceiling thinker without sector") as i32);
    // fixed_t bottomheight / topheight / speed
    w.write32(t.ceil_bottomheight);
    w.write32(t.ceil_topheight);
    w.write32(t.ceil_speed);
    // boolean crush (4-byte int)
    w.write32(t.ceil_crush as i32);
    // int direction / tag / olddirection
    w.write32(t.ceil_direction);
    w.write32(t.ceil_tag);
    w.write32(t.ceil_olddirection);
}

/// `saveg_write_vldoor_t` (p_saveg.c:1011). Note: `vldoor_t` has no
/// `crush`/`tag` fields — they simply are not on the wire.
fn write_door(w: &mut SaveWriter, t: &Thinker) {
    write_thinker_triple(w, true);

    // vldoor_e type
    w.write_enum(t.door_type);
    // sector_t* sector — the index
    w.write32(t.door_sector.expect("door thinker without sector") as i32);
    // fixed_t topheight / speed
    w.write32(t.door_topheight);
    w.write32(t.door_speed);
    // int direction / topwait / topcountdown
    w.write32(t.door_direction);
    w.write32(t.door_topwait);
    w.write32(t.door_topcountdown);
}

/// `saveg_write_floormove_t` (p_saveg.c:1075). Field order differs from its
/// neighbours: `crush` comes BEFORE `sector`, and `texture` is 16-bit.
fn write_floor(w: &mut SaveWriter, t: &Thinker) {
    write_thinker_triple(w, true);

    // floor_e type
    w.write_enum(t.floor_type);
    // boolean crush (4-byte int)
    w.write32(t.floor_crush as i32);
    // sector_t* sector — the index
    w.write32(t.floor_sector.expect("floor thinker without sector") as i32);
    // int direction / newspecial
    w.write32(t.floor_direction);
    w.write32(t.floor_newspecial);
    // short texture — 16-BIT (the port stores i32)
    w.write16(t.floor_texture as i16);
    // fixed_t floordestheight / speed
    w.write32(t.floor_destheight);
    w.write32(t.floor_speed);
}

/// `saveg_write_plat_t` (p_saveg.c:1151). No thinker-triple surprises: a
/// plat's `function` is never NULL in this tree (stasis is the
/// `PLAT_IN_STASIS` status, not a NULL function).
fn write_plat(w: &mut SaveWriter, t: &Thinker) {
    write_thinker_triple(w, true);

    // sector_t* sector — the index
    w.write32(t.plat_sector.expect("plat thinker without sector") as i32);
    // fixed_t speed / low / high
    w.write32(t.plat_speed);
    w.write32(t.plat_low);
    w.write32(t.plat_high);
    // int wait / count
    w.write32(t.plat_wait);
    w.write32(t.plat_count);
    // plat_e status / oldstatus
    w.write_enum(t.plat_status);
    w.write_enum(t.plat_oldstatus);
    // boolean crush (4-byte int)
    w.write32(t.plat_crush as i32);
    // int tag
    w.write32(t.plat_tag);
    // plattype_e type
    w.write_enum(t.plat_type);
}

/// `saveg_write_lightflash_t` (p_saveg.c:1221). Note the field order:
/// `maxlight` BEFORE `minlight` (strobe_t swaps them).
fn write_lightflash(w: &mut SaveWriter, t: &Thinker) {
    write_thinker_triple(w, true);

    // sector_t* sector — the index
    w.write32(t.spec_sector.expect("lightflash thinker without sector") as i32);
    // int count
    w.write32(t.spec_count);
    // int maxlight / minlight
    w.write32(t.spec_maxlight);
    w.write32(t.spec_minlight);
    // int maxtime / mintime: the port does not store these — they are the
    // constants `P_SpawnLightFlash` (p_lights.c:117, the only constructor of
    // a lightflash_t in this tree) sets and `T_LightFlash` never changes
    // (it re-rolls `count` with the hardcoded masks `&64` / `&7`, p_spec.rs).
    w.write32(64);
    w.write32(7);
}

/// `saveg_write_strobe_t` (p_saveg.c:1276).
fn write_strobe(w: &mut SaveWriter, t: &Thinker) {
    write_thinker_triple(w, true);

    // sector_t* sector — the index
    w.write32(t.spec_sector.expect("strobe thinker without sector") as i32);
    // int count
    w.write32(t.spec_count);
    // int minlight / maxlight (swapped vs lightflash_t)
    w.write32(t.spec_minlight);
    w.write32(t.spec_maxlight);
    // int darktime / brighttime
    w.write32(t.spec_darktime);
    w.write32(t.spec_brighttime);
}

/// `saveg_write_glow_t` (p_saveg.c:1325).
fn write_glow(w: &mut SaveWriter, t: &Thinker) {
    write_thinker_triple(w, true);

    // sector_t* sector — the index
    w.write32(t.spec_sector.expect("glow thinker without sector") as i32);
    // int minlight / maxlight
    w.write32(t.spec_minlight);
    w.write32(t.spec_maxlight);
    // int direction
    w.write32(t.spec_direction);
}

/// The `saveg_read_thinker_t` triple (p_saveg.c:272-283): consume the three
/// normalised pointer words. The port stores no list pointers (the Vec is
/// the list); the one semantic use the ref makes of the `function` word —
/// restoring `T_MoveCeiling` / `T_PlatRaise` only when it was non-NULL — is
/// unnecessary here: the port discriminates by `spec`, and an in-stasis
/// ceiling's state is carried by the record's own `direction` field.
fn read_thinker_triple(r: &mut SaveReader) {
    let _ = r.readp(); // prev
    let _ = r.readp(); // next
    let _ = r.readp(); // function
}

/// `P_UnArchiveSpecials` (p_saveg.c:1793).
pub fn unarchive_specials(r: &mut SaveReader, e: &mut Engine) {
    // Read in saved thinkers until the terminator.
    loop {
        let tclass = r.read8();
        match tclass {
            TC_ENDSPECIALS => return, // end of list

            TC_CEILING => {
                r.read_pad();
                // Rebuild template: EV_DoCeiling (p_ceil.rs:165-213).
                let mut t = Thinker::default();
                read_thinker_triple(r);
                t.spec = Some(SPEC_CEILING);
                t.ceil_type = r.read_enum();
                t.ceil_sector = Some(r.read32() as usize);
                t.ceil_bottomheight = r.read32();
                t.ceil_topheight = r.read32();
                t.ceil_speed = r.read32();
                t.ceil_crush = r.read32() != 0;
                // In-stasis (C: function == NULL) arrives here as
                // direction == 0 — the record's own field, no fixup needed.
                t.ceil_direction = r.read32();
                t.ceil_tag = r.read32();
                t.ceil_olddirection = r.read32();

                let idx = e.thinkers.len() as u32;
                let sec = t.ceil_sector.expect("ceiling record without sector");
                // ceiling->sector->specialdata = ceiling
                e.level.as_mut().unwrap().sectors[sec].specialdata = Some(idx);
                // P_AddThinker + P_AddActiveCeiling
                e.thinkers.push(t);
                e.p_add_active_ceiling(idx);
            }

            TC_DOOR => {
                r.read_pad();
                // Rebuild template: EV_DoDoor (p_doors.rs:190-242).
                let mut t = Thinker::default();
                read_thinker_triple(r);
                t.spec = Some(SPEC_DOOR);
                t.door_type = r.read_enum();
                t.door_sector = Some(r.read32() as usize);
                t.door_topheight = r.read32();
                t.door_speed = r.read32();
                t.door_direction = r.read32();
                t.door_topwait = r.read32();
                t.door_topcountdown = r.read32();

                let idx = e.thinkers.len() as u32;
                let sec = t.door_sector.expect("door record without sector");
                // door->sector->specialdata = door
                e.level.as_mut().unwrap().sectors[sec].specialdata = Some(idx);
                // P_AddThinker (no active list for doors)
                e.thinkers.push(t);
            }

            TC_FLOOR => {
                r.read_pad();
                // Rebuild template: EV_DoFloor (p_floor.rs:109-116ff).
                let mut t = Thinker::default();
                read_thinker_triple(r);
                t.floor_type = r.read_enum();
                t.floor_crush = r.read32() != 0;
                t.floor_sector = Some(r.read32() as usize);
                t.floor_direction = r.read32();
                t.floor_newspecial = r.read32();
                // short texture — 16-bit in the file
                t.floor_texture = r.read16() as i32;
                t.floor_destheight = r.read32();
                t.floor_speed = r.read32();
                t.spec = Some(SPEC_FLOOR);

                let idx = e.thinkers.len() as u32;
                let sec = t.floor_sector.expect("floor record without sector");
                // floor->sector->specialdata = floor
                e.level.as_mut().unwrap().sectors[sec].specialdata = Some(idx);
                // P_AddThinker (no active list for floors)
                e.thinkers.push(t);
            }

            TC_PLAT => {
                r.read_pad();
                // Rebuild template: EV_DoPlat (p_plats.rs:211-296).
                let mut t = Thinker::default();
                read_thinker_triple(r);
                t.plat_sector = Some(r.read32() as usize);
                t.plat_speed = r.read32();
                t.plat_low = r.read32();
                t.plat_high = r.read32();
                t.plat_wait = r.read32();
                t.plat_count = r.read32();
                t.plat_status = r.read_enum();
                t.plat_oldstatus = r.read_enum();
                t.plat_crush = r.read32() != 0;
                t.plat_tag = r.read32();
                t.plat_type = r.read_enum();
                t.spec = Some(SPEC_PLAT);

                let idx = e.thinkers.len() as u32;
                let sec = t.plat_sector.expect("plat record without sector");
                // plat->sector->specialdata = plat
                e.level.as_mut().unwrap().sectors[sec].specialdata = Some(idx);
                // P_AddThinker + P_AddActivePlat
                e.thinkers.push(t);
                e.p_add_active_plat(idx);
            }

            TC_FLASH => {
                r.read_pad();
                // Rebuild template: P_SpawnLightFlash (p_spec.rs:200-215).
                let mut t = Thinker::default();
                read_thinker_triple(r);
                t.spec_sector = Some(r.read32() as usize);
                t.spec_count = r.read32();
                t.spec_maxlight = r.read32();
                t.spec_minlight = r.read32();
                // maxtime (64) / mintime (7) are not stored by the port.
                let _ = r.read32();
                let _ = r.read32();
                t.spec = Some(SPEC_LIGHTFLASH);
                // P_AddThinker only — lights are not on an active list.
                e.thinkers.push(t);
            }

            TC_STROBE => {
                r.read_pad();
                // Rebuild template: P_SpawnStrobeFlash (p_spec.rs:238-260).
                let mut t = Thinker::default();
                read_thinker_triple(r);
                t.spec_sector = Some(r.read32() as usize);
                t.spec_count = r.read32();
                t.spec_minlight = r.read32();
                t.spec_maxlight = r.read32();
                t.spec_darktime = r.read32();
                t.spec_brighttime = r.read32();
                t.spec = Some(SPEC_STROBE);
                // P_AddThinker only.
                e.thinkers.push(t);
            }

            TC_GLOW => {
                r.read_pad();
                // Rebuild template: P_SpawnGlowingLight (p_spec.rs:282-294).
                let mut t = Thinker::default();
                read_thinker_triple(r);
                t.spec_sector = Some(r.read32() as usize);
                t.spec_minlight = r.read32();
                t.spec_maxlight = r.read32();
                t.spec_direction = r.read32();
                t.spec = Some(SPEC_GLOW);
                // P_AddThinker only.
                e.thinkers.push(t);
            }

            // I_Error ("P_UnarchiveSpecials:Unknown tclass %i in savegame")
            // — the port's i_error convention (see p_plats.rs).
            _ => {
                eprintln!(
                    "I_Error: P_UnarchiveSpecials:Unknown tclass {} in savegame",
                    tclass
                );
            }
        }
    }
}