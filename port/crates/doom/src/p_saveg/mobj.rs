//! `P_ArchiveThinkers` / `P_UnArchiveThinkers` + `saveg_write_mobj_t` /
//! `saveg_read_mobj_t` (ref `p_saveg.c:421-534`, `1592-1672`).
//!
//! The mobj record is 154 bytes, in the exact C field order (verified against
//! `saveg_write_mobj_t` / `saveg_read_mobj_t` in this tree):
//!
//! ```text
//! thinker.prev(P) thinker.next(P) thinker.function.acp1(P)   12 B
//! x y z            (fixed_t 32LE)                            12 B
//! snext(P) sprev(P)                                           8 B
//! angle (32)                                                  4 B
//! sprite (enum 32) frame (int 32)                             8 B
//! bnext(P) bprev(P) subsector(P)                             12 B
//! floorz ceilingz radius height                              16 B
//! momx momy momz validcount                                  16 B
//! type (enum 32) info(P) tics                                12 B
//! state (32) flags health movedir movecount                  20 B
//! target(P) reactiontime threshold                           12 B
//! player (1-based int32, 0 = NULL) lastlook                   8 B
//! spawnpoint (five 16LE shorts)                               10 B
//! tracer(P)                                                   4 B
//!                                                        = 154 B
//! ```
//!
//! Fidelity notes (all verified against the ref and the port's own helpers):
//!
//! * Pointer words are normalised to 0/1 by the harness (`writep`/`readp`),
//!   but the null-ness still has to match what the ref would write:
//!   - `thinker.prev/next/function`: never NULL for a thinker in the list —
//!     the `thinkercap` sentinel ends the chains (ref `P_AddThinker`,
//!     `p_tick.c:58-64`) — so `writep(true)` ×3.
//!   - `snext/sprev`: the sector thing-list is a real doubly-linked list whose
//!     head has `sprev == NULL` and whose tail has `snext == NULL` (ref
//!     `P_SetThingPosition`, `p_maputl.c:409-415`); `MF_NOSECTOR` mobjs keep
//!     both NULL (`P_SpawnMobj` memsets, `p_mobj.c:517`). The port's
//!     `p_set_thing_position`/`p_unset_thing_position` (`p_maputl.rs`)
//!     maintain exactly the same shape, so `writep(opt.is_some())` is
//!     ref-faithful. Same for `bnext/bprev` on the blockmap list.
//!   - `info`: `&mobjinfo[mo->type]`, always non-NULL for a live mobj →
//!     `writep(true)`.
//!   - `target`/`tracer`/`subsector`: `writep(opt.is_some())`.
//! * `sprite`/`frame` are not stored on the port's `Thinker`: in the ref the
//!   only writers are `P_SpawnMobj` (`p_mobj.c:539-540`) and `P_SetMobjState`
//!   (`p_mobj.c:66-67`), both of which set `states[mo->state].sprite` /
//!   `.frame`. Derive them from `state` on save; on load they are consumed
//!   and dropped (renderer-only, re-derived from `state` everywhere in the
//!   port).
//! * `player` is a 1-based index in the file (`player - players + 1`, 0 for
//!   NULL; ref `p_saveg.c:516-524`); the port's `Thinker.player` is a 0-based
//!   `Option<u32>`. On load the ref also re-establishes
//!   `players[pl - 1].mo = str` (`p_saveg.c:399-409`) — mirrored below.
//! * `state` is the `states`-relative index (ref writes `state - states`);
//!   the port stores that index already (`-1` only on a dead mobj, which
//!   never appears in the archive list).
//! * `spawnpoint` is a `mapthing_t`: five 16-bit LE shorts, x, y, angle,
//!   type, options (ref `saveg_write_mapthing_t`, `p_saveg.c:226-242`).
//! * `unarchive_thinkers` first destroys every current thinker the way the
//!   ref does (`p_saveg.c:1627-1640`): mobjs via `P_RemoveMobj` — which also
//!   queues dropped special items on the respawn queue, a genuine vanilla
//!   quirk of the load path — then an empty list (`P_InitThinkers`). On the
//!   port `e.thinkers` holds the freshly spawned level (`G_DoLoadGame` runs
//!   `G_InitNew` → `load_level` before unarchiving, mirroring the ref's
//!   `g_game.c:1572-1579`), so the destroy walks the Vec, calls
//!   `p_remove_mobj` on each live mobj (unlink + item queue + sound stop),
//!   and clears the Vec. Post-read fixups (`p_saveg.c:1656-1663`):
//!   `target`/`tracer` NULL, position rebuilt via `p_set_thing_position`
//!   (so `subsector`/`snext`/`sprev`/`bnext`/`bprev` come from the level,
//!   not the file), `floorz`/`ceilingz` from the subsector's sector, and
//!   `is_mobj = true` (the ref's `thinker.function = P_MobjThinker`). The
//!   ref's `mobj->info = &mobjinfo[mobj->type]` needs no port field — info
//!   is derived from `type_` on demand.
//!
//! Source of truth: `ref/doomgeneric/doomgeneric/p_saveg.c` (read the
//! writers/readers directly), port `Thinker` in `game.rs`, `p_mobj.rs` /
//! `p_maputl.rs` for the position/removal helpers.

use crate::engine::Engine;
use crate::game::Thinker;
use crate::info::STATES;
use super::SaveReader;
use super::SaveWriter;

/// `thinkerclass_t` (p_saveg.c:1581): `tc_end = 0`, `tc_mobj = 1`.
const TC_END: u8 = 0;
const TC_MOBJ: u8 = 1;

/// `saveg_write_mobj_t` (p_saveg.c:421): the 154-byte mobj record.
fn write_mobj(w: &mut SaveWriter, t: &Thinker) {
    // thinker_t (p_saveg.c:285-295): prev / next / function. All three are
    // never NULL for a thinker in the list (the thinkercap sentinel ends the
    // chains, p_tick.c:58-64), so the harness sees 1/1/1.
    w.writep(true); // thinker.prev
    w.writep(true); // thinker.next
    w.writep(true); // thinker.function.acp1 == P_MobjThinker

    w.write32(t.x);
    w.write32(t.y);
    w.write32(t.z);

    // snext/sprev: the sector thing-list. Null-ness mirrors the ref: list
    // head has sprev = NULL, tail has snext = NULL, and MF_NOSECTOR mobjs
    // leave both NULL (P_SpawnMobj memsets the mobj, p_mobj.c:517, and
    // P_SetThingPosition skips the sector links). The port's
    // p_set_thing_position/p_unset_thing_position maintain the same shape,
    // so is_some() is ref-faithful.
    w.writep(t.snext.is_some());
    w.writep(t.sprev.is_some());

    w.write32(t.angle);

    // sprite/frame: derived from the state — the ref's only writers are
    // P_SpawnMobj (p_mobj.c:539-540) and P_SetMobjState (p_mobj.c:66-67),
    // both setting states[mo->state].sprite / .frame. A live mobj always has
    // a valid state (state == -1 only happens on the way out of
    // P_SetMobjState, right before removal); the 0s are a dead-slot guard.
    let (sprite, frame) = if t.state >= 0 {
        (STATES[t.state as usize].sprite as i32, STATES[t.state as usize].frame)
    } else {
        (0, 0)
    };
    w.write_enum(sprite);
    w.write32(frame);

    // bnext/bprev: the blockmap list — same null shape as the sector list
    // (head has bprev = NULL, tail has bnext = NULL; MF_NOBLOCKMAP mobjs and
    // off-map positions leave both NULL, p_maputl.c:432-443).
    w.writep(t.bnext.is_some());
    w.writep(t.bprev.is_some());

    w.writep(t.subsector.is_some());

    w.write32(t.floorz);
    w.write32(t.ceilingz);
    w.write32(t.radius);
    w.write32(t.height);
    w.write32(t.momx);
    w.write32(t.momy);
    w.write32(t.momz);
    w.write32(t.validcount);
    w.write_enum(t.type_);

    // info = &mobjinfo[mo->type]: never NULL for a live mobj.
    w.writep(true);

    w.write32(t.tics);
    // ref: `saveg_write32(str->state - states)` — the states-relative index,
    // which is what the port stores.
    w.write32(t.state);
    w.write32(t.flags);
    w.write32(t.health);
    w.write32(t.movedir);
    w.write32(t.movecount);
    w.writep(t.target.is_some());
    w.write32(t.reactiontime);
    w.write32(t.threshold);

    // player: 1-based index, 0 = NULL (p_saveg.c:516-524).
    w.write32(t.player.map(|p| p as i32 + 1).unwrap_or(0));

    w.write32(t.lastlook);

    // spawnpoint: mapthing_t — five 16-bit LE shorts (p_saveg.c:226-242).
    for &v in &t.spawnpoint {
        w.write16(v as i16);
    }

    w.writep(t.tracer.is_some());
}

/// `saveg_read_mobj_t` (p_saveg.c:301): consume a 154-byte record into a
/// fresh [`Thinker`].
///
/// Pointer words are consumed but discarded: the list links, `subsector`,
/// `target` and `tracer` are rebuilt / NULLed by the caller's fixups
/// (p_saveg.c:1656-1658), and `info` is derived from `type_`. `sprite` and
/// `frame` have nowhere to live on the port's `Thinker` (they are always
/// `states[state].sprite` / `.frame`, re-derived everywhere), so they are
/// consumed and dropped. Returns the raw 1-based `player` word so the caller
/// can re-establish `players[pl - 1].mo` (p_saveg.c:399-409).
fn read_mobj(r: &mut SaveReader) -> (Thinker, i32) {
    let mut t = Thinker::default();
    // ref: thinker.function.acp1 = P_MobjThinker (p_saveg.c:1662).
    t.is_mobj = true;

    // thinker_t: prev / next / function — consumed, discarded (the port's
    // list linkage is the Vec position).
    r.readp(); // prev
    r.readp(); // next
    r.readp(); // function (acp1)

    t.x = r.read32();
    t.y = r.read32();
    t.z = r.read32();

    // snext/sprev/bnext/bprev/subsector: consumed, discarded —
    // P_SetThingPosition rebuilds them from the level (p_saveg.c:1658).
    r.readp(); // snext
    r.readp(); // sprev

    t.angle = r.read32();

    // sprite / frame: renderer-only, derived from `state` (see write_mobj);
    // consumed to advance the reader.
    r.read_enum(); // sprite
    r.read32(); // frame

    r.readp(); // bnext
    r.readp(); // bprev
    r.readp(); // subsector

    // floorz/ceilingz: read into the struct (as the ref does) but overwritten
    // from the subsector's sector right after the position rebuild.
    t.floorz = r.read32();
    t.ceilingz = r.read32();
    t.radius = r.read32();
    t.height = r.read32();
    t.momx = r.read32();
    t.momy = r.read32();
    t.momz = r.read32();
    t.validcount = r.read32();
    t.type_ = r.read_enum();

    // info = &mobjinfo[type]: the port derives info from type_ on demand —
    // nothing to store; consumed.
    r.readp();

    t.tics = r.read32();
    // ref: `str->state = &states[saveg_read32()]` — the port stores the
    // states-relative index directly.
    t.state = r.read32();
    t.flags = r.read32();
    t.health = r.read32();
    t.movedir = r.read32();
    t.movecount = r.read32();

    // target: the ref NULLs it right after the read (p_saveg.c:1656) —
    // leaving it None is equivalent; consumed.
    r.readp();

    t.reactiontime = r.read32();
    t.threshold = r.read32();

    // player (p_saveg.c:398-409): 1-based index; > 0 selects players[pl - 1].
    let pl = r.read32();
    t.player = if pl > 0 { Some((pl - 1) as u32) } else { None };

    t.lastlook = r.read32();

    // spawnpoint: five 16-bit LE shorts (p_saveg.c:208-224).
    for slot in t.spawnpoint.iter_mut() {
        *slot = r.read16() as i32;
    }

    // tracer: the ref NULLs it right after the read (p_saveg.c:1657).
    r.readp();

    (t, pl)
}

/// `P_ArchiveThinkers` (p_saveg.c:1592): tag byte `tc_mobj = 1`, a pad to the
/// next 4-byte boundary, then the 154-byte record, per mobj thinker in list
/// (Vec) order; non-mobj thinkers are silently skipped (the ref's `I_Error`
/// is commented out, p_saveg.c:1608). Terminating tag byte `tc_end = 0`.
pub fn archive_thinkers(w: &mut SaveWriter, e: &Engine) {
    let mut n_records = 0usize;
    for t in &e.thinkers {
        if !t.is_mobj {
            // Non-mobj thinkers (specials, lazily-removed slots) are skipped
            // here — specials are archived by P_ArchiveSpecials.
            continue;
        }
        n_records += 1;
        w.write8(TC_MOBJ);
        w.write_pad();
        write_mobj(w, t);
    }
    if std::env::var_os("DOOM1048_SECDUMP").is_some() {
        eprintln!("SECDUMP mobj_records={n_records} mobj_bytes={}", w.len());
    }
    // Terminating marker (p_saveg.c:1612).
    w.write8(TC_END);
}

/// `P_UnArchiveThinkers` (p_saveg.c:1620): destroy all current thinkers, then
/// read mobj records until `tc_end`, applying the ref's post-read fixups.
pub fn unarchive_thinkers(r: &mut SaveReader, e: &mut Engine) {
    // Destroy the current thinkers (p_saveg.c:1627-1639). At this point the
    // level was just reloaded fresh by G_InitNew (G_DoLoadGame: G_InitNew →
    // P_UnArchive*, mirroring the ref's g_game.c:1572-1579), so e.thinkers
    // holds the freshly spawned map things. The ref removes each mobj via
    // P_RemoveMobj — which unlinks the sector/blockmap lists, stops any
    // playing sound, and queues dropped special items on the respawn queue
    // (a genuine vanilla quirk of the load path, p_mobj.c:574-586) — then
    // Z_Frees the rest; the port's p_remove_mobj is the exact mirror, and
    // clearing the Vec is the P_InitThinkers equivalent (p_saveg.c:1640):
    // every mobj has been unlinked, so sector_thinglist/blocklinks are clean
    // and no index references survive.
    for i in 0..e.thinkers.len() {
        if e.thinkers[i].is_mobj {
            e.p_remove_mobj(i as u32);
        }
        // Non-mobj thinkers (specials) need no port-side teardown: the ref's
        // Z_Free is just dropping the slot, which clear() below does.
    }
    e.thinkers.clear();

    // Read in saved thinkers (p_saveg.c:1642-1670).
    loop {
        let tclass = r.read8();
        match tclass {
            TC_END => return, // end of list
            TC_MOBJ => {
                r.read_pad();
                let (t, pl) = read_mobj(r);
                // P_AddThinker (p_saveg.c:1663): the port appends — the Vec
                // position is the list link.
                let idx = e.thinkers.len() as u32;
                e.thinkers.push(t);

                // Post-read fixups (p_saveg.c:1656-1663). target/tracer are
                // already None (read_mobj consumed and dropped them, exactly
                // as the ref NULLs them). Rebuild the position from the level
                // so subsector/snext/sprev/bnext/bprev come from the geometry,
                // not the file.
                e.p_set_thing_position(idx);

                // ref: mobj->info = &mobjinfo[mobj->type] — the port derives
                // info from type_ on demand; nothing to store.

                // floorz/ceilingz from the subsector's sector (p_saveg.c:
                // 1660-1661), same shape as p_spawn_mobj.
                let (floorz, ceilingz) = {
                    let lvl = e.level.as_ref().unwrap();
                    let ss = e.thinkers[idx as usize].subsector.unwrap() as usize;
                    let sec = lvl.subsectors[ss].sector.unwrap();
                    (lvl.sectors[sec].floorheight, lvl.sectors[sec].ceilingheight)
                };
                e.thinkers[idx as usize].floorz = floorz;
                e.thinkers[idx as usize].ceilingz = ceilingz;

                // ref: mobj->thinker.function.acp1 = P_MobjThinker — the
                // port's marker is is_mobj, already set by read_mobj.

                // Re-establish the player linkage (p_saveg.c:399-409 did this
                // during the read; the port wires it once the Vec index is
                // known).
                if pl > 0 {
                    let pi = (pl - 1) as usize;
                    e.players[pi].mo = Some(idx as i32);
                }
            }
            other => e.i_error(&format!("Unknown tclass {} in savegame", other)),
        }
    }
}